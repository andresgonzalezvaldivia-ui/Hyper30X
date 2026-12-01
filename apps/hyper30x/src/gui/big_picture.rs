//! Big Picture: the launcher over the whole screen, for a controller (the
//! first one connected; the keyboard and the mouse work as well).
//!
//! It opens with the logo, then shows the game with JUGAR and, in a row
//! below, the options: performance profile, size, Series S, preparing the
//! game, the desktop window and leaving. A (or Enter) chooses, B (or Esc)
//! goes back. JUGAR starts the game without its console and says so,
//! "Iniciando juego…" and "Entrando…" once the game's window is up, then
//! hands the screen to the game; when the game ends it comes back to the
//! front with what happened.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, vec2,
};

use super::gamepad::{Pad, Press};
use super::i18n::{tr, trf};
use super::theme::{self, ACCENT, BORDER, ERROR, MUTED, OK, SUBTLE, TEXT, WARNING, mix};
use super::{Launcher, Mode, RESOLUTIONS};
use crate::profile::Profile;

/// How long the opening lasts, in seconds.
const OPENING: f32 = 1.9;
/// How long "Entrando…" shows before the game gets the screen.
const ENTERING: Duration = Duration::from_millis(900);

const BACK_TOP: Color32 = Color32::from_rgb(0x17, 0x19, 0x1E);
const BACK_BOTTOM: Color32 = Color32::from_rgb(0x0A, 0x0B, 0x0D);
const TILE: Color32 = Color32::from_rgb(0x1A, 0x1C, 0x21);
const TILE_FOCUS: Color32 = Color32::from_rgb(0x2A, 0x2D, 0x35);
const CAP: Color32 = Color32::from_rgb(0x26, 0x28, 0x2E);

pub(super) struct State {
    /// When the opening began; `None` once it is over or skipped.
    opening: Option<Instant>,
    /// The thing chosen with A: on the start screen a tile of [`TILES`],
    /// on the end screen one of its buttons.
    focus: usize,
    screen: Screen,
    pad: Pad,
    launch: Option<Launch>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Launching,
    Ended,
}

/// The game started from here, until it ends.
struct Launch {
    /// When its window showed.
    window_at: Option<Instant>,
    /// Whether the screen went to it.
    handed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Play,
    Optimize,
    Profile,
    Resolution,
    SeriesS,
    Prepare,
    Desktop,
    Quit,
}

/// JUGAR, then the row below it.
const TILES: [Tile; 8] = [
    Tile::Play,
    Tile::Optimize,
    Tile::Profile,
    Tile::Resolution,
    Tile::SeriesS,
    Tile::Prepare,
    Tile::Desktop,
    Tile::Quit,
];

/// The buttons of the end screen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum After {
    Back,
    Copy,
    Retry,
}

impl State {
    pub(super) fn new() -> Self {
        State {
            opening: Some(Instant::now()),
            focus: 0,
            screen: Screen::Home,
            pad: Pad::default(),
            launch: None,
        }
    }

    /// Big Picture shown again: the opening, then the start screen.
    pub(super) fn restart(&mut self) {
        self.opening = Some(Instant::now());
        self.focus = 0;
        if self.screen == Screen::Ended {
            self.screen = Screen::Home;
        }
    }
}

impl Launcher {
    /// Big Picture, the whole window.
    pub(super) fn big_picture(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.focused);
        let (presses, quiet) = self.presses(ctx, focused);
        self.follow_game(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BACK_BOTTOM))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let s = scale(rect);
                background(ui.painter(), rect);
                match self.big.screen {
                    Screen::Home => self.home(ui, rect, s, &presses, quiet),
                    Screen::Launching => self.launching(ui, rect, s),
                    Screen::Ended => self.ended(ui, rect, s, &presses, quiet),
                }
                if let Some(at) = self.big.opening {
                    let t = at.elapsed().as_secs_f32();
                    if t < OPENING {
                        opening(ui.painter(), rect, s, t);
                    } else {
                        self.big.opening = None;
                    }
                }
            });
        let busy = self.big.opening.is_some()
            || self.big.screen == Screen::Launching
            || self.preparing_any();
        ctx.request_repaint_after(if !focused {
            Duration::from_millis(400)
        } else if busy {
            Duration::from_millis(16)
        } else {
            Duration::from_millis(33)
        });
    }

    /// What the controller and the keyboard pressed, and whether this frame
    /// is to ignore clicks (one just ended the opening). Nothing while the
    /// window is not in front (the game is).
    fn presses(&mut self, ctx: &egui::Context, focused: bool) -> (Vec<Press>, bool) {
        if !focused {
            self.big.pad.forget();
            return (Vec::new(), true);
        }
        let mut presses = self.big.pad.poll();
        ctx.input(|i| {
            for (key, press) in [
                (Key::ArrowUp, Press::Up),
                (Key::ArrowDown, Press::Down),
                (Key::ArrowLeft, Press::Left),
                (Key::ArrowRight, Press::Right),
                (Key::Enter, Press::Accept),
                (Key::Space, Press::Accept),
                (Key::Escape, Press::Back),
                (Key::Backspace, Press::Back),
            ] {
                if i.key_pressed(key) {
                    presses.push(press);
                }
            }
        });
        let clicked = ctx.input(|i| i.pointer.any_click());
        if self.big.opening.is_some() && (!presses.is_empty() || clicked) {
            // What skips the opening does nothing else.
            self.big.opening = None;
            return (Vec::new(), true);
        }
        (presses, false)
    }

    /// Follows the game started from here: its window, the hand-over, its
    /// end.
    fn follow_game(&mut self, ctx: &egui::Context) {
        if self.big.screen != Screen::Launching {
            return;
        }
        let Some(child) = &self.game else {
            // It ended (`poll_game` said how): back in front, with that.
            self.big.screen = Screen::Ended;
            self.big.launch = None;
            self.big.focus = 0;
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            return;
        };
        let pid = child.id();
        let Some(launch) = &mut self.big.launch else {
            return;
        };
        if launch.window_at.is_none() && super::game_window(pid).is_some() {
            launch.window_at = Some(Instant::now());
        }
        if !launch.handed && launch.window_at.is_some_and(|at| at.elapsed() >= ENTERING) {
            if let Some(window) = super::game_window(pid) {
                super::bring_to_front(window);
            }
            launch.handed = true;
        }
    }

    /// JUGAR from Big Picture: the game without its console.
    fn play_big(&mut self) {
        if self.game.is_some() || self.preparing_any() {
            return;
        }
        if self.exe.is_none() {
            self.pick();
            return;
        }
        if self.start_game(true) {
            self.big.screen = Screen::Launching;
            self.big.launch = Some(Launch {
                window_at: None,
                handed: false,
            });
        }
    }

    fn activate(&mut self, tile: Tile, ctx: &egui::Context) {
        match tile {
            Tile::Play => self.play_big(),
            Tile::Optimize => {
                if !self.is_recommended() {
                    self.apply_recommended();
                }
            }
            Tile::Profile => {
                self.profile = match self.profile {
                    Profile::Fast => Profile::Ultra,
                    Profile::Ultra => Profile::Safe,
                    Profile::Safe => Profile::Fast,
                };
                self.save();
            }
            Tile::Resolution => {
                let at = RESOLUTIONS
                    .iter()
                    .position(|r| *r == self.resolution)
                    .unwrap_or(0);
                self.resolution = RESOLUTIONS[(at + 1) % RESOLUTIONS.len()].to_owned();
                self.save();
            }
            Tile::SeriesS => {
                self.series_s = !self.series_s;
                self.save();
            }
            Tile::Prepare => {
                if matches!(self.title, Some(Ok(_))) && !self.preparing_any() && self.game.is_none()
                {
                    self.prepare(true);
                }
            }
            Tile::Desktop => self.set_mode(Mode::Desktop, ctx),
            Tile::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    /// A tile's name, what it is set to, and that line's colour.
    fn tile_text(&self, tile: Tile) -> (&'static str, String, Color32) {
        let (name, value, color) = match tile {
            Tile::Play => ("Jugar", String::new(), MUTED),
            Tile::Optimize => {
                if self.is_recommended() {
                    ("Optimizar", "En uso".to_owned(), OK)
                } else {
                    ("Optimizar", "Aplicar".to_owned(), ACCENT)
                }
            }
            Tile::Profile => (
                "Rendimiento",
                super::profile_label(self.profile).to_owned(),
                MUTED,
            ),
            Tile::Resolution => (
                "Resolución",
                if self.resolution == "auto" {
                    trf("Auto: {what}", &[("what", &self.effective_resolution())])
                } else {
                    self.effective_resolution()
                },
                if self.oversized() { WARNING } else { MUTED },
            ),
            Tile::SeriesS => (
                "Series S",
                if self.series_s {
                    "Activado"
                } else {
                    "Desactivado"
                }
                .to_owned(),
                MUTED,
            ),
            Tile::Prepare => {
                if self.preparing_any() {
                    ("Preparar", "Preparando…".to_owned(), ACCENT)
                } else if self.prepared {
                    ("Preparar", "Listo".to_owned(), OK)
                } else {
                    ("Preparar", "Sin preparar".to_owned(), WARNING)
                }
            }
            Tile::Desktop => ("Escritorio", "Ventana normal".to_owned(), MUTED),
            Tile::Quit => ("Salir", "Cerrar Hyper30X".to_owned(), MUTED),
        };
        (tr(name), tr(&value).to_owned(), color)
    }

    /// The mouse over `rect` takes the focus there when it moves; a click
    /// chooses it.
    fn focusable(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        key: (&str, usize),
        quiet: bool,
    ) -> bool {
        let response = ui.interact(rect, Id::new(key), Sense::click());
        let moved = ui.ctx().input(|i| i.pointer.delta() != Vec2::ZERO);
        if response.hovered() && moved {
            self.big.focus = key.1;
        }
        response.clicked() && !quiet
    }

    /// The start screen: the game with JUGAR, the options below.
    fn home(&mut self, ui: &mut egui::Ui, rect: Rect, s: f32, presses: &[Press], quiet: bool) {
        let painter = ui.painter().clone();
        top_bar(&painter, rect, s, self.big.pad.connected());
        let last = TILES.len() - 1;
        let mut chosen = None;
        for press in presses {
            match (*press, self.big.focus) {
                (Press::Down | Press::Right, 0) => self.big.focus = 1,
                (Press::Up, _) => self.big.focus = 0,
                (Press::Left, f) if f > 0 => self.big.focus = f - 1,
                (Press::Right, f) if f > 0 => self.big.focus = (f + 1).min(last),
                (Press::Accept, f) => chosen = Some(f),
                _ => {}
            }
        }
        // The game.
        let margin = 56.0 * s;
        let top = rect.top() + 112.0 * s;
        let height = (rect.height() * 0.42).max(300.0 * s);
        let hero = Rect::from_min_max(
            Pos2::new(rect.left() + margin, top),
            Pos2::new(rect.right() - margin, top + height),
        );
        painter.rect(
            hero,
            CornerRadius::same(radius(10.0, s)),
            Color32::from_rgb(0x15, 0x17, 0x1B),
            Stroke::new(1.0_f32, BORDER),
            StrokeKind::Inside,
        );
        let mark = hero.height() * 0.78;
        theme::paint_logo(
            &painter,
            Rect::from_center_size(
                Pos2::new(hero.right() - mark * 0.62, hero.center().y),
                Vec2::splat(mark),
            ),
            0.07,
        );
        let left = hero.left() + 44.0 * s;
        let mut y = hero.top() + 40.0 * s;
        painter.text(
            Pos2::new(left, y),
            Align2::LEFT_TOP,
            "XBOX SERIES",
            theme::semibold(13.0 * s),
            SUBTLE,
        );
        y += 24.0 * s;
        let name = painter.text(
            Pos2::new(left, y),
            Align2::LEFT_TOP,
            self.game_name(),
            theme::bold(48.0 * s),
            TEXT,
        );
        y = name.bottom() + 10.0 * s;
        painter.text(
            Pos2::new(left, y),
            Align2::LEFT_TOP,
            self.summary(),
            theme::regular(18.0 * s),
            MUTED,
        );
        y += 34.0 * s;
        let (line, color) = self.readiness();
        painter.circle_filled(Pos2::new(left + 5.0 * s, y + 11.0 * s), 4.5 * s, color);
        painter.text(
            Pos2::new(left + 18.0 * s, y),
            Align2::LEFT_TOP,
            line,
            theme::regular(16.0 * s),
            if color == ERROR { ERROR } else { TEXT },
        );
        // JUGAR.
        let play = Rect::from_min_size(
            Pos2::new(left, hero.bottom() - 44.0 * s - 66.0 * s),
            vec2(280.0 * s, 66.0 * s),
        );
        if self.focusable(ui, play, ("big-home", 0), quiet) {
            chosen = Some(0);
        }
        let t = ui.ctx().animate_bool_with_time(
            Id::new(("big-focus", 0usize)),
            self.big.focus == 0,
            0.14,
        );
        let running = self.game.is_some();
        let ready = !running && !self.preparing_any();
        let r = play.expand(4.0 * s * t);
        let fill = if ready {
            mix(Color32::from_rgb(0x2F, 0x67, 0xC8), ACCENT, t)
        } else {
            Color32::from_rgb(0x2A, 0x2C, 0x31)
        };
        painter.rect(
            r,
            CornerRadius::same(radius(8.0, s)),
            fill,
            Stroke::new(2.0 * s * t, TEXT.gamma_multiply(t)),
            StrokeKind::Outside,
        );
        let label = if running {
            "En marcha"
        } else if self.exe.is_none() {
            "Elegir juego"
        } else {
            "Jugar"
        };
        let text = painter.layout_no_wrap(
            tr(label).to_owned(),
            theme::semibold(25.0 * s),
            Color32::WHITE,
        );
        let icon = 18.0 * s;
        let gap = 14.0 * s;
        let start = r.center().x - (icon + gap + text.size().x) / 2.0;
        if !running && self.exe.is_some() {
            let c = Pos2::new(start + icon * 0.45, r.center().y);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    c + vec2(-icon * 0.45, -icon * 0.55),
                    c + vec2(icon * 0.6, 0.0),
                    c + vec2(-icon * 0.45, icon * 0.55),
                ],
                Color32::WHITE,
                Stroke::NONE,
            ));
        }
        let text_x = if !running && self.exe.is_some() {
            start + icon + gap
        } else {
            r.center().x - text.size().x / 2.0
        };
        painter.galley(
            Pos2::new(text_x, r.center().y - text.size().y / 2.0),
            text,
            Color32::WHITE,
        );
        // The options.
        let row_top = hero.bottom() + 30.0 * s;
        let count = (TILES.len() - 1) as f32;
        let gap = 16.0 * s;
        let width = (hero.width() - gap * (count - 1.0)) / count;
        let height = 112.0 * s;
        for (i, &tile) in TILES.iter().enumerate().skip(1) {
            let x = hero.left() + (i - 1) as f32 * (width + gap);
            let r = Rect::from_min_size(Pos2::new(x, row_top), vec2(width, height));
            if self.focusable(ui, r, ("big-home", i), quiet) {
                chosen = Some(i);
            }
            let t = ui.ctx().animate_bool_with_time(
                Id::new(("big-focus", i)),
                self.big.focus == i,
                0.14,
            );
            let (title, value, color) = self.tile_text(tile);
            paint_tile(&painter, r, s, t, title, &value, color);
        }
        hints(
            &painter,
            rect,
            s,
            self.big.pad.connected(),
            &[("A", "Enter", "Elegir"), ("←→", "Flechas", "Moverse")],
        );
        if let Some(i) = chosen {
            self.big.focus = i;
            self.activate(TILES[i], ui.ctx());
        }
    }

    /// While the game starts: "Iniciando juego…", then "Entrando…" once its
    /// window is up.
    fn launching(&mut self, ui: &mut egui::Ui, rect: Rect, s: f32) {
        let painter = ui.painter();
        let t = ui.ctx().input(|i| i.time) as f32;
        let entering = self
            .big
            .launch
            .as_ref()
            .is_some_and(|l| l.window_at.is_some());
        let center = rect.center() - vec2(0.0, 70.0 * s);
        let size = 112.0 * s;
        theme::paint_logo(
            painter,
            Rect::from_center_size(center, Vec2::splat(size)),
            0.8 + 0.2 * (t * 2.6).sin(),
        );
        let below = center.y + size * 0.5;
        painter.text(
            Pos2::new(center.x, below + 46.0 * s),
            Align2::CENTER_CENTER,
            tr(if entering {
                "Entrando…"
            } else {
                "Iniciando juego…"
            }),
            theme::semibold(34.0 * s),
            TEXT,
        );
        painter.text(
            Pos2::new(center.x, below + 88.0 * s),
            Align2::CENTER_CENTER,
            self.game_name(),
            theme::regular(18.0 * s),
            MUTED,
        );
        // A bar that runs while there is nothing to measure.
        let track = Rect::from_center_size(
            Pos2::new(center.x, below + 128.0 * s),
            vec2(320.0 * s, 4.0 * s),
        );
        painter.rect_filled(track, CornerRadius::same(2), CAP);
        let phase = (t * 0.75).fract();
        let piece = 110.0 * s;
        let x0 = track.left() - piece + (track.width() + piece) * phase;
        let bar = Rect::from_min_max(
            Pos2::new(x0.max(track.left()), track.top()),
            Pos2::new((x0 + piece).min(track.right()), track.bottom()),
        );
        if bar.width() > 0.0 {
            painter.rect_filled(bar, CornerRadius::same(2), ACCENT);
        }
        painter.text(
            Pos2::new(rect.center().x, rect.bottom() - 56.0 * s),
            Align2::CENTER_CENTER,
            tr("La primera partida de una versión nueva tarda más mientras el driver crea los pipelines."),
            theme::regular(15.0 * s),
            SUBTLE,
        );
    }

    /// After the game: how it ended, and what to do.
    fn ended(&mut self, ui: &mut egui::Ui, rect: Rect, s: f32, presses: &[Press], quiet: bool) {
        let painter = ui.painter().clone();
        top_bar(&painter, rect, s, self.big.pad.connected());
        let crash = self.crash.clone();
        let mut buttons = vec![(After::Back, "Volver")];
        if let Some((code, _)) = &crash {
            buttons.push((After::Copy, "Copiar informe"));
            if crate::crash::is_gpu(*code) && self.profile != Profile::Safe {
                buttons.push((After::Retry, "Reintentar en modo seguro"));
            }
        }
        let last = buttons.len() - 1;
        self.big.focus = self.big.focus.min(last);
        let mut chosen = None;
        for press in presses {
            match *press {
                Press::Left => self.big.focus = self.big.focus.saturating_sub(1),
                Press::Right => self.big.focus = (self.big.focus + 1).min(last),
                Press::Accept => chosen = Some(self.big.focus),
                Press::Back => chosen = Some(0),
                _ => {}
            }
        }
        let center = rect.center() - vec2(0.0, 80.0 * s);
        let (title, color) = if crash.is_some() {
            (tr("El juego se cerró"), ERROR)
        } else {
            (tr("El juego terminó"), TEXT)
        };
        painter.text(
            center,
            Align2::CENTER_CENTER,
            title,
            theme::semibold(40.0 * s),
            color,
        );
        let mut y = center.y + 52.0 * s;
        if let Some((code, _)) = &crash {
            painter.text(
                Pos2::new(center.x, y),
                Align2::CENTER_CENTER,
                format!("{code:#010X}: {}", crate::crash::meaning(*code)),
                theme::regular(19.0 * s),
                MUTED,
            );
            y += 34.0 * s;
        }
        if let Some((text, _)) = &self.status {
            painter.text(
                Pos2::new(center.x, y),
                Align2::CENTER_CENTER,
                text,
                theme::regular(16.0 * s),
                SUBTLE,
            );
        }
        let width = 300.0 * s;
        let gap = 18.0 * s;
        let total = buttons.len() as f32 * width + (buttons.len() - 1) as f32 * gap;
        let top = center.y + 140.0 * s;
        for (i, (after, label)) in buttons.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(
                    rect.center().x - total / 2.0 + i as f32 * (width + gap),
                    top,
                ),
                vec2(width, 60.0 * s),
            );
            if self.focusable(ui, r, ("big-ended", i), quiet) {
                chosen = Some(i);
            }
            let t = ui.ctx().animate_bool_with_time(
                Id::new(("big-ended-focus", i)),
                self.big.focus == i,
                0.14,
            );
            let primary = *after == After::Retry;
            let fill = if primary {
                mix(Color32::from_rgb(0x2F, 0x67, 0xC8), ACCENT, t)
            } else {
                mix(TILE, TILE_FOCUS, t)
            };
            let r = r.expand(3.0 * s * t);
            painter.rect(
                r,
                CornerRadius::same(radius(8.0, s)),
                fill,
                Stroke::new(1.0 + (2.0 * s - 1.0) * t, mix(BORDER, TEXT, t)),
                StrokeKind::Inside,
            );
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                tr(label),
                theme::semibold(19.0 * s),
                TEXT,
            );
        }
        hints(
            &painter,
            rect,
            s,
            self.big.pad.connected(),
            &[("A", "Enter", "Elegir"), ("B", "Esc", "Volver")],
        );
        if let Some(i) = chosen {
            match buttons[i].0 {
                After::Back => {
                    self.big.screen = Screen::Home;
                    self.big.focus = 0;
                }
                After::Copy => {
                    if let Some((_, report)) = &crash {
                        let copied = crate::crash::copy_to_clipboard(report);
                        self.tell(
                            if copied {
                                "Informe copiado al portapapeles."
                            } else {
                                "No pude copiar el informe."
                            },
                            !copied,
                        );
                    }
                }
                After::Retry => {
                    self.profile = Profile::Safe;
                    self.crash = None;
                    self.big.focus = 0;
                    self.play_big();
                }
            }
        }
    }

    /// The line under the game: what is wrong, or that it is ready.
    fn readiness(&self) -> (String, Color32) {
        if let Some((text, true)) = &self.status {
            return (text.clone(), ERROR);
        }
        if self.game.is_some() {
            return (tr("El juego está en marcha.").to_owned(), OK);
        }
        if self.preparing_any() {
            return (tr("Preparando el juego: unos minutos.").to_owned(), ACCENT);
        }
        match &self.title {
            None => (
                tr("Elige el exe del juego de Xbox con JUGAR.").to_owned(),
                WARNING,
            ),
            Some(Err(why)) => (why.clone(), ERROR),
            Some(Ok(_)) if !self.prepared => (
                tr("Sin preparar: la primera partida dará tirones.").to_owned(),
                WARNING,
            ),
            Some(Ok(_)) => (tr("Listo para jugar.").to_owned(), OK),
        }
    }
}

/// How much bigger than at 1920x1080 everything is drawn.
fn scale(rect: Rect) -> f32 {
    (rect.height() / 1080.0)
        .min(rect.width() / 1920.0 * 1.25)
        .clamp(0.6, 2.0)
}

/// A corner radius scaled with the screen.
fn radius(at_1080: f32, s: f32) -> u8 {
    (at_1080 * s).round().clamp(0.0, 255.0) as u8
}

/// From a dark grey at the top to almost black at the bottom.
fn background(painter: &egui::Painter, rect: Rect) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), BACK_TOP);
    mesh.colored_vertex(rect.right_top(), BACK_TOP);
    mesh.colored_vertex(rect.left_bottom(), BACK_BOTTOM);
    mesh.colored_vertex(rect.right_bottom(), BACK_BOTTOM);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(mesh));
}

/// The logo and the name, the clock and the controller.
fn top_bar(painter: &egui::Painter, rect: Rect, s: f32, connected: bool) {
    let y = rect.top() + 52.0 * s;
    let left = rect.left() + 56.0 * s;
    let logo = Rect::from_center_size(Pos2::new(left + 16.0 * s, y), Vec2::splat(32.0 * s));
    theme::paint_logo(painter, logo, 1.0);
    painter.text(
        Pos2::new(logo.right() + 12.0 * s, y),
        Align2::LEFT_CENTER,
        "Hyper30X",
        theme::semibold(21.0 * s),
        TEXT,
    );
    let clock = painter.text(
        Pos2::new(rect.right() - 56.0 * s, y),
        Align2::RIGHT_CENTER,
        clock(),
        theme::semibold(21.0 * s),
        TEXT,
    );
    let pad = painter.text(
        Pos2::new(clock.left() - 30.0 * s, y),
        Align2::RIGHT_CENTER,
        tr(if connected {
            "Mando conectado"
        } else {
            "Teclado y ratón"
        }),
        theme::regular(15.0 * s),
        MUTED,
    );
    painter.circle_filled(
        Pos2::new(pad.left() - 12.0 * s, y),
        4.0 * s,
        if connected { OK } else { SUBTLE },
    );
}

/// A tile of the row: its name at the top, its value at the bottom, lifted
/// and outlined as it takes the focus (`t` from 0 to 1).
fn paint_tile(
    painter: &egui::Painter,
    rect: Rect,
    s: f32,
    t: f32,
    title: &str,
    value: &str,
    value_color: Color32,
) {
    let r = rect.expand(4.0 * s * t);
    painter.rect(
        r,
        CornerRadius::same(radius(8.0, s)),
        mix(TILE, TILE_FOCUS, t),
        Stroke::new(1.0 + (2.0 * s - 1.0) * t, mix(BORDER, TEXT, t)),
        StrokeKind::Inside,
    );
    painter.text(
        r.left_top() + vec2(20.0 * s, 22.0 * s),
        Align2::LEFT_TOP,
        title,
        theme::semibold(19.0 * s),
        TEXT,
    );
    painter.text(
        r.left_bottom() + vec2(20.0 * s, -22.0 * s),
        Align2::LEFT_BOTTOM,
        value,
        theme::regular(15.5 * s),
        value_color,
    );
}

/// The buttons at the bottom and what they do: the controller's when one
/// is connected, else the keyboard's.
fn hints(painter: &egui::Painter, rect: Rect, s: f32, pad: bool, items: &[(&str, &str, &str)]) {
    let y = rect.bottom() - 48.0 * s;
    let mut x = rect.left() + 56.0 * s;
    for (pad_key, keyboard_key, label) in items {
        let key = if pad { *pad_key } else { *keyboard_key };
        let galley = painter.layout_no_wrap(tr(key).to_owned(), theme::semibold(13.0 * s), TEXT);
        let width = (galley.size().x + 16.0 * s).max(26.0 * s);
        let cap = Rect::from_min_size(Pos2::new(x, y - 13.0 * s), vec2(width, 26.0 * s));
        let round = if pad && width <= 26.0 * s { 13.0 } else { 5.0 };
        painter.rect(
            cap,
            CornerRadius::same(radius(round, s)),
            CAP,
            Stroke::new(1.0_f32, BORDER),
            StrokeKind::Inside,
        );
        painter.galley(cap.center() - galley.size() / 2.0, galley, TEXT);
        let text = painter.text(
            Pos2::new(cap.right() + 10.0 * s, y),
            Align2::LEFT_CENTER,
            tr(label),
            theme::regular(15.0 * s),
            MUTED,
        );
        x = text.right() + 32.0 * s;
    }
}

/// The opening: the logo grows in, the name under it, a line of the accent,
/// and everything fades into the start screen (`t` in seconds).
fn opening(painter: &egui::Painter, rect: Rect, s: f32, t: f32) {
    let cover = 1.0 - smooth((t - 1.35) / 0.55);
    painter.rect_filled(
        rect,
        CornerRadius::ZERO,
        Color32::from_black_alpha((cover * 255.0).round() as u8),
    );
    let appear = smooth(t / 0.6) * cover;
    let size = 132.0 * s * (0.86 + 0.14 * ease_out(t / 0.8));
    let center = rect.center() - vec2(0.0, 34.0 * s);
    theme::paint_logo(
        painter,
        Rect::from_center_size(center, Vec2::splat(size)),
        appear,
    );
    let name = smooth((t - 0.45) / 0.45) * cover;
    painter.text(
        Pos2::new(center.x, center.y + 66.0 * s + 36.0 * s),
        Align2::CENTER_CENTER,
        "Hyper30X",
        theme::semibold(34.0 * s),
        TEXT.gamma_multiply(name),
    );
    let line = smooth((t - 0.75) / 0.45) * cover;
    let half = 92.0 * s * line;
    let y = center.y + 66.0 * s + 70.0 * s;
    painter.line_segment(
        [Pos2::new(center.x - half, y), Pos2::new(center.x + half, y)],
        Stroke::new(2.0 * s, ACCENT.gamma_multiply(line)),
    );
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

/// The time of day, hours and minutes.
#[cfg(windows)]
fn clock() -> String {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: a plain structure the call fills in.
    let mut now: SYSTEMTIME = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer.
    unsafe { GetLocalTime(&mut now) };
    format!("{:02}:{:02}", now.wHour, now.wMinute)
}

#[cfg(not(windows))]
fn clock() -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screen_scale_follows_the_height_and_stays_sane() {
        let at = |w: f32, h: f32| scale(Rect::from_min_size(Pos2::ZERO, vec2(w, h)));
        assert!((at(1920.0, 1080.0) - 1.0).abs() < 1e-6);
        assert!((at(3840.0, 2160.0) - 2.0).abs() < 1e-6);
        // 4:3 is narrower: the row of tiles must still fit.
        assert!(at(1280.0, 960.0) < 0.9);
        assert_eq!(at(100.0, 100.0), 0.6);
    }

    #[test]
    fn the_opening_ends_uncovered() {
        assert!(smooth((OPENING - 1.35) / 0.55) > 0.999);
        assert_eq!(smooth(-1.0), 0.0);
        assert_eq!(ease_out(2.0), 1.0);
    }
}
