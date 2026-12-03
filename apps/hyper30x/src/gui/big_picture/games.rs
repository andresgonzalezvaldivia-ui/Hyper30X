//! Mis juegos: the whole library. A menu on the left (Juegos, Historial,
//! Añadir juego, Administrar); on the right, the grid of games (by the last
//! played or by name, Y changes it), the last sessions, or each game's
//! figures with taking it off the list. Menu on a game opens its options:
//! play, prepare, take off the list.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, vec2,
};

use super::super::gamepad::Press;
use super::super::i18n::{tr, trf};
use super::super::sounds::Sound;
use super::super::theme::{self, MUTED, OK, TEXT, WARNING};
use super::icons::{self, Icon};
use super::motion::{self, Spot};
use super::{Ask, Launcher, clock, dialog, hints, nav, page_time};
use crate::consola::when;

/// The menu on the left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Tab {
    #[default]
    Games,
    History,
    Add,
    Manage,
}

const TABS: [(Tab, &str, Icon); 4] = [
    (Tab::Games, "Juegos", Icon::Pad),
    (Tab::History, "Historial", Icon::Clock),
    (Tab::Add, "Añadir juego", Icon::Plus),
    (Tab::Manage, "Administrar", Icon::Gear),
];

/// The grid's order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Sort {
    #[default]
    Recent,
    Name,
}

/// The page's own state, kept while Big Picture is open.
#[derive(Debug, Default)]
pub(super) struct GamesState {
    tab: Tab,
    sort: Sort,
    /// The focus is in the menu on the left (else on the right).
    in_menu: bool,
    /// The menu's line with the focus.
    menu: usize,
    /// The game (or line) with the focus on the right.
    at: usize,
    /// A game's options are open: its title and the option with the focus.
    options: Option<(u32, usize)>,
}

/// Games in a row of the grid.
const COLUMNS: usize = 5;
/// A game's options.
const OPTIONS: [&str; 3] = ["Jugar", "Preparar", "Quitar de la lista"];

impl Launcher {
    /// The library's titles in the grid's order.
    fn games_in_order(&self) -> Vec<u32> {
        let games = match self.big.games.sort {
            Sort::Recent => self.consola.recent(),
            Sort::Name => self.consola.by_name(),
        };
        games.iter().map(|g| g.title_id).collect()
    }

    /// Asks before taking `title_id` off the list.
    pub(super) fn ask_remove(&mut self, title_id: u32) {
        let name = self
            .consola
            .game(title_id)
            .map(|g| g.nombre.clone())
            .unwrap_or_default();
        self.big.dialog = Some((
            dialog::Confirm::new(
                trf("¿Quitar {game} de la lista?", &[("game", &name)]),
                tr("Sus hitos y su historial se quedan."),
                tr("Quitar"),
            ),
            Ask::RemoveGame(title_id),
        ));
    }

    /// An option of a game's.
    fn game_option(&mut self, title_id: u32, option: usize) {
        match option {
            0 => self.play_from_home(title_id),
            1 => self.prepare_title(title_id, false),
            _ => self.ask_remove(title_id),
        }
    }

    /// What `press` does on the page.
    fn games_press(&mut self, press: Press, ids: &[u32]) {
        let rows = match self.big.games.tab {
            Tab::Games | Tab::Manage => ids.len(),
            Tab::History => self.consola.history.len(),
            Tab::Add => 0,
        };
        let g = &mut self.big.games;
        if let Some((title_id, at)) = g.options {
            match press {
                Press::Up => g.options = Some((title_id, at.saturating_sub(1))),
                Press::Down => g.options = Some((title_id, (at + 1).min(OPTIONS.len() - 1))),
                Press::Back | Press::Menu => {
                    g.options = None;
                    // Back on the page: its frame shows anew.
                    self.big.ring.reset();
                }
                Press::Accept => {
                    g.options = None;
                    self.big.ring.reset();
                    self.game_option(title_id, at);
                }
                _ => {}
            }
            return;
        }
        match press {
            Press::Back => {
                self.big.go_back();
                return;
            }
            Press::Y if g.tab == Tab::Games => {
                g.sort = match g.sort {
                    Sort::Recent => Sort::Name,
                    Sort::Name => Sort::Recent,
                };
                g.at = 0;
                return;
            }
            Press::Lb | Press::Rb => {
                let i = TABS.iter().position(|t| t.0 == g.tab).unwrap_or(0);
                let next = if press == Press::Lb {
                    i.saturating_sub(1)
                } else {
                    (i + 1).min(TABS.len() - 1)
                };
                g.tab = TABS[next].0;
                g.menu = next;
                g.at = 0;
                return;
            }
            _ => {}
        }
        if g.in_menu || rows == 0 && press == Press::Left {
            g.in_menu = true;
            match press {
                Press::Up => g.menu = g.menu.saturating_sub(1),
                Press::Down => g.menu = (g.menu + 1).min(TABS.len() - 1),
                Press::Right if rows > 0 => g.in_menu = false,
                Press::Accept => {
                    let tab = TABS[g.menu].0;
                    if tab == Tab::Add {
                        self.pick();
                    } else {
                        g.tab = tab;
                        g.at = 0;
                        g.in_menu = rows == 0;
                    }
                }
                _ => {}
            }
            return;
        }
        match g.tab {
            Tab::Games => match press {
                Press::Left if g.at.is_multiple_of(COLUMNS) => g.in_menu = true,
                Press::Accept => {
                    if let Some(&title_id) = ids.get(g.at) {
                        self.choose_game(title_id);
                    }
                }
                Press::Menu => {
                    if let Some(&title_id) = ids.get(g.at) {
                        g.options = Some((title_id, 0));
                        // The options are a surface of their own: the
                        // frame shows there anew.
                        self.big.ring.reset();
                    }
                }
                press => g.at = nav::grid_move(g.at, press, ids.len(), COLUMNS),
            },
            Tab::History | Tab::Manage => match press {
                Press::Left => g.in_menu = true,
                Press::Up => g.at = g.at.saturating_sub(1),
                Press::Down => g.at = (g.at + 1).min(rows.saturating_sub(1)),
                Press::Accept if g.tab == Tab::Manage => {
                    if let Some(&title_id) = ids.get(g.at) {
                        self.ask_remove(title_id);
                    }
                }
                _ => {}
            },
            Tab::Add => {
                if matches!(press, Press::Left) {
                    g.in_menu = true;
                } else if press == Press::Accept {
                    self.pick();
                }
            }
        }
    }

    /// Mis juegos, the whole window.
    pub(super) fn games_page(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
        quiet: bool,
    ) {
        let ids = self.games_in_order();
        for &press in presses {
            self.games_press(press, &ids);
        }
        let ids = self.games_in_order();
        let now = page_time(ui);
        let h = rect.height();
        let w = rect.width();
        let margin = 0.042 * w;
        let ring = (0.0046 * h).max(2.0);
        let painter = ui.painter().clone();
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.045 * h),
            Align2::LEFT_TOP,
            tr("Mis juegos"),
            theme::semibold(0.032 * h),
            TEXT,
        );
        painter.text(
            Pos2::new(rect.right() - margin, rect.top() + 0.05 * h),
            Align2::RIGHT_TOP,
            clock(),
            theme::semibold(0.024 * h),
            TEXT,
        );
        // The menu on the left.
        let menu_w = 0.16 * w;
        let row_h = 0.052 * h;
        for (i, &(tab, label, icon)) in TABS.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(
                    rect.left() + margin,
                    rect.top() + 0.13 * h + i as f32 * (row_h + 0.008 * h),
                ),
                vec2(menu_w, row_h),
            );
            let response = ui.interact(r, Id::new(("juegos-menu", i)), Sense::click());
            if response.clicked() && !quiet {
                self.big.games.menu = i;
                self.big.games.in_menu = true;
                self.big.frame_sound.get_or_insert(Sound::Choose);
                self.games_press(Press::Accept, &ids);
            }
            let selected = self.big.games.tab == tab;
            if selected {
                painter.rect_filled(
                    r,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x2C, 0x2F, 0x36),
                );
            }
            if self.big.games.in_menu
                && self.big.games.menu == i
                && self.big.games.options.is_none()
            {
                self.big.aim(
                    Spot {
                        rect: r,
                        round: 4.0,
                    },
                    now,
                );
            }
            let color = if selected { TEXT } else { MUTED };
            icons::paint(
                &painter,
                Rect::from_min_size(
                    Pos2::new(r.left() + 0.012 * h, r.center().y - 0.013 * h),
                    Vec2::splat(0.026 * h),
                ),
                icon,
                color,
            );
            painter.text(
                Pos2::new(r.left() + 0.05 * h, r.center().y),
                Align2::LEFT_CENTER,
                tr(label),
                theme::regular(0.02 * h),
                color,
            );
        }
        // The right side.
        let area = Rect::from_min_max(
            Pos2::new(
                rect.left() + margin + menu_w + 0.025 * w,
                rect.top() + 0.13 * h,
            ),
            Pos2::new(rect.right() - margin, rect.bottom() - 0.09 * h),
        );
        match self.big.games.tab {
            Tab::Games => self.paint_grid(ui, area, h, &ids, ring, quiet),
            Tab::History => self.paint_history(&painter, area, h),
            Tab::Manage => self.paint_manage(&painter, area, h, &ids),
            Tab::Add => {
                painter.text(
                    area.center_top() + vec2(0.0, 0.12 * h),
                    Align2::CENTER_TOP,
                    tr("Elige el exe de un juego de Xbox para añadirlo."),
                    theme::regular(0.022 * h),
                    MUTED,
                );
            }
        }
        if let Some((title_id, at)) = self.big.games.options {
            self.paint_options(&painter, rect, h, title_id, at);
        }
        let mut keys = vec![("A", "Enter", "Elegir"), ("B", "Esc", "Volver")];
        if self.big.games.tab == Tab::Games && !ids.is_empty() {
            keys.push(("Y", "Supr", "Ordenar"));
            keys.push(("☰", "Tab", "Opciones"));
        }
        hints(&painter, rect, s, self.big.pad.connected(), &keys);
    }

    /// The grid of games, each with its name and time below.
    #[allow(clippy::too_many_arguments)]
    fn paint_grid(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        h: f32,
        ids: &[u32],
        ring: f32,
        quiet: bool,
    ) {
        let painter = ui.painter().clone();
        let now = page_time(ui);
        let order = match self.big.games.sort {
            Sort::Recent => "Ordenar: recientes",
            Sort::Name => "Ordenar: A-Z",
        };
        painter.text(
            area.left_top(),
            Align2::LEFT_TOP,
            trf("Juegos {n}", &[("n", &ids.len())]),
            theme::semibold(0.022 * h),
            TEXT,
        );
        painter.text(
            area.right_top(),
            Align2::RIGHT_TOP,
            tr(order),
            theme::regular(0.018 * h),
            MUTED,
        );
        if ids.is_empty() {
            painter.text(
                area.center_top() + vec2(0.0, 0.12 * h),
                Align2::CENTER_TOP,
                tr("Tu biblioteca está vacía: añade un juego."),
                theme::regular(0.022 * h),
                MUTED,
            );
            return;
        }
        let gap = 0.018 * h;
        let side = (area.width() - gap * (COLUMNS as f32 - 1.0)) / COLUMNS as f32;
        let side = side.min(0.2 * h);
        let line = side + 0.07 * h;
        let top = area.top() + 0.05 * h;
        let visible = (((area.bottom() - top) / line).floor() as usize).max(1);
        let at = self.big.games.at.min(ids.len() - 1);
        let first_row = (at / COLUMNS + 1).saturating_sub(visible);
        for (i, &title_id) in ids.iter().enumerate().skip(first_row * COLUMNS) {
            let row = i / COLUMNS - first_row;
            if row >= visible {
                break;
            }
            let col = i % COLUMNS;
            let tile = Rect::from_min_size(
                Pos2::new(
                    area.left() + col as f32 * (side + gap),
                    top + row as f32 * line,
                ),
                Vec2::splat(side),
            );
            let response = ui.interact(tile, Id::new(("juegos-cuadro", title_id)), Sense::click());
            if response.hovered() && ui.ctx().input(|i| i.pointer.delta() != Vec2::ZERO) {
                self.big.games.at = i;
                self.big.games.in_menu = false;
            }
            if response.clicked() && !quiet {
                self.big.pressed_at = Some(now);
                self.big.frame_sound.get_or_insert(Sound::Choose);
                self.choose_game(title_id);
            }
            let focused = !self.big.games.in_menu && i == at && self.big.games.options.is_none();
            let (drawn, _) = self.big.lifted(
                ui.ctx(),
                Id::new(("juegos-crece", title_id)),
                tile,
                focused,
                now,
            );
            self.paint_game_tile(&painter, drawn, title_id);
            if focused {
                let spot = Spot {
                    rect: motion::grown(tile, 1.0).expand(ring * 0.5),
                    round: 4.0,
                };
                self.big.aim(spot, now);
            }
            if let Some(game) = self.consola.game(title_id) {
                painter.text(
                    Pos2::new(tile.left(), tile.bottom() + 0.012 * h),
                    Align2::LEFT_TOP,
                    nav::ellipsize(&game.nombre, 22),
                    theme::regular(0.017 * h),
                    TEXT,
                );
                let played = if game.segundos > 0 {
                    when::duration_label(game.segundos)
                } else {
                    tr("Sin jugar").to_owned()
                };
                painter.text(
                    Pos2::new(tile.left(), tile.bottom() + 0.036 * h),
                    Align2::LEFT_TOP,
                    played,
                    theme::regular(0.015 * h),
                    MUTED,
                );
            }
        }
    }

    /// The last sessions, the newest first.
    fn paint_history(&mut self, painter: &egui::Painter, area: Rect, h: f32) {
        painter.text(
            area.left_top(),
            Align2::LEFT_TOP,
            tr("Historial"),
            theme::semibold(0.022 * h),
            TEXT,
        );
        let sessions: Vec<(u32, u64, u64)> = self
            .consola
            .history
            .iter()
            .rev()
            .map(|s| (s.title_id, s.inicio, s.segundos))
            .collect();
        if sessions.is_empty() {
            painter.text(
                area.center_top() + vec2(0.0, 0.12 * h),
                Align2::CENTER_TOP,
                tr("Todavía no has jugado."),
                theme::regular(0.022 * h),
                MUTED,
            );
            return;
        }
        let today = when::now();
        self.paint_lines(painter, area, h, sessions.len(), |me, painter, i, r| {
            let (title_id, inicio, segundos) = sessions[i];
            let logo = Rect::from_min_size(
                r.min + vec2(0.008 * h, 0.008 * h),
                Vec2::splat(r.height() - 0.016 * h),
            );
            me.paint_game_tile(painter, logo, title_id);
            let name = me
                .consola
                .game(title_id)
                .map_or_else(|| format!("{title_id:08X}"), |g| g.nombre.clone());
            painter.text(
                Pos2::new(logo.right() + 0.014 * h, r.center().y),
                Align2::LEFT_BOTTOM,
                name,
                theme::regular(0.02 * h),
                TEXT,
            );
            painter.text(
                Pos2::new(logo.right() + 0.014 * h, r.center().y + 0.002 * h),
                Align2::LEFT_TOP,
                format!(
                    "{} · {}",
                    when::day_label(when::local(inicio), today),
                    when::duration_label(segundos)
                ),
                theme::regular(0.016 * h),
                MUTED,
            );
        });
    }

    /// Each game's figures, and taking it off the list.
    fn paint_manage(&mut self, painter: &egui::Painter, area: Rect, h: f32, ids: &[u32]) {
        painter.text(
            area.left_top(),
            Align2::LEFT_TOP,
            tr("Administrar"),
            theme::semibold(0.022 * h),
            TEXT,
        );
        if ids.is_empty() {
            return;
        }
        let build = crate::system::build_id();
        self.paint_lines(painter, area, h, ids.len(), |me, painter, i, r| {
            let title_id = ids[i];
            let Some(game) = me.consola.game(title_id).cloned() else {
                return;
            };
            let logo = Rect::from_min_size(
                r.min + vec2(0.008 * h, 0.008 * h),
                Vec2::splat(r.height() - 0.016 * h),
            );
            me.paint_game_tile(painter, logo, title_id);
            painter.text(
                Pos2::new(logo.right() + 0.014 * h, r.center().y),
                Align2::LEFT_BOTTOM,
                &game.nombre,
                theme::regular(0.02 * h),
                TEXT,
            );
            let prepared = me.consola.is_prepared(title_id, &build);
            painter.text(
                Pos2::new(logo.right() + 0.014 * h, r.center().y + 0.002 * h),
                Align2::LEFT_TOP,
                format!(
                    "{} · {} · {}",
                    when::duration_label(game.segundos),
                    trf("{n} sesiones", &[("n", &game.sesiones)]),
                    trf("{n} capturas", &[("n", &game.capturas)]),
                ),
                theme::regular(0.016 * h),
                MUTED,
            );
            painter.text(
                Pos2::new(r.right() - 0.16 * h, r.center().y),
                Align2::RIGHT_CENTER,
                tr(if prepared { "Listo" } else { "Sin preparar" }),
                theme::regular(0.017 * h),
                if prepared { OK } else { WARNING },
            );
            painter.text(
                Pos2::new(r.right() - 0.02 * h, r.center().y),
                Align2::RIGHT_CENTER,
                tr("Quitar"),
                theme::semibold(0.018 * h),
                TEXT,
            );
        });
    }

    /// A list of `count` lines in `area`, the focused one framed and kept in
    /// sight; `line` draws each.
    fn paint_lines(
        &mut self,
        painter: &egui::Painter,
        area: Rect,
        h: f32,
        count: usize,
        mut line: impl FnMut(&mut Self, &egui::Painter, usize, Rect),
    ) {
        let now = painter.ctx().input(|i| i.time);
        let row_h = 0.075 * h;
        let gap = 0.008 * h;
        let top = area.top() + 0.05 * h;
        let visible = (((area.bottom() - top) / (row_h + gap)).floor() as usize).max(1);
        let at = self.big.games.at.min(count - 1);
        let first = (at + 1).saturating_sub(visible);
        for i in first..count.min(first + visible) {
            let r = Rect::from_min_size(
                Pos2::new(area.left(), top + (i - first) as f32 * (row_h + gap)),
                vec2(area.width(), row_h),
            );
            painter.rect_filled(
                r,
                CornerRadius::same(4),
                Color32::from_rgb(0x1E, 0x20, 0x24),
            );
            line(self, painter, i, r);
            if !self.big.games.in_menu && i == at && self.big.games.options.is_none() {
                self.big.aim(
                    Spot {
                        rect: r,
                        round: 4.0,
                    },
                    now,
                );
            }
        }
    }

    /// A game's options, over the page.
    fn paint_options(
        &mut self,
        painter: &egui::Painter,
        rect: Rect,
        h: f32,
        title_id: u32,
        at: usize,
    ) {
        painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(120));
        let panel = Rect::from_center_size(
            rect.center(),
            vec2(0.4 * h, 0.07 * h + OPTIONS.len() as f32 * 0.062 * h),
        );
        painter.rect(
            panel,
            CornerRadius::same(6),
            Color32::from_rgb(0x1E, 0x20, 0x24),
            Stroke::new(1.0_f32, Color32::from_rgb(0x2C, 0x2F, 0x36)),
            StrokeKind::Inside,
        );
        let name = self
            .consola
            .game(title_id)
            .map(|g| g.nombre.clone())
            .unwrap_or_default();
        painter.text(
            panel.left_top() + vec2(0.024 * h, 0.022 * h),
            Align2::LEFT_TOP,
            nav::ellipsize(&name, 28),
            theme::semibold(0.021 * h),
            TEXT,
        );
        // The focused option's highlight travels with the frame, under the
        // words.
        let now = painter.ctx().input(|i| i.time);
        let slot = painter.add(egui::Shape::Noop);
        for (i, option) in OPTIONS.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(
                    panel.left() + 0.016 * h,
                    panel.top() + 0.066 * h + i as f32 * 0.062 * h,
                ),
                vec2(panel.width() - 0.032 * h, 0.054 * h),
            );
            if i == at {
                self.big.aim(
                    Spot {
                        rect: r,
                        round: 4.0,
                    },
                    now,
                );
            }
            painter.text(
                Pos2::new(r.left() + 0.016 * h, r.center().y),
                Align2::LEFT_CENTER,
                tr(option),
                theme::regular(0.02 * h),
                TEXT,
            );
        }
        if let Some((spot, alpha, _)) = self.big.ring.at(now) {
            let fill = Color32::from_rgb(0x2C, 0x2F, 0x36).gamma_multiply(alpha);
            painter.set(slot, egui::Shape::rect_filled(spot.rect, spot.round, fill));
        }
    }
}
