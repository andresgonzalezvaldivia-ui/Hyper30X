//! Ajustes: every setting, by category (General, Juego, Pantalla, Mando,
//! Perfil, Personalización, Almacenamiento, Sistema, Sonido). The categories
//! on the left, their lines on the right: A changes the one with the focus,
//! or does what it says.

use std::sync::mpsc::Receiver;

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Vec2, vec2};

use super::super::gamepad::Press;
use super::super::i18n::{self, tr, trf};
use super::super::sounds::Sound;
use super::super::theme::{self, MUTED, OK, TEXT, WARNING};
use super::icons::{self, Icon};
use super::motion::Spot;
use super::{Ask, Launcher, Screen, accent_of, clock, dialog, hints, nav, page_time};
use crate::consola::{Accent, Background, SoundPrefs};
use crate::profile::Profile;

/// A line of the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Item {
    Language,
    OpenBig,
    GamePage,
    CloseList,
    Desktop,
    Engine,
    Performance,
    Resolution,
    SeriesS,
    Prepare,
    Optimize,
    RayTracing,
    MoreFps,
    MotionBlur,
    Fullscreen,
    FpsCounter,
    Controller,
    GuideButton,
    GuideCombo,
    GuideKey,
    CaptureKey,
    GameBar,
    OtherEngines,
    Name,
    Picture,
    Account,
    Color,
    Backdrop,
    DataDir,
    CacheDir,
    CacheSize,
    ClearCache,
    Version,
    News,
    Quit,
    SoundsOn,
    Volume,
}

/// The name of this version, in gold after its number.
const EDITION: &str = "Gold Edition";

/// The categories: their name, icon and lines.
pub(super) const CATEGORIES: [(usize, &str, Icon, &[Item]); 9] = [
    (
        0,
        "General",
        Icon::Gear,
        &[
            Item::Language,
            Item::OpenBig,
            Item::GamePage,
            Item::CloseList,
            Item::Desktop,
        ],
    ),
    (
        1,
        "Juego",
        Icon::Pad,
        &[
            Item::Engine,
            Item::Performance,
            Item::Resolution,
            Item::SeriesS,
            Item::Prepare,
            Item::Optimize,
            Item::RayTracing,
            Item::MoreFps,
            Item::MotionBlur,
        ],
    ),
    (
        2,
        "Pantalla",
        Icon::Chart,
        &[Item::Fullscreen, Item::FpsCounter],
    ),
    (
        3,
        "Mando",
        Icon::Pad,
        &[
            Item::Controller,
            Item::GuideButton,
            Item::GuideCombo,
            Item::GuideKey,
            Item::CaptureKey,
            Item::GameBar,
            Item::OtherEngines,
        ],
    ),
    (
        4,
        "Perfil",
        Icon::User,
        &[Item::Name, Item::Picture, Item::Account],
    ),
    (
        5,
        "Personalización",
        Icon::Brush,
        &[Item::Color, Item::Backdrop],
    ),
    (
        6,
        "Almacenamiento",
        Icon::Folder,
        &[
            Item::DataDir,
            Item::CacheDir,
            Item::CacheSize,
            Item::ClearCache,
        ],
    ),
    (
        7,
        "Sistema",
        Icon::Bell,
        &[Item::Version, Item::News, Item::Quit],
    ),
    (8, "Sonido", Icon::Speaker, &[Item::SoundsOn, Item::Volume]),
];

/// The kinds of the launcher's cache, one folder each.
const CACHE_KINDS: [(&str, &str); 4] = [
    ("shaders", "Shaders"),
    ("pipelines", "Pipelines"),
    ("images", "Imágenes"),
    ("motores", "Motores"),
];

/// The page's own state, kept while Big Picture is open.
#[derive(Debug, Default)]
pub(super) struct SettingsState {
    category: usize,
    /// The focus is on the lines (else on the categories).
    in_lines: bool,
    line: usize,
    /// Whether the Game Bar opens with the centre button, read once.
    game_bar: Option<bool>,
    /// The cache's sizes, being measured, then measured.
    measuring: Option<Receiver<Vec<u64>>>,
    sizes: Option<Vec<u64>>,
}

impl SettingsState {
    /// Opens on Personalización (the home's card).
    pub(super) fn personalize(&mut self) {
        self.show_category(5);
    }

    /// Opens on the category `index`, its first line with the focus.
    pub(super) fn show_category(&mut self, index: usize) {
        self.category = index.min(CATEGORIES.len() - 1);
        self.in_lines = true;
        self.line = 0;
    }
}

/// Whether Windows opens the Game Bar with the controller's centre button:
/// its switch (`UseNexusForGameBarEnabled`) off is 0, unset or else on.
pub(super) fn game_bar_on(value: Option<u32>) -> bool {
    value != Some(0)
}

/// The Game Bar's switch in the registry, if set.
#[cfg(windows)]
fn game_bar_switch() -> Option<u32> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, value) = (
        wide("Software\\Microsoft\\GameBar"),
        wide("UseNexusForGameBarEnabled"),
    );
    let mut data = 0u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: terminated wide strings and room for a DWORD, all living
    // through the call.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    (read == 0).then_some(data)
}

#[cfg(not(windows))]
fn game_bar_switch() -> Option<u32> {
    None
}

/// What a folder's files weigh.
fn dir_size(dir: &std::path::Path) -> u64 {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

/// `bytes` as "1,8 GB" or "239 MB" (a dot in English).
fn size_label(bytes: u64) -> String {
    let gb = bytes as f64 / f64::from(1u32 << 30);
    let text = if gb >= 1.0 {
        format!("{gb:.1} GB")
    } else {
        format!("{:.0} MB", bytes as f64 / f64::from(1u32 << 20))
    };
    if i18n::current() == i18n::Lang::Es {
        text.replace('.', ",")
    } else {
        text
    }
}

/// The folders "Borrar la caché" deletes: each kind's, but the other
/// engines' when the cache and the data are one folder (their saves are in
/// it).
fn folders_to_clear(
    cache_dir: &std::path::Path,
    data_dir: &std::path::Path,
) -> Vec<std::path::PathBuf> {
    let one = match (
        std::fs::canonicalize(cache_dir),
        std::fs::canonicalize(data_dir),
    ) {
        (Ok(cache), Ok(data)) => cache == data,
        _ => cache_dir == data_dir,
    };
    CACHE_KINDS
        .iter()
        .filter(|(folder, _)| !(one && *folder == "motores"))
        .map(|(folder, _)| cache_dir.join(folder))
        .collect()
}

/// F1 to F12, the next after `from` that neither the key map, the other
/// key, F2 (on foot / vehicle), F3 (the FPS counter) nor F11 (full screen)
/// use.
fn next_free_key(from: u8, other: u8, bound: &[u8]) -> u8 {
    const GAMES: [u8; 3] = [0x71, 0x72, 0x7A];
    (1..=12u8)
        .map(|step| 0x70 + (from.saturating_sub(0x70) + step) % 12)
        .find(|vk| *vk != other && !GAMES.contains(vk) && !bound.contains(vk))
        .unwrap_or(from)
}

impl Launcher {
    /// A line's name, what it says, its value and the value's colour.
    fn item_text(&self, item: Item) -> (&'static str, String, String, Color32) {
        let yes_no = |on: bool| tr(if on { "Sí" } else { "No" }).to_owned();
        let key = |vk: u8| hyper30x_core::keys::key_label(vk);
        let state = &self.big.settings;
        let (name, detail, value, color): (&str, &str, String, Color32) = match item {
            Item::Language => (
                "Idioma",
                "El de todo Hyper30X",
                (if self.language == i18n::Lang::Es {
                    "Español"
                } else {
                    "English"
                })
                .to_owned(),
                MUTED,
            ),
            Item::OpenBig => (
                "Abrir en Big Picture",
                "Al abrir Hyper30X",
                yes_no(self.start_big),
                MUTED,
            ),
            Item::GamePage => (
                "Al elegir un juego",
                "Qué hace A sobre un juego",
                tr(if self.consola.ui.pagina_del_juego {
                    "Abrir su página"
                } else {
                    "Jugar directo"
                })
                .to_owned(),
                MUTED,
            ),
            Item::CloseList => (
                "Programas que se cierran al jugar",
                "Se cambian en la ventana de escritorio",
                trf("{n} programas", &[("n", &self.close_list.len())]),
                MUTED,
            ),
            Item::Desktop => (
                "Ventana de escritorio",
                "Hyper30X en una ventana normal",
                String::new(),
                MUTED,
            ),
            Item::Engine => (
                "Motor",
                "Con qué emulador corre el juego",
                self.engine.name.to_owned(),
                MUTED,
            ),
            Item::Performance if crate::engines::has_extra_threads(self.engine) => (
                "Hilos extra",
                "Más FPS, a veces a tirones",
                yes_no(self.extra_threads),
                MUTED,
            ),
            Item::Performance => (
                "Rendimiento",
                "Más FPS o más calidad",
                self.of_classic(tr(super::super::profile_label(self.profile)).to_owned()),
                MUTED,
            ),
            Item::Resolution => (
                "Resolución",
                "A qué tamaño se dibuja",
                if self.resolution == "auto" {
                    trf("Auto: {what}", &[("what", &self.effective_resolution())])
                } else {
                    self.effective_resolution()
                },
                MUTED,
            ),
            Item::SeriesS => (
                "Series S",
                "Pide menos a la GPU",
                yes_no(self.series_s),
                MUTED,
            ),
            Item::Prepare => {
                let ready = self
                    .current_title_id()
                    .is_some_and(|id| self.ready_to_play(id));
                (
                    "Preparar juego",
                    "Crea sus shaders antes de jugar",
                    tr(if self.preparing_any() {
                        "Preparando…"
                    } else if ready {
                        "Listo"
                    } else {
                        "Sin preparar"
                    })
                    .to_owned(),
                    if ready { OK } else { WARNING },
                )
            }
            Item::Optimize => {
                let on = self.is_recommended();
                (
                    "Optimizar",
                    "Los ajustes medidos para tu PC",
                    tr(if on { "En uso" } else { "Aplicar" }).to_owned(),
                    if on { OK } else { WARNING },
                )
            }
            Item::RayTracing if crate::engines::always_traces_rays(self.engine) => (
                "Trazado de rayos",
                "Este motor lo usa siempre.",
                tr("Siempre").to_owned(),
                MUTED,
            ),
            Item::RayTracing => (
                "Trazado de rayos",
                "Luz más real, un tercio más lento",
                yes_no(self.ray_tracing),
                MUTED,
            ),
            Item::MoreFps => (
                "Más FPS",
                "Pasar de 30 FPS",
                yes_no(self.unlocked_fps),
                MUTED,
            ),
            Item::MotionBlur => (
                "Desenfoque de movimiento",
                "El del propio juego",
                self.of_classic(yes_no(self.motion_blur)),
                MUTED,
            ),
            Item::Fullscreen => (
                "Pantalla completa",
                "F11 lo cambia en el juego",
                yes_no(self.fullscreen),
                MUTED,
            ),
            Item::FpsCounter => (
                "Contador de FPS",
                "F3 lo oculta en el juego",
                yes_no(self.fps_counter),
                MUTED,
            ),
            Item::Controller => (
                "Usar el mando",
                "Un mando de Xbox conectado juega",
                yes_no(self.controller),
                MUTED,
            ),
            Item::GuideButton => (
                "Guía con el botón central",
                "El botón del centro del mando",
                yes_no(self.consola.pad.guia_boton_central),
                MUTED,
            ),
            Item::GuideCombo => (
                "Guía con Atrás + Menú",
                "Mantenidos un momento",
                yes_no(self.consola.pad.guia_atras_menu),
                MUTED,
            ),
            Item::GuideKey => (
                "Tecla de la guía",
                "En el teclado",
                key(self.consola.pad.tecla_guia),
                MUTED,
            ),
            Item::CaptureKey => (
                "Tecla de captura",
                "En el teclado",
                key(self.consola.pad.tecla_captura),
                MUTED,
            ),
            Item::GameBar => {
                let on = state.game_bar.unwrap_or(true);
                (
                    "Game Bar de Windows",
                    "Windows la abre con el botón central: apágalo para que abra la guía",
                    tr(if on {
                        "Encendida: abrir Configuración"
                    } else {
                        "Apagada"
                    })
                    .to_owned(),
                    if on { WARNING } else { OK },
                )
            }
            Item::OtherEngines => (
                "Motores de otros autores",
                "La guía se ve, pero el juego también recibe lo que pulses y no sabe tu nombre",
                String::new(),
                MUTED,
            ),
            Item::Name => (
                "Nombre",
                "El que ven los juegos",
                self.consola.player.nombre.clone(),
                MUTED,
            ),
            Item::Picture => (
                "Imagen",
                "La del perfil",
                tr(if self.consola.player.imagen.is_some() {
                    "Elegida"
                } else {
                    "La inicial"
                })
                .to_owned(),
                MUTED,
            ),
            Item::Account => (
                "Cuenta",
                "La que usaste para entrar",
                self.gate.who().map_or_else(
                    || tr("Esta copia no la pide").to_owned(),
                    |account| format!("{} · {}", account.name, account.maker.name()),
                ),
                MUTED,
            ),
            Item::Color => (
                "Color",
                "El del marco de lo elegido",
                tr(match self.consola.player.color {
                    Accent::Azul => "Azul",
                    Accent::Verde => "Verde",
                    Accent::Rojo => "Rojo",
                    Accent::Naranja => "Naranja",
                    Accent::Morado => "Morado",
                    Accent::Rosa => "Rosa",
                    Accent::Cian => "Cian",
                    Accent::Blanco => "Blanco",
                })
                .to_owned(),
                accent_of(&self.consola),
            ),
            Item::Backdrop => (
                "Fondo del inicio",
                "Detrás de los juegos",
                tr(match self.consola.player.fondo {
                    Background::Arte => "Arte del juego",
                    Background::Color => "Color liso",
                    Background::Imagen => "Imagen propia",
                })
                .to_owned(),
                MUTED,
            ),
            Item::DataDir => (
                "Carpeta de datos",
                "Partidas, consola.toml y capturas",
                nav::ellipsize(&self.data_dir.display().to_string(), 40),
                MUTED,
            ),
            Item::CacheDir => (
                "Carpeta de caché",
                "Lo que Hyper30X crea de los juegos",
                nav::ellipsize(&self.cache_dir.display().to_string(), 40),
                MUTED,
            ),
            Item::CacheSize => (
                "Lo que ocupa la caché",
                "Compartida por todos los juegos",
                match &state.sizes {
                    Some(sizes) => CACHE_KINDS
                        .iter()
                        .zip(sizes)
                        .map(|((_, label), &bytes)| format!("{} {}", tr(label), size_label(bytes)))
                        .collect::<Vec<_>>()
                        .join(" · "),
                    None => tr("Midiendo…").to_owned(),
                },
                MUTED,
            ),
            Item::ClearCache => (
                "Borrar la caché",
                "El próximo arranque será lento",
                String::new(),
                WARNING,
            ),
            Item::Version => (
                "Versión",
                "Hyper30X",
                env!("CARGO_PKG_VERSION").to_owned(),
                MUTED,
            ),
            Item::News => (
                "Novedades",
                "Lo que trae cada versión",
                String::new(),
                MUTED,
            ),
            Item::Quit => (
                "Salir de Hyper30X",
                "Cierra el lanzador",
                String::new(),
                MUTED,
            ),
            Item::SoundsOn => (
                "Sonidos de la interfaz",
                "Al moverte, elegir y volver",
                yes_no(self.consola.sound.activados),
                MUTED,
            ),
            Item::Volume => (
                "Volumen",
                "Izquierda y derecha lo cambian",
                format!("{} %", self.consola.sound.volume()),
                MUTED,
            ),
        };
        (name, tr(detail).to_owned(), value, color)
    }

    /// New sound settings: kept, heard at once, and a sample of them (A's
    /// own sound, at the new volume). The same ones again do nothing.
    fn set_sound(&mut self, prefs: SoundPrefs) {
        if prefs == self.consola.sound {
            return;
        }
        self.consola.sound = prefs;
        self.save_console();
        self.apply_sound_prefs();
        self.big.frame_sound = Some(Sound::Choose);
    }

    /// A on a line.
    fn item_activate(&mut self, item: Item, ctx: &egui::Context) {
        match item {
            Item::Language => {
                self.language = match self.language {
                    i18n::Lang::Es => i18n::Lang::En,
                    i18n::Lang::En => i18n::Lang::Es,
                };
                i18n::set(self.language);
                self.save();
            }
            Item::OpenBig => {
                self.start_big = !self.start_big;
                self.save();
            }
            Item::GamePage => {
                self.consola.ui.pagina_del_juego = !self.consola.ui.pagina_del_juego;
                self.save_console();
            }
            Item::SoundsOn => {
                let prefs = self.consola.sound;
                self.set_sound(SoundPrefs {
                    activados: !prefs.activados,
                    ..prefs
                });
            }
            Item::Volume => {
                // Up by ten, and from 100 round to 0.
                let prefs = self.consola.sound;
                self.set_sound(if prefs.volume() >= 100 {
                    SoundPrefs {
                        volumen: 0,
                        ..prefs
                    }
                } else {
                    prefs.louder()
                });
            }
            Item::CloseList
            | Item::OtherEngines
            | Item::DataDir
            | Item::CacheDir
            | Item::CacheSize
            | Item::Version => {}
            Item::Desktop => self.set_mode(super::super::Mode::Desktop, ctx),
            Item::Engine => {
                let vendor = self.gpu.as_ref().map(|g| g.vendor);
                let usable: Vec<&'static crate::engines::Engine> = crate::engines::choices()
                    .filter(|e| e.builtin || crate::engines::installed(e))
                    .filter(|e| crate::engines::suits(e, vendor) || e.builtin)
                    .collect();
                let at = usable
                    .iter()
                    .position(|e| e.id == self.engine.id)
                    .unwrap_or(0);
                if let Some(next) = usable.get((at + 1) % usable.len().max(1)) {
                    self.engine = next;
                    self.save();
                }
            }
            Item::Performance if crate::engines::has_extra_threads(self.engine) => {
                self.extra_threads = !self.extra_threads;
                self.save();
            }
            Item::Performance | Item::MotionBlur if !self.engine.builtin => {
                self.tell("Solo en Hyper clásico: este motor tiene los suyos.", false);
            }
            Item::Performance => {
                self.profile = match self.profile {
                    Profile::Fast => Profile::Ultra,
                    Profile::Ultra => Profile::Safe,
                    Profile::Safe => Profile::Fast,
                };
                self.save();
            }
            Item::Resolution => {
                let resolutions = super::super::RESOLUTIONS;
                let at = resolutions
                    .iter()
                    .position(|r| *r == self.resolution)
                    .unwrap_or(0);
                self.resolution = resolutions[(at + 1) % resolutions.len()].to_owned();
                self.save();
            }
            Item::SeriesS => {
                self.series_s = !self.series_s;
                self.save();
            }
            Item::Prepare => self.prepare_chosen(),
            Item::Optimize => {
                if !self.is_recommended() {
                    self.apply_recommended();
                }
            }
            Item::RayTracing if crate::engines::always_traces_rays(self.engine) => {
                self.tell("Este motor lo usa siempre.", false);
            }
            Item::RayTracing => {
                self.ray_tracing = !self.ray_tracing;
                self.save();
            }
            Item::MoreFps => {
                self.unlocked_fps = !self.unlocked_fps;
                self.save();
            }
            Item::MotionBlur => {
                self.motion_blur = !self.motion_blur;
                self.save();
            }
            Item::Fullscreen => {
                self.fullscreen = !self.fullscreen;
                self.save();
            }
            Item::FpsCounter => {
                self.fps_counter = !self.fps_counter;
                self.save();
            }
            Item::Controller => {
                self.controller = !self.controller;
                self.save();
            }
            Item::GuideButton => {
                self.consola.pad.guia_boton_central = !self.consola.pad.guia_boton_central;
                self.save_console();
            }
            Item::GuideCombo => {
                self.consola.pad.guia_atras_menu = !self.consola.pad.guia_atras_menu;
                self.save_console();
            }
            Item::GuideKey | Item::CaptureKey => {
                let bound: Vec<u8> = self.bindings.iter().map(|(_, vk)| vk).collect();
                let pad = &mut self.consola.pad;
                if item == Item::GuideKey {
                    pad.tecla_guia = next_free_key(pad.tecla_guia, pad.tecla_captura, &bound);
                } else {
                    pad.tecla_captura = next_free_key(pad.tecla_captura, pad.tecla_guia, &bound);
                }
                self.save_console();
            }
            Item::GameBar => {
                let _ = std::process::Command::new("explorer.exe")
                    .arg("ms-settings:gaming-gamebar")
                    .spawn();
                // Read again when the page shows next.
                self.big.settings.game_bar = None;
            }
            Item::Name => self.big.open(Screen::Player),
            Item::Picture => self.choose_avatar(),
            Item::Account => {
                if let Some(account) = self.gate.who() {
                    self.big.dialog = Some((
                        dialog::Confirm::new(
                            tr("¿Salir de tu cuenta?"),
                            trf(
                                "Has entrado con {maker} como {name}. Para volver a usar Hyper30X \
                                 tendrás que entrar otra vez.",
                                &[("maker", &account.maker.name()), ("name", &account.name)],
                            ),
                            tr("Salir de la cuenta"),
                        ),
                        Ask::SignOut,
                    ));
                }
            }
            Item::Color => {
                let at = Accent::ALL
                    .iter()
                    .position(|a| *a == self.consola.player.color)
                    .unwrap_or(0);
                self.consola.player.color = Accent::ALL[(at + 1) % Accent::ALL.len()];
                self.save_console();
            }
            Item::Backdrop => {
                let player = &mut self.consola.player;
                player.fondo = match player.fondo {
                    Background::Arte => Background::Color,
                    Background::Color => match crate::pick_image() {
                        Ok(Some(picture)) => {
                            player.imagen_fondo = Some(picture);
                            Background::Imagen
                        }
                        _ => Background::Arte,
                    },
                    Background::Imagen => Background::Arte,
                };
                self.save_console();
            }
            Item::ClearCache => {
                self.big.dialog = Some((
                    dialog::Confirm::new(
                        tr("¿Borrar la caché?"),
                        tr("El próximo arranque será lento y tendrás que preparar otra vez."),
                        tr("Borrar"),
                    ),
                    Ask::ClearCache,
                ));
            }
            Item::News => {
                self.page = super::super::Page::Releases;
                self.set_mode(super::super::Mode::Desktop, ctx);
            }
            Item::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    /// A yes to clearing the cache: its four folders and the preparation's
    /// marker, only inside the cache folder; the games are to prepare again.
    pub(super) fn clear_cache(&mut self) {
        if self.game.is_some() || self.preparing_any() {
            self.tell("Cierra el juego antes de borrar la caché.", true);
            return;
        }
        for dir in folders_to_clear(&self.cache_dir, &self.data_dir) {
            if dir.is_dir() {
                let _ = std::fs::remove_dir_all(&dir);
            }
        }
        let _ = std::fs::remove_file(crate::system::prepared_marker(&self.cache_dir));
        self.prepared = false;
        for game in &mut self.consola.games {
            game.preparado = None;
        }
        self.save_console();
        self.big.settings.sizes = None;
        self.tell("Caché borrada: prepara los juegos otra vez.", false);
    }

    /// Ajustes, the whole window.
    pub(super) fn settings_page(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
    ) {
        // What is read apart: the Game Bar's switch, the cache's sizes.
        if self.big.settings.game_bar.is_none() {
            self.big.settings.game_bar = Some(game_bar_on(game_bar_switch()));
        }
        if self.big.settings.sizes.is_none() && self.big.settings.measuring.is_none() {
            let (send, receive) = std::sync::mpsc::channel();
            let cache = self.cache_dir.clone();
            let repaint = ui.ctx().clone();
            std::thread::spawn(move || {
                let sizes = CACHE_KINDS
                    .iter()
                    .map(|(f, _)| dir_size(&cache.join(f)))
                    .collect();
                let _ = send.send(sizes);
                repaint.request_repaint();
            });
            self.big.settings.measuring = Some(receive);
        }
        if let Some(receive) = &self.big.settings.measuring
            && let Ok(sizes) = receive.try_recv()
        {
            self.big.settings.sizes = Some(sizes);
            self.big.settings.measuring = None;
        }
        let ctx = ui.ctx().clone();
        for &press in presses {
            let state = &mut self.big.settings;
            let items = CATEGORIES[state.category].3;
            match press {
                Press::Back if state.in_lines => state.in_lines = false,
                Press::Back => {
                    self.big.go_back();
                    return;
                }
                Press::Lb => {
                    state.category = state.category.saturating_sub(1);
                    state.line = 0;
                }
                Press::Rb => {
                    state.category = (state.category + 1).min(CATEGORIES.len() - 1);
                    state.line = 0;
                }
                Press::Up if state.in_lines => state.line = state.line.saturating_sub(1),
                Press::Down if state.in_lines => state.line = (state.line + 1).min(items.len() - 1),
                Press::Up => {
                    state.category = state.category.saturating_sub(1);
                    state.line = 0;
                }
                Press::Down => {
                    state.category = (state.category + 1).min(CATEGORIES.len() - 1);
                    state.line = 0;
                }
                Press::Right | Press::Accept if !state.in_lines => state.in_lines = true,
                // On Volumen, left and right change it (B goes back).
                Press::Left | Press::Right
                    if state.in_lines && items.get(state.line) == Some(&Item::Volume) =>
                {
                    let prefs = self.consola.sound;
                    self.set_sound(if press == Press::Right {
                        prefs.louder()
                    } else {
                        prefs.quieter()
                    });
                }
                Press::Left if state.in_lines => state.in_lines = false,
                Press::Accept => {
                    let item = items[state.line.min(items.len() - 1)];
                    self.item_activate(item, &ctx);
                }
                _ => {}
            }
        }
        let h = rect.height();
        let w = rect.width();
        let margin = 0.042 * w;
        let now = page_time(ui);
        let painter = ui.painter().clone();
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.045 * h),
            Align2::LEFT_TOP,
            tr("Ajustes"),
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
        let state = &self.big.settings;
        let (category, in_lines, line) = (state.category, state.in_lines, state.line);
        for (i, &(_, label, icon, _)) in CATEGORIES.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(
                    rect.left() + margin,
                    rect.top() + 0.13 * h + i as f32 * 0.06 * h,
                ),
                vec2(0.2 * w, 0.052 * h),
            );
            let selected = i == category;
            if selected {
                painter.rect_filled(
                    r,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x2C, 0x2F, 0x36),
                );
            }
            if selected && !in_lines {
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
                    Pos2::new(r.left() + 0.012 * h, r.center().y - 0.012 * h),
                    Vec2::splat(0.024 * h),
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
        let left = rect.left() + margin + 0.22 * w;
        let right = rect.right() - margin;
        painter.text(
            Pos2::new(left, rect.top() + 0.1 * h),
            Align2::LEFT_TOP,
            tr(CATEGORIES[category].1),
            theme::regular(0.018 * h),
            MUTED,
        );
        let items = CATEGORIES[category].3;
        for (i, &item) in items.iter().enumerate() {
            let (name, detail, value, color) = self.item_text(item);
            let r = Rect::from_min_size(
                Pos2::new(left, rect.top() + 0.13 * h + i as f32 * 0.075 * h),
                vec2(right - left, 0.066 * h),
            );
            painter.rect_filled(
                r,
                CornerRadius::same(4),
                Color32::from_rgb(0x1E, 0x20, 0x24),
            );
            if in_lines && i == line {
                self.big.aim(
                    Spot {
                        rect: r,
                        round: 4.0,
                    },
                    now,
                );
            }
            painter.text(
                Pos2::new(r.left() + 0.018 * h, r.center().y - 0.001 * h),
                Align2::LEFT_BOTTOM,
                tr(name),
                theme::regular(0.02 * h),
                TEXT,
            );
            painter.text(
                Pos2::new(r.left() + 0.018 * h, r.center().y + 0.002 * h),
                Align2::LEFT_TOP,
                nav::ellipsize(&detail, 80),
                theme::regular(0.015 * h),
                MUTED,
            );
            // The version's name goes after its number, in gold.
            let mut end = r.right() - 0.018 * h;
            if item == Item::Version {
                let name = painter.text(
                    Pos2::new(end, r.center().y),
                    Align2::RIGHT_CENTER,
                    EDITION,
                    theme::semibold(0.018 * h),
                    theme::GOLD,
                );
                end = name.left() - 0.008 * h;
            }
            painter.text(
                Pos2::new(end, r.center().y),
                Align2::RIGHT_CENTER,
                value,
                theme::regular(0.018 * h),
                color,
            );
        }
        hints(
            &painter,
            rect,
            s,
            self.big.pad.connected(),
            &[
                ("A", "Enter", "Cambiar"),
                ("LB RB", "RePág AvPág", "Categoría"),
                ("B", "Esc", "Volver"),
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_bar_counts_as_on_unless_its_switch_is_0() {
        assert!(game_bar_on(None));
        assert!(!game_bar_on(Some(0)));
        assert!(game_bar_on(Some(1)));
    }

    #[test]
    fn the_guide_key_skips_the_games_own_keys() {
        // From F1: F2 (on foot / vehicle) and F3 (the counter) are the game's.
        assert_eq!(next_free_key(0x70, 0x7B, &[]), 0x73);
        // From F10: F11 is full screen and F12 the other key, so F1.
        assert_eq!(next_free_key(0x79, 0x7B, &[]), 0x70);
        // A key of the key map is skipped too.
        assert_eq!(next_free_key(0x70, 0x7B, &[0x73]), 0x74);
    }

    #[test]
    fn clearing_the_cache_keeps_the_engines_saves_when_both_folders_are_one() {
        let dir = tempfile::tempdir().unwrap();
        let (cache, data) = (dir.path().join("cache"), dir.path().join("data"));
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        let apart = folders_to_clear(&cache, &data);
        assert_eq!(apart.len(), CACHE_KINDS.len());
        assert!(apart.contains(&cache.join("motores")));
        // One folder for both: the other engines keep their saves in it.
        let one = folders_to_clear(&cache, &cache);
        assert_eq!(one.len(), CACHE_KINDS.len() - 1);
        assert!(!one.contains(&cache.join("motores")));
    }

    #[test]
    fn the_new_lines_have_their_place() {
        let sound = CATEGORIES.iter().find(|c| c.1 == "Sonido").unwrap();
        assert_eq!(sound.3, &[Item::SoundsOn, Item::Volume]);
        assert!(CATEGORIES[0].3.contains(&Item::GamePage));
        let all: Vec<Item> = CATEGORIES
            .iter()
            .flat_map(|c| c.3.iter().copied())
            .collect();
        for item in &all {
            assert_eq!(all.iter().filter(|i| *i == item).count(), 1, "{item:?}");
        }
    }

    #[test]
    fn every_category_has_lines_and_no_line_is_twice() {
        let mut seen = std::collections::HashSet::new();
        for (_, _, _, items) in CATEGORIES {
            assert!(!items.is_empty());
            for item in items {
                assert!(seen.insert(*item), "{item:?} twice");
            }
        }
    }
}
