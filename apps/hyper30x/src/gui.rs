//! The launcher window, what a double click on `Hyper30X.exe` opens.
//!
//! - Jugar: the title's exe (the last one picked), the performance profile,
//!   the GPU in use and the button that starts the game: a child process
//!   (`Hyper30X run <exe> --execute`) in a console of its own titled
//!   Hyper30X with the run's whole log, so the launcher stays open.
//! - Teclas: every action's key (GTA V's PC keys by default) and the mouse.
//! - Versiones: what each version brought (`crate::releases`).
//! - Ajustes: where the settings, the cache and the saves are.
//!
//! Settings go to the config file that was read (`hyper30x.toml`), or to
//! `%LOCALAPPDATA%\Hyper30X\hyper30x.toml`; the game reads them when it
//! starts.

use std::path::PathBuf;
use std::process::Child;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, RichText, Stroke, Vec2, vec2};
use hyper30x_core::keys::{self, Action, Bindings, Group};
use hyper30x_core::{Config, Settings};

use crate::logo;
use crate::profile::{self, Profile};
use crate::releases::RELEASES;

const ACCENT: Color32 = Color32::from_rgb(0x00, 0xE5, 0xFF);
const VIOLET: Color32 = Color32::from_rgb(0x7C, 0x4D, 0xFF);
const BACKGROUND: Color32 = Color32::from_rgb(0x0B, 0x10, 0x1E);
const SIDEBAR: Color32 = Color32::from_rgb(0x10, 0x16, 0x28);
const CARD: Color32 = Color32::from_rgb(0x17, 0x1F, 0x35);
const CARD_HOVER: Color32 = Color32::from_rgb(0x20, 0x2A, 0x46);
const TEXT: Color32 = Color32::from_rgb(0xE8, 0xEC, 0xF5);
const MUTED: Color32 = Color32::from_rgb(0x8A, 0x96, 0xB0);
const WARNING: Color32 = Color32::from_rgb(0xFF, 0xB0, 0x4D);
const ERROR: Color32 = Color32::from_rgb(0xFF, 0x6B, 0x81);
const OK: Color32 = Color32::from_rgb(0x5E, 0xF0, 0xA8);

/// Opens the launcher and returns when its window is closed.
pub fn run() -> anyhow::Result<()> {
    let icon = egui::IconData {
        rgba: logo::rgba(64),
        width: 64,
        height: 64,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Hyper30X")
            .with_inner_size([1000.0, 760.0])
            .with_min_inner_size([860.0, 560.0])
            .with_icon(icon),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Hyper30X",
        options,
        Box::new(|cc| Ok(Box::new(Launcher::new(&cc.egui_ctx)))),
    )
    .map_err(|e| anyhow::anyhow!("la ventana de Hyper30X no pudo abrirse: {e}"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Play,
    Keys,
    Releases,
    Settings,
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
    gpu: Option<hyper30x_gpu::adapter::Gpu>,
    /// The PC's memory and the system drive's free space, looked at once.
    memory: Option<u64>,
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
}

impl Launcher {
    fn new(ctx: &egui::Context) -> Self {
        style(ctx);
        let (config, mut warnings) = match Config::load() {
            Ok(config) => (config, Vec::new()),
            Err(e) => (
                Config::default(),
                vec![format!("no pude leer la configuración: {e:#}")],
            ),
        };
        let (bindings, key_warnings) = Bindings::from_table(&config.keys);
        warnings.extend(key_warnings);
        // `HYPER30X_LAUNCHER_PAGE=teclas|versiones|ajustes`: opens on that page
        // (for checking the window).
        let page = match std::env::var("HYPER30X_LAUNCHER_PAGE").as_deref() {
            Ok("teclas") => Page::Keys,
            Ok("versiones") => Page::Releases,
            Ok("ajustes") => Page::Settings,
            _ => Page::Play,
        };
        let mut launcher = Launcher {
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
            gpu: hyper30x_gpu::adapter::preferred_gpu(),
            memory: crate::system::memory(),
            system_free: crate::system::free_space(&crate::system::system_drive()),
            prepared: crate::system::prepared(&config.cache_dir),
            listening: None,
            assigned: None,
            game: None,
            preparing: None,
            crash: None,
            status: None,
            settings_file: config.settings_file().ok(),
            cache_dir: config.cache_dir.clone(),
            data_dir: config.data_dir.clone(),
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
            },
            warnings,
        };
        launcher.saved = launcher.current();
        launcher.title = launcher.exe.as_deref().map(crate::title::check);
        launcher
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
        }
    }

    fn unsaved(&self) -> bool {
        self.current() != self.saved
    }

    fn tell(&mut self, text: impl Into<String>, failed: bool) {
        self.status = Some((text.into(), failed));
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
                self.tell(format!("Ajustes guardados en {}", path.display()), false);
                true
            }
            Err(e) => {
                self.tell(format!("No pude guardar los ajustes: {e:#}"), true);
                false
            }
        }
    }

    fn pick(&mut self) {
        match crate::pick_exe() {
            Ok(Some(exe)) => {
                self.tell(format!("Elegido: {}", exe.display()), false);
                self.title = Some(crate::title::check(&exe));
                self.exe = Some(exe);
            }
            Ok(None) => {}
            Err(e) => self.tell(format!("No pude abrir el selector: {e:#}"), true),
        }
    }

    /// Starts the game in its own Hyper30X console, after saving what it
    /// will read.
    fn launch(&mut self) {
        let Some(exe) = self.exe.clone() else { return };
        if let Some(Err(why)) = &self.title {
            let why = why.clone();
            return self.tell(why, true);
        }
        if self.unsaved() && !self.save() {
            return;
        }
        let series_s = self.series_s;
        let started = in_console(|c| {
            c.arg("run")
                .arg(&exe)
                .arg("--execute")
                .env("HYPER30X_PERFIL", self.profile_name());
            if series_s {
                c.args(["--console", "series-s"]);
            }
        });
        match started {
            Ok(child) => {
                self.game = Some(child);
                self.tell(
                    "El juego arranca en la consola Hyper30X, con todo el registro.",
                    false,
                );
            }
            Err(e) => self.tell(format!("No pude arrancar el juego: {e}"), true),
        }
    }

    /// What the clipboard gets when the game ends with `code`.
    fn crash_report(&self, code: u32) -> String {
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
        let context = [
            ("Juego", title),
            ("GPU", gpu),
            ("RAM", gb(self.memory)),
            ("Modo de poca memoria", yes(saves_memory(self.memory))),
            ("Libre en el disco del sistema", gb(self.system_free)),
            ("Perfil", self.profile_name().to_owned()),
            ("Resolución", self.resolution.clone()),
            ("Pantalla completa", yes(self.fullscreen)),
            ("Más de 30 FPS", yes(self.unlocked_fps)),
            ("Series S", yes(self.series_s)),
            ("Trazado de rayos", yes(self.ray_tracing)),
            ("Preparado", yes(self.prepared)),
        ];
        let log = match &self.title {
            Some(Ok(t)) => self
                .data_dir
                .join(format!("{:08X}", t.title_id))
                .join("crashes.log"),
            _ => self.data_dir.join("crashes.log"),
        };
        let last = crate::crash::last_entry(&log, 4000);
        crate::crash::report(code, &context, last.as_deref())
    }

    /// Translates every shader and makes the pipelines runs used, in a
    /// console of its own (`Hyper30X prepare`).
    fn prepare(&mut self) {
        let Some(exe) = self.exe.clone() else { return };
        match in_console(|c| {
            c.arg("prepare").arg(&exe);
        }) {
            Ok(child) => {
                self.preparing = Some(child);
                self.tell(
                    "Preparando el juego en la consola Hyper30X: unos minutos.",
                    false,
                );
            }
            Err(e) => self.tell(format!("No pude preparar el juego: {e}"), true),
        }
    }

    fn poll_preparing(&mut self) {
        let Some(child) = &mut self.preparing else {
            return;
        };
        if let Ok(Some(status)) = child.try_wait() {
            self.preparing = None;
            self.prepared = crate::system::prepared(&self.cache_dir);
            if status.success() {
                self.tell(
                    "Juego preparado: la próxima partida cargará más rápido.",
                    false,
                );
            } else {
                self.tell(
                    format!("La preparación terminó con un error ({status}): mira su consola."),
                    true,
                );
            }
        }
    }

    fn poll_game(&mut self) {
        let Some(child) = &mut self.game else { return };
        match child.try_wait() {
            Ok(None) => {}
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
                self.tell(format!("Perdí la pista del juego: {e}"), true);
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
        self.poll_preparing();
        self.poll_listening(ctx);
        egui::SidePanel::left("nav")
            .exact_width(220.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(SIDEBAR).inner_margin(18.0))
            .show(ctx, |ui| self.sidebar(ui));
        if self.page == Page::Play {
            egui::TopBottomPanel::bottom("jugar")
                .frame(
                    egui::Frame::new()
                        .fill(SIDEBAR)
                        .inner_margin(egui::Margin::symmetric(28, 14)),
                )
                .show(ctx, |ui| self.play_bar(ui));
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BACKGROUND).inner_margin(28.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self.page {
                            Page::Play => self.play(ui),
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
                    });
            });
        if self.game.is_some() || self.preparing.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }
}

impl Launcher {
    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            draw_logo(ui, 46.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("Hyper30X").size(24.0).strong().color(TEXT));
                ui.label(RichText::new(format!("v{}", env!("CARGO_PKG_VERSION"))).color(MUTED));
            });
        });
        ui.add_space(26.0);
        for (page, icon, name) in [
            (Page::Play, "▶", "Jugar"),
            (Page::Keys, "⌨", "Teclas"),
            (Page::Releases, "☰", "Versiones"),
            (Page::Settings, "⚙", "Ajustes"),
        ] {
            let selected = self.page == page;
            let text = RichText::new(format!("{icon}   {name}"))
                .size(17.0)
                .color(if selected { BACKGROUND } else { TEXT });
            let button = egui::Button::new(text)
                .min_size(vec2(ui.available_width(), 42.0))
                .fill(if selected { ACCENT } else { SIDEBAR })
                .stroke(Stroke::NONE)
                .corner_radius(10);
            if ui.add(button).clicked() {
                self.page = page;
            }
            ui.add_space(4.0);
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            if self.game.is_some() {
                ui.label(RichText::new("•  Juego en marcha").color(OK));
            }
            if self.preparing.is_some() {
                ui.label(RichText::new("•  Preparando el juego").color(ACCENT));
            }
            if self.unsaved() {
                ui.label(RichText::new("•  Cambios sin guardar").color(WARNING));
            }
        });
    }

    fn play(&mut self, ui: &mut egui::Ui) {
        title(ui, "Jugar", "Elige el ejecutable del juego y pulsa JUGAR.");
        card(ui, |ui| {
            ui.label(RichText::new("Juego").size(16.0).strong().color(TEXT));
            ui.add_space(4.0);
            match &self.exe {
                Some(exe) => {
                    let name = exe
                        .file_name()
                        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                    match &self.title {
                        Some(Ok(title)) => {
                            ui.label(RichText::new(&title.name).size(20.0).strong().color(ACCENT));
                            ui.label(
                                RichText::new(format!(
                                    "Juego de Xbox Series  ·  {name}  ·  título {:08X}",
                                    title.title_id
                                ))
                                .color(OK),
                            );
                        }
                        Some(Err(why)) => {
                            ui.label(RichText::new(name).size(18.0).color(TEXT));
                            ui.label(RichText::new(format!("⚠ {why}")).color(WARNING));
                        }
                        None => {
                            ui.label(RichText::new(name).size(18.0).color(ACCENT));
                        }
                    }
                    ui.label(RichText::new(exe.display().to_string()).color(MUTED));
                }
                None => {
                    ui.label(
                        RichText::new("Todavía no has elegido el exe del juego.").color(MUTED),
                    );
                }
            }
            ui.add_space(8.0);
            if ui.add(secondary_button("Elegir exe…")).clicked() {
                self.pick();
            }
        });
        card(ui, |ui| {
            ui.label(RichText::new("Rendimiento").size(16.0).strong().color(TEXT));
            ui.add_space(4.0);
            ui.radio_value(
                &mut self.profile,
                Profile::Fast,
                "Rápido (recomendado): las mejoras de velocidad medidas",
            );
            ui.radio_value(
                &mut self.profile,
                Profile::Ultra,
                "Ultra: el rápido y los parches del renderizador (más FPS, en pruebas)",
            );
            ui.radio_value(
                &mut self.profile,
                Profile::Safe,
                "Seguro: sin ellas, si ves fallos gráficos o cuelgues",
            );
            ui.add_space(6.0);
            egui::CollapsingHeader::new(RichText::new("Opciones avanzadas").color(TEXT))
                .id_salt("avanzadas")
                .default_open(self.unlocked_fps || self.series_s || self.ray_tracing)
                .show(ui, |ui| {
                    ui.checkbox(
                        &mut self.unlocked_fps,
                        "Más de 30 FPS (menús y vídeos a 60; en la calle depende de tu GPU)",
                    );
                    ui.checkbox(
                        &mut self.series_s,
                        "Perfil Series S: 1080p, menos memoria y algo más rápido",
                    );
                    ui.checkbox(
                        &mut self.ray_tracing,
                        "Trazado de rayos: interiores iluminados, un tercio más lento",
                    );
                });
            ui.add_space(8.0);
            match &self.gpu {
                Some(gpu) => ui.label(
                    RichText::new(format!(
                        "GPU: {}  ·  {}  ·  {:.1} GB",
                        gpu.name,
                        hyper30x_gpu::adapter::vendor_name(gpu.vendor),
                        gpu.memory_mb as f32 / 1024.0
                    ))
                    .color(MUTED),
                ),
                None => ui.label(
                    RichText::new("No encontré una GPU con Direct3D 12 nivel 12_0.").color(WARNING),
                ),
            };
        });
        card(ui, |ui| self.display_card(ui));
        card(ui, |ui| self.prepare_card(ui));
        card(ui, |ui| self.system_card(ui));
    }

    /// What the PC has that the title needs: memory, room on the system
    /// drive (the GPU driver's shader cache is there) and the preparation.
    fn system_card(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Estado del PC")
                .size(16.0)
                .strong()
                .color(TEXT),
        );
        ui.add_space(4.0);
        let row =
            |ui: &mut egui::Ui, good: bool, text: String| {
                ui.label(
                    RichText::new(format!("{}  {text}", if good { "✔" } else { "⚠" }))
                        .color(if good { OK } else { WARNING }),
                );
            };
        match self.memory {
            Some(bytes) => {
                let gb = crate::system::gb(bytes);
                let enough = !profile::low_memory(Some(bytes));
                row(
                    ui,
                    enough,
                    if enough {
                        format!("Memoria: {gb} GB")
                    } else if saves_memory(self.memory) {
                        format!(
                            "Memoria: {gb} GB. El emulador va en modo de poca memoria, pero el \
                             juego llega a usar más de 20 GB: cierra el navegador, los lanzadores \
                             de juegos y otros programas antes de jugar."
                        )
                    } else {
                        format!(
                            "Memoria: {gb} GB, con el modo de poca memoria apagado \
                             (HYPER30X_POCA_MEMORIA=0): al empezar la partida la GPU puede caerse."
                        )
                    },
                );
            }
            None => row(ui, false, "Memoria: no pude leerla".to_owned()),
        }
        if let Some(bytes) = self.system_free {
            let gb = crate::system::gb(bytes);
            let enough = bytes >= 10 << 30;
            let drive = crate::system::system_drive().display().to_string();
            let drive = drive.trim_end_matches('\\');
            row(
                ui,
                enough,
                if enough {
                    format!("Espacio libre en {drive} {gb} GB")
                } else {
                    format!(
                        "Espacio libre en {drive} {gb} GB. El driver de la GPU guarda ahí sus shaders: \
                         deja al menos 10 GB libres o la carga irá más lenta."
                    )
                },
            );
        }
        row(
            ui,
            self.prepared,
            if self.prepared {
                "Juego preparado con esta versión".to_owned()
            } else {
                "Juego sin preparar con esta versión: pulsa «Preparar shaders» (arriba)".to_owned()
            },
        );
        ui.add_space(6.0);
        if ui.add(secondary_button("Volver a mirar")).clicked() {
            self.memory = crate::system::memory();
            self.system_free = crate::system::free_space(&crate::system::system_drive());
            self.prepared = crate::system::prepared(&self.cache_dir);
        }
    }

    /// JUGAR, always in sight below the play page, with what happened last.
    fn play_bar(&mut self, ui: &mut egui::Ui) {
        let running = self.game.is_some();
        let is_title = matches!(self.title, Some(Ok(_)));
        let ready = is_title && !running && self.preparing.is_none();
        let text = RichText::new(if running { "EN MARCHA" } else { "▶  JUGAR" })
            .size(24.0)
            .strong()
            .color(if running { TEXT } else { BACKGROUND });
        let play = egui::Button::new(text)
            .min_size(vec2(280.0, 64.0))
            .fill(if running { VIOLET } else { ACCENT })
            .corner_radius(14);
        ui.horizontal(|ui| {
            if ui.add_enabled(ready, play).clicked() {
                self.launch();
            }
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.add_space(8.0);
                let hint = if self.preparing.is_some() {
                    Some("Espera a que termine la preparación.")
                } else if self.exe.is_none() {
                    Some("Primero elige el exe del juego.")
                } else if !is_title {
                    Some("Elige el exe del juego de Xbox para poder jugar.")
                } else {
                    None
                };
                if let Some(hint) = hint {
                    ui.label(RichText::new(hint).color(MUTED));
                }
                if let Some((text, failed)) = &self.status {
                    ui.label(RichText::new(text).color(if *failed { ERROR } else { OK }));
                }
                if let Some((code, report)) = self.crash.clone() {
                    ui.horizontal(|ui| {
                        if ui.add(secondary_button("Copiar informe")).clicked() {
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
                        let safe_retry =
                            crate::crash::is_gpu(code) && self.profile != Profile::Safe;
                        if safe_retry
                            && ui
                                .add_enabled(ready, primary_button("Reintentar en modo seguro"))
                                .clicked()
                        {
                            self.profile = Profile::Safe;
                            self.crash = None;
                            self.launch();
                        }
                    });
                }
            });
        });
    }

    fn display_card(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Pantalla").size(16.0).strong().color(TEXT));
        ui.add_space(4.0);
        ui.checkbox(
            &mut self.fullscreen,
            "Pantalla completa (en el juego, F11 o Alt+Enter la cambian)",
        );
        let screen = crate::display::screen();
        let auto = crate::display::output_for(Some("auto"), screen)
            .map_or("la del juego".to_owned(), |(w, h)| format!("{w}x{h}"));
        let label = |value: &str| match value {
            "auto" => format!("Automática ({auto})"),
            "3840x2160" => "3840x2160 (la de la consola)".to_owned(),
            "1280x720" | "1664x936" => format!("{value} (experimental)"),
            other => other.to_owned(),
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new("Resolución").color(TEXT));
            egui::ComboBox::from_id_salt("resolucion")
                .selected_text(label(&self.resolution))
                .width(240.0)
                .show_ui(ui, |ui| {
                    for value in [
                        "auto",
                        "1280x720",
                        "1664x936",
                        "1920x1080",
                        "2560x1440",
                        "3840x2160",
                    ] {
                        ui.selectable_value(&mut self.resolution, value.to_owned(), label(value));
                    }
                });
        });
        let screen = screen.map_or("?".to_owned(), |(w, h)| format!("{w}x{h}"));
        ui.label(
            RichText::new(format!(
                "Tu pantalla: {screen}. El juego dibuja a 2/3 de la resolución elegida: \
                 menos resolución, más FPS."
            ))
            .color(MUTED),
        );
    }

    fn prepare_card(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Preparar el juego")
                .size(16.0)
                .strong()
                .color(TEXT),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Traduce todos los shaders y crea los pipelines que ya usaste, para que la \
                 carga no se atasque. Una vez al instalar o actualizar Hyper30X o el driver \
                 de la GPU: unos minutos.",
            )
            .color(MUTED),
        );
        ui.add_space(6.0);
        let can =
            matches!(self.title, Some(Ok(_))) && self.preparing.is_none() && self.game.is_none();
        let text = if self.preparing.is_some() {
            "Preparando…"
        } else {
            "Preparar shaders"
        };
        if ui.add_enabled(can, secondary_button(text)).clicked() {
            self.prepare();
        }
    }

    fn keys(&mut self, ui: &mut egui::Ui) {
        title(
            ui,
            "Teclas",
            "Las de GTA V en PC. Haz clic en una tecla y pulsa la nueva; para un botón del ratón, \
             haz clic con él sobre la tecla. Clic derecho: vuelve a la de GTA V.",
        );
        let clashes = self.bindings.clashes();
        let clash_with = |id: &str| -> Vec<&'static str> {
            clashes
                .iter()
                .filter_map(|(a, b)| {
                    if a.id == id {
                        Some(b.label)
                    } else if b.id == id {
                        Some(a.label)
                    } else {
                        None
                    }
                })
                .collect()
        };
        for group in Group::ALL {
            let rows: Vec<(&'static Action, u8)> = self
                .bindings
                .iter()
                .filter(|(a, _)| a.group == group)
                .collect();
            card(ui, |ui| {
                ui.label(RichText::new(group.label()).size(16.0).strong().color(TEXT));
                ui.add_space(6.0);
                egui::Grid::new(group.label())
                    .num_columns(3)
                    .spacing([28.0, 6.0])
                    .show(ui, |ui| {
                        for (action, key) in rows {
                            ui.label(RichText::new(action.label).color(TEXT));
                            self.key_button(ui, action, key);
                            let others = clash_with(action.id);
                            if others.is_empty() {
                                ui.label("");
                            } else {
                                ui.label(RichText::new("⚠").color(WARNING))
                                    .on_hover_text(format!(
                                        "La misma tecla que: {}",
                                        others.join(", ")
                                    ));
                            }
                            ui.end_row();
                        }
                    });
            });
        }
        card(ui, |ui| {
            ui.label(RichText::new("Ratón").size(16.0).strong().color(TEXT));
            ui.add_space(6.0);
            ui.add(
                egui::Slider::new(&mut self.sensitivity, 0.2..=4.0)
                    .step_by(0.05)
                    .text("Sensibilidad"),
            );
            ui.checkbox(&mut self.invert_y, "Invertir el eje vertical");
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if self.listening.is_some() && ui.add(secondary_button("Cancelar")).clicked() {
                self.listening = None;
            }
            if ui
                .add_enabled(self.unsaved(), primary_button("Guardar"))
                .clicked()
            {
                self.save();
            }
            if ui.add(secondary_button("↺  Teclas de GTA V")).clicked() {
                self.bindings = Bindings::default();
                self.tell("Teclas de GTA V restauradas (falta guardar).", false);
            }
        });
        for warning in &self.warnings {
            ui.label(RichText::new(format!("⚠ {warning}")).color(WARNING));
        }
    }

    fn key_button(&mut self, ui: &mut egui::Ui, action: &'static Action, key: u8) {
        let listening = self
            .listening
            .as_ref()
            .is_some_and(|l| l.action == action.id);
        let text = if listening {
            RichText::new("Pulsa una tecla…").color(BACKGROUND).strong()
        } else {
            RichText::new(key_label(key)).color(if key == action.default { TEXT } else { ACCENT })
        };
        let button = egui::Button::new(text)
            .min_size(vec2(190.0, 30.0))
            .fill(if listening { ACCENT } else { CARD_HOVER })
            .corner_radius(8);
        let response = ui.add(button).on_hover_text(format!(
            "De GTA V: {}. Clic: cambiar · clic derecho: la de GTA V",
            key_label(action.default)
        ));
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
        title(ui, "Versiones", "Qué trae cada versión de Hyper30X.");
        for (i, release) in RELEASES.iter().enumerate() {
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("v{}", release.version))
                            .size(20.0)
                            .strong()
                            .color(ACCENT),
                    );
                    ui.label(RichText::new(release.title).size(18.0).strong().color(TEXT));
                    if i == 0 {
                        ui.label(
                            RichText::new("  INSTALADA  ")
                                .color(BACKGROUND)
                                .background_color(OK)
                                .strong(),
                        );
                    }
                });
                ui.label(RichText::new(release.date).color(MUTED));
                ui.add_space(4.0);
                for note in release.notes {
                    ui.label(RichText::new(format!("•  {note}")).color(TEXT));
                }
            });
        }
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        title(ui, "Ajustes", "Dónde guarda Hyper30X lo que necesita.");
        let rows = [
            (
                "Archivo de ajustes",
                self.settings_file.clone(),
                "Teclas, ratón y perfil.",
            ),
            (
                "Caché",
                Some(self.cache_dir.clone()),
                "Shaders y pipelines traducidos. Se puede borrar: se rehace.",
            ),
            (
                "Partidas",
                Some(self.data_dir.clone()),
                "Partidas guardadas y crashes.log. No la borres.",
            ),
        ];
        for (name, path, note) in rows {
            card(ui, |ui| {
                ui.label(RichText::new(name).size(16.0).strong().color(TEXT));
                match &path {
                    Some(path) => {
                        ui.label(RichText::new(path.display().to_string()).color(ACCENT));
                        ui.label(RichText::new(note).color(MUTED));
                        let folder = if path.extension().is_some() {
                            path.parent().map(PathBuf::from)
                        } else {
                            Some(path.clone())
                        };
                        if let Some(folder) = folder
                            && ui.add(secondary_button("Abrir carpeta")).clicked()
                        {
                            let _ = std::fs::create_dir_all(&folder);
                            if let Err(e) =
                                std::process::Command::new("explorer").arg(&folder).spawn()
                            {
                                self.tell(format!("No pude abrir {}: {e}", folder.display()), true);
                            }
                        }
                    }
                    None => {
                        ui.label(RichText::new("(sin carpeta de usuario)").color(WARNING));
                    }
                }
            });
        }
        card(ui, |ui| {
            ui.label(
                RichText::new("Para otro disco")
                    .size(16.0)
                    .strong()
                    .color(TEXT),
            );
            ui.label(
                RichText::new(
                    "Pon cache_dir y data_dir en [paths] del archivo de ajustes \
                     (ver hyper30x.example.toml) y vuelve a abrir Hyper30X.",
                )
                .color(MUTED),
            );
        });
    }
}

/// Whether a game started from here runs in the low-memory mode, as its own
/// process decides it ([`profile::saves_memory`]).
fn saves_memory(memory: Option<u64>) -> bool {
    let asked = std::env::var("HYPER30X_POCA_MEMORIA").ok();
    profile::saves_memory(memory, asked.as_deref())
}

/// Starts `Hyper30X.exe` again with what `args` adds, in a console of its
/// own titled Hyper30X (its log, and Enter to close it at the end).
fn in_console(args: impl FnOnce(&mut std::process::Command)) -> std::io::Result<Child> {
    let mut command = std::process::Command::new(std::env::current_exe()?);
    args(&mut command);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x10;
        command.creation_flags(CREATE_NEW_CONSOLE);
    }
    command.spawn()
}

/// The dark theme with the logo's colours.
fn style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = CARD;
    visuals.extreme_bg_color = Color32::from_rgb(0x08, 0x0C, 0x16);
    visuals.selection.bg_fill = VIOLET;
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.hyperlink_color = ACCENT;
    visuals.widgets.inactive.weak_bg_fill = CARD_HOVER;
    visuals.widgets.inactive.bg_fill = CARD_HOVER;
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2A, 0x36, 0x5A);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x2A, 0x36, 0x5A);
    visuals.widgets.active.weak_bg_fill = VIOLET;
    // Outlines, so radio buttons and boxes show on the cards.
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x46, 0x55, 0x80));
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
    ] {
        widget.corner_radius = CornerRadius::same(8);
    }
    ctx.set_visuals_of(egui::Theme::Dark, visuals);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = vec2(10.0, 8.0);
        style.spacing.button_padding = vec2(14.0, 6.0);
        style.spacing.slider_width = 260.0;
        style
            .text_styles
            .iter_mut()
            .for_each(|(_, font)| font.size += 1.5);
    });
}

fn title(ui: &mut egui::Ui, heading: &str, subtitle: &str) {
    ui.label(RichText::new(heading).size(30.0).strong().color(TEXT));
    ui.label(RichText::new(subtitle).color(MUTED));
    ui.add_space(14.0);
}

fn card(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(CARD)
        .corner_radius(14)
        .inner_margin(18.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
    ui.add_space(12.0);
}

fn primary_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).strong().color(BACKGROUND))
        .fill(ACCENT)
        .min_size(vec2(150.0, 36.0))
        .corner_radius(10)
}

fn secondary_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).color(TEXT))
        .fill(CARD_HOVER)
        .min_size(vec2(150.0, 36.0))
        .corner_radius(10)
}

/// Draws the logo in a `size` square at the cursor.
fn draw_logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    let scale = size / 256.0;
    let at = |(x, y): (f32, f32)| Pos2::new(rect.left() + x * scale, rect.top() + y * scale);
    let rgb = |[r, g, b]: [u8; 3]| Color32::from_rgb(r, g, b);
    let painter = ui.painter();
    // The ring: a fan with the gradient on its corners.
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(at((128.0, 128.0)), rgb(logo::ring(128.0, 128.0)));
    for &(x, y) in logo::OUTER {
        mesh.colored_vertex(at((x, y)), rgb(logo::ring(x, y)));
    }
    let n = logo::OUTER.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(egui::Shape::mesh(mesh));
    painter.add(egui::Shape::convex_polygon(
        logo::INNER.iter().map(|&p| at(p)).collect(),
        rgb(logo::DARK),
        Stroke::NONE,
    ));
    for polygon in logo::GLYPH {
        let mut mesh = egui::Mesh::default();
        for &(x, y) in *polygon {
            mesh.colored_vertex(at((x, y)), rgb(logo::light(y)));
        }
        for i in 1..polygon.len() as u32 - 1 {
            mesh.add_triangle(0, i, i + 1);
        }
        painter.add(egui::Shape::mesh(mesh));
    }
}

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
