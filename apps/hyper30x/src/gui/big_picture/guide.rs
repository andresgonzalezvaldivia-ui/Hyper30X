//! The guide: a panel on the left, over the game (in the overlay) or over
//! Big Picture's page. Icons for its tabs above (LB, RB), the game running
//! with its time and FPS, what can be done (A), and the recent games. Closing
//! the game, or switching to another, takes a second A.

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2, vec2};

use super::super::gamepad::Press;
use super::super::i18n::{tr, trf};
use super::super::sounds::Sound;
use super::super::theme::{self, BORDER, MUTED, TEXT, WARNING};
use super::icons::{self, Icon};
use super::motion::{self, Spot};
use super::{Launcher, Screen, accent_of, nav, page_time};
use crate::consola::when;

/// The guide's tabs, LB and RB move between them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum GuideTab {
    #[default]
    Home,
    Player,
    Achievements,
    Captures,
    Settings,
}

const TABS: [(GuideTab, Icon); 5] = [
    (GuideTab::Home, Icon::Home),
    (GuideTab::Player, Icon::User),
    (GuideTab::Achievements, Icon::Trophy),
    (GuideTab::Captures, Icon::Camera),
    (GuideTab::Settings, Icon::Gear),
];

/// What the guide can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GuideAction {
    Resume,
    Home,
    MyGames,
    Capture,
    FpsCounter,
    CloseGame,
    Recent(u32),
    Desktop,
    Quit,
    Achievements,
    Captures,
    AllSettings,
}

/// What tab `tab` offers, with a game running or not, and the recent
/// games (not the one running).
pub(super) fn guide_items(tab: GuideTab, running: bool, recent: &[u32]) -> Vec<GuideAction> {
    use GuideAction as A;
    let mut items = Vec::new();
    match tab {
        GuideTab::Home => {
            if running {
                items.extend([
                    A::Resume,
                    A::Home,
                    A::MyGames,
                    A::Capture,
                    A::FpsCounter,
                    A::CloseGame,
                ]);
            } else {
                items.extend([A::Home, A::MyGames]);
            }
            items.extend(recent.iter().take(3).map(|&id| A::Recent(id)));
        }
        GuideTab::Player => items.extend([A::Desktop, A::Quit]),
        GuideTab::Achievements => items.push(A::Achievements),
        GuideTab::Captures => {
            if running {
                items.push(A::Capture);
            }
            items.push(A::Captures);
        }
        GuideTab::Settings => {
            if running {
                items.push(A::FpsCounter);
            }
            items.push(A::AllSettings);
        }
    }
    items
}

/// The guide's state.
#[derive(Debug, Default)]
pub(super) struct Guide {
    pub open: bool,
    /// Opened over the game: drawn in the overlay, its presses heard there.
    pub over_game: bool,
    /// The whole of Big Picture over the game (the guide's Inicio, pages).
    pub full: bool,
    pub tab: GuideTab,
    pub focus: usize,
    /// Closing the game, or switching, waits for a second A.
    pub armed: Option<GuideAction>,
    /// Its own frame, travelling between its rows.
    pub ring: motion::Glide,
    /// When it opened (the UI's clock): over the page it slides in.
    pub opened_at: f64,
    /// When it closed over the page: it slides out for a moment, as it
    /// was, taking no presses.
    pub closing_at: Option<f64>,
}

impl Launcher {
    /// Opens the guide, over the game (the overlay) or over the page.
    pub(super) fn open_guide(&mut self, over_game: bool) {
        self.big.guide = Guide {
            open: true,
            over_game,
            opened_at: self.ctx.input(|i| i.time),
            ..Guide::default()
        };
        self.big.frame_sound = Some(Sound::GuideOpen);
        if over_game {
            if let Some(ipc) = &self.ipc {
                ipc.set_guide(true);
            }
            if let Some(global) = &self.global {
                global.set_navigation(true);
            }
        }
    }

    /// Closes the guide (and Big Picture over the game): the game hears
    /// its controller again.
    pub(super) fn close_guide(&mut self) {
        let was = std::mem::take(&mut self.big.guide);
        if was.open {
            self.big.frame_sound = Some(Sound::GuideClose);
        }
        if was.open && !was.over_game {
            self.big.guide = Guide {
                open: false,
                closing_at: Some(self.ctx.input(|i| i.time)),
                ..was
            };
        }
        if let Some(ipc) = &self.ipc {
            ipc.set_guide(false);
        }
        if let Some(global) = &self.global {
            global.set_navigation(false);
        }
    }

    /// The recent games, not the one running.
    fn guide_recent(&self) -> Vec<u32> {
        let running = self
            .game
            .as_ref()
            .and(self.session.as_ref())
            .map(|s| s.title_id);
        self.consola
            .recent()
            .iter()
            .map(|g| g.title_id)
            .filter(|&id| Some(id) != running)
            .take(3)
            .collect()
    }

    /// What `presses` do in the guide; the action chosen, if any.
    pub(super) fn guide_press(&mut self, presses: &[Press]) -> Option<GuideAction> {
        let running = self.game.is_some();
        let recent = self.guide_recent();
        for &press in presses {
            let guide = &mut self.big.guide;
            let items = guide_items(guide.tab, running, &recent);
            let tab = TABS.iter().position(|t| t.0 == guide.tab).unwrap_or(0);
            match press {
                Press::Back | Press::Guide => {
                    self.close_guide();
                    return None;
                }
                Press::Lb | Press::Rb => {
                    let next = if press == Press::Lb {
                        tab.saturating_sub(1)
                    } else {
                        (tab + 1).min(TABS.len() - 1)
                    };
                    guide.tab = TABS[next].0;
                    guide.focus = 0;
                    guide.armed = None;
                }
                Press::Up => {
                    guide.focus = guide.focus.saturating_sub(1);
                    guide.armed = None;
                }
                Press::Down => {
                    guide.focus = (guide.focus + 1).min(items.len().saturating_sub(1));
                    guide.armed = None;
                }
                Press::Accept => {
                    if let Some(&item) = items.get(guide.focus) {
                        let second = item == GuideAction::CloseGame
                            || (running && matches!(item, GuideAction::Recent(_)));
                        if second && guide.armed != Some(item) {
                            guide.armed = Some(item);
                        } else {
                            guide.armed = None;
                            return Some(item);
                        }
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// Does what the guide chose.
    pub(super) fn guide_do(&mut self, action: GuideAction) {
        match action {
            GuideAction::Resume => self.close_guide(),
            GuideAction::Home => self.guide_full(Screen::Home),
            GuideAction::MyGames => self.guide_full(Screen::Games),
            GuideAction::Achievements => self.guide_full(Screen::Achievements),
            GuideAction::Captures => self.guide_full(Screen::Captures),
            GuideAction::AllSettings => self.guide_full(Screen::Settings),
            GuideAction::Capture => {
                self.close_guide();
                self.capture_soon();
            }
            GuideAction::FpsCounter => match &self.ipc {
                Some(ipc) => ipc.request_panel(),
                None => self.tell("Este motor tiene su propia tecla para el contador.", false),
            },
            GuideAction::CloseGame => {
                self.close_guide();
                self.close_game();
            }
            GuideAction::Recent(title_id) => {
                self.close_guide();
                if self.game.is_some() {
                    self.close_game();
                    self.big.pending = Some(title_id);
                } else if self.select_game(title_id) {
                    self.play_big();
                }
            }
            GuideAction::Desktop => {
                self.close_guide();
                let ctx = self.ctx.clone();
                self.set_mode(super::super::Mode::Desktop, &ctx);
            }
            GuideAction::Quit => {
                self.close_guide();
                self.ctx
                    .send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
            }
        }
    }

    /// Big Picture's `screen`: over the game in the overlay, or in the
    /// window without one in front.
    fn guide_full(&mut self, screen: Screen) {
        if self.big.guide.over_game {
            self.big.guide.full = true;
        } else {
            self.close_guide();
        }
        self.big.screen = screen;
        self.big.back.clear();
        self.big.home_fresh = true;
        if screen != Screen::Home {
            self.big.back.push(Screen::Home);
        }
    }

    /// The guide's panel, filling `panel`.
    pub(super) fn paint_guide(&mut self, ui: &mut egui::Ui, panel: Rect) {
        let accent = accent_of(&self.consola);
        let h = panel.height();
        let pad = 0.022 * h;
        let ring = (0.0046 * h).max(2.0);
        let painter = ui.painter().clone();
        painter.rect_filled(
            panel,
            CornerRadius::ZERO,
            Color32::from_rgb(0x1E, 0x20, 0x24),
        );
        painter.line_segment(
            [panel.right_top(), panel.right_bottom()],
            Stroke::new(1.0_f32, BORDER),
        );
        let guide = &self.big.guide;
        // The tabs.
        let side = 0.05 * h;
        for (i, &(tab, icon)) in TABS.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(
                    panel.left() + pad + i as f32 * (side + 0.008 * h),
                    panel.top() + pad,
                ),
                Vec2::splat(side),
            );
            let selected = guide.tab == tab;
            if selected {
                painter.rect_filled(
                    r,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x2C, 0x2F, 0x36),
                );
                painter.line_segment(
                    [r.left_bottom(), r.right_bottom()],
                    Stroke::new(ring, accent),
                );
            }
            icons::paint(
                &painter,
                r.shrink(side * 0.22),
                icon,
                if selected { TEXT } else { MUTED },
            );
        }
        let mut y = panel.top() + pad + side + 0.025 * h;
        // The game running.
        if let (Some(session), true) = (self.session.as_ref(), self.game.is_some()) {
            let (title_id, started) = (session.title_id, session.window_at);
            let tile = Rect::from_min_size(Pos2::new(panel.left() + pad, y), Vec2::splat(0.07 * h));
            self.paint_game_tile(&painter, tile, title_id);
            let name = self
                .consola
                .game(title_id)
                .map(|g| g.nombre.clone())
                .unwrap_or_default();
            painter.text(
                Pos2::new(tile.right() + 0.016 * h, tile.center().y),
                Align2::LEFT_BOTTOM,
                nav::ellipsize(&name, 26),
                theme::semibold(0.021 * h),
                TEXT,
            );
            let played = started.map_or(0, |at| at.elapsed().as_secs());
            painter.text(
                Pos2::new(tile.right() + 0.016 * h, tile.center().y + 0.003 * h),
                Align2::LEFT_TOP,
                trf(
                    "Jugando: {time}",
                    &[("time", &when::duration_label(played))],
                ),
                theme::regular(0.017 * h),
                MUTED,
            );
            y = tile.bottom() + 0.025 * h;
        }
        // What can be done.
        let running = self.game.is_some();
        let recent = self.guide_recent();
        let guide = &self.big.guide;
        let items = guide_items(guide.tab, running, &recent);
        let (focus, armed) = (guide.focus.min(items.len().saturating_sub(1)), guide.armed);
        let row_h = 0.058 * h;
        let mut said_recent = false;
        // The focused row's highlight travels with the frame, under the
        // rows' words.
        let slot = painter.add(egui::Shape::Noop);
        let mut focused_row = None;
        for (i, item) in items.iter().enumerate() {
            if matches!(item, GuideAction::Recent(_)) && !said_recent {
                said_recent = true;
                painter.text(
                    Pos2::new(panel.left() + pad, y + 0.01 * h),
                    Align2::LEFT_TOP,
                    tr("Recientes"),
                    theme::regular(0.016 * h),
                    MUTED,
                );
                y += 0.04 * h;
            }
            let r = Rect::from_min_size(
                Pos2::new(panel.left() + pad, y),
                vec2(panel.width() - 2.0 * pad, row_h - 0.006 * h),
            );
            y += row_h;
            if i == focus {
                focused_row = Some(r);
            }
            let (icon, label) = match *item {
                GuideAction::Resume => (Icon::Back, tr("Volver al juego").to_owned()),
                GuideAction::Home => (Icon::Home, tr("Inicio").to_owned()),
                GuideAction::MyGames => (Icon::Books, tr("Mis juegos").to_owned()),
                GuideAction::Capture => (Icon::Camera, tr("Capturar pantalla").to_owned()),
                GuideAction::FpsCounter => (Icon::Chart, tr("Contador de FPS").to_owned()),
                GuideAction::CloseGame => (Icon::Close, tr("Cerrar juego").to_owned()),
                GuideAction::Recent(id) => (
                    Icon::Pad,
                    self.consola
                        .game(id)
                        .map(|g| g.nombre.clone())
                        .unwrap_or_default(),
                ),
                GuideAction::Desktop => (Icon::Home, tr("Ventana de escritorio").to_owned()),
                GuideAction::Quit => (Icon::Close, tr("Salir de Hyper30X").to_owned()),
                GuideAction::Achievements => (Icon::Trophy, tr("Ver logros").to_owned()),
                GuideAction::Captures => (Icon::Camera, tr("Ver capturas").to_owned()),
                GuideAction::AllSettings => (Icon::Gear, tr("Todos los ajustes").to_owned()),
            };
            let icon_rect = Rect::from_min_size(
                Pos2::new(r.left() + 0.012 * h, r.center().y - 0.013 * h),
                Vec2::splat(0.026 * h),
            );
            if let GuideAction::Recent(id) = *item {
                self.paint_game_tile(&painter, icon_rect.expand(0.004 * h), id);
            } else {
                icons::paint(&painter, icon_rect, icon, TEXT);
            }
            let text = if armed == Some(*item) {
                match item {
                    GuideAction::CloseGame => {
                        tr("Pulsa A otra vez para cerrar el juego").to_owned()
                    }
                    _ => tr("Pulsa A otra vez: se cierra el juego en marcha").to_owned(),
                }
            } else {
                nav::ellipsize(&label, 30)
            };
            painter.text(
                Pos2::new(r.left() + 0.052 * h, r.center().y),
                Align2::LEFT_CENTER,
                text,
                theme::regular(0.019 * h),
                if armed == Some(*item) { WARNING } else { TEXT },
            );
        }
        if let Some(r) = focused_row {
            let now = page_time(ui);
            // Its spots are the panel's own, so the frame does not trail
            // behind the panel as it slides.
            let origin = panel.min.to_vec2();
            let frame = &mut self.big.guide.ring;
            self.big.moved |= frame.aim(
                Spot {
                    rect: r.translate(-origin),
                    round: 4.0,
                },
                now,
            );
            if let Some((spot, alpha, _)) = frame.at(now) {
                let spot = spot.translate(origin);
                let fill = Color32::from_rgb(0x2C, 0x2F, 0x36).gamma_multiply(alpha);
                painter.set(slot, egui::Shape::rect_filled(spot.rect, spot.round, fill));
                motion::paint_ring(&painter, spot, alpha, ring, accent);
            }
        }
        painter.text(
            Pos2::new(panel.left() + pad, panel.bottom() - pad),
            Align2::LEFT_BOTTOM,
            tr("A elegir · B volver · LB RB pestañas"),
            theme::regular(0.015 * h),
            MUTED,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_a_game_the_guide_starts_on_resume() {
        let items = guide_items(GuideTab::Home, true, &[]);
        assert_eq!(items[0], GuideAction::Resume);
        assert!(items.contains(&GuideAction::CloseGame));
        assert!(items.contains(&GuideAction::Capture));
    }

    #[test]
    fn without_a_game_it_has_no_game_actions() {
        let items = guide_items(GuideTab::Home, false, &[5]);
        for game_only in [
            GuideAction::Resume,
            GuideAction::Capture,
            GuideAction::FpsCounter,
            GuideAction::CloseGame,
        ] {
            assert!(!items.contains(&game_only), "{game_only:?}");
        }
        assert!(items.contains(&GuideAction::Recent(5)));
    }

    #[test]
    fn the_player_tab_offers_the_desktop_and_quitting() {
        assert_eq!(
            guide_items(GuideTab::Player, true, &[]),
            [GuideAction::Desktop, GuideAction::Quit]
        );
    }
}
