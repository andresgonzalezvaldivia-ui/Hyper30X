//! Big Picture: the launcher over the whole screen, for a controller (the
//! first one connected; the keyboard and the mouse work as well), laid out
//! like a console's home but drawn here: no logo, icon or font of any
//! console maker's, each game with its own logo and art.
//!
//! It opens with the logo, then the home: the player and the shortcuts
//! above, the row of games with the chosen one's art behind, the cards
//! below. Its pages (Mis juegos, Buscar, Perfil, Logros, Capturas, Ajustes,
//! Controles, Mods, Progreso) go back with B (or Esc); A (or Enter) chooses. The guide (the
//! centre button, F1) opens over the page, or over the game in the overlay.
//! Playing says "Iniciando juego…" and "Entrando…" once the game's window
//! is up, then hands the screen to the game; when the game ends it comes
//! back to the front with what happened.

mod achievements;
mod art;
mod captures;
mod controls;
mod dialog;
mod game_page;
mod games;
mod guide;
mod home;
mod icons;
mod keyboard;
mod mods;
mod motion;
mod nav;
mod notices;
mod overlay;
mod player;
mod progress;
mod search;
mod settings;
mod terminal;

use std::collections::HashMap;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, vec2,
};

use super::Launcher;
use super::gamepad::{Pad, Press};
use super::i18n::tr;
use super::sounds::Sound;
use super::theme::{self, ACCENT, BORDER, ERROR, MUTED, OK, SUBTLE, TEXT, mix};
use crate::consola::notices::{NoticeKind, Notices, SHOWN_FOR};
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
    /// The thing chosen with A on a page's list (the end screen's buttons).
    focus: usize,
    /// The page's one focus frame.
    ring: motion::Glide,
    /// Whether the page put its frame somewhere this frame: a page with
    /// nothing focused shows none.
    ring_aimed: bool,
    /// The page the frame was last on: on another it shows anew.
    ring_page: Screen,
    /// When A or a click last chose something (the UI's clock): what is
    /// focused sinks for a moment.
    pressed_at: Option<f64>,
    /// When the page showing came in (the UI's clock); `None` from `open`
    /// or `go_back` until the page draws.
    page_at: Option<f64>,
    /// The page came in going back: from the left.
    page_back: bool,
    /// How far the page is still shifted as it comes in. The frame keeps
    /// its spots without it, so it does not trail behind the page.
    page_shift: Vec2,
    screen: Screen,
    /// The pages opened before this one: B goes back to the last.
    back: Vec<Screen>,
    pad: Pad,
    launch: Option<Launch>,
    /// The games' and the player's pictures.
    art: art::Art,
    /// A question over the page, and what a yes does.
    dialog: Option<(dialog::Confirm, Ask)>,
    /// Preparar's terminal: over the page while open; hidden, it still
    /// reads how far the preparation is.
    terminal: Option<terminal::Terminal>,
    /// The focus on the home.
    home: nav::HomeFocus,
    /// The home is shown anew: its focus goes to the first game.
    home_fresh: bool,
    /// What each library game's manifest says (read once): its images.
    titles: HashMap<u32, Option<crate::title::XboxTitle>>,
    /// The home's background, and the one it fades from.
    backdrop: home::Backdrop,
    /// The game to start once the one running has closed.
    pending: Option<u32>,
    /// Mis juegos' own state.
    games: games::GamesState,
    /// The game page's own state.
    game_page: game_page::GamePageState,
    /// Buscar's own state.
    search: search::SearchState,
    /// Perfil's own state.
    player: player::PlayerState,
    /// Logros' own state.
    achievements: achievements::AchievementsState,
    /// Capturas' own state.
    captures: captures::CapturesState,
    /// Ajustes' own state.
    settings: settings::SettingsState,
    /// Mods' own state.
    mods: mods::ModsState,
    /// Progreso is on its second tab, Nuestro motor.
    our_engine: bool,
    /// A page is writing with the keyboard: Enter accepts, Space and the
    /// letters write (into `typed`).
    typing: bool,
    /// What the PC's keyboard wrote this frame, while `typing`.
    typed: Vec<String>,
    /// The guide, over the page or over the game.
    guide: guide::Guide,
    /// The presses heard for the overlay, not yet used.
    injected: Vec<Press>,
    /// When to take the capture asked for.
    capture_at: Option<Instant>,
    /// A capture being written.
    writing: Option<overlay::Writing>,
    /// The controller as last seen, for its notices.
    pad_seen: Option<bool>,
    battery_seen: Option<super::gamepad::Battery>,
    /// What this frame sounds when it is more than its presses say (the
    /// guide, JUGAR, a click).
    frame_sound: Option<Sound>,
    /// Whether a frame (the page's, the guide's or the question's) went
    /// somewhere new this frame.
    moved: bool,
    /// When the notice that last sounded came in: each sounds once.
    notice_sounded: Option<Instant>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Home,
    Games,
    Search,
    Player,
    Achievements,
    Captures,
    Settings,
    Controls,
    Mods,
    Progress,
    /// A game's page.
    Game,
    Launching,
    Ended,
}

/// What a yes to the question over the page does (each page adds its own).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ask {
    /// Take the game off the library (its milestones and sessions stay).
    RemoveGame(u32),
    /// Close the game running and start this one.
    SwitchGame(u32),
    /// Send this capture to the recycle bin.
    DeleteCapture(std::path::PathBuf),
    /// Delete the launcher's cache.
    ClearCache,
    /// Take this mod (or component) out.
    RemoveExtra(&'static str),
    /// Out of the account they signed in with.
    SignOut,
}

/// The game started from here, until it ends.
struct Launch {
    /// When its window showed.
    window_at: Option<Instant>,
    /// Whether the screen went to it.
    handed: bool,
}

/// The buttons of the end screen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum After {
    Back,
    Copy,
    Retry,
}

impl State {
    pub(super) fn new(ctx: &egui::Context) -> Self {
        let screen = first_page();
        State {
            opening: Some(Instant::now()),
            focus: 0,
            ring: motion::Glide::default(),
            ring_aimed: false,
            ring_page: screen,
            pressed_at: None,
            // The first page is covered by the opening: no slide.
            page_at: Some(f64::NEG_INFINITY),
            page_back: false,
            page_shift: Vec2::ZERO,
            screen,
            back: Vec::new(),
            pad: Pad::default(),
            launch: None,
            art: art::Art::new(ctx),
            dialog: None,
            terminal: example_terminal(),
            home: nav::HomeFocus::start(nav::HomeCounts {
                top: home::TOP,
                row: 0,
                cards: 4,
            }),
            home_fresh: true,
            titles: HashMap::new(),
            backdrop: home::Backdrop::default(),
            pending: None,
            games: games::GamesState::default(),
            game_page: game_page::GamePageState::default(),
            search: search::SearchState::default(),
            player: player::PlayerState::default(),
            achievements: achievements::AchievementsState::default(),
            captures: captures::CapturesState::default(),
            settings: settings::SettingsState::default(),
            mods: mods::ModsState::default(),
            our_engine: std::env::var("HYPER30X_BIG_PAGE").as_deref() == Ok("nuestro"),
            typing: false,
            typed: Vec::new(),
            // `HYPER30X_BIG_PAGE=guia`: open with the guide over the home (for
            // checking it).
            guide: guide::Guide {
                open: std::env::var("HYPER30X_BIG_PAGE").as_deref() == Ok("guia"),
                ..guide::Guide::default()
            },
            injected: Vec::new(),
            capture_at: None,
            writing: None,
            pad_seen: None,
            battery_seen: None,
            frame_sound: None,
            moved: false,
            notice_sounded: None,
        }
    }

    /// Big Picture shown again: the opening, then the start screen.
    pub(super) fn restart(&mut self) {
        self.opening = Some(Instant::now());
        self.focus = 0;
        self.home_fresh = true;
        self.ring.reset();
        if self.screen == Screen::Ended {
            self.screen = Screen::Home;
        }
    }

    /// Opens `screen` over the current one (B comes back).
    fn open(&mut self, screen: Screen) {
        if screen != self.screen {
            self.back.push(self.screen);
            self.screen = screen;
            self.focus = 0;
            self.ring.reset();
            self.page_at = None;
            self.page_back = false;
        }
    }

    /// Back to the page before, or the home.
    fn go_back(&mut self) {
        self.screen = self.back.pop().unwrap_or(Screen::Home);
        self.focus = 0;
        self.ring.reset();
        self.page_at = None;
        self.page_back = true;
    }

    /// Puts the page's frame on `spot` this frame; true if that is
    /// somewhere new.
    fn aim(&mut self, spot: motion::Spot, now: f64) -> bool {
        self.ring_aimed = true;
        let moved = self.ring.aim(spot.translate(-self.page_shift), now);
        self.moved |= moved;
        moved
    }

    /// How far a pressed thing is pushed in at `now`: 1 when it is not.
    fn sunk(&self, now: f64) -> f32 {
        self.pressed_at
            .map_or(1.0, |at| motion::sink((now - at) as f32))
    }

    /// Where a thing that grows with the focus is drawn at `now` (grown as
    /// far as its focus has come, and pushed in while a press sinks it), and
    /// how far its focus has come, from 0 to 1.
    fn lifted(
        &self,
        ctx: &egui::Context,
        id: Id,
        rect: Rect,
        focused: bool,
        now: f64,
    ) -> (Rect, f32) {
        let t = ctx.animate_bool_with_time(id, focused, motion::GROW_TIME);
        let drawn = motion::grown(rect, t);
        if focused {
            (drawn.scale_from_center(self.sunk(now)), t)
        } else {
            (drawn, t)
        }
    }

    /// Whether a frame is still travelling or a press still sinking: Big
    /// Picture keeps asking for frames until they settle.
    fn animating(&self, now: f64) -> bool {
        let moving = |ring: &motion::Glide| ring.at(now).is_some_and(|(_, _, moving)| moving);
        (self.ring_aimed && moving(&self.ring))
            || self
                .pressed_at
                .is_some_and(|at| now - at < f64::from(motion::SINK_TIME))
            || self
                .dialog
                .as_ref()
                .is_some_and(|(question, _)| moving(&question.ring))
            || self
                .page_at
                .is_some_and(|at| now - at < f64::from(motion::SLIDE))
            || self.guide.closing_at.is_some()
    }

    /// How much of the guide shows over the page at `now`: it slides in
    /// from the left, and out again after it closed. None when it is not
    /// there (over the game, its own window shows it).
    fn guide_shown(&mut self, now: f64) -> Option<f32> {
        let guide = &mut self.guide;
        if guide.over_game {
            return None;
        }
        if guide.open {
            return Some(motion::slide_in((now - guide.opened_at) as f32));
        }
        let t = (now - guide.closing_at?) as f32;
        if t < motion::SLIDE {
            Some(motion::slide_in(motion::SLIDE - t))
        } else {
            guide.closing_at = None;
            None
        }
    }

    /// The preparation started here ended (`Err` with its exit code): its
    /// terminal, open or not, shows how.
    pub(super) fn preparation_ended(&mut self, ended: Result<(), String>) {
        if let Some(terminal) = &mut self.terminal {
            terminal.finish(ended);
        }
    }

    /// A preparation of another window's ended (`prepared`, or cut short):
    /// the terminal that said so shows it ready, or goes.
    pub(super) fn elsewhere_ended(&mut self, prepared: bool) {
        if self.terminal.as_ref().is_some_and(|t| !t.reads_log()) {
            if prepared {
                self.preparation_ended(Ok(()));
            } else {
                self.terminal = None;
            }
        }
    }

    /// Where Big Picture is, as far as B can change it.
    fn place(&self) -> Place {
        Place {
            screen: self.screen,
            behind: self.back.len(),
            question: self.dialog.is_some(),
            terminal: self.terminal.as_ref().is_some_and(|t| t.open),
            guide: self.guide.open,
            framed: self.ring_aimed,
            frame: self.ring.target(),
        }
    }
}

/// Where Big Picture is, as far as B can change it: the page, what is over
/// it, and where the page's frame is (B takes it from a page's inner list
/// back to its outer one).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    screen: Screen,
    behind: usize,
    question: bool,
    terminal: bool,
    guide: bool,
    framed: bool,
    frame: Option<motion::Spot>,
}

/// The sound of a notice of `kind`.
fn sound_of(kind: NoticeKind) -> Sound {
    match kind {
        NoticeKind::Milestone => Sound::Milestone,
        NoticeKind::Capture => Sound::Capture,
        NoticeKind::Prepared => Sound::Prepared,
        NoticeKind::Error => Sound::Error,
        NoticeKind::PadOn | NoticeKind::PadOff | NoticeKind::BatteryLow | NoticeKind::Info => {
            Sound::Notice
        }
    }
}

/// What a frame sounds: its own sound (`specific`) first, then A, then B
/// that went back or closed something, then a frame moved by a direction
/// (the mouse moves it in silence).
fn frame_sound(
    specific: Option<Sound>,
    presses: &[Press],
    moved: bool,
    went_back: bool,
) -> Option<Sound> {
    const DIRECTIONS: [Press; 6] = [
        Press::Up,
        Press::Down,
        Press::Left,
        Press::Right,
        Press::Lb,
        Press::Rb,
    ];
    let directed = presses.iter().any(|press| DIRECTIONS.contains(press));
    specific
        .or_else(|| presses.contains(&Press::Accept).then_some(Sound::Choose))
        .or_else(|| went_back.then_some(Sound::Back))
        .or_else(|| (moved && directed).then_some(Sound::Move))
}

/// Whether B went back or closed something: it was pressed, and where Big
/// Picture is changed.
fn went_back(presses: &[Press], before: Place, after: Place) -> bool {
    presses.contains(&Press::Back) && before != after
}

/// The sound of the notice showing (when it came in, and its kind), the
/// first time it is seen.
fn notice_sound(
    showing: Option<(Instant, NoticeKind)>,
    sounded: &mut Option<Instant>,
) -> Option<Sound> {
    let (since, kind) = showing?;
    if *sounded == Some(since) {
        return None;
    }
    *sounded = Some(since);
    Some(sound_of(kind))
}

/// The clock every surface's frame runs on: the UI's, in seconds.
fn page_time(ui: &egui::Ui) -> f64 {
    ui.ctx().input(|i| i.time)
}

/// How long the notice showing has shown at `at`, in seconds.
fn notice_age(notices: &Notices, at: Instant) -> f32 {
    notices.current_since().map_or(0.0, |since| {
        at.saturating_duration_since(since).as_secs_f32()
    })
}

/// How much of the notice showing shows at `at`, from 0 to 1.
fn notice_shown(notices: &Notices, at: Instant) -> f32 {
    motion::notice_shown(notice_age(notices, at), SHOWN_FOR.as_secs_f32())
}

/// How soon the notice's window over the game wants its next frame: as at
/// the desk while it drops in or rises out (and just before it rises),
/// else every 100 ms.
fn notice_wait(notices: &Notices, at: Instant) -> Duration {
    let age = notice_age(notices, at);
    let rises = SHOWN_FOR.as_secs_f32() - motion::NOTICE_SLIDE;
    let moving = age < motion::NOTICE_SLIDE || age > rises - 0.1;
    Duration::from_millis(if moving { 16 } else { 100 })
}

impl Launcher {
    /// Big Picture, the whole window.
    pub(super) fn big_picture(&mut self, ctx: &egui::Context) {
        // The sounds are read once, as Big Picture first shows.
        self.sounds.wake();
        // The terminal reads the log even hidden: the buttons show how far.
        if let Some(terminal) = &mut self.big.terminal {
            terminal.poll(Instant::now());
        }
        let focused = ctx.input(|i| i.focused);
        let (presses, quiet) = self.presses(ctx, focused);
        let heard = presses.clone();
        let before = self.sound_before();
        self.follow_game(ctx);
        self.pad_notices();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BACK_BOTTOM))
            .show(ctx, |ui| {
                // The whole window, past the panel's margins.
                let rect = ui.ctx().content_rect();
                ui.set_clip_rect(rect);
                self.big_picture_body(ui, rect, presses, quiet);
            });
        self.sound_after(&heard, before);
        let now = ctx.input(|i| i.time);
        let busy = self.big.opening.is_some()
            || self.big.screen == Screen::Launching
            || self.preparing_any()
            || self.big.terminal.as_ref().is_some_and(|t| t.open)
            || !self.notices.is_idle()
            || self.big.guide.open
            || self.big.animating(now);
        ctx.request_repaint_after(if !focused {
            Duration::from_millis(400)
        } else if busy {
            Duration::from_millis(16)
        } else {
            Duration::from_millis(33)
        });
    }

    /// Big Picture's page in `rect` (the window's, or the overlay's over the
    /// game), with the guide over it while it is open there.
    pub(super) fn big_picture_body(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        presses: Vec<Press>,
        quiet: bool,
    ) {
        {
            {
                let s = scale(rect);
                let now = page_time(ui);
                // A page shown by any road shows its frame anew and slides
                // in: from the left going back, else from the right.
                if self.big.ring_page != self.big.screen || self.big.page_at.is_none() {
                    self.big.ring.reset();
                    self.big.ring_page = self.big.screen;
                    if self.big.page_at.is_some() {
                        self.big.page_back = false;
                    }
                    self.big.page_at = Some(now);
                }
                self.big.ring_aimed = false;
                background(ui.painter(), rect);
                if self.gate.closed() {
                    self.gate_big(ui, rect, &presses, accent_of(&self.consola));
                    return;
                }
                // Without a game, the centre button (or F1) opens the guide
                // over the page; with one, the overlay's thread hears it.
                let mut just_opened = false;
                if !self.big.guide.open && self.game.is_none() && presses.contains(&Press::Guide) {
                    self.open_guide(false);
                    just_opened = true;
                }
                let guide_here = self.big.guide.open && !self.big.guide.over_game;
                let terminal_here = self.big.terminal.as_ref().is_some_and(|t| t.open);
                // With a question, the guide or the terminal over the page,
                // the presses are theirs.
                let (page_presses, page_quiet) =
                    if self.big.dialog.is_some() || guide_here || terminal_here {
                        (Vec::new(), true)
                    } else {
                        (presses.clone(), quiet)
                    };
                if page_presses.contains(&Press::Accept) {
                    self.big.pressed_at = Some(now);
                }
                self.big.typing = false;
                let since = (now - self.big.page_at.unwrap_or(now)) as f32;
                let (shift, shows) = motion::page_entry(since, self.big.page_back, s);
                self.big.page_shift = shift;
                let page = rect.translate(shift);
                ui.scope(|ui| {
                    ui.multiply_opacity(shows);
                    let (p, q) = (&page_presses, page_quiet);
                    match self.big.screen {
                        Screen::Games => self.games_page(ui, page, s, p, q),
                        Screen::Player => {
                            let typed = std::mem::take(&mut self.big.typed);
                            self.player_page(ui, page, s, p, &typed, q);
                        }
                        Screen::Achievements => self.achievements_page(ui, page, s, p),
                        Screen::Captures => self.captures_page(ui, page, s, p),
                        Screen::Settings => self.settings_page(ui, page, s, p),
                        Screen::Controls => self.controls_page(ui, page, s, p),
                        Screen::Mods => self.big_mods_page(ui, page, s, p, q),
                        Screen::Progress => self.big_progress_page(ui, page, s, p),
                        Screen::Search => {
                            let typed = std::mem::take(&mut self.big.typed);
                            self.search_page(ui, page, s, p, &typed, q);
                        }
                        Screen::Home => self.home(ui, page, s, p, q),
                        Screen::Game => self.game_page(ui, page, s, p, q),
                        Screen::Launching => self.launching(ui, page, s),
                        Screen::Ended => self.ended(ui, page, s, p, q),
                    }
                    // The page's frame, over the page and under what covers
                    // it, coming in with the page.
                    if self.big.ring_aimed
                        && let Some((spot, alpha, _)) = self.big.ring.at(now)
                    {
                        let width = (0.0046 * rect.height()).max(2.0);
                        let accent = accent_of(&self.consola);
                        let spot = spot.translate(self.big.page_shift);
                        motion::paint_ring(ui.painter(), spot, alpha, width, accent);
                    }
                });
                // The terminal: over the page, under the question, the guide
                // and the notices, which take the presses while they show.
                if terminal_here {
                    let covered = self.big.dialog.is_some() || guide_here;
                    let presses: &[Press] = if covered { &[] } else { &presses };
                    self.terminal_panel(ui, rect, s, presses);
                }
                if let Some((question, ask)) = &mut self.big.dialog {
                    let accent = accent_of(&self.consola);
                    let answer = question.show(ui, rect, s, accent, &presses);
                    self.big.moved |= question.moved;
                    if let Some(yes) = answer {
                        if !presses.contains(&Press::Accept) && !presses.contains(&Press::Back) {
                            // Answered with a click: it sounds as A does.
                            self.big.frame_sound.get_or_insert(Sound::Choose);
                        }
                        let ask = ask.clone();
                        self.big.dialog = None;
                        if yes {
                            self.confirmed(ask);
                        }
                    }
                }
                if guide_here
                    && !just_opened
                    && let Some(action) = self.guide_press(&presses)
                {
                    self.guide_do(action);
                }
                if let Some(shown) = self.big.guide_shown(now) {
                    let width = rect.width() * 0.3;
                    let panel = Rect::from_min_size(
                        rect.min - vec2((1.0 - shown) * width, 0.0),
                        vec2(width, rect.height()),
                    );
                    self.paint_guide(ui, panel);
                }
                // A notice drops in from the top, and rises out.
                let at = Instant::now();
                if let Some(notice) = self.notices.current(at).cloned() {
                    let shown = notice_shown(&self.notices, at);
                    let accent = accent_of(&self.consola);
                    notices::paint(ui.painter(), rect, s, &notice, accent, shown);
                    self.sound_notice(at);
                }
                if let Some(at) = self.big.opening {
                    let t = at.elapsed().as_secs_f32();
                    if t < OPENING {
                        opening(ui.painter(), rect, s, t);
                    } else {
                        self.big.opening = None;
                    }
                }
            }
        }
    }

    /// The controller coming, going or running low, while no game runs (with
    /// one, its thread tells it).
    fn pad_notices(&mut self) {
        use crate::consola::notices::Notice;
        if self.global.is_some() {
            return;
        }
        let notice = |kind, title: &str| Notice {
            kind,
            title: tr(title).to_owned(),
            detail: String::new(),
        };
        let connected = self.big.pad.connected();
        if let Some(was) = self.big.pad_seen
            && was != connected
        {
            self.notices.push(if connected {
                notice(NoticeKind::PadOn, "Mando conectado")
            } else {
                notice(NoticeKind::PadOff, "Mando desconectado")
            });
        }
        self.big.pad_seen = Some(connected);
        let battery = self.big.pad.battery();
        if super::global_input::battery_notice(self.big.battery_seen, battery) {
            self.notices
                .push(notice(NoticeKind::BatteryLow, "Batería baja"));
        }
        self.big.battery_seen = battery;
    }

    /// What the game's thread heard for Big Picture: the guide opens or
    /// closes over the game, a capture, a press for the overlay.
    pub(super) fn heard_while_playing(&mut self, item: super::global_input::Global) {
        use super::global_input::Global;
        match item {
            Global::Guide => {
                if self.big.guide.open {
                    self.close_guide();
                } else {
                    self.open_guide(true);
                }
            }
            Global::Capture => self.capture_soon(),
            Global::Press(press) => {
                if self.big.guide.open && self.big.guide.over_game {
                    self.big.injected.push(press);
                }
            }
            _ => {}
        }
    }

    /// The overlay over the game, each frame.
    pub(super) fn over_game(&mut self, ctx: &egui::Context) {
        // The guide and the notices sound over the game too, even when Big
        // Picture never showed.
        if self.game.is_some() && (self.big.guide.open || !self.notices.is_idle()) {
            self.sounds.wake();
        }
        let heard = self.big.injected.clone();
        let before = self.sound_before();
        self.overlay(ctx);
        self.sound_after(&heard, before);
    }

    /// Where Big Picture is as a frame begins, for the frame's sound.
    fn sound_before(&mut self) -> Place {
        self.big.moved = false;
        self.big.place()
    }

    /// The frame's sound, once it is drawn: what it chose, B that went
    /// back, a frame moved with a direction.
    fn sound_after(&mut self, presses: &[Press], before: Place) {
        let back = went_back(presses, before, self.big.place());
        let specific = self.big.frame_sound.take();
        if let Some(sound) = frame_sound(specific, presses, self.big.moved, back) {
            self.sounds.play(sound);
        }
    }

    /// The notice showing at `at` sounds, the first time it shows.
    fn sound_notice(&mut self, at: Instant) {
        let showing = self
            .notices
            .current(at)
            .map(|notice| notice.kind)
            .zip(self.notices.current_since())
            .map(|(kind, since)| (since, kind));
        if let Some(sound) = notice_sound(showing, &mut self.big.notice_sounded) {
            self.sounds.play(sound);
        }
    }

    /// A yes to the question over the page.
    fn confirmed(&mut self, ask: Ask) {
        match ask {
            Ask::RemoveGame(title_id) => {
                self.big.titles.remove(&title_id);
                self.consola.remove_game(title_id);
                self.save_console();
            }
            Ask::SwitchGame(title_id) => {
                self.close_game();
                self.big.pending = Some(title_id);
            }
            Ask::DeleteCapture(path) => self.delete_capture(path),
            Ask::ClearCache => self.clear_cache(),
            Ask::SignOut => self.sign_out(),
            Ask::RemoveExtra(id) => {
                if let Some(extra) = crate::extras::by_id(id) {
                    self.asked(extra, super::extras_page::Ask::Remove);
                }
            }
        }
    }

    /// The game asked for once the one running has closed: as Big
    /// Picture's JUGAR, or the desktop window's.
    pub(super) fn start_pending(&mut self) {
        if self.game.is_some() {
            return;
        }
        if let Some(title_id) = self.big.pending.take()
            && self.select_game(title_id)
        {
            if self.mode == super::Mode::BigPicture {
                self.play_big();
            } else {
                self.start_game(false);
            }
        }
    }

    /// What the controller and the keyboard pressed, and whether this frame
    /// is to ignore clicks (one just ended the opening). Nothing while the
    /// window is not in front (the game is).
    fn presses(&mut self, ctx: &egui::Context, focused: bool) -> (Vec<Press>, bool) {
        if !focused || look_only() {
            self.big.pad.forget();
            return (Vec::new(), true);
        }
        let mut presses = self.big.pad.poll();
        let typing = self.big.typing;
        // Writing, Enter accepts the text and Space and the letters write.
        let keys: &[(Key, Press)] = if typing {
            &[
                (Key::ArrowUp, Press::Up),
                (Key::ArrowDown, Press::Down),
                (Key::ArrowLeft, Press::Left),
                (Key::ArrowRight, Press::Right),
                (Key::Enter, Press::Menu),
                (Key::Escape, Press::Back),
                (Key::Backspace, Press::Back),
                (Key::Delete, Press::X),
                (Key::F1, Press::Guide),
            ]
        } else {
            &[
                (Key::ArrowUp, Press::Up),
                (Key::ArrowDown, Press::Down),
                (Key::ArrowLeft, Press::Left),
                (Key::ArrowRight, Press::Right),
                (Key::Enter, Press::Accept),
                (Key::Space, Press::Accept),
                (Key::Escape, Press::Back),
                (Key::Backspace, Press::Back),
                (Key::PageUp, Press::Lb),
                (Key::PageDown, Press::Rb),
                (Key::Tab, Press::Menu),
                (Key::Delete, Press::Y),
                (Key::X, Press::X),
                (Key::F1, Press::Guide),
            ]
        };
        let mut typed = Vec::new();
        ctx.input(|i| {
            for &(key, press) in keys {
                if i.key_pressed(key) {
                    presses.push(press);
                }
            }
            if typing {
                for event in &i.events {
                    if let egui::Event::Text(text) = event {
                        typed.push(text.clone());
                    }
                }
            }
        });
        self.big.typed = typed;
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
        self.play_big_on(self.engine);
    }

    /// The same on `engine`, for this play.
    pub(super) fn play_big_on(&mut self, engine: &'static crate::engines::Engine) {
        if self.game.is_some() || self.preparing_any() {
            return;
        }
        if self.exe.is_none() {
            self.pick();
            return;
        }
        if self.start_game_on(engine, true) {
            self.big.frame_sound = Some(Sound::Play);
            self.big.screen = Screen::Launching;
            self.big.launch = Some(Launch {
                window_at: None,
                handed: false,
            });
        }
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
        let clicked = response.clicked() && !quiet;
        if clicked {
            self.big.pressed_at = Some(page_time(ui));
            self.big.frame_sound.get_or_insert(Sound::Choose);
        }
        clicked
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
        let now = page_time(ui);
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
            let focused = self.big.focus == i;
            let round = radius(8.0, s);
            if focused {
                let spot = motion::Spot {
                    rect: motion::grown(r, 1.0),
                    round: f32::from(round),
                };
                self.big.aim(spot, now);
            }
            let (r, t) =
                self.big
                    .lifted(ui.ctx(), Id::new(("big-ended-focus", i)), r, focused, now);
            let primary = *after == After::Retry;
            let fill = if primary {
                mix(Color32::from_rgb(0x2F, 0x67, 0xC8), ACCENT, t)
            } else {
                mix(TILE, TILE_FOCUS, t)
            };
            painter.rect(
                r,
                CornerRadius::same(round),
                fill,
                Stroke::new(1.0_f32, BORDER),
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
}

/// `HYPER30X_BIG_LOOK=1`: Big Picture takes no input at all, neither keys,
/// mouse nor controller (a window opened for checking how it looks, which
/// someone typing elsewhere could otherwise start a game from); its window
/// opens without the focus (`gui::run`).
pub(super) fn look_only() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("HYPER30X_BIG_LOOK").is_some_and(|v| v == "1"))
}

/// `HYPER30X_BIG_PAGE=juegos|buscar|perfil|logros|capturas|ajustes|controles|mods|progreso|nuestro|juego|preparar|guia`:
/// Big Picture opens on that page (for checking it), else on the home.
fn first_page() -> Screen {
    match std::env::var("HYPER30X_BIG_PAGE").as_deref() {
        Ok("juegos") => Screen::Games,
        Ok("buscar") => Screen::Search,
        Ok("perfil") => Screen::Player,
        Ok("logros") => Screen::Achievements,
        Ok("capturas") => Screen::Captures,
        Ok("ajustes") => Screen::Settings,
        Ok("controles") => Screen::Controls,
        Ok("mods") => Screen::Mods,
        Ok("progreso" | "nuestro") => Screen::Progress,
        // The page of the game last played (with the terminal over it).
        Ok("juego" | "preparar") => Screen::Game,
        _ => Screen::Home,
    }
}

/// `HYPER30X_BIG_PAGE=preparar`: a terminal over the game's page, reading
/// the log `HYPER30X_BIG_LOG` names (for checking it).
fn example_terminal() -> Option<terminal::Terminal> {
    (std::env::var("HYPER30X_BIG_PAGE").as_deref() == Ok("preparar")).then(|| {
        let log = std::env::var_os("HYPER30X_BIG_LOG").map(std::path::PathBuf::from);
        terminal::Terminal::start(0, log, Instant::now())
    })
}

/// The player's colour (`consola.toml`'s `[perfil].color`).
fn accent_of(consola: &crate::consola::Console) -> Color32 {
    let [r, g, b] = consola.player.color.rgb();
    Color32::from_rgb(r, g, b)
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

/// A card with the focus, and the tab on show.
const CARD_FOCUS: Color32 = Color32::from_rgb(0x2C, 0x2F, 0x36);

/// A page's tabs in a line from `at`, for a window `h` high; LB and RB move
/// between them.
fn tabs(painter: &egui::Painter, mut at: Pos2, h: f32, names: &[&str], on: usize) {
    for (i, name) in names.iter().enumerate() {
        let color = if i == on { TEXT } else { MUTED };
        let text = painter.layout_no_wrap(tr(name).to_owned(), theme::regular(0.018 * h), color);
        let pill = Rect::from_min_size(at, text.size() + vec2(0.036 * h, 0.014 * h));
        if i == on {
            painter.rect_filled(pill, CornerRadius::same(12), CARD_FOCUS);
        }
        painter.galley(pill.min + vec2(0.018 * h, 0.007 * h), text, color);
        at.x = pill.right() + 0.01 * h;
    }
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

    #[test]
    fn opening_a_page_resets_the_frame() {
        let ctx = egui::Context::default();
        let mut state = State::new(&ctx);
        let spot = motion::Spot {
            rect: Rect::from_min_size(Pos2::ZERO, vec2(10.0, 10.0)),
            round: 2.0,
        };
        state.ring.aim(spot, 0.0);
        state.open(Screen::Games);
        assert!(state.ring.at(0.0).is_none());
        state.ring.aim(spot, 1.0);
        state.go_back();
        assert!(state.ring.at(1.0).is_none());
    }

    #[test]
    fn a_notice_kind_has_its_sound() {
        use crate::consola::notices::NoticeKind as K;
        assert_eq!(sound_of(K::Milestone), Sound::Milestone);
        assert_eq!(sound_of(K::Prepared), Sound::Prepared);
        assert_eq!(sound_of(K::Error), Sound::Error);
        assert_eq!(sound_of(K::PadOn), Sound::Notice);
    }

    #[test]
    fn a_specific_sound_wins_over_the_press() {
        assert_eq!(
            frame_sound(Some(Sound::Play), &[Press::Accept], false, false),
            Some(Sound::Play)
        );
        assert_eq!(
            frame_sound(None, &[Press::Accept], false, false),
            Some(Sound::Choose)
        );
        assert_eq!(
            frame_sound(None, &[Press::Back], false, true),
            Some(Sound::Back)
        );
        assert_eq!(
            frame_sound(None, &[Press::Right], true, false),
            Some(Sound::Move)
        );
        assert_eq!(
            frame_sound(None, &[], true, false),
            None,
            "the mouse moved it"
        );
        assert_eq!(
            frame_sound(None, &[Press::Back], false, false),
            None,
            "B on the home does nothing"
        );
    }

    #[test]
    fn the_shoulder_buttons_move_like_directions() {
        assert_eq!(
            frame_sound(None, &[Press::Rb], true, false),
            Some(Sound::Move)
        );
        assert_eq!(
            frame_sound(None, &[Press::Lb], false, false),
            None,
            "already on the first tab"
        );
    }

    #[test]
    fn b_goes_back_when_it_changes_where_big_picture_is() {
        let ctx = egui::Context::default();
        let mut state = State::new(&ctx);
        let home = state.place();
        assert!(
            !went_back(&[Press::Back], home, state.place()),
            "B on the home"
        );
        state.open(Screen::Settings);
        let settings = state.place();
        assert!(!went_back(&[Press::Accept], home, settings), "A opened it");
        state.go_back();
        assert!(went_back(&[Press::Back], settings, state.place()));
        let spot = |x: f32| motion::Spot {
            rect: Rect::from_min_size(Pos2::new(x, 0.0), vec2(10.0, 10.0)),
            round: 2.0,
        };
        state.aim(spot(0.0), 0.0);
        let inner = state.place();
        state.aim(spot(50.0), 0.1);
        assert!(
            went_back(&[Press::Back], inner, state.place()),
            "out of a page's inner list"
        );
    }

    #[test]
    fn a_notice_sounds_once() {
        use crate::consola::notices::NoticeKind as K;
        let t = Instant::now();
        let mut sounded = None;
        assert_eq!(
            notice_sound(Some((t, K::Capture)), &mut sounded),
            Some(Sound::Capture)
        );
        assert_eq!(notice_sound(Some((t, K::Capture)), &mut sounded), None);
        let next = t + Duration::from_secs(4);
        assert_eq!(
            notice_sound(Some((next, K::Milestone)), &mut sounded),
            Some(Sound::Milestone)
        );
        assert_eq!(notice_sound(None, &mut sounded), None);
    }
}
