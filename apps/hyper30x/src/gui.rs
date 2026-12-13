//! The launcher, what a double click on `Hyper30X.exe` opens, in one of two
//! faces:
//!
//! - The desktop window, the default: Jugar (the title, its performance
//!   profile and options, the screen, the preparation, the PC's state and
//!   JUGAR in the bar below), Motor (the engine the game runs on:
//!   `crate::engines`), Mods (other authors' mods, downloaded and put in:
//!   [`extras_page`]), Teclas (every action's key, GTA V's PC keys by
//!   default, and the mouse), Config (the language, how the launcher opens,
//!   the FPS counter, the controller, and where the settings, the cache and
//!   the saves are) and Versiones (`crate::releases`). The game starts in a
//!   console of its own titled Hyper30X with the run's whole log.
//! - Big Picture ([`big_picture`]): over the whole screen, for a
//!   controller; the game starts without its console.
//!
//! Every text is written in Spanish and shown in the language chosen
//! ([`i18n`]). Settings go to the config file that was read
//! (`hyper30x.toml`), or to `%LOCALAPPDATA%\Hyper30X\hyper30x.toml`; the game
//! reads them when it starts.

mod account_page;
mod big_picture;
mod extras_page;
mod gamepad;
mod global_input;
pub mod i18n;
mod our_engine_page;
mod progress_page;
mod setup;
mod sounds;
mod theme;

/// Opens the setup (`setup`) and returns when its window is closed.
pub fn run_setup() -> anyhow::Result<()> {
    setup::run()
}

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Layout, Rect, RichText, Stroke, vec2};
use hyper30x_core::keys::{self, Action, Bindings, Group, Pad};
use hyper30x_core::{Config, Settings};

use crate::profile::{self, Profile};
use crate::releases::RELEASES;
use theme::{ACCENT, BG, BORDER, ERROR, MUTED, OK, PANEL, RAIL, RAISED, SUBTLE, TEXT, WARNING};

/// Hyper30X's Discord.
const DISCORD: &str = "https://discord.gg/h84PqsR6qZ";

/// Opens a page in the player's own browser.
fn open_link(url: &str) {
    let _ = Command::new("explorer").arg(url).spawn();
}

/// The sizes the title can draw at, as the launcher offers them.
const RESOLUTIONS: [&str; 6] = [
    "auto",
    "1280x720",
    "1664x936",
    "1920x1080",
    "2560x1440",
    "3840x2160",
];

/// Opens the launcher and returns when its window is closed: in Big Picture
/// if `big_picture` says so, else as the settings say (the desktop window
/// unless set).
pub fn run(big_picture: Option<bool>) -> anyhow::Result<()> {
    let big = big_picture.unwrap_or_else(|| {
        Config::load()
            .ok()
            .and_then(|c| c.big_picture)
            .unwrap_or(false)
    });
    let icon = egui::IconData {
        rgba: crate::logo::rgba(64),
        width: 64,
        height: 64,
    };
    // `HYPER30X_BIG_WINDOW=1600x900`: Big Picture in a window of that size
    // instead of over the whole screen (for checking it).
    let windowed = std::env::var("HYPER30X_BIG_WINDOW").ok().and_then(|v| {
        let (w, h) = v.trim().split_once('x')?;
        Some([w.parse::<f32>().ok()?, h.parse::<f32>().ok()?])
    });
    let viewport = egui::ViewportBuilder::default()
        .with_title("Hyper30X")
        .with_inner_size(windowed.unwrap_or([1100.0, 740.0]))
        .with_min_inner_size([900.0, 600.0])
        .with_fullscreen(big && windowed.is_none())
        // A window opened only to look at Big Picture leaves the keyboard
        // where it was.
        .with_active(!big_picture::look_only())
        .with_icon(icon);
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Hyper30X",
        options,
        Box::new(move |cc| Ok(Box::new(Launcher::new(&cc.egui_ctx, big)))),
    )
    .map_err(|e| anyhow::anyhow!("la ventana de Hyper30X no pudo abrirse: {e}"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Desktop,
    BigPicture,
}

/// The settings [`Launcher::recommended`] picks for this PC.
struct Recommended {
    profile: Profile,
    resolution: &'static str,
    series_s: bool,
    ray_tracing: bool,
    motion_blur: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Play,
    Engine,
    Mods,
    Progress,
    OurEngine,
    Keys,
    Releases,
    Settings,
}

/// A game started from here, for its play time: from when its window shows
/// until it ends (`consola::finish_game`).
struct PlaySession {
    title_id: u32,
    /// When it started, in seconds since 1970.
    started: u64,
    /// When its window showed.
    window_at: Option<Instant>,
    /// When the window was last looked for.
    looked: Option<Instant>,
}

impl PlaySession {
    fn new(title_id: u32) -> Self {
        PlaySession {
            title_id,
            started: crate::consola::now_secs(),
            window_at: None,
            looked: None,
        }
    }

    /// The seconds played up to `now`; none if its window never showed.
    fn seconds(&self, now: Instant) -> Option<u64> {
        self.window_at
            .map(|at| now.saturating_duration_since(at).as_secs())
    }
}

/// Waiting for the key of an action.
struct Listening {
    action: &'static str,
    /// Every key was up once since it started (the click that started it is
    /// not taken as the key).
    armed: bool,
    /// Where its button was last drawn: mouse buttons count only there.
    button: Option<Rect>,
}

struct Launcher {
    mode: Mode,
    /// Big Picture's own state.
    big: big_picture::State,
    /// Whether the launcher opens in Big Picture (`[lanzador].big_picture`).
    start_big: bool,
    page: Page,
    exe: Option<PathBuf>,
    /// What the exe is: an Xbox title, or why not (`crate::title`).
    title: Option<Result<crate::title::XboxTitle, String>>,
    profile: Profile,
    bindings: Bindings,
    sensitivity: f32,
    invert_y: bool,
    /// The title over the whole screen (F11 changes it in the game).
    fullscreen: bool,
    /// `auto` or one of the title's output sizes.
    resolution: String,
    /// More than 30 fps (`[rendimiento].mas_fps`).
    unlocked_fps: bool,
    /// The Series S profile (`--console series-s`).
    series_s: bool,
    /// The title's ray-traced indirect light.
    ray_tracing: bool,
    /// Hyper AMD takes threads for itself (`[rendimiento].hilos_extra`).
    extra_threads: bool,
    /// The title's motion blur, written into its own settings at the start.
    motion_blur: bool,
    /// The launcher's language (`[lanzador].idioma`).
    language: i18n::Lang,
    /// The engine the game runs on (`[lanzador].motor`).
    engine: &'static crate::engines::Engine,
    /// The engine of the game started last (its crash report and log).
    game_engine: &'static crate::engines::Engine,
    /// The FPS counter on the picture from the start (`[pantalla].contador_fps`).
    fps_counter: bool,
    /// A plugged-in Xbox controller plays (`[mando].usar`).
    controller: bool,
    gpu: Option<hyper30x_gpu::adapter::Gpu>,
    /// The PC's memory and the system drive's free space, looked at once.
    memory: Option<u64>,
    /// The memory's speed as the firmware set it, and its kind.
    memory_speed: Option<(u32, crate::system::MemoryKind)>,
    system_free: Option<u64>,
    /// Whether this build prepared the title (`prepare`).
    prepared: bool,
    listening: Option<Listening>,
    /// The action just given a key, and when: the click that gave a mouse
    /// button ends on its button and is not a new click there.
    assigned: Option<(&'static str, Instant)>,
    game: Option<Child>,
    /// `Hyper30X prepare`, while it runs.
    preparing: Option<Child>,
    /// A `prepare` running outside this window (another launcher's, or one a
    /// closed launcher left behind), and when that was last looked at.
    elsewhere: Option<u32>,
    elsewhere_checked: Option<Instant>,
    /// The last time the game ended with an error: its code and the report
    /// put on the clipboard.
    crash: Option<(u32, String)>,
    /// The last thing worth telling, and whether it went wrong.
    status: Option<(String, bool)>,
    settings_file: Option<PathBuf>,
    cache_dir: PathBuf,
    data_dir: PathBuf,
    /// What the settings file holds, to tell unsaved changes.
    saved: Settings,
    /// What could not be read from the settings.
    warnings: Vec<String>,
    /// The programs closed when the game starts (`[lanzador].cerrar_al_jugar`).
    close_list: Vec<String>,
    /// Closing them, while it lasts.
    closing: Option<std::thread::JoinHandle<crate::programs::Closed>>,
    /// The wallpapers stopped for the game, to play again after it.
    stopped: Vec<PathBuf>,
    /// AMD Fluid Motion Frames, read apart (an AMD GPU only).
    afmf: Option<crate::amd::Afmf>,
    afmf_reading: Option<std::sync::mpsc::Receiver<crate::amd::Afmf>>,
    /// The paging files the setup set and that count from the next start of
    /// Windows (their bytes), while that start has not come.
    paging_pending: Option<u64>,
    /// The control of the pad whose row the pointer was over (Teclas): lit
    /// on the pad drawn above them.
    keys_hover: Option<Pad>,
    /// Big Picture's data (`consola.toml`): the library, the profile, the
    /// time played.
    consola: crate::consola::Console,
    /// The notices waiting to be shown.
    notices: crate::consola::notices::Notices,
    /// The game started from here, while it runs.
    session: Option<PlaySession>,
    /// What the launcher tells the Hyper engine it started: the guide, the
    /// FPS counter.
    ipc: Option<hyper30x_core::console_ipc::Host>,
    /// The last save of `consola.toml` failed (told once).
    consola_unsaved: bool,
    /// `consola.toml` could not be read: it is not written over until the
    /// next start.
    consola_kept: bool,
    /// The game running was closed from here: its end is no crash.
    closed_by_us: bool,
    /// When the game running started (seconds since 1970): a crashes.log
    /// entry older than that is another game's.
    game_started: u64,
    /// What is heard while a game runs (its window in front): the guide,
    /// the capture, the controller.
    global: Option<global_input::GlobalInput>,
    /// The window's context, for the threads that ask it to repaint.
    ctx: egui::Context,
    /// Big Picture's sounds, on their own thread once it shows.
    sounds: sounds::Sounds,
    /// The mods and the components, and their downloads.
    extras: extras_page::Extras,
    /// How far the ports have come.
    watch: crate::portwatch::Watch,
    /// Who plays, where one is asked.
    gate: account_page::Gate,
}

/// What else `action`'s key works at the same time, by the control of the
/// pad (and when), if anything does.
fn clash_text(
    clashes: &[(&'static Action, &'static Action)],
    action: &'static Action,
) -> Option<String> {
    let others: Vec<String> = clashes
        .iter()
        .filter_map(|(a, b)| {
            if a.id == action.id {
                Some(*b)
            } else if b.id == action.id {
                Some(*a)
            } else {
                None
            }
        })
        .map(|other| {
            if other.pad == Pad::Own {
                other.label.to_owned()
            } else {
                format!(
                    "{} ({})",
                    other.pad.name(),
                    other.group.label().to_lowercase()
                )
            }
        })
        .collect();
    (!others.is_empty()).then(|| others.join(", "))
}

/// The RAM the title needs at least: it commits 25-30 GB in play.
const MINIMUM_RAM: u64 = 32 << 30;
/// The card's memory it uses: about 10.5 GB on a Series X profile.
const MINIMUM_VRAM_MB: u64 = 10 << 10;

/// What of the PC is below the title's minimum, in words (`memory` in bytes,
/// the card's in MB); nothing when it all reaches it. 32 GB of RAM read as a
/// little under (31.9 GB): what counts is the module size.
fn below_minimum(memory: Option<u64>, card_mb: Option<u64>) -> Vec<String> {
    let mut short = Vec::new();
    if let Some(bytes) = memory
        && bytes.div_ceil(1 << 30) << 30 < MINIMUM_RAM
    {
        short.push(format!("{} GB de RAM (mínimo 32)", bytes.div_ceil(1 << 30)));
    }
    if let Some(mb) = card_mb
        && mb.div_ceil(1 << 10) << 10 < MINIMUM_VRAM_MB
    {
        short.push(format!(
            "tarjeta de {} GB (el juego usa unos 10)",
            mb.div_ceil(1 << 10)
        ));
    }
    short
}

/// The paging files' bytes waiting for a restart of Windows, if any
/// ([`crate::pc::restart_pending`]).
fn paging_pending(memory: Option<u64>) -> Option<u64> {
    let entries = crate::pc::paging_files().ok()?;
    let (commit, memory) = (crate::pc::commit_limit()?, memory?);
    crate::pc::restart_pending(&entries, commit, memory)
        .then(|| crate::pc::planned_initial(&entries))
        .flatten()
}

impl Launcher {
    fn new(ctx: &egui::Context, big: bool) -> Self {
        theme::apply(ctx);
        let (config, mut warnings) = match Config::load() {
            Ok(config) => (config, Vec::new()),
            Err(e) => (
                Config::default(),
                vec![format!("no pude leer la configuración: {e:#}")],
            ),
        };
        let (bindings, key_warnings) = Bindings::from_table(&config.keys);
        warnings.extend(key_warnings);
        // The language first, so that the first frame is in it.
        let language = i18n::Lang::or_system(config.language.as_deref());
        i18n::set(language);
        let gpu = hyper30x_gpu::adapter::preferred_gpu();
        let engine =
            crate::engines::chosen(config.engine.as_deref(), gpu.as_ref().map(|g| g.vendor));
        // `HYPER30X_LAUNCHER_PAGE=motor|mods|progreso|nuestro|teclas|versiones|config`: opens on
        // that page (for checking the window).
        let (consola, loaded) = crate::consola::load(&config.data_dir);
        let page = match std::env::var("HYPER30X_LAUNCHER_PAGE").as_deref() {
            Ok("motor") => Page::Engine,
            Ok("mods") => Page::Mods,
            Ok("progreso") => Page::Progress,
            Ok("nuestro") => Page::OurEngine,
            Ok("teclas") => Page::Keys,
            Ok("versiones") => Page::Releases,
            Ok("config" | "ajustes") => Page::Settings,
            _ => Page::Play,
        };
        let mut launcher = Launcher {
            mode: if big { Mode::BigPicture } else { Mode::Desktop },
            big: big_picture::State::new(ctx),
            start_big: config.big_picture.unwrap_or(false),
            page,
            exe: crate::last_exe(),
            title: None,
            profile: profile::choose(config.profile.as_deref()).0,
            bindings,
            sensitivity: config
                .mouse_sensitivity
                .filter(|s| s.is_finite() && *s > 0.0)
                .unwrap_or(1.0),
            invert_y: config.invert_y.unwrap_or(false),
            fullscreen: config.fullscreen.unwrap_or(true),
            resolution: config
                .resolution
                .clone()
                .unwrap_or_else(|| "auto".to_owned()),
            unlocked_fps: config.unlocked_fps.unwrap_or(false),
            series_s: config.series_s.unwrap_or(false),
            ray_tracing: config.ray_tracing.unwrap_or(false),
            extra_threads: config.extra_threads.unwrap_or(false),
            motion_blur: config.motion_blur.unwrap_or(false),
            language,
            engine,
            game_engine: engine,
            fps_counter: config.fps_counter.unwrap_or(true),
            controller: config.controller.unwrap_or(true),
            gpu,
            memory: crate::system::memory(),
            memory_speed: crate::system::memory_speed(),
            system_free: crate::system::free_space(&crate::system::system_drive()),
            prepared: crate::system::prepared(&config.cache_dir),
            listening: None,
            assigned: None,
            game: None,
            preparing: None,
            elsewhere: None,
            elsewhere_checked: None,
            crash: None,
            status: None,
            settings_file: config.settings_file().ok(),
            cache_dir: config.cache_dir.clone(),
            data_dir: config.data_dir.clone(),
            extras: extras_page::Extras::new(&config.data_dir),
            watch: crate::portwatch::Watch::new(&config.data_dir),
            gate: account_page::Gate::new(&config.data_dir),
            saved: Settings {
                profile: None,
                keys: Default::default(),
                mouse_sensitivity: 1.0,
                invert_y: false,
                fullscreen: true,
                resolution: String::new(),
                unlocked_fps: false,
                series_s: false,
                ray_tracing: false,
                extra_threads: false,
                big_picture: false,
                motion_blur: false,
                language: String::new(),
                engine: String::new(),
                fps_counter: true,
                controller: true,
            },
            warnings,
            close_list: config.close_while_playing.clone(),
            closing: None,
            stopped: Vec::new(),
            afmf: None,
            afmf_reading: None,
            paging_pending: None,
            keys_hover: None,
            consola,
            notices: Default::default(),
            session: None,
            ipc: None,
            consola_unsaved: false,
            consola_kept: false,
            closed_by_us: false,
            game_started: 0,
            global: None,
            ctx: ctx.clone(),
            // A window opened only to look at Big Picture is silent.
            sounds: if big_picture::look_only() {
                sounds::Sounds::silent()
            } else {
                sounds::Sounds::new(sounds::folder())
            },
        };
        launcher.paging_pending = paging_pending(launcher.memory);
        launcher.saved = launcher.current();
        launcher.title = launcher.exe.as_deref().map(crate::title::check);
        launcher.adopt_console(loaded);
        launcher.apply_sound_prefs();
        if launcher.gpu.as_ref().is_some_and(|g| g.vendor == 0x1002) {
            let (send, receive) = std::sync::mpsc::channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = send.send(crate::amd::afmf());
                ctx.request_repaint();
            });
            launcher.afmf_reading = Some(receive);
        }
        // `HYPER30X_LAUNCHER_PLAY=1`: the game starts at once, as Jugar
        // starts it, on the engine the settings name (for checking a start).
        if std::env::var_os("HYPER30X_LAUNCHER_PLAY").is_some_and(|v| v == "1") {
            launcher.start_game(false);
        }
        launcher
    }

    /// Takes AMD Fluid Motion Frames once read.
    fn poll_afmf(&mut self) {
        if let Some(receive) = &self.afmf_reading
            && let Ok(afmf) = receive.try_recv()
        {
            self.afmf = Some(afmf);
            self.afmf_reading = None;
        }
    }

    /// Closes the programs chosen in the setup, apart, as the game starts.
    fn close_programs(&mut self) {
        if self.close_list.is_empty() || self.closing.is_some() {
            return;
        }
        let list = self.close_list.clone();
        self.closing = Some(std::thread::spawn(move || crate::programs::close(&list)));
    }

    /// Once they are closed: what was, and what stays.
    fn poll_closing(&mut self) {
        if !self.closing.as_ref().is_some_and(|c| c.is_finished()) {
            return;
        }
        let Some(Ok(closed)) = self.closing.take().map(|c| c.join()) else {
            return;
        };
        self.stopped.extend(closed.stopped);
        let mut parts = Vec::new();
        if !closed.closed.is_empty() {
            parts.push(i18n::trf(
                "Cerrado para jugar: {list}.",
                &[("list", &closed.closed.join(", "))],
            ));
        }
        if !closed.left.is_empty() {
            parts.push(i18n::trf(
                "Siguen abiertos: {list}.",
                &[("list", &closed.left.join(", "))],
            ));
        }
        if !parts.is_empty() && !self.status.as_ref().is_some_and(|(_, failed)| *failed) {
            self.tell(parts.join(" "), false);
        }
    }

    /// The sounds as Ajustes > Sonido has them.
    fn apply_sound_prefs(&mut self) {
        let prefs = self.consola.sound;
        self.sounds.set(prefs.activados, prefs.volume());
    }

    /// What `consola.toml` was found as. A broken one is said. The game
    /// chosen goes into the library if it is not there (the first start
    /// with a library), and counts as prepared if this build prepared it.
    fn adopt_console(&mut self, loaded: crate::consola::Loaded) {
        match loaded {
            crate::consola::Loaded::Broken => self.tell(
                "consola.toml estaba dañado: lo guardé como consola.toml.roto y empecé uno nuevo.",
                true,
            ),
            crate::consola::Loaded::Unreadable => {
                self.consola_kept = true;
                self.tell(
                    "No pude leer consola.toml (¿lo tiene abierto otro programa?): no lo cambio hasta que abras Hyper30X otra vez.",
                    true,
                );
            }
            // F. A new profile's name, in the language chosen.
            crate::consola::Loaded::New => {
                self.consola.player.nombre = i18n::tr("Jugador").to_owned();
            }
            crate::consola::Loaded::Read => {}
        }
        let (Some(exe), Some(Ok(title))) = (self.exe.clone(), self.title.clone()) else {
            return;
        };
        let build = crate::system::build_id();
        let mut changed = false;
        if self.consola.game(title.title_id).is_none() {
            let now = crate::consola::now_secs();
            self.consola
                .add_game(&exe, title.title_id, &title.name, now);
            changed = true;
        }
        if self.prepared && !self.consola.is_prepared(title.title_id, &build) {
            self.consola.set_prepared(title.title_id, &build);
            changed = true;
        }
        if changed {
            self.save_console();
        }
    }

    /// Writes `consola.toml`; a failure is told once, until a save works
    /// again (what it holds stays in memory).
    fn save_console(&mut self) {
        if self.consola_kept {
            return;
        }
        match self.consola.save(&self.data_dir) {
            Ok(()) => self.consola_unsaved = false,
            Err(e) => {
                if !self.consola_unsaved {
                    self.tell(
                        i18n::trf(
                            "No pude guardar consola.toml: {e}",
                            &[("e", &format!("{e:#}"))],
                        ),
                        true,
                    );
                }
                self.consola_unsaved = true;
            }
        }
    }

    /// The title of the game chosen, if it is one.
    fn current_title_id(&self) -> Option<u32> {
        match &self.title {
            Some(Ok(title)) => Some(title.title_id),
            _ => None,
        }
    }

    /// What was heard while the game runs.
    fn poll_global(&mut self) {
        use crate::consola::notices::{Notice, NoticeKind};
        use global_input::Global;
        let heard = self.global.as_ref().map(|g| g.take()).unwrap_or_default();
        for item in heard {
            let notice = |kind, title: &str| Notice {
                kind,
                title: i18n::tr(title).to_owned(),
                detail: String::new(),
            };
            match item {
                Global::PadOn => self
                    .notices
                    .push(notice(NoticeKind::PadOn, "Mando conectado")),
                Global::PadOff => self
                    .notices
                    .push(notice(NoticeKind::PadOff, "Mando desconectado")),
                Global::BatteryLow => self
                    .notices
                    .push(notice(NoticeKind::BatteryLow, "Batería baja")),
                Global::KeyTaken(vk) => self.tell(
                    i18n::trf(
                        "{key} ya la usa otro programa: la guía sigue con el mando.",
                        &[("key", &keys::key_label(vk))],
                    ),
                    true,
                ),
                Global::Guide | Global::Capture | Global::Press(_) => {
                    self.heard_while_playing(item)
                }
            }
        }
    }

    /// Looks once a second for the game's window, from which its time
    /// counts.
    fn poll_session(&mut self) {
        let (Some(session), Some(child)) = (&mut self.session, &self.game) else {
            return;
        };
        if session.window_at.is_some()
            || session
                .looked
                .is_some_and(|at| at.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        session.looked = Some(Instant::now());
        if game_window(child.id()).is_some() {
            session.window_at = Some(Instant::now());
        }
    }

    /// The game ended: its time goes into the library, and what it earned
    /// is told.
    fn end_session(&mut self) {
        self.ipc = None;
        self.global = None;
        let Some(session) = self.session.take() else {
            return;
        };
        let Some(seconds) = session.seconds(Instant::now()) else {
            return;
        };
        let prepared = self
            .consola
            .is_prepared(session.title_id, &crate::system::build_id());
        let told = crate::consola::finish_game(
            &mut self.consola,
            session.title_id,
            session.started,
            seconds,
            prepared,
            crate::consola::now_secs(),
        );
        for notice in told {
            self.notices.push(notice);
        }
        self.save_console();
    }

    /// This build prepared the game chosen: so in the library, with its
    /// milestone and a notice.
    fn prepared_now(&mut self) {
        if !self.prepared {
            return;
        }
        let Some(title_id) = self.current_title_id() else {
            return;
        };
        use crate::consola::{milestones, notices};
        self.consola
            .set_prepared(title_id, &crate::system::build_id());
        let name = self.game_name();
        self.notices.push(notices::Notice {
            kind: notices::NoticeKind::Prepared,
            title: i18n::tr("Juego preparado").to_owned(),
            detail: i18n::trf(
                "{game}: la próxima partida cargará más rápido.",
                &[("game", &name)],
            ),
        });
        let now = crate::consola::now_secs();
        for milestone in milestones::grant(&mut self.consola, title_id, true, now) {
            self.notices.push(milestones::notice(milestone, &name));
        }
        self.save_console();
    }

    /// The game is over: the wallpapers stopped for it play again.
    fn after_game(&mut self) {
        self.end_session();
        if let Some(closing) = self.closing.take() {
            // Still closing: they play again once that is done.
            std::thread::spawn(move || {
                if let Ok(closed) = closing.join() {
                    crate::programs::resume(&closed.stopped);
                }
            });
        }
        crate::programs::resume(&std::mem::take(&mut self.stopped));
    }

    /// Opens the setup (a copy named `Hyper30X Setup.exe` beside this one,
    /// else this exe with `--setup`).
    fn open_setup(&mut self) {
        let started = std::env::current_exe().and_then(|exe| {
            let copy = exe.with_file_name("Hyper30X Setup.exe");
            if copy.is_file() {
                Command::new(copy).spawn()
            } else {
                Command::new(exe).arg("--setup").spawn()
            }
        });
        match started {
            Ok(_) => self.tell("Abriendo el setup.", false),
            Err(e) => self.tell(i18n::trf("No pude abrir el setup: {e}", &[("e", &e)]), true),
        }
    }

    fn profile_name(&self) -> &'static str {
        match self.profile {
            Profile::Fast => "rapido",
            Profile::Safe => "seguro",
            Profile::Ultra => "ultra",
        }
    }

    fn current(&self) -> Settings {
        Settings {
            profile: Some(self.profile_name().to_owned()),
            keys: self.bindings.to_table(),
            mouse_sensitivity: self.sensitivity,
            invert_y: self.invert_y,
            fullscreen: self.fullscreen,
            resolution: self.resolution.clone(),
            unlocked_fps: self.unlocked_fps,
            series_s: self.series_s,
            ray_tracing: self.ray_tracing,
            big_picture: self.start_big,
            motion_blur: self.motion_blur,
            extra_threads: self.extra_threads,
            language: self.language.code().to_owned(),
            engine: self.engine.id.to_owned(),
            fps_counter: self.fps_counter,
            controller: self.controller,
        }
    }

    fn unsaved(&self) -> bool {
        self.current() != self.saved
    }

    /// Shows `text` in the bar below, in the language chosen (a text made
    /// with places is translated where it is made: [`i18n::trf`]).
    fn tell(&mut self, text: impl Into<String>, failed: bool) {
        let text = i18n::tr(&text.into()).to_owned();
        if self.mode == Mode::BigPicture {
            // Big Picture has no bar for it: a notice.
            use crate::consola::notices::{Notice, NoticeKind};
            self.notices.push(Notice {
                kind: if failed {
                    NoticeKind::Error
                } else {
                    NoticeKind::Info
                },
                title: i18n::tr(if failed { "Algo falló" } else { "Hyper30X" }).to_owned(),
                detail: text.clone(),
            });
        }
        self.status = Some((text, failed));
    }

    /// Closes the game started from here (what it did not save is lost):
    /// its end is not taken for a crash.
    fn close_game(&mut self) {
        if let Some(child) = &mut self.game {
            self.closed_by_us = true;
            let _ = child.kill();
        }
    }

    fn save(&mut self) -> bool {
        let Some(path) = self.settings_file.clone() else {
            self.tell(
                "No sé dónde guardar los ajustes (no hay carpeta de usuario).",
                true,
            );
            return false;
        };
        let settings = self.current();
        match hyper30x_core::save_settings(&path, &settings) {
            Ok(()) => {
                self.saved = settings;
                self.tell(
                    i18n::trf("Ajustes guardados en {path}", &[("path", &path.display())]),
                    false,
                );
                true
            }
            Err(e) => {
                self.tell(
                    i18n::trf(
                        "No pude guardar los ajustes: {e}",
                        &[("e", &format!("{e:#}"))],
                    ),
                    true,
                );
                false
            }
        }
    }

    fn pick(&mut self) {
        match crate::pick_exe() {
            Ok(Some(exe)) => {
                self.tell(
                    i18n::trf("Elegido: {exe}", &[("exe", &exe.display())]),
                    false,
                );
                self.title = Some(crate::title::check(&exe));
                if let Some(Ok(title)) = self.title.clone() {
                    let now = crate::consola::now_secs();
                    self.consola
                        .add_game(&exe, title.title_id, &title.name, now);
                    self.save_console();
                }
                self.exe = Some(exe);
            }
            Ok(None) => {}
            Err(e) => self.tell(
                i18n::trf(
                    "No pude abrir el selector: {e}",
                    &[("e", &format!("{e:#}"))],
                ),
                true,
            ),
        }
    }

    /// Switches the face, the window over the whole screen in Big Picture.
    fn set_mode(&mut self, mode: Mode, ctx: &egui::Context) {
        self.mode = mode;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(mode == Mode::BigPicture));
        if mode == Mode::BigPicture {
            self.big.restart();
        }
    }

    /// What runs best on this PC: the ultra profile (measured the fastest and
    /// smoothest on a Ryzen 9 5950X with an RX 6950 XT), the size for its
    /// screen, the Series X console (with the low-memory mode it gets through the
    /// start of play on 32 GB too; it keeps the title's own upscaler, not
    /// FidelityFX, which runs on a fallback here and smears), no ray tracing
    /// (a third slower) and no motion blur (it smears at these frame rates).
    /// The frame rate stays as chosen.
    fn recommended(&self) -> Recommended {
        Recommended {
            profile: Profile::Ultra,
            resolution: "auto",
            series_s: false,
            ray_tracing: false,
            motion_blur: false,
        }
    }

    /// The profile and the motion blur only count for the engine inside
    /// this program, the one that reads them.
    fn is_recommended(&self) -> bool {
        let r = self.recommended();
        self.resolution == r.resolution
            && self.series_s == r.series_s
            && self.ray_tracing == r.ray_tracing
            && (!self.engine.builtin
                || self.profile == r.profile && self.motion_blur == r.motion_blur)
    }

    /// Whether `title_id` needs no Preparar: this build did it, or its
    /// engine does it by itself.
    fn ready_to_play(&self, title_id: u32) -> bool {
        !crate::engines::prepares(self.engine)
            || self
                .consola
                .is_prepared(title_id, &crate::system::build_id())
    }

    /// `value`, of a setting only the engine inside this program reads.
    fn of_classic(&self, value: String) -> String {
        if self.engine.builtin {
            value
        } else {
            i18n::tr("Solo en Hyper clásico").to_owned()
        }
    }

    /// Takes the recommended settings and saves them.
    fn apply_recommended(&mut self) {
        let r = self.recommended();
        self.profile = r.profile;
        self.resolution = r.resolution.to_owned();
        self.series_s = r.series_s;
        self.ray_tracing = r.ray_tracing;
        self.motion_blur = r.motion_blur;
        if self.save() {
            self.tell("Ajustes recomendados para este PC guardados.", false);
        }
    }

    /// The size the game will draw at, as its process will choose it: `auto`
    /// on this screen, the Series S profile held to 1920x1080; and whether
    /// it was held.
    fn effective_output(&self) -> (Option<(u32, u32)>, bool) {
        let asked = crate::display::output_for(Some(&self.resolution), crate::display::screen());
        crate::display::for_console(asked, self.series_s)
    }

    /// [`Self::effective_output`] in words.
    fn effective_resolution(&self) -> String {
        match self.effective_output() {
            (Some((w, h)), true) => format!("{w}x{h} (Series S)"),
            (Some((w, h)), false) => format!("{w}x{h}"),
            (None, _) => i18n::tr("la del juego").to_owned(),
        }
    }

    /// Whether the size the game will draw at is far larger than the
    /// screen: much more to draw and copy each frame, nothing more to see.
    fn oversized(&self) -> bool {
        let (output, _) = self.effective_output();
        output.is_some_and(|(w, h)| oversized(&format!("{w}x{h}"), crate::display::screen()))
    }

    /// The game's name, or that there is none yet.
    fn game_name(&self) -> String {
        match (&self.title, &self.exe) {
            (Some(Ok(title)), _) => title.name.clone(),
            (_, Some(exe)) => file_name(exe),
            (_, None) => "Ningún juego elegido".to_owned(),
        }
    }

    /// The settings the game will start with, in one line.
    fn summary(&self) -> String {
        // The engine first; the profile and the low-memory mode are Hyper's.
        let mut parts = vec![self.engine.name.to_owned()];
        if self.engine.builtin {
            let name = i18n::tr(profile_label(self.profile)).to_lowercase();
            parts.push(i18n::trf("Perfil {name}", &[("name", &name)]));
        }
        parts.push(self.effective_resolution());
        if self.series_s {
            parts.push("Series S".to_owned());
        }
        if self.unlocked_fps {
            parts.push(i18n::tr("más de 30 FPS").to_owned());
        }
        if self.ray_tracing || crate::engines::always_traces_rays(self.engine) {
            parts.push(i18n::tr("trazado de rayos").to_owned());
        }
        if self.engine.builtin && saves_memory(self.memory) {
            parts.push(i18n::tr("modo de poca memoria").to_owned());
        }
        parts.join(" · ")
    }

    /// The title's folder beside the saves (`crashes.log`, the last run's
    /// log), or the saves' folder without a title.
    fn title_dir(&self) -> PathBuf {
        match &self.title {
            Some(Ok(t)) => self.data_dir.join(format!("{:08X}", t.title_id)),
            _ => self.data_dir.clone(),
        }
    }

    /// The title's own settings in its storage (`settings.xml`), its motion
    /// blur among its video settings.
    fn title_settings(&self) -> PathBuf {
        self.title_dir()
            .join("storage")
            .join("settings")
            .join("settings.xml")
    }

    /// Writes the chosen motion blur into the title's own settings before it
    /// starts; the first time the original is kept beside them
    /// (`settings.xml.original`). Nothing without the file or the setting:
    /// the title writes it on its first run.
    fn write_motion_blur(&self) -> std::io::Result<()> {
        let path = self.title_settings();
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Ok(());
        };
        let Some(changed) = with_motion_blur(&text, self.motion_blur) else {
            return Ok(());
        };
        let original = path.with_extension("xml.original");
        if !original.exists() {
            std::fs::copy(&path, &original)?;
        }
        let partial = path.with_extension("xml.partial");
        std::fs::write(&partial, changed)?;
        std::fs::rename(&partial, &path)
    }

    /// Starts the game, after saving what it will read: in a console of its
    /// own with the whole log, or (`hidden`, from Big Picture) without one,
    /// its output in `ultima-partida.log` beside `crashes.log`.
    fn start_game(&mut self, hidden: bool) -> bool {
        self.start_game_on(self.engine, hidden)
    }

    /// Starts the game on `engine`, for this play: the one chosen stays.
    fn start_game_on(&mut self, engine: &'static crate::engines::Engine, hidden: bool) -> bool {
        if self.gate.closed() {
            return false;
        }
        let Some(exe) = self.exe.clone() else {
            return false;
        };
        if let Some(Err(why)) = &self.title {
            let why = why.clone();
            self.tell(why, true);
            return false;
        }
        if self.preparing_any() {
            self.tell("Espera a que termine la preparación del juego.", true);
            return false;
        }
        if self.game.is_some() || (self.unsaved() && !self.save()) {
            return false;
        }
        if !engine.builtin {
            return self.start_engine(engine, &exe, hidden);
        }
        self.game_engine = engine;
        if let Err(e) = self.write_motion_blur() {
            self.tell(
                i18n::trf(
                    "No pude poner el desenfoque de movimiento en los ajustes del juego: {e}",
                    &[("e", &e)],
                ),
                true,
            );
        }
        let series_s = self.series_s;
        let profile = self.profile_name();
        let gamertag = self.consola.player.nombre.clone();
        let args = |c: &mut Command| {
            c.arg("run")
                .arg(&exe)
                .arg("--execute")
                .env("HYPER30X_PERFIL", profile)
                .env("HYPER30X_GAMERTAG", &gamertag);
            if series_s {
                c.args(["--console", "series-s"]);
            }
        };
        let started = if hidden {
            hidden_run(args, &self.title_dir().join("ultima-partida.log"))
        } else {
            in_console(args)
        };
        match started {
            Ok(child) => {
                self.ipc = hyper30x_core::console_ipc::Host::create(child.id()).ok();
                self.global = Some(global_input::GlobalInput::start(
                    &self.ctx,
                    &self.consola.pad,
                    engine.own_keys,
                ));
                self.session = self.current_title_id().map(PlaySession::new);
                self.game = Some(child);
                self.game_started = crate::consola::now_secs();
                self.crash = None;
                self.tell(
                    if hidden {
                        "Iniciando el juego."
                    } else {
                        "El juego arranca en la consola Hyper30X, con todo el registro."
                    },
                    false,
                );
                self.close_programs();
                true
            }
            Err(e) => {
                self.tell(
                    i18n::trf("No pude arrancar el juego: {e}", &[("e", &e)]),
                    true,
                );
                false
            }
        }
    }

    /// Starts the game on an engine of another author (`crate::engines`):
    /// its own program with its own settings, none of Hyper30X's; in a
    /// console of its own, or (`hidden`) without one, its output in
    /// `ultima-partida.log` in its folder of saves.
    fn start_engine(
        &mut self,
        engine: &'static crate::engines::Engine,
        exe: &Path,
        hidden: bool,
    ) -> bool {
        if let Some(kit) = crate::engines::lacks(engine, &self.data_dir) {
            self.tell(
                i18n::trf(
                    "{name} necesita {kit}: descárgalo en Motor, en Componentes.",
                    &[("name", &engine.name), ("kit", &kit.name)],
                ),
                true,
            );
            return false;
        }
        if self.extras.putting() {
            self.tell("Se está instalando un mod: prueba en unos segundos.", true);
            return false;
        }
        let (output, _) = self.effective_output();
        let wanted = crate::engines::Wanted {
            exe,
            series_s: self.series_s,
            output,
            unlocked_fps: self.unlocked_fps,
            ray_tracing: self.ray_tracing,
            fullscreen: self.fullscreen,
            fps_counter: self.fps_counter,
            low_memory: saves_memory(self.memory),
            extra_threads: self.extra_threads,
            vram_gb: self.gpu.as_ref().map_or(0, |g| (g.memory_mb + 512) / 1024),
            ram_gb: self
                .memory
                .map_or(0, |bytes| crate::system::gb(bytes).round() as u64),
            threads: std::thread::available_parallelism().map_or(4, |n| n.get()),
            gpu_name: self.gpu.as_ref().map_or("", |g| g.name.as_str()),
            vendor: self.gpu.as_ref().map(|g| g.vendor),
            language: i18n::current().code(),
            cache_dir: &self.cache_dir,
            data_dir: &self.data_dir,
        };
        let Some(start) = crate::engines::start(engine, &wanted) else {
            let there = crate::engines::program(engine).is_some_and(|p| p.is_file());
            let why = i18n::tr(if there {
                "su archivo está vacío o dañado; vuelve a instalarlo"
            } else {
                "No incluido en esta copia"
            });
            self.tell(
                i18n::trf(
                    "No pude arrancar el motor {name}: {e}",
                    &[("name", &engine.name), ("e", &why)],
                ),
                true,
            );
            return false;
        };
        if let Err(e) = crate::engines::ready(engine, &start, &wanted) {
            self.tell(
                i18n::trf(
                    "No pude arrancar el motor {name}: {e}",
                    &[("name", &engine.name), ("e", &e)],
                ),
                true,
            );
            return false;
        }
        let mut command = Command::new(&start.program);
        command.args(&start.args).current_dir(&start.dir);
        // Only the engine's own switches: none of Hyper30X's, none left over.
        for (name, _) in std::env::vars_os() {
            if crate::engines::leftover(&name.to_string_lossy()) {
                command.env_remove(&name);
            }
        }
        command.envs(start.env.iter().map(|(name, value)| (name, value)));
        let keys = crate::engine_keys::save(engine.id, &start.data, &self.bindings);
        let log = start.data.join("ultima-partida.log");
        match spawn_apart(command, hidden.then_some(log.as_path())) {
            Ok(child) => {
                self.session = self.current_title_id().map(PlaySession::new);
                self.global = Some(global_input::GlobalInput::start(
                    &self.ctx,
                    &self.consola.pad,
                    engine.own_keys,
                ));
                self.game = Some(child);
                self.game_started = crate::consola::now_secs();
                self.game_engine = engine;
                self.crash = None;
                match keys {
                    Ok(()) => self.tell(
                        i18n::trf("Iniciando el juego con {name}.", &[("name", &engine.name)]),
                        false,
                    ),
                    Err(e) => self.tell(
                        i18n::trf(
                            "Iniciando el juego con {name}, con sus teclas: no pude pasarle las tuyas ({e}).",
                            &[("name", &engine.name), ("e", &e)],
                        ),
                        true,
                    ),
                }
                self.close_programs();
                true
            }
            Err(e) => {
                self.tell(
                    i18n::trf(
                        "No pude arrancar el motor {name}: {e}",
                        &[("name", &engine.name), ("e", &e)],
                    ),
                    true,
                );
                false
            }
        }
    }

    /// What the clipboard gets when the game ends with `code`.
    fn crash_report(&mut self, code: u32) -> String {
        let mods = if self.game_engine.mods {
            self.extras.mods_on(&self.data_dir)
        } else {
            String::new()
        };
        let title = match &self.title {
            Some(Ok(t)) => format!("{} (título {:08X})", t.name, t.title_id),
            _ => "?".to_owned(),
        };
        let gpu = self.gpu.as_ref().map_or("?".to_owned(), |g| {
            format!(
                "{} ({}, {} MB)",
                g.name,
                hyper30x_gpu::adapter::vendor_name(g.vendor),
                g.memory_mb
            )
        });
        let yes = |on: bool| if on { "sí" } else { "no" }.to_owned();
        let gb = |bytes: Option<u64>| {
            bytes.map_or("?".to_owned(), |b| format!("{} GB", crate::system::gb(b)))
        };
        let short = below_minimum(self.memory, self.gpu.as_ref().map(|g| g.memory_mb));
        let engine = self.game_engine;
        let context = [
            ("Juego", title),
            (
                "Motor",
                format!("{} {} ({})", engine.name, engine.version, engine.author),
            ),
            (
                "Mods",
                if mods.is_empty() {
                    "no".to_owned()
                } else {
                    mods
                },
            ),
            ("GPU", gpu),
            ("RAM", gb(self.memory)),
            (
                "Requisitos",
                if short.is_empty() {
                    "los cumple".to_owned()
                } else {
                    format!("por debajo del mínimo: {}", short.join("; "))
                },
            ),
            ("Modo de poca memoria", yes(saves_memory(self.memory))),
            ("Libre en el disco del sistema", gb(self.system_free)),
            ("Perfil", self.profile_name().to_owned()),
            ("Resolución", self.resolution.clone()),
            ("Pantalla completa", yes(self.fullscreen)),
            ("Más de 30 FPS", yes(self.unlocked_fps)),
            ("Series S", yes(self.series_s)),
            ("Trazado de rayos", yes(self.ray_tracing)),
            ("Hilos extra", yes(self.extra_threads)),
            ("Desenfoque de movimiento", yes(self.motion_blur)),
            ("Preparado", yes(self.prepared)),
            ("Big Picture", yes(self.mode == Mode::BigPicture)),
        ];
        // A second of margin: the game may have started in the second before.
        let since = self.game_started.saturating_sub(1);
        let last = crate::crash::last_entry(&self.crashes_log(), 4000, since);
        crate::crash::report(code, &context, last.as_deref())
    }

    /// The `crashes.log` of the engine the game ran on last: Hyper's beside
    /// the saves, another's in its own folder of saves.
    fn crashes_log(&self) -> PathBuf {
        let engine = self.game_engine;
        if engine.builtin {
            return self.title_dir().join("crashes.log");
        }
        let title = match &self.title {
            Some(Ok(t)) => format!("{:08X}", t.title_id),
            _ => String::new(),
        };
        let own = self.data_dir.join("motores").join(engine.id);
        // Darner keeps its saves in `data` under its folder.
        [own.join(&title), own.join("data").join(&title)]
            .into_iter()
            .map(|dir| dir.join("crashes.log"))
            .find(|log| log.is_file())
            .unwrap_or_else(|| own.join(&title).join("crashes.log"))
    }

    /// Translates every shader and makes the pipelines runs used: in a
    /// console of its own (`Hyper30X prepare`), or (`hidden`) without one,
    /// its output in `preparacion.log` beside the saves.
    fn prepare(&mut self, hidden: bool) {
        let Some(exe) = self.exe.clone() else { return };
        let args = |c: &mut Command| {
            c.arg("prepare").arg(&exe);
        };
        let started = if hidden {
            hidden_run(args, &self.preparation_log())
        } else {
            in_console(args)
        };
        match started {
            Ok(child) => {
                self.preparing = Some(child);
                self.tell(
                    if hidden {
                        "Preparando el juego: unos minutos."
                    } else {
                        "Preparando el juego en la consola Hyper30X: unos minutos."
                    },
                    false,
                );
            }
            Err(e) => self.tell(
                i18n::trf("No pude preparar el juego: {e}", &[("e", &e)]),
                true,
            ),
        }
    }

    /// Where a preparation without a console of its own writes what it says.
    fn preparation_log(&self) -> PathBuf {
        self.data_dir.join("preparacion.log")
    }

    /// Whether the title is being prepared, here or elsewhere: the game does
    /// not start on a cache being written.
    fn preparing_any(&self) -> bool {
        self.preparing.is_some() || self.elsewhere.is_some()
    }

    /// Looks, once a second, for a preparation running outside this window;
    /// when one ends, the title may be prepared.
    fn poll_elsewhere(&mut self) {
        if self
            .elsewhere_checked
            .is_some_and(|at| at.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        self.elsewhere_checked = Some(Instant::now());
        let ours = self.preparing.as_ref().map(Child::id);
        let now =
            crate::system::preparing_elsewhere(&self.cache_dir).filter(|pid| Some(*pid) != ours);
        if self.elsewhere.is_some() && now.is_none() {
            self.prepared = crate::system::prepared(&self.cache_dir);
            self.prepared_now();
            self.big.elsewhere_ended(self.prepared);
        }
        self.elsewhere = now;
    }

    fn poll_preparing(&mut self) {
        let Some(child) = &mut self.preparing else {
            return;
        };
        if let Ok(Some(status)) = child.try_wait() {
            self.preparing = None;
            self.prepared = crate::system::prepared(&self.cache_dir);
            self.big.preparation_ended(if status.success() {
                Ok(())
            } else {
                Err(status.to_string())
            });
            if status.success() {
                self.tell(
                    "Juego preparado: la próxima partida cargará más rápido.",
                    false,
                );
                self.prepared_now();
            } else {
                self.tell(
                    i18n::trf(
                        "La preparación terminó con un error ({status}).",
                        &[("status", &status)],
                    ),
                    true,
                );
            }
        }
    }

    fn poll_game(&mut self) {
        let Some(child) = &mut self.game else { return };
        let outcome = child.try_wait();
        if !matches!(outcome, Ok(None)) {
            self.after_game();
        }
        match outcome {
            Ok(None) => {}
            Ok(Some(_)) if std::mem::take(&mut self.closed_by_us) => {
                self.game = None;
                self.crash = None;
                self.tell("Juego cerrado.", false);
            }
            Ok(Some(status)) if status.success() => {
                self.game = None;
                self.crash = None;
                self.tell("El juego terminó.", false);
            }
            Ok(Some(status)) => {
                self.game = None;
                let code = status.code().unwrap_or(-1) as u32;
                let report = self.crash_report(code);
                let copied = crate::crash::copy_to_clipboard(&report);
                self.tell(
                    format!(
                        "El juego se cerró: {code:#010X}, {}.{}",
                        crate::crash::meaning(code),
                        if copied {
                            " Informe copiado al portapapeles."
                        } else {
                            ""
                        }
                    ),
                    true,
                );
                self.crash = Some((code, report));
            }
            Err(e) => {
                self.game = None;
                self.tell(
                    i18n::trf("Perdí la pista del juego: {e}", &[("e", &e)]),
                    true,
                );
            }
        }
    }

    /// Takes the first key that goes down for the action being set.
    fn poll_listening(&mut self, ctx: &egui::Context) {
        let Some(listening) = &mut self.listening else {
            return;
        };
        ctx.request_repaint();
        // Keys pressed in another window are not for us.
        if !ctx.input(|i| i.focused) {
            return;
        }
        let down = keys_down();
        if !listening.armed {
            listening.armed = down.is_empty();
            return;
        }
        let over_button = listening
            .button
            .zip(ctx.pointer_hover_pos())
            .is_some_and(|(rect, at)| rect.contains(at));
        // The mouse cannot let itself go: no mouse button for that action.
        let mouse_ok = over_button && listening.action != "soltar_raton";
        let Some(&key) = down
            .iter()
            .find(|&&key| key > keys::vk::MOUSE_X2 || (mouse_ok && is_mouse(key)))
        else {
            return;
        };
        let action = listening.action;
        self.listening = None;
        self.assigned = Some((action, Instant::now()));
        self.bindings.set(action, key);
        let label = keys::find(action).map_or(action, |a| a.label);
        self.tell(format!("{label}: {}", key_label(key)), false);
    }
}

impl eframe::App for Launcher {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_game();
        self.poll_session();
        self.poll_global();
        self.start_pending();
        self.poll_preparing();
        self.poll_elsewhere();
        self.poll_afmf();
        self.poll_closing();
        self.poll_extras();
        self.watch.poll(std::time::SystemTime::now());
        self.poll_gate(ctx);
        match self.mode {
            Mode::BigPicture => self.big_picture(ctx),
            Mode::Desktop if self.gate.closed() => self.gate_desktop(ctx),
            Mode::Desktop => self.desktop(ctx),
        }
        self.over_game(ctx);
    }
}

/// The desktop window.
impl Launcher {
    fn desktop(&mut self, ctx: &egui::Context) {
        self.poll_listening(ctx);
        egui::SidePanel::left("nav")
            .exact_width(212.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(RAIL)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin {
                        left: 14,
                        right: 14,
                        top: 18,
                        bottom: 14,
                    }),
            )
            .show(ctx, |ui| self.rail(ui));
        if self.page == Page::Play {
            egui::TopBottomPanel::bottom("jugar")
                .exact_height(76.0)
                .frame(
                    egui::Frame::new()
                        .fill(RAIL)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .inner_margin(egui::Margin::symmetric(28, 0)),
                )
                .show(ctx, |ui| self.play_bar(ui));
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin {
                left: 36,
                right: 24,
                top: 26,
                bottom: 8,
            }))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // A column easy to read on a wide window; never past
                        // the edge of a narrow one (set_max_width can widen).
                        let width = ui.available_width().min(880.0);
                        ui.set_max_width(width);
                        match self.page {
                            Page::Play => self.play(ui),
                            Page::Engine => self.engines_page(ui),
                            Page::Mods => self.mods_page(ui),
                            Page::Progress => self.progress_page(ui),
                            Page::OurEngine => self.our_engine_page(ui),
                            Page::Keys => self.keys(ui),
                            Page::Releases => self.releases(ui),
                            Page::Settings => self.settings(ui),
                        }
                        if let Some((text, failed)) = &self.status
                            && self.page != Page::Play
                        {
                            ui.add_space(14.0);
                            ui.label(RichText::new(text).color(if *failed { ERROR } else { OK }));
                        }
                        ui.add_space(24.0);
                    });
            });
        // A second at the most between looks, for a preparation started or
        // ended outside this window.
        ctx.request_repaint_after(if self.extras.busy() {
            Duration::from_millis(100)
        } else if self.game.is_some() || self.preparing_any() {
            Duration::from_millis(250)
        } else {
            Duration::from_secs(1)
        });
    }

    fn rail(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            theme::logo(ui, 30.0);
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Hyper30X")
                        .font(theme::semibold(16.0))
                        .color(TEXT),
                );
                ui.label(
                    RichText::new(i18n::trf(
                        "Versión {v}",
                        &[("v", &env!("CARGO_PKG_VERSION"))],
                    ))
                    .font(theme::regular(12.0))
                    .color(SUBTLE),
                );
            });
        });
        ui.add_space(12.0);
        if theme::discord(ui).clicked() {
            open_link(DISCORD);
        }
        ui.add_space(14.0);
        for (page, name) in [
            (Page::Play, "Jugar"),
            (Page::Engine, "Motor"),
            (Page::Mods, "Mods"),
            (Page::Progress, "Progreso"),
            (Page::OurEngine, "Nuestro motor"),
            (Page::Keys, "Teclas"),
            (Page::Settings, "Config"),
            (Page::Releases, "Versiones"),
        ] {
            if theme::nav_item(ui, self.page == page, name).clicked() {
                self.page = page;
            }
            ui.add_space(2.0);
        }
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            let wide = vec2(ui.available_width(), 34.0);
            if ui
                .add(theme::secondary("Big Picture").min_size(wide))
                .on_hover_text(i18n::tr("Pantalla completa, para jugar con mando"))
                .clicked()
            {
                let ctx = ui.ctx().clone();
                self.set_mode(Mode::BigPicture, &ctx);
            }
            ui.add_space(10.0);
            if self.unsaved() {
                theme::status(ui, WARNING, "Cambios sin guardar");
            }
            if self.preparing_any() {
                theme::status(ui, ACCENT, "Preparando el juego");
            }
            if self.game.is_some() {
                theme::status(ui, OK, "Juego en marcha");
            }
        });
    }

    fn play(&mut self, ui: &mut egui::Ui) {
        self.game_card(ui);
        theme::section(ui, "Rendimiento", |ui| {
            let recommended = self.is_recommended();
            let classic = self.engine.builtin;
            let always_traced = crate::engines::always_traces_rays(self.engine);
            theme::row(
                ui,
                true,
                "Ajustes recomendados para este PC",
                Some(if always_traced {
                    "La resolución de tu pantalla y Series X."
                } else if !classic {
                    "La resolución de tu pantalla, Series X y sin trazado de rayos."
                } else if recommended {
                    "En uso: perfil ultra, la resolución de tu pantalla, Series X, sin trazado \
                     de rayos ni desenfoque de movimiento."
                } else {
                    "Perfil ultra, la resolución de tu pantalla, Series X, sin trazado de rayos \
                     ni desenfoque de movimiento: lo que mejor va aquí."
                }),
                |ui| {
                    if recommended {
                        ui.label(
                            RichText::new(i18n::tr("En uso"))
                                .font(theme::semibold(13.5))
                                .color(OK),
                        );
                    } else if ui
                        .add(theme::primary("Aplicar", vec2(96.0, 30.0)))
                        .clicked()
                    {
                        self.apply_recommended();
                    }
                },
            );
            if classic {
                theme::row(
                    ui,
                    false,
                    "Perfil",
                    Some(profile_detail(self.profile)),
                    |ui| {
                        theme::segmented(
                            ui,
                            &mut self.profile,
                            &[
                                (Profile::Fast, "Rápido"),
                                (Profile::Ultra, "Ultra"),
                                (Profile::Safe, "Seguro"),
                            ],
                        );
                    },
                );
            } else if crate::engines::has_extra_threads(self.engine) {
                theme::row(ui, false, "Hilos extra", Some(EXTRA_THREADS), |ui| {
                    theme::switch(ui, &mut self.extra_threads);
                });
            }
            theme::row(
                ui,
                false,
                "Más de 30 FPS",
                Some("Menús y vídeos a 60; en la calle depende de la GPU."),
                |ui| {
                    theme::switch(ui, &mut self.unlocked_fps);
                },
            );
            theme::row(
                ui,
                false,
                "Perfil Series S",
                Some("1080p y menos memoria: el más ligero con 32 GB de RAM."),
                |ui| {
                    theme::switch(ui, &mut self.series_s);
                },
            );
            theme::row(
                ui,
                false,
                "Trazado de rayos",
                Some(if always_traced {
                    "Este motor lo usa siempre."
                } else {
                    "Luz indirecta en interiores; un tercio más lento."
                }),
                |ui| {
                    if always_traced {
                        let always = RichText::new(i18n::tr("Siempre"));
                        ui.label(always.font(theme::regular(13.5)).color(MUTED));
                    } else {
                        theme::switch(ui, &mut self.ray_tracing);
                    }
                },
            );
            let gpu = match &self.gpu {
                Some(g) => format!("{}  ·  {:.0} GB", g.name, g.memory_mb as f32 / 1024.0),
                None => i18n::tr("Ninguna con Direct3D 12 nivel 12_0").to_owned(),
            };
            theme::row(ui, false, "Tarjeta gráfica", None, |ui| {
                ui.label(RichText::new(gpu).font(theme::regular(13.5)).color(MUTED));
            });
        });
        theme::section(ui, "Pantalla", |ui| self.display_rows(ui));
        if crate::engines::prepares(self.engine) {
            theme::section(ui, "Preparación", |ui| self.prepare_row(ui));
        }
        theme::section(ui, "Estado del PC", |ui| self.system_rows(ui));
    }

    /// The game: its name, what it is, and the button to choose another.
    fn game_card(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(6)
            .inner_margin(egui::Margin::symmetric(20, 16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width((ui.available_width() - 170.0).max(200.0));
                        ui.label(
                            RichText::new(i18n::tr("JUEGO"))
                                .font(theme::semibold(11.5))
                                .color(SUBTLE)
                                .extra_letter_spacing(0.8),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(self.game_name())
                                .font(theme::bold(24.0))
                                .color(TEXT),
                        );
                        match (&self.exe, &self.title) {
                            (Some(exe), Some(Ok(title))) => {
                                ui.label(
                                    RichText::new(format!(
                                        "Xbox Series  ·  {}  ·  {} {:08X}",
                                        file_name(exe),
                                        i18n::tr("título"),
                                        title.title_id
                                    ))
                                    .font(theme::regular(13.0))
                                    .color(MUTED),
                                );
                                ui.label(
                                    RichText::new(exe.display().to_string())
                                        .font(theme::regular(12.0))
                                        .color(SUBTLE),
                                );
                            }
                            (Some(_), Some(Err(why))) => {
                                ui.label(
                                    RichText::new(why).font(theme::regular(13.0)).color(WARNING),
                                );
                            }
                            (Some(exe), None) => {
                                ui.label(
                                    RichText::new(exe.display().to_string())
                                        .font(theme::regular(12.0))
                                        .color(SUBTLE),
                                );
                            }
                            (None, _) => {
                                ui.label(
                                    RichText::new(i18n::tr(
                                        "Elige el exe del juego de Xbox, el que está junto a \
                                         MicrosoftGame.config.",
                                    ))
                                    .font(theme::regular(13.0))
                                    .color(MUTED),
                                );
                            }
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let label = if self.exe.is_some() {
                            "Cambiar…"
                        } else {
                            "Elegir juego…"
                        };
                        if ui.add(theme::secondary(label)).clicked() {
                            self.pick();
                        }
                    });
                });
            });
    }

    fn display_rows(&mut self, ui: &mut egui::Ui) {
        theme::row(
            ui,
            true,
            "Pantalla completa",
            Some("En el juego, F11 o Alt+Enter la cambian."),
            |ui| {
                theme::switch(ui, &mut self.fullscreen);
            },
        );
        let screen = crate::display::screen();
        let auto = crate::display::output_for(Some("auto"), screen)
            .map_or(i18n::tr("la del juego").to_owned(), |(w, h)| {
                format!("{w}x{h}")
            });
        let screen_text = screen.map_or("?".to_owned(), |(w, h)| format!("{w}x{h}"));
        let detail = if self.effective_output().1 {
            "Con el perfil Series S el juego usa 1920x1080: con más no arranca.".to_owned()
        } else if self.oversized() {
            i18n::trf(
                "Mucho más grande que tu pantalla ({screen}): cuesta mucho más cada \
                 frame y no se ve mejor. La automática va más rápida.",
                &[("screen", &screen_text)],
            )
        } else {
            i18n::trf(
                "Tu pantalla: {screen}. El juego dibuja a 2/3 de la elegida: menos \
                 resolución, más FPS.",
                &[("screen", &screen_text)],
            )
        };
        theme::row(ui, false, "Resolución", Some(&detail), |ui| {
            egui::ComboBox::from_id_salt("resolucion")
                .selected_text(resolution_label(&self.resolution, &auto))
                .width(220.0)
                .show_ui(ui, |ui| {
                    for value in RESOLUTIONS {
                        ui.selectable_value(
                            &mut self.resolution,
                            value.to_owned(),
                            resolution_label(value, &auto),
                        );
                    }
                });
        });
        if !self.engine.builtin {
            return;
        }
        theme::row(
            ui,
            false,
            "Desenfoque de movimiento",
            Some(
                "El del juego. Con los FPS de un PC deja estelas detrás de lo que se mueve: \
                 mejor apagado.",
            ),
            |ui| {
                theme::switch(ui, &mut self.motion_blur);
            },
        );
    }

    fn prepare_row(&mut self, ui: &mut egui::Ui) {
        let detail = if self.elsewhere.is_some() && self.preparing.is_none() {
            "Otra ventana de Hyper30X lo está preparando: unos minutos."
        } else if self.preparing.is_some() {
            "Traduciendo los shaders y creando los pipelines: unos minutos."
        } else if self.prepared {
            "Listo para esta versión."
        } else {
            "Sin preparar: la primera partida dará tirones mientras se crean. Una vez al \
             instalar o actualizar Hyper30X o el driver de la GPU."
        };
        let can = matches!(self.title, Some(Ok(_))) && !self.preparing_any() && self.game.is_none();
        theme::row(ui, true, "Shaders y pipelines", Some(detail), |ui| {
            let text = if self.preparing_any() {
                "Preparando…"
            } else if self.prepared {
                "Volver a preparar"
            } else {
                "Preparar"
            };
            if ui.add_enabled(can, theme::secondary(text)).clicked() {
                self.prepare(false);
            }
        });
    }

    /// What the PC has that the title needs: memory, room on the system
    /// drive (the GPU driver's shader cache is there) and the preparation.
    fn system_rows(&mut self, ui: &mut egui::Ui) {
        match self.memory {
            Some(bytes) => {
                let gb = crate::system::gb(bytes);
                let enough = !profile::low_memory(Some(bytes));
                let below = !below_minimum(Some(bytes), None).is_empty();
                let detail = if enough {
                    ""
                } else if below {
                    "Menos del mínimo (32 GB): el juego llega a usar 25-30 GB y con esta memoria se \
                     cierra al cargar o al empezar. El setup puede ponerte memoria virtual (irá \
                     lento); lo que lo arregla es más RAM."
                } else if saves_memory(self.memory) {
                    "El modo de poca memoria va solo, pero el juego llega a usar más de 20 GB: \
                     cierra el navegador y los lanzadores de juegos antes de jugar."
                } else {
                    "El modo de poca memoria está apagado (HYPER30X_POCA_MEMORIA=0): al \
                     empezar la partida la GPU puede caerse."
                };
                theme::check(
                    ui,
                    true,
                    enough,
                    &i18n::trf("Memoria: {gb} GB", &[("gb", &gb)]),
                    detail,
                );
            }
            None => theme::check(ui, true, false, "Memoria: no pude leerla", ""),
        }
        if let Some(g) = &self.gpu
            && !below_minimum(None, Some(g.memory_mb)).is_empty()
        {
            theme::check(
                ui,
                false,
                false,
                &i18n::trf(
                    "Tarjeta de {gb} GB: menos de lo que usa el juego",
                    &[("gb", &format!("{:.0}", g.memory_mb as f32 / 1024.0))],
                ),
                "El juego usa unos 10 GB de la tarjeta: con menos se puede cerrar al cargar. \
                 Pon el perfil Series S (usa menos) y la resolución en Automática.",
            );
        }
        if let Some(bytes) = self.paging_pending {
            theme::check(
                ui,
                false,
                false,
                "Memoria virtual nueva: falta reiniciar",
                &i18n::trf(
                    "El setup la dejó en {gb} GB fijos, pero vale desde que reinicies Windows. Hasta \
                     entonces el juego se puede quedar sin memoria y cerrarse.",
                    &[("gb", &crate::system::gb(bytes))],
                ),
            );
        }
        let screen = crate::display::screen();
        if past_the_screen(self.effective_output().0, screen) {
            let screen = screen.map_or("?".to_owned(), |(w, h)| format!("{w}x{h}"));
            theme::check(
                ui,
                false,
                false,
                &i18n::trf(
                    "Resolución {res} en una pantalla de {screen}",
                    &[("res", &self.effective_resolution()), ("screen", &screen)],
                ),
                "Dibuja y copia mucho más cada frame y no se ve mejor: ponla en Automática \
                 (Pantalla → Resolución) para más FPS.",
            );
        }
        if let Some((speed, kind)) = self.memory_speed {
            let base = crate::system::memory_at_base_speed(speed, kind);
            let name = match kind {
                crate::system::MemoryKind::Ddr4 => "DDR4",
                crate::system::MemoryKind::Ddr5 => "DDR5",
                crate::system::MemoryKind::Other => "RAM",
            };
            theme::check(
                ui,
                false,
                !base,
                &i18n::trf(
                    "Memoria {name} a {speed} MHz",
                    &[("name", &name), ("speed", &speed)],
                ),
                if base {
                    "Es la velocidad base de la memoria. Si la tuya es más rápida (lo dice su \
                     nombre o su caja, p. ej. 3600), activa su perfil DOCP, XMP o EXPO en la \
                     BIOS: el emulador va limitado por la memoria, y en los Ryzen el enlace \
                     entre chiplets va a su velocidad."
                } else {
                    ""
                },
            );
        }
        if self.gpu.as_ref().is_some_and(|g| g.vendor == 0x1002) {
            use crate::amd::Afmf;
            let what = "El driver genera un frame entre cada dos y duplica los FPS que ves; los \
                        del juego no cambian, y con pocos se nota más retraso y algún borrón al \
                        moverse. Solo con el juego a pantalla completa.";
            match self.afmf {
                Some(Afmf::On) => {
                    theme::check(ui, false, true, "AMD Fluid Motion Frames encendido", what)
                }
                Some(Afmf::Off) => theme::check(
                    ui,
                    false,
                    false,
                    "AMD Fluid Motion Frames apagado",
                    &i18n::trf(
                        "{what} Enciéndelo con el setup o en AMD Software → Juegos → Gráficos.",
                        &[("what", &i18n::tr(what))],
                    ),
                ),
                _ => theme::tip(
                    ui,
                    "AMD Fluid Motion Frames",
                    &i18n::trf(
                        "En AMD Software → Juegos → Gráficos. {what}",
                        &[("what", &i18n::tr(what))],
                    ),
                ),
            }
        }
        let closes = if self.close_list.is_empty() {
            "Ninguno: el setup te deja elegirlos (lanzadores, el fondo animado…).".to_owned()
        } else {
            let mut names: Vec<&str> = self
                .close_list
                .iter()
                .map(|exe| crate::programs::find(exe).map_or(exe.as_str(), |k| k.name))
                .collect();
            names.dedup();
            let wallpaper = self.close_list.iter().any(|exe| {
                crate::programs::find(exe).is_some_and(|k| k.how == crate::programs::How::Wallpaper)
            });
            format!(
                "{}.{}",
                names.join(", "),
                if wallpaper {
                    i18n::tr(" El fondo animado vuelve al terminar.")
                } else {
                    ""
                }
            )
        };
        theme::row(
            ui,
            false,
            "Programas que se cierran al jugar",
            Some(&closes),
            |ui| {
                if ui.add(theme::secondary("Abrir el setup")).clicked() {
                    self.open_setup();
                }
            },
        );
        if let Some(bytes) = self.system_free {
            let gb = crate::system::gb(bytes);
            let enough = bytes >= 10 << 30;
            let drive = crate::system::system_drive().display().to_string();
            let drive = drive.trim_end_matches('\\').to_owned();
            theme::check(
                ui,
                false,
                enough,
                &i18n::trf(
                    "Libre en {drive} {gb} GB",
                    &[("drive", &drive), ("gb", &gb)],
                ),
                if enough {
                    ""
                } else {
                    "El driver de la GPU guarda ahí sus shaders: deja al menos 10 GB libres o \
                     la carga irá más lenta."
                },
            );
        }
        if crate::engines::prepares(self.engine) {
            theme::check(
                ui,
                false,
                self.prepared,
                if self.prepared {
                    "Juego preparado con esta versión"
                } else {
                    "Juego sin preparar con esta versión"
                },
                "",
            );
        }
        ui.add_space(2.0);
        if ui.add(theme::secondary("Volver a mirar")).clicked() {
            self.memory = crate::system::memory();
            self.system_free = crate::system::free_space(&crate::system::system_drive());
            self.prepared = crate::system::prepared(&self.cache_dir);
            self.paging_pending = paging_pending(self.memory);
        }
        ui.add_space(12.0);
    }

    /// The bar below the play page: the game and what happened last, and
    /// JUGAR.
    fn play_bar(&mut self, ui: &mut egui::Ui) {
        let running = self.game.is_some();
        let is_title = matches!(self.title, Some(Ok(_)));
        let ready = is_title && !running && !self.preparing_any();
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = if running { "En marcha" } else { "Jugar" };
            if ui
                .add_enabled(ready, theme::primary(label, vec2(150.0, 42.0)))
                .clicked()
            {
                self.start_game(false);
            }
            if let Some((code, report)) = self.crash.clone() {
                ui.add_space(4.0);
                let safe_retry = crate::crash::is_gpu(code) && self.profile != Profile::Safe;
                if safe_retry
                    && ui
                        .add_enabled(ready, theme::secondary("Reintentar en modo seguro"))
                        .clicked()
                {
                    self.profile = Profile::Safe;
                    self.crash = None;
                    self.start_game(false);
                }
                if ui.add(theme::secondary("Copiar informe")).clicked() {
                    let copied = crate::crash::copy_to_clipboard(&report);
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
            ui.add_space(16.0);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width());
                    ui.add(
                        egui::Label::new(
                            RichText::new(self.game_name())
                                .font(theme::semibold(15.0))
                                .color(TEXT),
                        )
                        .truncate(),
                    );
                    let (line, color) = match &self.status {
                        Some((text, true)) => (text.clone(), ERROR),
                        _ if self.preparing_any() => {
                            ("Espera a que termine la preparación.".to_owned(), MUTED)
                        }
                        _ if self.exe.is_none() => {
                            ("Primero elige el exe del juego.".to_owned(), MUTED)
                        }
                        Some((text, false)) if running => (text.clone(), MUTED),
                        _ => (self.summary(), MUTED),
                    };
                    ui.add(
                        egui::Label::new(
                            RichText::new(line).font(theme::regular(13.0)).color(color),
                        )
                        .truncate(),
                    );
                });
            });
        });
    }

    fn keys(&mut self, ui: &mut egui::Ui) {
        theme::header(
            ui,
            "Teclas",
            "Cada control del mando de Xbox y la tecla o el botón del ratón que lo hace: a pie, en \
             vehículo o siempre. Haz clic en una tecla y pulsa la nueva (para un botón del ratón, \
             haz clic con él encima). Clic derecho: la de GTA V.",
        );
        // The pad, lit where the pointer was or where a key is being set.
        let lit = self
            .listening
            .as_ref()
            .and_then(|l| keys::find(l.action))
            .map(|a| a.pad)
            .or(self.keys_hover.take());
        ui.add_space(10.0);
        let width = ui.available_width().min(560.0);
        let (space, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), width * 0.64),
            egui::Sense::hover(),
        );
        theme::paint_controller(
            ui.painter(),
            Rect::from_center_size(space.center(), vec2(width, width * 0.64)),
            lit,
        );
        let clashes = self.bindings.clashes();
        let sections: [(&str, &[Pad]); 6] = [
            ("Botones", &[Pad::A, Pad::B, Pad::X, Pad::Y]),
            (
                "Gatillos y parachoques",
                &[
                    Pad::LeftTrigger,
                    Pad::RightTrigger,
                    Pad::LeftBumper,
                    Pad::RightBumper,
                ],
            ),
            ("Cruceta", &[Pad::Up, Pad::Down, Pad::Left, Pad::Right]),
            (
                "Sticks",
                &[
                    Pad::StickUp,
                    Pad::StickDown,
                    Pad::StickLeft,
                    Pad::StickRight,
                    Pad::LeftStickClick,
                    Pad::RightStickClick,
                    Pad::BothStickClicks,
                ],
            ),
            ("Vista y Menú", &[Pad::View, Pad::Menu]),
            ("Del emulador", &[Pad::Own]),
        ];
        for (name, pads) in sections {
            theme::section(ui, name, |ui| {
                if pads == [Pad::Own] {
                    self.own_rows(ui, &clashes);
                    return;
                }
                self.pad_table(ui, name, pads, &clashes, lit);
                if pads.contains(&Pad::StickUp) {
                    Self::camera_row(ui);
                }
            });
        }
        theme::section(ui, "Ratón", |ui| {
            theme::row(ui, true, "Sensibilidad", None, |ui| {
                ui.add(egui::Slider::new(&mut self.sensitivity, 0.2..=4.0).step_by(0.05));
            });
            theme::row(ui, false, "Invertir el eje vertical", None, |ui| {
                theme::switch(ui, &mut self.invert_y);
            });
        });
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.unsaved(), theme::primary("Guardar", vec2(110.0, 34.0)))
                .clicked()
            {
                self.save();
            }
            if ui.add(theme::secondary("Volver a las de GTA V")).clicked() {
                self.bindings = Bindings::default();
                self.tell("Teclas de GTA V restauradas (falta guardar).", false);
            }
            if self.listening.is_some() && ui.add(theme::secondary("Cancelar")).clicked() {
                self.listening = None;
            }
        });
        for warning in &self.warnings {
            ui.label(RichText::new(warning).color(WARNING));
        }
    }

    /// Controls of the pad as a table: each one's sign, name and what it is
    /// for, then the keys that work it on foot, in a vehicle and always, a
    /// column each (more than one in a column: one under the other).
    fn pad_table(
        &mut self,
        ui: &mut egui::Ui,
        id: &str,
        pads: &[Pad],
        clashes: &[(&'static Action, &'static Action)],
        lit: Option<Pad>,
    ) {
        ui.add_space(10.0);
        egui::Grid::new(("teclas", id))
            .num_columns(4)
            .spacing([18.0, 12.0])
            .min_col_width(124.0)
            .show(ui, |ui| {
                ui.label("");
                for group in Group::ALL {
                    ui.with_layout(Layout::top_down(Align::Center), |ui| {
                        ui.label(
                            RichText::new(group.label().to_uppercase())
                                .font(theme::semibold(11.0))
                                .color(SUBTLE)
                                .extra_letter_spacing(0.6),
                        );
                    });
                }
                ui.end_row();
                for &pad in pads {
                    let rows: Vec<(&'static Action, u8)> =
                        self.bindings.iter().filter(|(a, _)| a.pad == pad).collect();
                    let control = ui.horizontal(|ui| {
                        let (sign, _) =
                            ui.allocate_exact_size(vec2(46.0, 36.0), egui::Sense::hover());
                        theme::pad_glyph(ui.painter(), sign.center(), 30.0, pad, lit == Some(pad));
                        ui.vertical(|ui| {
                            ui.set_width(196.0);
                            ui.label(
                                RichText::new(pad.name())
                                    .font(theme::semibold(14.5))
                                    .color(TEXT),
                            );
                            ui.label(
                                RichText::new(pad.hint())
                                    .font(theme::regular(12.5))
                                    .color(MUTED),
                            );
                        });
                    });
                    if ui.rect_contains_pointer(control.response.rect) {
                        self.keys_hover = Some(pad);
                    }
                    for group in Group::ALL {
                        ui.with_layout(Layout::top_down(Align::Center), |ui| {
                            for &(action, key) in rows.iter().filter(|(a, _)| a.group == group) {
                                let clash = clash_text(clashes, action);
                                self.key_button(ui, action, key, clash);
                            }
                        });
                    }
                    ui.end_row();
                }
            });
        ui.add_space(10.0);
    }

    /// The emulator's own keys (no control of the pad): a row each, by what
    /// it does.
    fn own_rows(&mut self, ui: &mut egui::Ui, clashes: &[(&'static Action, &'static Action)]) {
        let rows: Vec<(&'static Action, u8)> = self
            .bindings
            .iter()
            .filter(|(a, _)| a.pad == Pad::Own)
            .collect();
        for (i, (action, key)) in rows.into_iter().enumerate() {
            let clash = clash_text(clashes, action);
            theme::row(ui, i == 0, action.label, None, |ui| {
                self.key_button(ui, action, key, clash);
            });
        }
    }

    /// The right stick: the mouse, which no key takes the place of.
    fn camera_row(ui: &mut egui::Ui) {
        theme::divider(ui);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let (sign, _) = ui.allocate_exact_size(vec2(46.0, 36.0), egui::Sense::hover());
            theme::paint_stick(ui.painter(), sign.center(), 30.0, None, false);
            ui.vertical(|ui| {
                ui.set_width(196.0);
                ui.label(
                    RichText::new(i18n::tr("Stick derecho"))
                        .font(theme::semibold(14.5))
                        .color(TEXT),
                );
                ui.label(
                    RichText::new(i18n::tr("La cámara"))
                        .font(theme::regular(12.5))
                        .color(MUTED),
                );
            });
            ui.label(
                RichText::new(i18n::tr("El ratón (sensibilidad e inversión, abajo)"))
                    .font(theme::regular(13.5))
                    .color(TEXT),
            );
        });
        ui.add_space(8.0);
    }

    fn key_button(
        &mut self,
        ui: &mut egui::Ui,
        action: &'static Action,
        key: u8,
        clash: Option<String>,
    ) {
        let listening = self
            .listening
            .as_ref()
            .is_some_and(|l| l.action == action.id);
        let text = if listening {
            RichText::new(i18n::tr("Pulsa una tecla…"))
                .font(theme::semibold(13.5))
                .color(egui::Color32::WHITE)
        } else {
            RichText::new(key_label(key))
                .font(theme::regular(13.5))
                .color(if key == action.default { TEXT } else { ACCENT })
        };
        let edge = if listening {
            ACCENT
        } else if clash.is_some() {
            WARNING
        } else {
            BORDER
        };
        let button = egui::Button::new(text)
            .min_size(vec2(118.0, 28.0))
            .fill(if listening { ACCENT } else { RAISED })
            .stroke(Stroke::new(1.0_f32, edge))
            .corner_radius(4);
        let gta = key_label(action.default);
        let hint = match &clash {
            Some(other) => i18n::trf(
                "La misma tecla que {other}. De GTA V: {gta}. Clic: cambiar · clic derecho: la de \
                 GTA V",
                &[("other", other), ("gta", &gta)],
            ),
            None => i18n::trf(
                "De GTA V: {gta}. Clic: cambiar · clic derecho: la de GTA V",
                &[("gta", &gta)],
            ),
        };
        let response = ui.add(button).on_hover_text(hint);
        // Its control lit on the pad drawn above.
        if response.hovered() && action.pad != Pad::Own {
            self.keys_hover = Some(action.pad);
        }
        let just_set = self
            .assigned
            .is_some_and(|(id, at)| id == action.id && at.elapsed() < Duration::from_secs(1));
        if listening {
            if let Some(l) = &mut self.listening {
                l.button = Some(response.rect);
            }
        } else if just_set {
            // The release of the click that set it.
        } else if response.clicked() {
            self.listening = Some(Listening {
                action: action.id,
                armed: false,
                button: None,
            });
        }
        if response.secondary_clicked() && !just_set {
            self.listening = None;
            self.bindings.set(action.id, action.default);
        }
    }

    fn releases(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "Versiones", "Lo que trae cada versión de Hyper30X.");
        for (i, release) in RELEASES.iter().enumerate() {
            ui.add_space(14.0);
            egui::Frame::new()
                .fill(PANEL)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .corner_radius(6)
                .inner_margin(egui::Margin::symmetric(20, 14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(release.version)
                                .font(theme::semibold(15.0))
                                .color(if i == 0 { ACCENT } else { MUTED }),
                        );
                        ui.label(
                            RichText::new(release.title)
                                .font(theme::semibold(15.0))
                                .color(TEXT),
                        );
                        if i == 0 {
                            egui::Frame::new()
                                .stroke(Stroke::new(1.0_f32, OK))
                                .corner_radius(9)
                                .inner_margin(egui::Margin::symmetric(8, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(i18n::tr("Instalada"))
                                            .font(theme::semibold(11.5))
                                            .color(OK),
                                    );
                                });
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(release.date)
                                    .font(theme::regular(12.5))
                                    .color(SUBTLE),
                            );
                        });
                    });
                    ui.add_space(6.0);
                    for note in release.notes {
                        ui.horizontal(|ui| {
                            let (dot, _) =
                                ui.allocate_exact_size(vec2(10.0, 18.0), egui::Sense::hover());
                            ui.painter().circle_filled(dot.center(), 2.0, MUTED);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(*note).font(theme::regular(13.5)).color(TEXT),
                                );
                            });
                        });
                    }
                });
        }
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        theme::header(
            ui,
            "Config",
            "Idioma, cómo se abre Hyper30X, el juego y dónde guarda lo que necesita.",
        );
        theme::section(ui, "Idioma", |ui| {
            let mut language = self.language;
            theme::row(
                ui,
                true,
                "Idioma",
                Some("El de Hyper30X: menús, botones y avisos."),
                |ui| {
                    theme::segmented(
                        ui,
                        &mut language,
                        &[(i18n::Lang::Es, "Español"), (i18n::Lang::En, "English")],
                    );
                },
            );
            if language != self.language {
                self.language = language;
                i18n::set(language);
                self.save();
            }
        });
        theme::section(ui, "En el juego", |ui| {
            let (mut fps_counter, mut controller) = (self.fps_counter, self.controller);
            theme::row(
                ui,
                true,
                "Contador de FPS",
                Some(
                    "Arriba a la izquierda desde el principio: FPS, ms por frame, GPU, VRAM, CPU y \
                     RAM. F3 lo oculta y lo muestra en el juego.",
                ),
                |ui| {
                    theme::switch(ui, &mut fps_counter);
                },
            );
            theme::row(
                ui,
                false,
                "Mando de Xbox",
                Some(
                    "Si hay uno conectado, juega con él (el teclado y el ratón siguen funcionando). \
                     Apagado: solo teclado y ratón.",
                ),
                |ui| {
                    theme::switch(ui, &mut controller);
                },
            );
            if (fps_counter, controller) != (self.fps_counter, self.controller) {
                (self.fps_counter, self.controller) = (fps_counter, controller);
                self.save();
            }
        });
        self.account_section(ui);
        let mut open_big = false;
        theme::section(ui, "Lanzador", |ui| {
            let mut start_big = self.start_big;
            theme::row(
                ui,
                true,
                "Abrir en Big Picture",
                Some("A pantalla completa, para jugar con mando; el juego arranca sin consola."),
                |ui| {
                    theme::switch(ui, &mut start_big);
                },
            );
            if start_big != self.start_big {
                self.start_big = start_big;
                self.save();
            }
            theme::row(
                ui,
                false,
                "Big Picture",
                Some("Ahora, sin cambiar cómo se abre."),
                |ui| {
                    if ui.add(theme::secondary("Abrir")).clicked() {
                        open_big = true;
                    }
                },
            );
        });
        if open_big {
            let ctx = ui.ctx().clone();
            self.set_mode(Mode::BigPicture, &ctx);
        }
        let rows = [
            (
                "Archivo de ajustes",
                self.settings_file.clone(),
                "Teclas, ratón, perfil y pantalla.",
            ),
            (
                "Caché",
                Some(self.cache_dir.clone()),
                "Shaders y pipelines traducidos. Se puede borrar: se rehace.",
            ),
            (
                "Partidas",
                Some(self.data_dir.clone()),
                "Partidas guardadas, crashes.log y el registro de la última partida. No la \
                 borres.",
            ),
        ];
        let mut failed = None;
        theme::section(ui, "Carpetas", |ui| {
            for (i, (name, path, note)) in rows.iter().enumerate() {
                let detail = match path {
                    Some(path) => format!("{}\n{}", path.display(), i18n::tr(note)),
                    None => i18n::tr("(sin carpeta de usuario)").to_owned(),
                };
                let folder = path.as_ref().and_then(|p| {
                    if p.extension().is_some() {
                        p.parent().map(PathBuf::from)
                    } else {
                        Some(p.clone())
                    }
                });
                theme::row(ui, i == 0, name, Some(&detail), |ui| {
                    if let Some(folder) = folder
                        && ui.add(theme::secondary("Abrir carpeta")).clicked()
                    {
                        let _ = std::fs::create_dir_all(&folder);
                        if let Err(e) = Command::new("explorer").arg(&folder).spawn() {
                            failed = Some(i18n::trf(
                                "No pude abrir {path}: {e}",
                                &[("path", &folder.display()), ("e", &e)],
                            ));
                        }
                    }
                });
            }
        });
        if let Some(why) = failed {
            self.tell(why, true);
        }
        theme::section(ui, "Para otro disco", |ui| {
            ui.add_space(9.0);
            ui.label(
                RichText::new(i18n::tr(
                    "Pon cache_dir y data_dir en [paths] del archivo de ajustes (ver \
                     hyper30x.example.toml) y vuelve a abrir Hyper30X.",
                ))
                .font(theme::regular(13.5))
                .color(MUTED),
            );
            ui.add_space(9.0);
        });
    }

    /// The game runs on `engine` from now on.
    fn use_engine(&mut self, engine: &'static crate::engines::Engine) {
        self.engine = engine;
        if self.save() {
            self.tell(
                i18n::trf("Motor elegido: {name}.", &[("name", &engine.name)]),
                false,
            );
        }
    }

    /// The Motor page: the engines, the one in use, the one for this card,
    /// and the button to change.
    fn engines_page(&mut self, ui: &mut egui::Ui) {
        use crate::engines;
        theme::header(
            ui,
            "Motor",
            "El motor es el emulador que corre el juego. Los Hyper son los de Hyper30X; los demás \
             son de otros autores, como ellos los publican.",
        );
        let vendor = self.gpu.as_ref().map(|g| g.vendor);
        let mut picked = None;
        theme::section(ui, "Motores", |ui| {
            for (i, engine) in engines::choices().enumerate() {
                let installed = engines::installed(engine);
                let suits = engines::suits(engine, vendor);
                let in_use = std::ptr::eq(engine, self.engine);
                let mut detail = format!(
                    "{} · {}\n{}",
                    engine.author,
                    engine.version,
                    i18n::tr(engine.about)
                );
                let note = if !installed {
                    Some(i18n::tr("No incluido en esta copia").to_owned())
                } else {
                    engines::lacks(engine, &self.data_dir).map(|kit| {
                        i18n::trf(
                            "Le falta {kit}: descárgalo abajo, en Componentes",
                            &[("kit", &kit.name)],
                        )
                    })
                };
                if let Some(note) = note {
                    detail.push_str(&format!("\n{note}"));
                }
                // What an engine not made for the PC's card says of it.
                let only = match engine.cards {
                    _ if suits => None,
                    engines::Cards::Nvidia => Some("Solo NVIDIA"),
                    engines::Cards::Amd => Some("Solo AMD"),
                    engines::Cards::Any => None,
                };
                let title = if suits && std::ptr::eq(engine, engines::default_for(vendor)) {
                    format!(
                        "{}  ·  {}",
                        engine.name,
                        i18n::tr("Recomendado para tu tarjeta")
                    )
                } else if let Some(only) = only {
                    format!("{}  ·  {}", engine.name, i18n::tr(only))
                } else {
                    engine.name.to_owned()
                };
                theme::row(ui, i == 0, &title, Some(&detail), |ui| {
                    if in_use {
                        ui.label(
                            RichText::new(i18n::tr("En uso"))
                                .font(theme::semibold(13.5))
                                .color(OK),
                        );
                    } else if installed && ui.add(theme::secondary("Usar")).clicked() {
                        picked = Some(engine);
                    }
                    if ui
                        .add(theme::secondary("Código fuente"))
                        .on_hover_text(engine.source)
                        .clicked()
                    {
                        open_link(engine.source);
                    }
                });
            }
        });
        if let Some(engine) = picked {
            self.use_engine(engine);
        }
        self.kits_section(ui);
        theme::section(ui, "Con este motor", |ui| {
            ui.add_space(9.0);
            ui.label(
                RichText::new(i18n::tr(
                    "El perfil y la preparación son de Hyper clásico. Los otros preparan el juego \
                     solos la primera vez (puede tardar media hora) y guardan su caché y sus \
                     partidas en su carpeta: cada uno sigue la suya (los Hyper nuevos, la \
                     primera vez, la de Hyper clásico). Las \
                     teclas que cambies en Teclas llegan también a Hyper AMD, Hyper NVIDIA, larp, \
                     MiniXS y vodka; los demás tienen las suyas.",
                ))
                .font(theme::regular(13.5))
                .color(MUTED),
            );
            ui.add_space(9.0);
        });
    }
}

fn profile_label(profile: Profile) -> &'static str {
    match profile {
        Profile::Fast => "Rápido",
        Profile::Ultra => "Ultra",
        Profile::Safe => "Seguro",
    }
}

const EXTRA_THREADS: &str = "Más FPS con un procesador de 16 hilos o más, pero a veces a \
                             tirones. Apágalo si la gráfica se cuelga.";

fn profile_detail(profile: Profile) -> &'static str {
    match profile {
        Profile::Fast => "Las mejoras de velocidad medidas, sin los parches del renderizador.",
        Profile::Ultra => {
            "El rápido y los parches del renderizador: medido, un 11-22 % más FPS y un \
             tercio de los tirones. El recomendado."
        }
        Profile::Safe => "Sin las vías más nuevas: si ves fallos gráficos o cuelgues.",
    }
}

/// `text`, the title's settings, with its motion blur set to `on`; `None`
/// if it already is, or the setting is not there.
fn with_motion_blur(text: &str, on: bool) -> Option<String> {
    let from = format!("<motionBlur value=\"{}\" />", !on);
    let to = format!("<motionBlur value=\"{on}\" />");
    text.contains(&from).then(|| text.replacen(&from, &to, 1))
}

/// Whether the game draws at `output`, bigger than `screen`, where
/// Automática would draw less: what lies past the screen is not seen. On a
/// smaller screen Automática itself stays at 1920x1080, the least the title
/// was tried at, and then there is nothing better to say.
fn past_the_screen(output: Option<(u32, u32)>, screen: Option<(u32, u32)>) -> bool {
    let auto = crate::display::output_for(Some("auto"), screen);
    match (output, screen, auto) {
        (Some((w, h)), Some((sw, sh)), Some((aw, ah))) => {
            (w > sw || h > sh) && u64::from(w) * u64::from(h) > u64::from(aw) * u64::from(ah)
        }
        _ => false,
    }
}

/// Whether `resolution` (`WxH`, or `auto`) is more than half again as wide
/// as `screen`.
fn oversized(resolution: &str, screen: Option<(u32, u32)>) -> bool {
    let width = resolution
        .split_once('x')
        .and_then(|(w, _)| w.parse::<u32>().ok());
    match (width, screen) {
        (Some(width), Some((screen, _))) => width * 2 > screen * 3,
        _ => false,
    }
}

fn resolution_label(value: &str, auto: &str) -> String {
    match value {
        "auto" => i18n::trf("Automática ({auto})", &[("auto", &auto)]),
        "3840x2160" => i18n::tr("3840x2160 (la de la consola)").to_owned(),
        "1280x720" | "1664x936" => i18n::trf("{value} (experimental)", &[("value", &value)]),
        other => other.to_owned(),
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

/// Whether a game started from here runs in the low-memory mode, as its own
/// process decides it ([`profile::saves_memory`]).
fn saves_memory(memory: Option<u64>) -> bool {
    let asked = std::env::var("HYPER30X_POCA_MEMORIA").ok();
    profile::saves_memory(memory, asked.as_deref())
}

/// Starts `Hyper30X.exe` again with what `args` adds, in a console of its
/// own titled Hyper30X (its log, and Enter to close it at the end).
fn in_console(args: impl FnOnce(&mut Command)) -> std::io::Result<Child> {
    let mut command = Command::new(std::env::current_exe()?);
    args(&mut command);
    spawn_apart(command, None)
}

/// Starts `Hyper30X.exe` again with what `args` adds, without a console
/// (`HYPER30X_SIN_CONSOLA=1`): what it prints goes to `log`, written anew,
/// and it ends by itself. It may take the foreground.
fn hidden_run(args: impl FnOnce(&mut Command), log: &Path) -> std::io::Result<Child> {
    let mut command = Command::new(std::env::current_exe()?);
    args(&mut command);
    command.env("HYPER30X_SIN_CONSOLA", "1");
    spawn_apart(command, Some(log))
}

/// Starts `command` in a console of its own or, with a `log` (written anew),
/// without one or any window of its own, what it prints going there. It
/// may take the foreground.
fn spawn_apart(mut command: Command, log: Option<&Path>) -> std::io::Result<Child> {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;
    match log {
        None => {
            #[cfg(windows)]
            {
                const CREATE_NEW_CONSOLE: u32 = 0x10;
                command.creation_flags(CREATE_NEW_CONSOLE);
            }
        }
        Some(log) => {
            if let Some(folder) = log.parent() {
                std::fs::create_dir_all(folder)?;
            }
            let file = std::fs::File::create(log)?;
            command
                .stdin(Stdio::null())
                .stdout(file.try_clone()?)
                .stderr(file);
            #[cfg(windows)]
            {
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                command.creation_flags(CREATE_NO_WINDOW);
            }
        }
    }
    let child = command.spawn()?;
    #[cfg(windows)]
    if log.is_some() {
        // SAFETY: a plain call naming the process just started.
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(child.id());
        }
    }
    Ok(child)
}

/// A visible top-level window of process `pid`, if it has one yet.
#[cfg(windows)]
fn game_window(pid: u32) -> Option<isize> {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GW_OWNER, GetWindow, GetWindowThreadProcessId, IsWindowVisible,
    };
    use windows_sys::core::BOOL;
    struct Search {
        pid: u32,
        found: HWND,
    }
    unsafe extern "system" fn each(window: HWND, data: LPARAM) -> BOOL {
        // SAFETY: `data` is the `Search` below, alive during the walk.
        let search = unsafe { &mut *(data as *mut Search) };
        let mut owner = 0u32;
        // SAFETY: plain queries of a window Windows handed us.
        unsafe {
            GetWindowThreadProcessId(window, &mut owner);
            if owner == search.pid
                && IsWindowVisible(window) != 0
                && GetWindow(window, GW_OWNER).is_null()
            {
                search.found = window;
                return 0;
            }
        }
        1
    }
    let mut search = Search {
        pid,
        found: std::ptr::null_mut(),
    };
    // SAFETY: the callback only reads and writes `search`, which outlives
    // the walk.
    unsafe { EnumWindows(Some(each), &mut search as *mut Search as LPARAM) };
    (!search.found.is_null()).then_some(search.found as isize)
}

#[cfg(not(windows))]
fn game_window(_pid: u32) -> Option<isize> {
    None
}

/// Puts `window` in front, with the keyboard's focus.
#[cfg(windows)]
fn bring_to_front(window: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
    // SAFETY: a plain call; a window that is gone makes it fail, no more.
    unsafe { SetForegroundWindow(window as windows_sys::Win32::Foundation::HWND) };
}

#[cfg(not(windows))]
fn bring_to_front(_window: isize) {}

fn is_mouse(key: u8) -> bool {
    key <= keys::vk::MOUSE_X2 && key != 0x03
}

/// The keys and mouse buttons held now (left/right modifiers, not the
/// generic Shift/Ctrl/Alt codes).
#[cfg(windows)]
fn keys_down() -> Vec<u8> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    (1u8..=0xFE)
        .filter(|key| !matches!(key, 0x03 | 0x10..=0x12))
        // SAFETY: plain queries.
        .filter(|&key| unsafe { GetAsyncKeyState(i32::from(key)) } < 0)
        .collect()
}

#[cfg(not(windows))]
fn keys_down() -> Vec<u8> {
    Vec::new()
}

/// A key's name as the launcher shows it: the character of the keyboard
/// layout for the keys that depend on it (Ñ, ´, ...).
fn key_label(key: u8) -> String {
    let label = keys::key_label(key);
    #[cfg(windows)]
    if label.starts_with("Tecla ") {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VK_TO_CHAR, MapVirtualKeyW};
        // SAFETY: plain query.
        let code = unsafe { MapVirtualKeyW(u32::from(key), MAPVK_VK_TO_CHAR) } & 0xFFFF;
        if let Some(c) = char::from_u32(code).filter(|c| !c.is_control() && *c != ' ') {
            return c.to_uppercase().collect();
        }
    }
    label
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_counts_from_the_game_window_only() {
        let mut session = PlaySession::new(7);
        let t = Instant::now();
        assert_eq!(session.seconds(t), None, "no window yet");
        session.window_at = Some(t);
        assert_eq!(session.seconds(t + Duration::from_secs(90)), Some(90));
        assert_eq!(session.title_id, 7);
    }

    #[test]
    fn below_the_minimum_is_said_in_words() {
        // What Windows says of 32 GB, and an RX 6950 XT: all there.
        assert!(below_minimum(Some(32_675 << 20), Some(16_338)).is_empty());
        // 16 GB and an RX 7600 of 8 GB, as a friend's PC reported them.
        assert_eq!(
            below_minimum(Some((15 << 30) + (900 << 20)), Some(8_133)),
            [
                "16 GB de RAM (mínimo 32)",
                "tarjeta de 8 GB (el juego usa unos 10)"
            ]
        );
        assert!(below_minimum(None, None).is_empty());
    }

    #[test]
    fn a_key_shared_by_two_controls_names_the_other() {
        let mut bindings = Bindings::default();
        // Space jumps on foot (X); as the stick's up it would clash.
        bindings.set("avanzar", keys::vk::SPACE);
        let clashes = bindings.clashes();
        let saltar = keys::find("saltar").unwrap();
        assert_eq!(
            clash_text(&clashes, saltar).as_deref(),
            Some("Stick izquierdo arriba (a pie)")
        );
        assert_eq!(clash_text(&[], saltar), None);
    }

    #[test]
    fn every_resolution_has_a_label_and_auto_names_its_size() {
        assert_eq!(
            resolution_label("auto", "1920x1080"),
            "Automática (1920x1080)"
        );
        for value in RESOLUTIONS {
            assert!(!resolution_label(value, "x").is_empty());
        }
    }

    #[test]
    fn the_motion_blur_is_set_in_the_titles_settings() {
        let on = "<video>\n  <motionBlur value=\"true\" />\n  <motionBlurScale value=\"1.000000\" />\n</video>";
        let off = with_motion_blur(on, false).unwrap();
        assert!(off.contains("<motionBlur value=\"false\" />"));
        assert!(off.contains("<motionBlurScale value=\"1.000000\" />"));
        assert_eq!(with_motion_blur(&off, false), None, "already off");
        assert_eq!(with_motion_blur(&off, true).as_deref(), Some(on));
        assert_eq!(
            with_motion_blur("<video />", false),
            None,
            "no such setting"
        );
    }

    #[test]
    fn a_size_far_above_the_screen_is_oversized() {
        assert!(oversized("3840x2160", Some((1280, 960))));
        assert!(oversized("2560x1440", Some((1280, 960))));
        assert!(!oversized("1920x1080", Some((1280, 960))));
        assert!(!oversized("3840x2160", Some((3840, 2160))));
        assert!(!oversized("auto", Some((1280, 960))));
        assert!(!oversized("3840x2160", None));
    }

    #[test]
    fn past_the_screen_only_where_automatica_draws_less() {
        // Automática on a 1280x960 screen draws 1920x1080 itself.
        assert!(!past_the_screen(Some((1920, 1080)), Some((1280, 960))));
        assert!(past_the_screen(Some((2560, 1440)), Some((1280, 960))));
        assert!(past_the_screen(Some((2560, 1440)), Some((1920, 1080))));
        assert!(!past_the_screen(Some((1920, 1080)), Some((1920, 1080))));
        assert!(!past_the_screen(Some((2560, 1440)), None));
    }

    #[test]
    fn a_path_shows_its_file_name() {
        assert_eq!(
            file_name(Path::new(r"D:\juego\game_scarlett_master.exe")),
            "game_scarlett_master.exe"
        );
    }
}
