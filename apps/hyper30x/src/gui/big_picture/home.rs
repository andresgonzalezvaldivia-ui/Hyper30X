//! Inicio: the home, laid out as a console's is.
//!
//! - The chosen game's own 1920x1080 picture fills the screen. Two flat
//!   dark layers lower down keep the text readable.
//! - The top bar holds the profile (picture, name, points), Discord, the round
//!   buttons (Mis juegos, Logros, Capturas, Mods, Progreso, Buscar,
//!   Ajustes), the
//!   controller, its battery and the time.
//! - Below, the row of games: the last played big, with its name, and the
//!   others small, each its own logo. Then four wide cards.
//!
//! Every place and size is a share of the screen, taken from a console's
//! home at 16:9.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Sense, Vec2, pos2, vec2};

use super::super::gamepad::{Battery, Press};
use super::super::i18n::{tr, trf};
use super::super::sounds::Sound;
use super::super::theme::{self, ACCENT, MUTED, OK, TEXT, WARNING, mix};
use super::super::{DISCORD, open_link};
use super::icons::{self, Icon};
use super::motion::{self, Spot};
use super::nav::{self, HomeCounts, HomeFocus, Zone};
use super::{Ask, Launcher, Screen, accent_of, art, clock, dialog, page_time};
use crate::title::XboxTitle;

/// The games the row shows, the last played first.
const ROW_GAMES: usize = 10;
/// The round buttons after the profile, and the page each opens.
pub(super) const BUTTONS: [(Icon, Screen); 7] = [
    (Icon::Books, Screen::Games),
    (Icon::Trophy, Screen::Achievements),
    (Icon::Camera, Screen::Captures),
    (Icon::Piece, Screen::Mods),
    (Icon::Chart, Screen::Progress),
    (Icon::Search, Screen::Search),
    (Icon::Gear, Screen::Settings),
];
/// What has the focus in the top bar: the profile, Discord and the buttons.
pub(super) const TOP: usize = 2 + BUTTONS.len();
/// How long the background takes to change to another game's.
const FADE: Duration = Duration::from_millis(200);
/// Behind everything when a game has no picture.
const NIGHT: Color32 = Color32::from_rgb(0x0E, 0x0F, 0x11);

/// The home's cards.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Card {
    Add,
    Personalize,
    Prepare,
    Controls,
}

const CARDS: [Card; 4] = [Card::Add, Card::Personalize, Card::Prepare, Card::Controls];

/// The background on show: whose, the one before, since when.
#[derive(Default)]
pub(super) struct Backdrop {
    now: Option<u32>,
    before: Option<u32>,
    since: Option<Instant>,
}

/// A game of the row, as drawn.
struct Shown {
    title_id: u32,
    name: String,
    exe: PathBuf,
    title: Option<XboxTitle>,
}

impl Launcher {
    /// What the manifest of the library's game `title_id` says, read once.
    pub(super) fn title_of(&mut self, title_id: u32, exe: &std::path::Path) -> Option<XboxTitle> {
        if let Some(known) = self.big.titles.get(&title_id) {
            return known.clone();
        }
        let title = crate::title::check(exe).ok();
        self.big.titles.insert(title_id, title.clone());
        title
    }

    /// The library's game `title_id` in `tile`, as the home's small tiles
    /// draw it (its logo, or its colour and name).
    pub(super) fn paint_game_tile(&mut self, painter: &egui::Painter, tile: Rect, title_id: u32) {
        let Some((name, exe)) = self
            .consola
            .game(title_id)
            .map(|g| (g.nombre.clone(), g.exe.clone()))
        else {
            return;
        };
        let title = self.title_of(title_id, &exe);
        let running = self.game.is_some()
            && self
                .session
                .as_ref()
                .is_some_and(|s| s.title_id == title_id);
        let shown = Shown {
            title_id,
            name,
            exe,
            title,
        };
        self.paint_tile(painter, tile, &shown, false, running);
    }

    /// The row's games, the last played first.
    fn row_games(&mut self) -> Vec<Shown> {
        let games: Vec<(u32, String, PathBuf)> = self
            .consola
            .recent()
            .into_iter()
            .take(ROW_GAMES)
            .map(|g| (g.title_id, g.nombre.clone(), g.exe.clone()))
            .collect();
        games
            .into_iter()
            .map(|(title_id, name, exe)| {
                let title = self.title_of(title_id, &exe);
                Shown {
                    title_id,
                    name,
                    exe,
                    title,
                }
            })
            .collect()
    }

    /// Makes the library's game `title_id` the one chosen (the desktop
    /// window's too). False, and said, when its exe is gone.
    pub(super) fn select_game(&mut self, title_id: u32) -> bool {
        let Some(exe) = self.consola.game(title_id).map(|g| g.exe.clone()) else {
            return false;
        };
        if !exe.is_file() {
            self.tell("No encuentro el juego: elige su exe otra vez.", true);
            return false;
        }
        self.title = Some(crate::title::check(&exe));
        crate::remember_exe(&exe);
        self.exe = Some(exe);
        self.prepared = self
            .consola
            .is_prepared(title_id, &crate::system::build_id());
        true
    }

    /// A from the row: back to the game running, or (after a yes to closing
    /// it) another, or the game chosen.
    pub(super) fn play_from_home(&mut self, title_id: u32) {
        if let Some(child) = &self.game {
            if self
                .session
                .as_ref()
                .is_some_and(|s| s.title_id == title_id)
            {
                if self.big.guide.over_game {
                    // Big Picture over the game: the game is right below.
                    self.close_guide();
                } else if let Some(window) = super::super::game_window(child.id()) {
                    super::super::bring_to_front(window);
                }
                return;
            }
            let name = self.game_name();
            self.big.dialog = Some((
                dialog::Confirm::new(
                    trf("¿Cerrar {game}?", &[("game", &name)]),
                    tr("Lo que no hayas guardado se pierde."),
                    tr("Cerrar y jugar"),
                ),
                Ask::SwitchGame(title_id),
            ));
            return;
        }
        if self.select_game(title_id) {
            self.play_big();
        }
    }

    /// Prepares the library's game `title_id`, making it the one chosen,
    /// with its terminal over the page; while it is prepared, shows the
    /// terminal again. Not while a game runs or another preparation does
    /// (and it says so), and not when it is ready unless `again`.
    pub(super) fn prepare_title(&mut self, title_id: u32, again: bool) {
        if self.preparing_any() {
            if self.preparing_title() == Some(title_id) {
                self.show_terminal(title_id);
            } else {
                self.tell(
                    "Ya se está preparando un juego: espera a que termine.",
                    false,
                );
            }
            return;
        }
        if !crate::engines::prepares(self.engine) {
            self.tell(
                trf(
                    "{name} lo prepara solo al abrir el juego.",
                    &[("name", &self.engine.name)],
                ),
                false,
            );
            return;
        }
        if self.game.is_some() {
            self.tell("Cierra el juego para prepararlo.", true);
            return;
        }
        if !again
            && self
                .consola
                .is_prepared(title_id, &crate::system::build_id())
        {
            self.tell("Ya está preparado.", false);
            return;
        }
        if self.select_game(title_id) {
            self.prepare(true);
            if self.preparing.is_some() {
                self.start_terminal(title_id);
            }
        }
    }

    /// Preparar for the game chosen: the home's card, Ajustes' line.
    pub(super) fn prepare_chosen(&mut self) {
        match self.current_title_id() {
            Some(title_id) => self.prepare_title(title_id, false),
            None => self.tell("Elige un juego primero.", true),
        }
    }

    /// What A does where the focus is.
    fn home_choose(&mut self, focus: HomeFocus, games: &[u32]) {
        match focus.zone {
            Zone::Top => match focus.top {
                0 => self.big.open(Screen::Player),
                1 => open_link(DISCORD),
                i => self.big.open(BUTTONS[i - 2].1),
            },
            Zone::Row => {
                if let Some(&title_id) = games.get(focus.row) {
                    self.choose_game(title_id);
                }
            }
            Zone::Cards => match CARDS[focus.card] {
                Card::Add => self.pick(),
                Card::Personalize => {
                    self.big.settings.personalize();
                    self.big.open(Screen::Settings);
                }
                Card::Prepare => self.prepare_chosen(),
                Card::Controls => self.big.open(Screen::Controls),
            },
        }
    }

    /// The home, the whole window.
    pub(super) fn home(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        _s: f32,
        presses: &[Press],
        quiet: bool,
    ) {
        let games = self.row_games();
        let counts = HomeCounts {
            top: TOP,
            row: games.len(),
            cards: CARDS.len(),
        };
        let ids: Vec<u32> = games.iter().map(|g| g.title_id).collect();
        if std::mem::take(&mut self.big.home_fresh) {
            self.big.home = HomeFocus::start(counts);
        }
        // A press that moves nothing (here, the guide's) keeps the focus
        // inside a library that shrank.
        self.big.home = nav::home_move(self.big.home, Press::Guide, counts);
        let mut chosen = None;
        for &press in presses {
            match press {
                Press::Accept => chosen = Some(self.big.home),
                press => self.big.home = nav::home_move(self.big.home, press, counts),
            }
        }
        let accent = accent_of(&self.consola);
        let focused_game = match self.big.home.zone {
            Zone::Row => games.get(self.big.home.row),
            _ => games.first(),
        };
        self.paint_backdrop(ui, rect, focused_game.map(|g| g.title_id));
        let h = rect.height();
        let w = rect.width();
        let margin = 0.052 * w;
        let ring = (0.0046 * h).max(2.0);
        let now = page_time(ui);
        // A round thing's frame: a circle a little out from it, where the
        // ring was drawn before.
        let circle = |center: Pos2, radius: f32| {
            let r = radius + ring * 1.1;
            Spot {
                rect: Rect::from_center_size(center, Vec2::splat(2.0 * r)),
                round: r,
            }
        };
        // The top bar.
        let cy = rect.top() + 0.1 * h;
        let avatar = Rect::from_center_size(
            Pos2::new(rect.left() + margin + 0.027 * h, cy),
            Vec2::splat(0.054 * h),
        );
        if self.home_spot(ui, avatar, (Zone::Top, 0), quiet) {
            chosen = Some(self.big.home);
        }
        self.paint_avatar(ui.painter(), avatar, accent);
        let focus = self.big.home;
        if focus.zone == Zone::Top && focus.top == 0 {
            self.big
                .aim(circle(avatar.center(), avatar.width() / 2.0), now);
        }
        let name_x = avatar.right() + 0.012 * w;
        let name = ui.painter().text(
            Pos2::new(name_x, cy - 0.002 * h),
            Align2::LEFT_BOTTOM,
            nav::ellipsize(&self.consola.player.nombre, 20),
            theme::semibold(0.021 * h),
            TEXT,
        );
        let trophy = Rect::from_min_size(Pos2::new(name_x, cy + 0.004 * h), Vec2::splat(0.019 * h));
        icons::paint(ui.painter(), trophy, Icon::Trophy, MUTED);
        let points = ui.painter().text(
            Pos2::new(trophy.right() + 0.004 * w, trophy.center().y),
            Align2::LEFT_CENTER,
            self.consola.total_points().to_string(),
            theme::regular(0.018 * h),
            MUTED,
        );
        let radius = 0.027 * h;
        // Discord, beside the profile.
        let after = name.right().max(points.right()) + 0.014 * w;
        let word =
            ui.painter()
                .layout_no_wrap("Discord".to_owned(), theme::semibold(0.018 * h), TEXT);
        let (side, pad) = (0.023 * h, 0.014 * h);
        let pill = Rect::from_min_max(
            Pos2::new(after, cy - 0.021 * h),
            Pos2::new(after + 2.6 * pad + side + word.size().x, cy + 0.021 * h),
        );
        if self.home_spot(ui, pill, (Zone::Top, 1), quiet) {
            chosen = Some(self.big.home);
        }
        let round = pill.height() / 2.0;
        ui.painter()
            .rect_filled(pill, CornerRadius::same(round as u8), theme::CHAT);
        let bubble = Rect::from_min_size(
            Pos2::new(pill.left() + pad, cy - side / 2.0),
            Vec2::splat(side),
        );
        theme::paint_bubble(ui.painter(), bubble, Color32::WHITE, theme::CHAT);
        let at = Pos2::new(bubble.right() + 0.6 * pad, cy - word.size().y / 2.0);
        ui.painter().galley(at, word, Color32::WHITE);
        let focus = self.big.home;
        if focus.zone == Zone::Top && focus.top == 1 {
            let rect = pill.expand(ring * 1.1);
            let round = rect.height() / 2.0;
            self.big.aim(Spot { rect, round }, now);
        }
        for (i, &(icon, _)) in BUTTONS.iter().enumerate() {
            let center = Pos2::new(
                rect.center().x + (i as f32 - (BUTTONS.len() - 1) as f32 / 2.0) * 0.0456 * w,
                cy,
            );
            let spot = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
            if self.home_spot(ui, spot, (Zone::Top, i + 2), quiet) {
                chosen = Some(self.big.home);
            }
            icons::in_circle(
                ui.painter(),
                center,
                radius,
                icon,
                Color32::from_black_alpha(110),
                TEXT,
            );
            let focus = self.big.home;
            if focus.zone == Zone::Top && focus.top == i + 2 {
                self.big.aim(circle(center, radius), now);
            }
        }
        let time = ui.painter().text(
            Pos2::new(rect.right() - margin, cy),
            Align2::RIGHT_CENTER,
            clock(),
            theme::semibold(0.024 * h),
            TEXT,
        );
        let side = 0.026 * h;
        let mut x = time.left() - 0.012 * w - side;
        if let Some(battery) = self.big.pad.battery() {
            let icon = match battery {
                Battery::Wired => Icon::Plug,
                Battery::Full => Icon::Battery(4),
                Battery::Medium => Icon::Battery(3),
                Battery::Low => Icon::Battery(1),
                Battery::Empty => Icon::Battery(0),
            };
            icons::paint(
                ui.painter(),
                Rect::from_min_size(Pos2::new(x, cy - side / 2.0), Vec2::splat(side)),
                icon,
                TEXT,
            );
            x -= side + 0.008 * w;
        }
        icons::paint(
            ui.painter(),
            Rect::from_min_size(Pos2::new(x, cy - side / 2.0), Vec2::splat(side)),
            Icon::Pad,
            if self.big.pad.connected() {
                TEXT
            } else {
                MUTED
            },
        );
        // The row of games.
        let big = 0.241 * h;
        let small = 0.142 * h;
        let gap = 0.0143 * w;
        let bottom = rect.top() + 0.495 * h + big;
        let mut left = rect.left() + margin;
        let running = self
            .game
            .as_ref()
            .and(self.session.as_ref())
            .map(|s| s.title_id);
        for (i, game) in games.iter().enumerate() {
            let side = if i == 0 { big } else { small };
            let tile = Rect::from_min_size(
                Pos2::new(
                    left,
                    if i == 0 {
                        bottom - big
                    } else {
                        bottom - small - 0.007 * h
                    },
                ),
                Vec2::splat(side),
            );
            left = tile.right() + gap;
            if tile.left() > rect.right() {
                break;
            }
            if self.home_spot(ui, tile, (Zone::Row, i), quiet) {
                chosen = Some(self.big.home);
            }
            let focus = self.big.home;
            let focused = focus.zone == Zone::Row && focus.row == i;
            let (drawn, _) = self.big.lifted(
                ui.ctx(),
                Id::new(("inicio-crece", 1u8, i)),
                tile,
                focused,
                now,
            );
            self.paint_tile(
                ui.painter(),
                drawn,
                game,
                i == 0,
                running == Some(game.title_id),
            );
            if focused {
                let spot = Spot {
                    rect: motion::grown(tile, 1.0).expand(ring * 0.5),
                    round: 4.0,
                };
                self.big.aim(spot, now);
            }
        }
        // The cards.
        let card_gap = 0.0195 * w;
        let card_w = (w - 2.0 * margin - 3.0 * card_gap) / 4.0;
        let card_h = (0.208 * h).min(card_w * 0.6);
        let top = rect.top() + 0.76 * h;
        for (i, &card) in CARDS.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(rect.left() + margin + i as f32 * (card_w + card_gap), top),
                vec2(card_w, card_h),
            );
            if self.home_spot(ui, r, (Zone::Cards, i), quiet) {
                chosen = Some(self.big.home);
            }
            let focus = self.big.home;
            let focused = focus.zone == Zone::Cards && focus.card == i;
            let (drawn, _) =
                self.big
                    .lifted(ui.ctx(), Id::new(("inicio-crece", 2u8, i)), r, focused, now);
            self.paint_card(ui.painter(), drawn, card, h);
            if focused {
                let spot = Spot {
                    rect: motion::grown(r, 1.0).expand(ring * 0.5),
                    round: 4.0,
                };
                self.big.aim(spot, now);
            }
        }
        if let Some(focus) = chosen {
            self.big.home = focus;
            self.home_choose(focus, &ids);
        }
    }

    /// A place of the home the mouse can point at and click: the focus
    /// follows the pointer; true when clicked.
    fn home_spot(&mut self, ui: &mut egui::Ui, rect: Rect, at: (Zone, usize), quiet: bool) -> bool {
        let response = ui.interact(rect, Id::new(("inicio", at.0 as u8, at.1)), Sense::click());
        let moved = ui.ctx().input(|i| i.pointer.delta() != Vec2::ZERO);
        if response.hovered() && moved {
            let focus = &mut self.big.home;
            focus.zone = at.0;
            match at.0 {
                Zone::Top => focus.top = at.1,
                Zone::Row => focus.row = at.1,
                Zone::Cards => focus.card = at.1,
            }
        }
        let clicked = response.clicked() && !quiet;
        if clicked {
            self.big.pressed_at = Some(page_time(ui));
            self.big.frame_sound.get_or_insert(Sound::Choose);
        }
        clicked
    }

    /// The background: the focused game's picture (or the player's choice),
    /// fading from the one before, and two dark layers lower down.
    pub(super) fn paint_backdrop(&mut self, ui: &mut egui::Ui, rect: Rect, id: Option<u32>) {
        let backdrop = &mut self.big.backdrop;
        if backdrop.now != id {
            backdrop.before = backdrop.now;
            backdrop.now = id;
            backdrop.since = Some(Instant::now());
        }
        let t = backdrop.since.map_or(1.0, |at| {
            (at.elapsed().as_secs_f32() / FADE.as_secs_f32()).min(1.0)
        });
        if t < 1.0 {
            ui.ctx().request_repaint();
        }
        let before = backdrop.before;
        let painter = ui.painter().clone();
        painter.rect_filled(rect, CornerRadius::ZERO, NIGHT);
        if t < 1.0
            && let Some(before) = before
        {
            self.paint_picture_of(&painter, rect, before, 1.0);
        }
        if let Some(id) = id {
            self.paint_picture_of(&painter, rect, id, t);
        } else {
            self.paint_picture_of(&painter, rect, 0, t);
        }
        // Darker lower down, smoothly, where the games and cards are; a
        // little at the top too, for the bar.
        let h = rect.height();
        let shade = |y: f32, alpha: u8| (rect.top() + y * h, Color32::from_black_alpha(alpha));
        let mut mesh = egui::Mesh::default();
        let stops = [
            shade(0.0, 70),
            shade(0.2, 0),
            shade(0.4, 0),
            shade(0.74, 130),
            shade(1.0, 200),
        ];
        for (i, &(y, color)) in stops.iter().enumerate() {
            mesh.colored_vertex(Pos2::new(rect.left(), y), color);
            mesh.colored_vertex(Pos2::new(rect.right(), y), color);
            if i > 0 {
                let at = 2 * i as u32;
                mesh.add_triangle(at - 2, at - 1, at);
                mesh.add_triangle(at - 1, at + 1, at);
            }
        }
        painter.add(egui::Shape::mesh(mesh));
    }

    /// What fills the home for the game `title_id`, at `alpha`.
    fn paint_picture_of(&mut self, painter: &egui::Painter, rect: Rect, title_id: u32, alpha: f32) {
        use crate::consola::Background;
        let accent = accent_of(&self.consola);
        let picture = match self.consola.player.fondo {
            Background::Color => None,
            Background::Imagen => self.consola.player.imagen_fondo.clone(),
            Background::Arte => self
                .big
                .titles
                .get(&title_id)
                .and_then(|t| t.as_ref())
                .and_then(|t| t.visuals.splash.clone()),
        };
        let fill = match self.consola.player.fondo {
            Background::Color => mix(NIGHT, accent, 0.25),
            _ => self
                .big
                .titles
                .get(&title_id)
                .and_then(|t| t.as_ref())
                .and_then(|t| t.visuals.background)
                .map_or(NIGHT, |[r, g, b]| Color32::from_rgb(r, g, b)),
        };
        painter.rect_filled(rect, CornerRadius::ZERO, fill.gamma_multiply(alpha));
        if let Some(path) = picture
            && let Some(texture) = self.big.art.get(&path, (1920, 1080))
        {
            cover(painter, rect, &texture, alpha);
        }
    }

    /// The profile's picture, or its initial on the player's colour.
    pub(super) fn paint_avatar(&mut self, painter: &egui::Painter, rect: Rect, accent: Color32) {
        let picture = self
            .consola
            .player
            .imagen
            .clone()
            .and_then(|path| self.big.art.get(&path, (256, 256)));
        match picture {
            Some(texture) => {
                painter.circle_filled(rect.center(), rect.width() / 2.0, accent);
                // A square picture inside the circle, its corners rounded off.
                painter.add(egui::Shape::Rect(
                    egui::epaint::RectShape::filled(
                        rect,
                        CornerRadius::same((rect.width() / 2.0).round().clamp(0.0, 255.0) as u8),
                        Color32::WHITE,
                    )
                    .with_texture(
                        texture.id(),
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    ),
                ));
            }
            None => {
                painter.circle_filled(rect.center(), rect.width() / 2.0, accent);
                let initial = self
                    .consola
                    .player
                    .nombre
                    .chars()
                    .next()
                    .map_or_else(String::new, |c| c.to_uppercase().collect());
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    initial,
                    theme::semibold(rect.height() * 0.48),
                    Color32::WHITE,
                );
            }
        }
    }

    /// A game's tile: its own logo (or its colour and name), the big one
    /// with its name in a dark band.
    fn paint_tile(
        &mut self,
        painter: &egui::Painter,
        tile: Rect,
        game: &Shown,
        big: bool,
        running: bool,
    ) {
        let visuals = game
            .title
            .as_ref()
            .map(|t| t.visuals.clone())
            .unwrap_or_default();
        let fill = visuals
            .background
            .map_or(Color32::from_rgb(0x2A, 0x2D, 0x35), |[r, g, b]| {
                Color32::from_rgb(r, g, b)
            });
        painter.rect_filled(tile, CornerRadius::same(4), fill);
        let missing = !game.exe.is_file();
        let logo = visuals.logo.or(visuals.tile).or(visuals.store_logo);
        let mut drawn = false;
        if !missing
            && let Some(path) = logo
            && let Some(texture) = self.big.art.get(&path, art::LOGO)
        {
            cover(painter, tile, &texture, 1.0);
            drawn = true;
        }
        let h = tile.height();
        if !drawn {
            let name = painter.layout(
                game.name.clone(),
                theme::semibold(h * if big { 0.1 } else { 0.12 }),
                TEXT,
                tile.width() * 0.86,
            );
            painter.galley(tile.center() - name.size() / 2.0, name, TEXT);
        }
        if missing {
            painter.text(
                tile.center_bottom() - vec2(0.0, h * 0.08),
                Align2::CENTER_BOTTOM,
                tr("No encontrado"),
                theme::regular(h * 0.09),
                WARNING,
            );
        }
        if big {
            let band =
                Rect::from_min_max(Pos2::new(tile.left(), tile.bottom() - h * 0.25), tile.max);
            painter.rect_filled(
                band,
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 4,
                    se: 4,
                },
                Color32::from_black_alpha(158),
            );
            let name = painter.layout(
                nav::ellipsize(&game.name, 40),
                theme::regular(h * 0.085),
                TEXT,
                band.width() - h * 0.1,
            );
            painter.galley(
                Pos2::new(
                    band.left() + h * 0.05,
                    band.center().y - name.size().y / 2.0,
                ),
                name,
                TEXT,
            );
        }
        if running {
            let label = painter.layout_no_wrap(
                tr("En marcha").to_owned(),
                theme::semibold(h * if big { 0.06 } else { 0.08 }),
                Color32::WHITE,
            );
            let pill = Rect::from_min_size(
                tile.min + vec2(h * 0.05, h * 0.05),
                label.size() + vec2(h * 0.06, h * 0.02),
            );
            painter.rect_filled(pill, CornerRadius::same(3), OK);
            painter.galley(pill.min + vec2(h * 0.03, h * 0.01), label, Color32::WHITE);
        }
    }

    /// One of the four cards.
    fn paint_card(&mut self, painter: &egui::Painter, r: Rect, card: Card, h: f32) {
        let label_size = 0.024 * h;
        let (fill, icon, label) = match card {
            Card::Add => (
                Color32::from_rgb(0x3B, 0x35, 0x61),
                Some(Icon::Plus),
                tr("Añadir juego").to_owned(),
            ),
            Card::Personalize => (
                Color32::from_rgb(0x17, 0x3D, 0x4A),
                Some(Icon::Brush),
                tr("Personalizar inicio").to_owned(),
            ),
            Card::Prepare => (
                Color32::from_rgb(0x2A, 0x2D, 0x35),
                None,
                trf(
                    "Preparar {game}",
                    &[("game", &nav::ellipsize(&self.game_name(), 22))],
                ),
            ),
            Card::Controls => (
                Color32::from_rgb(0x0B, 0x0C, 0x0E),
                Some(Icon::Pad),
                tr("Controles y teclas").to_owned(),
            ),
        };
        painter.rect_filled(r, CornerRadius::same(4), fill);
        if card == Card::Prepare {
            if let Some(splash) = self
                .current_title_id()
                .and_then(|id| self.big.titles.get(&id).cloned().flatten())
                .and_then(|t| t.visuals.splash)
                && let Some(texture) = self.big.art.get(&splash, (1920, 1080))
            {
                cover(painter, r, &texture, 0.55);
            }
            let (state, color) = if self.preparing_any() {
                let percent = self
                    .current_title_id()
                    .and_then(|id| self.preparing_percent(id));
                let state = match percent {
                    Some(p) => trf("Preparando… {p} %", &[("p", &p)]),
                    None => tr("Preparando…").to_owned(),
                };
                (state, ACCENT)
            } else if self
                .current_title_id()
                .is_some_and(|id| self.ready_to_play(id))
            {
                (tr("Listo").to_owned(), OK)
            } else {
                (tr("Sin preparar").to_owned(), WARNING)
            };
            let text = painter.layout_no_wrap(state, theme::semibold(0.018 * h), Color32::WHITE);
            let pill = Rect::from_min_size(
                r.min + vec2(0.012 * h, 0.012 * h),
                text.size() + vec2(0.016 * h, 0.006 * h),
            );
            painter.rect_filled(pill, CornerRadius::same(3), color);
            painter.galley(pill.min + vec2(0.008 * h, 0.003 * h), text, Color32::WHITE);
        }
        if let Some(icon) = icon {
            icons::paint(
                painter,
                Rect::from_center_size(
                    Pos2::new(r.center().x, r.top() + r.height() * 0.38),
                    Vec2::splat(0.05 * h),
                ),
                icon,
                TEXT,
            );
        }
        // On two lines when it does not fit on one.
        let text = painter.layout(
            label,
            theme::regular(label_size),
            TEXT,
            r.width() - 0.04 * h,
        );
        if card == Card::Prepare {
            // Over the game's picture, a dark band to read it on.
            let band = Rect::from_min_max(
                Pos2::new(r.left(), r.bottom() - 0.036 * h - text.size().y),
                r.max,
            );
            painter.rect_filled(
                band,
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 4,
                    se: 4,
                },
                Color32::from_black_alpha(150),
            );
        }
        painter.galley(
            Pos2::new(r.left() + 0.02 * h, r.bottom() - 0.018 * h - text.size().y),
            text,
            TEXT,
        );
    }
}

/// `texture` over `rect`, cut to fill it with its shape kept, at `alpha`.
pub(super) fn cover(
    painter: &egui::Painter,
    rect: Rect,
    texture: &egui::TextureHandle,
    alpha: f32,
) {
    let [w, h] = texture.size();
    if w == 0 || h == 0 || rect.height() <= 0.0 {
        return;
    }
    let picture = w as f32 / h as f32;
    let place = rect.width() / rect.height();
    let uv = if picture > place {
        let k = place / picture;
        Rect::from_min_max(pos2((1.0 - k) / 2.0, 0.0), pos2((1.0 + k) / 2.0, 1.0))
    } else {
        let k = picture / place;
        Rect::from_min_max(pos2(0.0, (1.0 - k) / 2.0), pos2(1.0, (1.0 + k) / 2.0))
    };
    painter.image(texture.id(), rect, uv, Color32::WHITE.gamma_multiply(alpha));
}
