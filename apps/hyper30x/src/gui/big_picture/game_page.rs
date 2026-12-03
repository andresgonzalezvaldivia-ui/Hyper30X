//! A game's page, like a console's: its name and who publishes it, its art,
//! what was played of it, its captures and whether it is ready to play, and
//! below them its buttons (JUGAR, Preparar, Logros, Capturas, Controles,
//! Ajustes, Detalles). A on a game in Inicio, Mis juegos or Buscar opens
//! it, unless Ajustes says to play right away; B goes back.

use std::path::PathBuf;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, vec2,
};

use super::super::gamepad::Press;
use super::super::i18n::{tr, trf};
use super::super::sounds::Sound;
use super::super::theme::{self, BORDER, MUTED, OK, TEXT, WARNING, mix};
use super::icons::{self, Icon};
use super::motion::{self, Spot};
use super::{Launcher, Screen, TILE, TILE_FOCUS, accent_of, art, clock, hints, nav, page_time};
use crate::consola::milestones::{self, Filter, Progress};
use crate::consola::{Game, when};
use crate::screenshot;

/// The page's buttons, left to right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GameButton {
    Play,
    Prepare,
    Achievements,
    Captures,
    Controls,
    Settings,
    Details,
}

pub(super) const GAME_BUTTONS: [GameButton; 7] = [
    GameButton::Play,
    GameButton::Prepare,
    GameButton::Achievements,
    GameButton::Captures,
    GameButton::Controls,
    GameButton::Settings,
    GameButton::Details,
];

/// The cards that take the focus (the art does not).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GameCard {
    Numbers,
    Shots,
    Ready,
}

pub(super) const GAME_CARDS: [GameCard; 3] = [GameCard::Numbers, GameCard::Shots, GameCard::Ready];

/// What A on each card does: the button of the same page.
const CARD_OPENS: [GameButton; 3] = [
    GameButton::Achievements,
    GameButton::Captures,
    GameButton::Settings,
];
/// Up from each button: the card above it.
const UP_TO: [usize; 7] = [0, 0, 0, 1, 2, 2, 2];
/// Down from each card: the button below it.
const DOWN_TO: [usize; 3] = [0, 3, 5];
/// The newest captures a page shows.
const SHOTS: usize = 4;

/// Where the focus is: a card, or a button (JUGAR, at first).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct GameFocus {
    pub(super) on_cards: bool,
    pub(super) at: usize,
}

/// The page's own state: whose it is, its focus, its details.
#[derive(Debug, Default)]
pub(super) struct GamePageState {
    /// The game shown; 0 until one is (then the last played).
    pub(super) title_id: u32,
    focus: GameFocus,
    /// The details are open over the page.
    details: bool,
    /// Their button with the focus: Abrir carpeta, Quitar de la lista.
    details_at: usize,
    /// The game's newest captures, read once the page shows.
    shots: Option<Vec<PathBuf>>,
}

/// Where `press` takes the focus: left and right along its row, up from a
/// button to the card above it, down from a card to the button below it.
pub(super) fn game_move(f: GameFocus, press: Press) -> GameFocus {
    let len = if f.on_cards {
        GAME_CARDS.len()
    } else {
        GAME_BUTTONS.len()
    };
    match press {
        Press::Left => GameFocus {
            at: f.at.saturating_sub(1),
            ..f
        },
        Press::Right => GameFocus {
            at: (f.at + 1).min(len - 1),
            ..f
        },
        Press::Up if !f.on_cards => GameFocus {
            on_cards: true,
            at: UP_TO[f.at.min(UP_TO.len() - 1)],
        },
        Press::Down if f.on_cards => GameFocus {
            on_cards: false,
            at: DOWN_TO[f.at.min(DOWN_TO.len() - 1)],
        },
        _ => f,
    }
}

/// The time played, as a console says it.
pub(super) fn played_text(seconds: u64) -> String {
    if seconds == 0 {
        tr("Sin jugar").to_owned()
    } else {
        when::duration_label(seconds)
    }
}

/// Preparar's text, and whether A does it: not for a game that is not
/// there, nor while a game runs (`running`, or another one is prepared);
/// while this one is prepared (`preparing`, with how far when known), A
/// shows how it goes.
pub(super) fn prepare_label(
    missing: bool,
    running: bool,
    preparing: Option<Option<u8>>,
    prepared: bool,
) -> (String, bool) {
    if missing {
        return (tr("No encuentro el juego").to_owned(), false);
    }
    if let Some(percent) = preparing {
        let text = match percent {
            Some(p) => trf("Preparando… {p} %", &[("p", &p)]),
            None => tr("Preparando…").to_owned(),
        };
        return (text, true);
    }
    let text = tr(if prepared {
        "Volver a preparar"
    } else {
        "Preparar"
    });
    (text.to_owned(), !running)
}

/// A round button's icon and name.
fn round(button: GameButton) -> Option<(Icon, &'static str)> {
    match button {
        GameButton::Achievements => Some((Icon::Trophy, "Logros")),
        GameButton::Captures => Some((Icon::Camera, "Capturas")),
        GameButton::Controls => Some((Icon::Pad, "Controles")),
        GameButton::Settings => Some((Icon::Gear, "Ajustes")),
        GameButton::Play | GameButton::Prepare | GameButton::Details => None,
    }
}

impl Launcher {
    /// A on a game in Inicio, Mis juegos or Buscar: its page, or the game
    /// right away when Ajustes says so.
    pub(super) fn choose_game(&mut self, title_id: u32) {
        if self.consola.ui.pagina_del_juego {
            self.open_game_page(title_id);
        } else {
            self.play_from_home(title_id);
        }
    }

    /// Opens the page of the library's game `title_id`, the focus on JUGAR.
    pub(super) fn open_game_page(&mut self, title_id: u32) {
        self.big.game_page = GamePageState {
            title_id,
            ..GamePageState::default()
        };
        self.big.open(Screen::Game);
    }

    /// The mouse over `rect`: whether it moved onto it (the focus follows
    /// it there), and whether it clicked it.
    fn pointed(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        id: (&str, usize),
        quiet: bool,
    ) -> (bool, bool) {
        let response = ui.interact(rect, Id::new(id), Sense::click());
        let moved = ui.ctx().input(|i| i.pointer.delta() != Vec2::ZERO);
        let clicked = response.clicked() && !quiet;
        if clicked {
            self.big.pressed_at = Some(page_time(ui));
            self.big.frame_sound.get_or_insert(Sound::Choose);
        }
        (response.hovered() && moved, clicked)
    }

    /// What a button of the page (or the card that opens the same) does.
    fn game_button(&mut self, title_id: u32, button: GameButton, prepared: bool, folder: String) {
        match button {
            GameButton::Play => self.play_from_home(title_id),
            GameButton::Prepare => self.prepare_title(title_id, prepared),
            GameButton::Achievements => {
                self.big.achievements.show_game(title_id);
                self.big.open(Screen::Achievements);
            }
            GameButton::Captures => {
                self.big.captures.show_game(folder);
                self.big.open(Screen::Captures);
            }
            GameButton::Controls => self.big.open(Screen::Controls),
            GameButton::Settings => {
                self.big.settings.show_category(1);
                self.big.open(Screen::Settings);
            }
            GameButton::Details => {
                let state = &mut self.big.game_page;
                state.details = true;
                state.details_at = 0;
            }
        }
    }

    /// The game's page, the whole window.
    pub(super) fn game_page(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
        quiet: bool,
    ) {
        if self.big.game_page.title_id == 0 {
            // Opened as the first page (HYPER30X_BIG_PAGE=juego): the game
            // last played.
            self.big.game_page.title_id = self.consola.recent().first().map_or(0, |g| g.title_id);
        }
        let title_id = self.big.game_page.title_id;
        let Some(game) = self.consola.game(title_id).cloned() else {
            // Taken off the list: back to the page before.
            self.big.go_back();
            return;
        };
        let title = self.title_of(title_id, &game.exe);
        let folder = screenshot::folder_name(&game.nombre);
        if self.big.game_page.shots.is_none() {
            let shots = screenshot::list(&self.captures_dir())
                .into_iter()
                .filter(|c| c.game == folder)
                .take(SHOTS)
                .map(|c| c.path)
                .collect();
            self.big.game_page.shots = Some(shots);
        }
        let prepared = self
            .consola
            .is_prepared(title_id, &crate::system::build_id());
        let missing = !game.exe.is_file();
        let this_running = self.game.is_some()
            && self
                .session
                .as_ref()
                .is_some_and(|s| s.title_id == title_id);
        let preparing_this = self.preparing_title() == Some(title_id);
        let blocked = self.game.is_some() || (self.preparing_any() && !preparing_this);
        let percent = preparing_this.then(|| self.preparing_percent(title_id));
        let (prepare_text, can_prepare) = prepare_label(missing, blocked, percent, prepared);

        let mut chosen = None;
        let mut details_chosen = None;
        for &press in presses {
            let state = &mut self.big.game_page;
            if state.details {
                match press {
                    Press::Back => state.details = false,
                    Press::Left | Press::Up => state.details_at = 0,
                    Press::Right | Press::Down => state.details_at = 1,
                    Press::Accept => details_chosen = Some(state.details_at),
                    _ => {}
                }
                continue;
            }
            match press {
                Press::Back => {
                    self.big.go_back();
                    return;
                }
                Press::Accept => chosen = Some(state.focus),
                press => state.focus = game_move(state.focus, press),
            }
        }

        self.paint_backdrop(ui, rect, Some(title_id));
        let h = rect.height();
        let w = rect.width();
        let margin = 0.052 * w;
        let gap = 0.0143 * w;
        let ring = (0.0046 * h).max(2.0);
        let now = page_time(ui);
        let painter = ui.painter().clone();
        let accent = accent_of(&self.consola);
        // The name, and who publishes it.
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.05 * h),
            Align2::LEFT_TOP,
            nav::ellipsize(&game.nombre, 48),
            theme::semibold(0.045 * h),
            TEXT,
        );
        if let Some(publisher) = title.as_ref().and_then(|t| t.publisher.clone()) {
            painter.text(
                Pos2::new(rect.left() + margin, rect.top() + 0.112 * h),
                Align2::LEFT_TOP,
                nav::ellipsize(&publisher, 60),
                theme::regular(0.022 * h),
                MUTED,
            );
        }
        painter.text(
            Pos2::new(rect.right() - margin, rect.top() + 0.05 * h),
            Align2::RIGHT_TOP,
            clock(),
            theme::semibold(0.024 * h),
            TEXT,
        );
        let details_open = self.big.game_page.details;
        let page_quiet = quiet || details_open;
        // The art, then the cards.
        let top = rect.top() + 0.17 * h;
        let card_h = 0.45 * h;
        let art_w = card_h.min((w - 2.0 * margin) * 0.28);
        let card_w = (w - 2.0 * margin - art_w - 3.0 * gap) / 3.0;
        let art = Rect::from_min_size(Pos2::new(rect.left() + margin, top), vec2(art_w, card_h));
        self.paint_game_tile(&painter, art, title_id);
        for (i, &card) in GAME_CARDS.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(art.right() + gap + i as f32 * (card_w + gap), top),
                vec2(card_w, card_h),
            );
            let here = GameFocus {
                on_cards: true,
                at: i,
            };
            let (pointed, clicked) = self.pointed(ui, r, ("juego-tarjeta", i), page_quiet);
            if pointed && !details_open {
                self.big.game_page.focus = here;
            }
            if clicked {
                chosen = Some(here);
            }
            let focused = self.big.game_page.focus == here && !details_open;
            let (drawn, _) =
                self.big
                    .lifted(ui.ctx(), Id::new(("juego-crece", 1u8, i)), r, focused, now);
            self.paint_game_card(&painter, drawn, card, &game, prepared, h);
            if focused {
                let spot = Spot {
                    rect: motion::grown(r, 1.0).expand(ring * 0.5),
                    round: 4.0,
                };
                self.big.aim(spot, now);
            }
        }
        // The buttons.
        let y = rect.top() + 0.68 * h;
        let side = 0.07 * h;
        let corner = (8.0 * s).round().clamp(0.0, 255.0) as u8;
        // Wider apart than the cards: a button grows with the focus.
        let button_gap = 0.022 * w;
        let mut x = rect.left() + margin;
        for (i, &button) in GAME_BUTTONS.iter().enumerate() {
            let width = match button {
                GameButton::Play => 0.19 * w,
                GameButton::Prepare => 0.15 * w,
                GameButton::Details => 0.1 * w,
                _ => side,
            };
            let r = Rect::from_min_size(Pos2::new(x, y), vec2(width, side));
            x = r.right() + button_gap;
            let here = GameFocus {
                on_cards: false,
                at: i,
            };
            let (pointed, clicked) = self.pointed(ui, r, ("juego-boton", i), page_quiet);
            if pointed && !details_open {
                self.big.game_page.focus = here;
            }
            if clicked {
                chosen = Some(here);
            }
            let focused = self.big.game_page.focus == here && !details_open;
            let (drawn, t) =
                self.big
                    .lifted(ui.ctx(), Id::new(("juego-crece", 2u8, i)), r, focused, now);
            if let Some((icon, label)) = round(button) {
                let fill = mix(Color32::from_black_alpha(110), TILE_FOCUS, t);
                icons::in_circle(
                    &painter,
                    drawn.center(),
                    drawn.width() / 2.0,
                    icon,
                    fill,
                    TEXT,
                );
                if focused {
                    painter.text(
                        r.center_bottom() + vec2(0.0, 0.014 * h),
                        Align2::CENTER_TOP,
                        tr(label),
                        theme::regular(0.018 * h),
                        TEXT,
                    );
                    let radius = side / 2.0 + ring * 1.1;
                    let spot = Spot {
                        rect: Rect::from_center_size(r.center(), Vec2::splat(2.0 * radius)),
                        round: radius,
                    };
                    self.big.aim(spot, now);
                }
                continue;
            }
            let (text, fill, color) = match button {
                GameButton::Play => (
                    tr(if this_running {
                        "Volver al juego"
                    } else {
                        "JUGAR"
                    })
                    .to_owned(),
                    mix(accent, Color32::WHITE, 0.12 * t),
                    Color32::WHITE,
                ),
                GameButton::Prepare => (
                    prepare_text.clone(),
                    mix(TILE, TILE_FOCUS, t),
                    if can_prepare { TEXT } else { MUTED },
                ),
                _ => (tr("Detalles").to_owned(), mix(TILE, TILE_FOCUS, t), TEXT),
            };
            painter.rect(
                drawn,
                CornerRadius::same(corner),
                fill,
                Stroke::new(1.0_f32, BORDER),
                StrokeKind::Inside,
            );
            painter.text(
                drawn.center(),
                Align2::CENTER_CENTER,
                text,
                theme::semibold(0.022 * h),
                color,
            );
            if focused {
                let spot = Spot {
                    rect: motion::grown(r, 1.0),
                    round: f32::from(corner),
                };
                self.big.aim(spot, now);
            }
        }
        hints(
            &painter,
            rect,
            s,
            self.big.pad.connected(),
            &[("A", "Enter", "Elegir"), ("B", "Esc", "Volver")],
        );
        let dir = game.exe.parent().map(PathBuf::from).unwrap_or_default();
        if details_open {
            self.paint_details(ui, rect, &game, &dir, quiet, &mut details_chosen);
        }
        if let Some(i) = details_chosen {
            if i == 0 {
                if dir.is_dir() {
                    let _ = std::process::Command::new("explorer.exe").arg(&dir).spawn();
                } else {
                    self.tell("No encuentro el juego: elige su exe otra vez.", true);
                }
            } else {
                self.big.game_page.details = false;
                self.ask_remove(title_id);
            }
        }
        if let Some(focus) = chosen {
            self.big.game_page.focus = focus;
            let button = if focus.on_cards {
                CARD_OPENS[focus.at.min(CARD_OPENS.len() - 1)]
            } else {
                GAME_BUTTONS[focus.at.min(GAME_BUTTONS.len() - 1)]
            };
            self.game_button(title_id, button, prepared, folder);
        }
    }

    /// One of the page's cards.
    fn paint_game_card(
        &mut self,
        painter: &egui::Painter,
        r: Rect,
        card: GameCard,
        game: &Game,
        prepared: bool,
        h: f32,
    ) {
        painter.rect_filled(
            r,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(0x1A, 0x1C, 0x21, 230),
        );
        let pad = 0.022 * h;
        let title = match card {
            GameCard::Numbers => "Tus números",
            GameCard::Shots => "Tus capturas",
            GameCard::Ready => "Listo para jugar",
        };
        painter.text(
            r.left_top() + vec2(pad, pad),
            Align2::LEFT_TOP,
            tr(title),
            theme::semibold(0.022 * h),
            TEXT,
        );
        let mut y = r.top() + pad + 0.055 * h;
        // A line: its name on the left, its value on the right.
        let row = |y: f32, name: &str, value: &str, color: Color32| {
            painter.text(
                Pos2::new(r.left() + pad, y),
                Align2::LEFT_TOP,
                name,
                theme::regular(0.018 * h),
                MUTED,
            );
            painter.text(
                Pos2::new(r.right() - pad, y),
                Align2::RIGHT_TOP,
                value,
                theme::semibold(0.018 * h),
                color,
            );
        };
        match card {
            GameCard::Numbers => {
                let longest = if game.sesion_mas_larga == 0 {
                    "—".to_owned()
                } else {
                    when::duration_label(game.sesion_mas_larga)
                };
                let lines = [
                    (tr("Jugado"), played_text(game.segundos)),
                    (tr("Sesiones"), game.sesiones.to_string()),
                    (tr("Sesión más larga"), longest),
                ];
                for (name, value) in &lines {
                    row(y, name, value, TEXT);
                    y += 0.04 * h;
                }
                let all = milestones::filtered(&self.consola, game.title_id, prepared, Filter::All);
                let mut earned: Vec<(&str, u32, u64)> = all
                    .iter()
                    .filter_map(|(m, p)| match p {
                        Progress::Earned(at) => Some((m.name, m.points, *at)),
                        _ => None,
                    })
                    .collect();
                let points: u32 = earned.iter().map(|e| e.1).sum();
                y += 0.01 * h;
                painter.text(
                    Pos2::new(r.left() + pad, y),
                    Align2::LEFT_TOP,
                    trf(
                        "{n} de 6 · {p} / 100 puntos",
                        &[("n", &earned.len()), ("p", &points)],
                    ),
                    theme::regular(0.018 * h),
                    TEXT,
                );
                y += 0.034 * h;
                let bar = Rect::from_min_size(
                    Pos2::new(r.left() + pad, y),
                    vec2(r.width() - 2.0 * pad, 0.008 * h),
                );
                painter.rect_filled(bar, CornerRadius::same(2), BORDER);
                let done = earned.len() as f32 / all.len().max(1) as f32;
                let mut filled = bar;
                filled.set_width(bar.width() * done);
                painter.rect_filled(filled, CornerRadius::same(2), accent_of(&self.consola));
                y += 0.03 * h;
                // The last two earned.
                earned.sort_by_key(|e| std::cmp::Reverse(e.2));
                for (name, _, _) in earned.iter().take(2) {
                    let icon =
                        Rect::from_min_size(Pos2::new(r.left() + pad, y), Vec2::splat(0.02 * h));
                    icons::paint(painter, icon, Icon::Trophy, MUTED);
                    painter.text(
                        Pos2::new(icon.right() + 0.01 * h, icon.center().y),
                        Align2::LEFT_CENTER,
                        nav::ellipsize(tr(name), 30),
                        theme::regular(0.017 * h),
                        MUTED,
                    );
                    y += 0.032 * h;
                }
            }
            GameCard::Shots => {
                let shots = self.big.game_page.shots.clone().unwrap_or_default();
                if shots.is_empty() {
                    let text = painter.layout(
                        tr("Cuando hagas capturas de este juego, saldrán aquí.").to_owned(),
                        theme::regular(0.018 * h),
                        MUTED,
                        r.width() - 2.0 * pad,
                    );
                    painter.galley(Pos2::new(r.left() + pad, y), text, MUTED);
                }
                let thumb_w = (r.width() - 3.0 * pad) / 2.0;
                let thumb = vec2(thumb_w, thumb_w * 9.0 / 16.0);
                for (i, path) in shots.iter().enumerate() {
                    let at = Pos2::new(
                        r.left() + pad + (i % 2) as f32 * (thumb.x + pad),
                        y + (i / 2) as f32 * (thumb.y + pad),
                    );
                    let place = Rect::from_min_size(at, thumb);
                    painter.rect_filled(place, CornerRadius::same(2), BORDER);
                    if let Some(texture) = self.big.art.get(path, art::THUMB) {
                        super::home::cover(painter, place, &texture, 1.0);
                    }
                }
            }
            GameCard::Ready => {
                let status =
                    Rect::from_min_size(Pos2::new(r.left() + pad, y), Vec2::splat(0.022 * h));
                let (text, color) = if prepared {
                    icons::paint(painter, status, Icon::Check, OK);
                    ("Preparado", OK)
                } else {
                    ("Sin preparar", WARNING)
                };
                let text_x = if prepared {
                    status.right() + 0.008 * h
                } else {
                    r.left() + pad
                };
                painter.text(
                    Pos2::new(text_x, status.center().y),
                    Align2::LEFT_CENTER,
                    tr(text),
                    theme::semibold(0.02 * h),
                    color,
                );
                y += 0.05 * h;
                let console = if self.series_s {
                    "Series S"
                } else {
                    "Series X"
                };
                let lines = [
                    (tr("Motor"), self.engine.name.to_owned()),
                    (
                        tr("Rendimiento"),
                        tr(super::super::profile_label(self.profile)).to_owned(),
                    ),
                    (tr("Consola"), console.to_owned()),
                ];
                for (name, value) in &lines {
                    row(y, name, value, TEXT);
                    y += 0.04 * h;
                }
            }
        }
    }

    /// The details over the page: the game's folder, its ID, when it was
    /// added and last played; Abrir carpeta and Quitar de la lista.
    fn paint_details(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        game: &Game,
        dir: &std::path::Path,
        quiet: bool,
        chosen: &mut Option<usize>,
    ) {
        let h = rect.height();
        let w = rect.width();
        let now = page_time(ui);
        let painter = ui.painter().clone();
        painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(150));
        let panel = Rect::from_center_size(rect.center(), vec2(0.5 * w, 0.46 * h));
        painter.rect(
            panel,
            CornerRadius::same(8),
            Color32::from_rgb(0x1E, 0x20, 0x24),
            Stroke::new(1.0_f32, BORDER),
            StrokeKind::Inside,
        );
        let pad = 0.035 * h;
        painter.text(
            panel.left_top() + vec2(pad, pad),
            Align2::LEFT_TOP,
            tr("Detalles"),
            theme::semibold(0.028 * h),
            TEXT,
        );
        let today = when::now();
        let day = |secs: u64| when::day_label(when::local(secs), today);
        let added = if game.anadido == 0 {
            "—".to_owned()
        } else {
            day(game.anadido)
        };
        let lines = [
            (
                tr("Carpeta"),
                nav::ellipsize(&dir.display().to_string(), 64),
            ),
            ("ID", format!("{:08X}", game.title_id)),
            (tr("Añadido"), added),
            (
                tr("Última vez"),
                game.ultima_vez.map_or_else(|| tr("Nunca").to_owned(), day),
            ),
        ];
        let mut y = panel.top() + pad + 0.065 * h;
        for (name, value) in &lines {
            painter.text(
                Pos2::new(panel.left() + pad, y),
                Align2::LEFT_TOP,
                *name,
                theme::regular(0.019 * h),
                MUTED,
            );
            painter.text(
                Pos2::new(panel.left() + pad + 0.16 * h, y),
                Align2::LEFT_TOP,
                value,
                theme::regular(0.019 * h),
                TEXT,
            );
            y += 0.045 * h;
        }
        let width = 0.2 * w;
        let gap = 0.015 * w;
        let corner = (0.008 * h).round().clamp(0.0, 255.0) as u8;
        let ring = (0.0046 * h).max(2.0);
        for (i, label) in ["Abrir carpeta", "Quitar de la lista"]
            .into_iter()
            .enumerate()
        {
            let r = Rect::from_min_size(
                Pos2::new(
                    panel.center().x - width - gap / 2.0 + i as f32 * (width + gap),
                    panel.bottom() - pad - 0.065 * h,
                ),
                vec2(width, 0.065 * h),
            );
            let (pointed, clicked) = self.pointed(ui, r, ("juego-detalles", i), quiet);
            if pointed {
                self.big.game_page.details_at = i;
            }
            if clicked {
                *chosen = Some(i);
            }
            let focused = self.big.game_page.details_at == i;
            painter.rect(
                r,
                CornerRadius::same(corner),
                if focused { TILE_FOCUS } else { TILE },
                Stroke::new(1.0_f32, BORDER),
                StrokeKind::Inside,
            );
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                tr(label),
                theme::semibold(0.02 * h),
                if i == 1 { WARNING } else { TEXT },
            );
            if focused {
                let spot = Spot {
                    rect: r.expand(ring * 0.5),
                    round: f32::from(corner),
                };
                self.big.aim(spot, now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_page_opens_on_play() {
        let f = GameFocus::default();
        assert_eq!((f.on_cards, GAME_BUTTONS[f.at]), (false, GameButton::Play));
    }

    #[test]
    fn game_focus_moves_between_cards_and_buttons() {
        let play = GameFocus::default();
        assert_eq!(game_move(play, Press::Left), play);
        let details = GameFocus {
            on_cards: false,
            at: 6,
        };
        assert_eq!(game_move(details, Press::Right), details);
        assert_eq!(
            game_move(details, Press::Up),
            GameFocus {
                on_cards: true,
                at: 2
            }
        );
        assert_eq!(
            game_move(
                GameFocus {
                    on_cards: true,
                    at: 1
                },
                Press::Down
            ),
            GameFocus {
                on_cards: false,
                at: 3
            }
        );
        assert_eq!(
            game_move(
                GameFocus {
                    on_cards: true,
                    at: 0
                },
                Press::Up
            ),
            GameFocus {
                on_cards: true,
                at: 0
            }
        );
    }

    #[test]
    fn played_time_reads_like_a_console() {
        assert_eq!(played_text(0), "Sin jugar");
        assert_eq!(played_text(30), "Menos de 1 min");
        assert_eq!(played_text(45 * 60), "45 min");
        assert_eq!(played_text(3 * 3600 + 5 * 60 + 59), "3 h 5 min");
    }

    #[test]
    fn a_missing_game_still_opens_its_page() {
        assert_eq!(
            prepare_label(true, false, None, false),
            ("No encuentro el juego".to_owned(), false)
        );
        assert!(!prepare_label(false, true, None, false).1);
        assert_eq!(
            prepare_label(false, false, Some(Some(37)), false).0,
            "Preparando… 37 %"
        );
        assert_eq!(
            prepare_label(false, false, Some(None), false).0,
            "Preparando…"
        );
        assert_eq!(
            prepare_label(false, false, None, true),
            ("Volver a preparar".to_owned(), true)
        );
        assert_eq!(
            prepare_label(false, false, None, false),
            ("Preparar".to_owned(), true)
        );
    }
}
