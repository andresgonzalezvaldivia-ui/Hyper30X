//! The engines the game can run on (the launcher's Motor page): Hyper AMD,
//! born of larp, and Hyper NVIDIA, of vodka; the Hyper of before 1.5.0,
//! inside this program; and builds of other authors' engines. All but that
//! one are bundled beside it (`motores\<id>\<its program>`) and started the
//! way their authors start them: LarpCity's larp (its package's
//! `launch.ps1`), its forks MiniXS (its own `play`) and vodka (its README's
//! command), TrustNo1's Darner (its own `play`), eikkapine's victory-amd (its
//! launcher's settings for the PC, `release/VIctory.ps1`) and Belobug's (its
//! `scripts/play.ps1`). Each keeps its cache and saves in folders of its own
//! under Hyper30X's (`motores\<id>`), apart from Hyper's and from each
//! other.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use hyper30x_gpu::adapter::{AMD, NVIDIA};

use crate::engine_keys;

/// The cards an engine is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cards {
    Amd,
    Nvidia,
    /// Both.
    Any,
}

pub struct Engine {
    /// Its name in the config file (`[lanzador].motor`).
    pub id: &'static str,
    pub name: &'static str,
    pub author: &'static str,
    /// The release or commit bundled.
    pub version: &'static str,
    pub cards: Cards,
    /// What it is, in Spanish (the launcher translates it).
    pub about: &'static str,
    /// Where its source is.
    pub source: &'static str,
    /// Hyper30X's own: no folder of its own.
    pub builtin: bool,
    /// Its program in `motores\<id>` (empty for Hyper's own).
    pub program: &'static str,
    /// Keys it uses itself (virtual-key codes): the launcher does not take
    /// them (the guide's, the capture's) while it runs.
    pub own_keys: &'static [u8],
    /// It loads the mods in `motores\mods`.
    pub mods: bool,
}

/// What larp and vodka use themselves: F5 on foot, F6 the mouse, F7 first
/// person, F8 the car's camera, F9 their panel, F10 their menu.
const LARP_KEYS: &[u8] = &[0x74, 0x75, 0x76, 0x77, 0x78, 0x79];

pub const ENGINES: &[Engine] = &[
    Engine {
        id: "hyper-amd",
        name: "Hyper AMD",
        author: "Hyper30X, sobre larp de LarpCity",
        version: env!("CARGO_PKG_VERSION"),
        cards: Cards::Amd,
        about: "El de Hyper30X para Radeon RX 6000 o más nueva: el larp AMD de LarpCity con decenas de mejoras posteriores a su versión 1.3.1. Trae las teclas de PC de GTA V, carga los mods y siempre usa trazado de rayos; F10 abre su menú en el juego.",
        source: "https://github.com/andresgonzalezvaldivia-ui/Hyper30X/tree/motor/hyper-amd",
        builtin: false,
        program: "larp.exe",
        own_keys: LARP_KEYS,
        mods: true,
    },
    Engine {
        id: "hyper-nvidia",
        name: "Hyper NVIDIA",
        author: "Hyper30X, sobre vodka de skuza",
        version: env!("CARGO_PKG_VERSION"),
        cards: Cards::Nvidia,
        about: "El de Hyper30X para GeForce RTX: el vodka de skuza con mejoras de larp que le faltaban. Carga los mods; F10 abre su menú en el juego. Necesita Direct3D 12 Agility, de Microsoft. Sin probar en una NVIDIA.",
        source: "https://github.com/andresgonzalezvaldivia-ui/Hyper30X/tree/motor/hyper-nvidia",
        builtin: false,
        program: "vodka.exe",
        own_keys: LARP_KEYS,
        mods: true,
    },
    Engine {
        id: CLASSIC,
        name: "Hyper clásico",
        author: "Hyper30X, sobre Belobug",
        version: env!("CARGO_PKG_VERSION"),
        cards: Cards::Any,
        about: "El Hyper de antes, dentro de este programa: con sus perfiles, la preparación y el modo de poca memoria. Va más lento que los nuevos; es el que probar si el tuyo no arranca. Sin mods.",
        source: "https://github.com/andresgonzalezvaldivia-ui/Hyper30X",
        builtin: true,
        program: "",
        own_keys: &[],
        mods: false,
    },
    Engine {
        id: "larp-amd",
        name: "larp AMD",
        author: "LarpCity",
        version: "v1.3.1-amd",
        cards: Cards::Amd,
        about: "El larp de LarpCity para Radeon RX 6000 o más nueva: en una RX 6950 XT, sus versiones dan de 25 a 30 FPS jugando. Trae las teclas de PC de GTA V y siempre usa trazado de rayos; F10 abre su menú en el juego.",
        source: "https://github.com/larpcity/larp",
        builtin: false,
        program: "larp.exe",
        own_keys: LARP_KEYS,
        mods: true,
    },
    Engine {
        id: "larp-nvidia",
        name: "larp NVIDIA",
        author: "LarpCity",
        version: "v1.3.1",
        cards: Cards::Nvidia,
        about: "El larp de LarpCity para GeForce RTX, con DLSS y sus cuadros generados. Trae las teclas de PC de GTA V y siempre usa trazado de rayos; F10 abre su menú en el juego.",
        source: "https://github.com/larpcity/larp",
        builtin: false,
        program: "larp.exe",
        own_keys: LARP_KEYS,
        mods: true,
    },
    Engine {
        id: "minixs",
        name: "MiniXS",
        author: "Androtim",
        version: "v2.1.2",
        cards: Cards::Any,
        about: "Nace de larp y cuida la memoria: es el que probar con 8 GB de VRAM o 16 GB de RAM. Para AMD y NVIDIA, con las teclas de PC de GTA V; F10 abre su menú en el juego.",
        source: "https://github.com/Androtim/MiniXS",
        builtin: false,
        program: "MiniXS.exe",
        // F1 and F10 its menu, F3 its panel, F5 on foot, F6 the mouse, F7
        // first person, F8 the car's camera, F12 a screenshot.
        own_keys: &[0x70, 0x72, 0x74, 0x75, 0x76, 0x77, 0x79, 0x7B],
        mods: true,
    },
    Engine {
        id: "vodka",
        name: "vodka",
        author: "skuza",
        version: "v0.6.3",
        cards: Cards::Nvidia,
        about: "Nace de larp y va a por los FPS: solo GeForce RTX (en AMD se cierra). Según su autor, un 20 % más que larp en una RTX 3070. Necesita Direct3D 12 Agility, de Microsoft.",
        source: "https://github.com/skuza-oss/vodka",
        builtin: false,
        program: "vodka.exe",
        own_keys: LARP_KEYS,
        mods: true,
    },
    Engine {
        id: "belobug",
        name: "Belobug",
        author: "Belobug (beloooo)",
        version: "cd8dfc0",
        cards: Cards::Amd,
        about: "La base de Hyper30X tal cual, con los ajustes de su scripts/play.ps1 y, con menos de 64 GB de RAM, su modo de poca memoria (sin él, en un PC de 32 GB la GPU se cae al empezar). Su repositorio ya no está en GitHub; esta es su última versión.",
        source: "https://github.com/andresgonzalezvaldivia-ui/Hyper30X/tree/motor/belobug",
        builtin: false,
        program: "victory.exe",
        own_keys: &[],
        mods: false,
    },
    Engine {
        id: "victory-amd",
        name: "victory-amd",
        author: "eikkapine",
        version: "v2026.11.30.7",
        cards: Cards::Amd,
        about: "Para Radeon RX 6000 o más nueva, con ajustes según la VRAM, la RAM y los hilos del PC (los de su lanzador). Va desde 8 GB de VRAM y 16 GB de RAM.",
        source: "https://github.com/eikkapine/victory-amd",
        builtin: false,
        program: "victory.exe",
        own_keys: &[],
        mods: false,
    },
    Engine {
        id: "darner",
        name: "Darner",
        author: "TrustNo1",
        version: "v2026.12.02.02",
        cards: Cards::Any,
        about: "El sucesor de VIctory-NVIDIA, para AMD y NVIDIA: en una RX 6950 XT con 32 GB dio unos 17 FPS jugando. Con NVIDIA usa DLSS (con los archivos de NVIDIA, que pide al empezar); menú F1 en el juego.",
        source: "https://codefloe.com/TrustNo1/Darner",
        builtin: false,
        program: "darner.exe",
        // Its menu.
        own_keys: &[0x70],
        mods: false,
    },
    Engine {
        id: "coop",
        name: "4PlayersCoop",
        author: "vyksav",
        version: "v1",
        cards: Cards::Any,
        about: "El motor del mod 4PlayersCoop (un larp anterior): hasta 4 jugadores en la misma pantalla, cada uno con su mando. F8 abre su menú en el juego.",
        source: "https://github.com/vyksav/4PlayersCoop",
        builtin: false,
        program: "larp-coop.exe",
        own_keys: LARP_KEYS,
        mods: false,
    },
];

/// The engine inside this program, the only one that is always here.
const CLASSIC: &str = "hyper-clasico";

/// The engine of 4PlayersCoop, which only its mod's button starts.
pub const COOP: &str = "coop";

/// The engines to choose from: all but a mod's own.
pub fn choices() -> impl Iterator<Item = &'static Engine> {
    ENGINES.iter().filter(|e| e.id != COOP)
}

/// Engines whose id changed: a config that names the old one gets the new.
const RENAMED: &[(&str, &str)] = &[("victory-nvidia", "darner")];

/// The engine named `id`.
pub fn by_id(id: &str) -> Option<&'static Engine> {
    let id = RENAMED
        .iter()
        .find(|(old, _)| *old == id)
        .map_or(id, |(_, new)| new);
    ENGINES.iter().find(|e| e.id == id)
}

/// The cards of a PCI vendor id.
pub fn cards_of(vendor: Option<u32>) -> Cards {
    if vendor == Some(NVIDIA) {
        Cards::Nvidia
    } else {
        Cards::Amd
    }
}

/// Hyper for the PC's card: the default engine.
pub fn default_for(vendor: Option<u32>) -> &'static Engine {
    default_with(vendor, installed)
}

/// [`default_for`], given which engines are `here`: without its own program
/// (this one copied alone, with no `motores`), the one inside.
fn default_with(vendor: Option<u32>, here: impl Fn(&Engine) -> bool) -> &'static Engine {
    let id = match cards_of(vendor) {
        Cards::Nvidia => "hyper-nvidia",
        _ => "hyper-amd",
    };
    by_id(id)
        .filter(|engine| here(engine))
        .or_else(|| by_id(CLASSIC))
        .unwrap_or(&ENGINES[0])
}

/// The engine `id` names, else Hyper for the PC's card.
pub fn chosen(id: Option<&str>, vendor: Option<u32>) -> &'static Engine {
    chosen_with(id, vendor, installed)
}

/// [`chosen`], given which engines are `here`: a Hyper that is not is the
/// default one.
fn chosen_with(
    id: Option<&str>,
    vendor: Option<u32>,
    here: impl Fn(&Engine) -> bool,
) -> &'static Engine {
    id.and_then(by_id)
        .filter(|e| e.id != COOP && (here(e) || !e.id.starts_with("hyper-")))
        .unwrap_or_else(|| default_with(vendor, here))
}

/// Whether `engine` is made for the PC's card (an unknown one counts as AMD,
/// what Hyper30X is made for).
pub fn suits(engine: &Engine, vendor: Option<u32>) -> bool {
    engine.cards == Cards::Any
        || engine.cards == cards_of(vendor)
        || (vendor.is_some_and(|v| v != AMD && v != NVIDIA))
}

/// Whether the game needs Preparar before it plays on `engine`: only the one
/// inside this program; the others make their shaders as the game opens.
pub fn prepares(engine: &Engine) -> bool {
    engine.builtin
}

/// The prefixes of the switches Hyper30X and the engines read.
const SWITCHES: &[&str] = &["HYPER30X_", "VICTORY_", "DARNER_", "LARP_", "MIMALLOC_"];

/// Whether a variable of the launcher's environment is a switch of Hyper30X
/// or of an engine, which a start does not pass on: each start sets its own.
pub fn leftover(name: &str) -> bool {
    SWITCHES.iter().any(|prefix| name.starts_with(prefix))
}

/// The folder the bundled engines are in: `motores` beside this program.
pub fn root() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("motores"))
}

/// The program of a bundled engine.
pub fn program(engine: &Engine) -> Option<PathBuf> {
    if engine.builtin {
        return None;
    }
    Some(root()?.join(engine.id).join(engine.program))
}

/// Whether `engine` is here: Hyper always, the others when bundled.
pub fn installed(engine: &Engine) -> bool {
    engine.builtin || program(engine).is_some_and(|p| runs(&p))
}

/// Whether `path` is a program Windows can start: it is there, and begins as
/// one does (an empty file, or a page saved with its name, does not).
fn runs(path: &Path) -> bool {
    use std::io::Read;
    let mut start = [0; 2];
    std::fs::File::open(path).is_ok_and(|mut file| file.read_exact(&mut start).is_ok())
        && start == *b"MZ"
}

/// Whether `engine` always traces rays, whatever [`Wanted::ray_tracing`]
/// says: larp has no switch for it.
pub fn always_traces_rays(engine: &Engine) -> bool {
    matches!(engine.id, "hyper-amd" | "larp-amd" | "larp-nvidia" | "coop")
}

/// Whether `engine` has a use for [`Wanted::extra_threads`].
pub fn has_extra_threads(engine: &Engine) -> bool {
    engine.id == "hyper-amd"
}

/// What a start on an engine of another author is asked for.
pub struct Wanted<'a> {
    /// The title's executable.
    pub exe: &'a Path,
    pub series_s: bool,
    /// The size the game should draw at, `None` for the engine's own.
    pub output: Option<(u32, u32)>,
    pub unlocked_fps: bool,
    pub ray_tracing: bool,
    pub fullscreen: bool,
    pub fps_counter: bool,
    /// Hyper's low-memory mode is on (under 64 GB: `crate::profile`).
    pub low_memory: bool,
    /// Hyper AMD may take threads of the processor for itself.
    pub extra_threads: bool,
    /// The PC.
    pub vram_gb: u64,
    pub ram_gb: u64,
    pub threads: usize,
    pub gpu_name: &'a str,
    pub vendor: Option<u32>,
    /// The launcher's language (`es`, `en`).
    pub language: &'a str,
    /// Hyper30X's cache and saves folders: the engine's go under them.
    pub cache_dir: &'a Path,
    pub data_dir: &'a Path,
}

/// A start of an engine: its program, what it is given and where it runs.
#[derive(Debug)]
pub struct Start {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub env: Vec<(String, String)>,
    pub dir: PathBuf,
    /// Its own folder of Hyper30X's: its saves, its log, its keys.
    pub data: PathBuf,
}

/// The start of `engine` (one of another author) for what is `wanted`;
/// `None` for Hyper or when it is not bundled.
pub fn start(engine: &Engine, wanted: &Wanted) -> Option<Start> {
    let program = program(engine).filter(|p| runs(p))?;
    let dir = program.parent()?.to_path_buf();
    Some(start_at(engine, wanted, program, dir))
}

fn start_at(engine: &Engine, wanted: &Wanted, program: PathBuf, dir: PathBuf) -> Start {
    let cache = wanted.cache_dir.join("motores").join(engine.id);
    let data = wanted.data_dir.join("motores").join(engine.id);
    let game_dir = wanted.exe.parent().unwrap_or(Path::new(".")).to_path_buf();
    let (args, mut env) = match engine.id {
        "belobug" => belobug(wanted, &cache, &data, &game_dir),
        "victory-amd" => victory_amd(wanted, &cache, &data, &game_dir, &dir),
        "hyper-amd" => hyper_amd(wanted, &cache, &data),
        "larp-amd" | "larp-nvidia" => larp(wanted, &cache, &data),
        "minixs" => minixs(wanted, &cache, &data),
        "hyper-nvidia" | "vodka" => vodka(wanted, &cache, &data, &dir),
        "coop" => coop(wanted, &cache, &data, &dir),
        _ => darner(wanted, &data),
    };
    if let Some((name, path)) = engine_keys::file(engine.id, &data) {
        env.push((name.into(), path_string(&path)));
    }
    Start {
        program,
        args,
        env,
        dir,
        data,
    }
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// Belobug: its `scripts/play.ps1`, the fast way (the default), with the
/// launcher's size, console, frame rate, ray tracing and FPS counter; and,
/// with Hyper's low-memory mode on, its five switches, all of them
/// Belobug's own (on a Ryzen 9 5950X with 32 GB and the paging file on D:,
/// without them the GPU was reset at 259 s, 0x887A0005, as the memory went
/// from 11 to 16 GB: docs/cierre-al-empezar.md).
fn belobug(
    w: &Wanted,
    cache: &Path,
    data: &Path,
    game_dir: &Path,
) -> (Vec<OsString>, Vec<(String, String)>) {
    let mut env = pairs(&[
        ("VICTORY_TEXTURE_NO_WAIT", "1"),
        ("VICTORY_RELAY", "2"),
        ("VICTORY_WIDE_BACK", "1"),
        ("VICTORY_CARD_REHASH_RUNS", "1"),
        ("VICTORY_JOIN_COPIES", "1"),
        ("VICTORY_INDIRECT_WINDOW", "1"),
        ("VICTORY_RELAY_COPY", "1"),
        ("VICTORY_CARD_STEPS", "2"),
        ("VICTORY_INDIRECT_BATCH", "2"),
        ("VICTORY_MAP_THREADS", "1"),
        ("VICTORY_TITLE_PRIORITIES", "0"),
        ("VICTORY_CARD_AWAKE", "1"),
        ("VICTORY_SHOW_AFTER", "1"),
        ("VICTORY_AMBIENT", "0.8"),
        ("VICTORY_D3D12_DRED", "light"),
        ("VICTORY_THIN", "1"),
        ("VICTORY_JOIN_PARTS", "8"),
        ("VICTORY_UPLOAD_AHEAD", "1"),
    ]);
    env.push(("VICTORY_GAME_DIR".into(), path_string(game_dir)));
    env.push(("VICTORY_CACHE_DIR".into(), path_string(cache)));
    env.push(("VICTORY_DATA_DIR".into(), path_string(data)));
    if let Some((width, height)) = w.output {
        env.push(("VICTORY_OUTPUT".into(), format!("{width}x{height}")));
    }
    if w.unlocked_fps {
        env.push(("VICTORY_FRAME_INTERVAL_MS".into(), "16.667".into()));
    }
    if w.ray_tracing {
        env.push(("VICTORY_BVH_BUILDER".into(), "1".into()));
    }
    if w.fps_counter {
        env.push(("VICTORY_PANEL".into(), "1".into()));
    }
    if w.low_memory {
        env.extend(pairs(&[
            ("VICTORY_RESIDENCY", "1"),
            ("VICTORY_BURY_LAG", "4"),
            ("VICTORY_LATE_WAIT_LISTS", "64"),
            ("VICTORY_WINDOW_KB", "256"),
            ("VICTORY_WINDOW_TAILS", "1"),
        ]));
    }
    let mut args: Vec<OsString> = vec!["run".into(), w.exe.into(), "--execute".into()];
    if w.series_s {
        args.extend(["--console".into(), "series-s".into()]);
    }
    (args, env)
}

/// The generation of a Radeon by its name, as victory-amd's launcher reads it.
fn radeon_generation(name: &str) -> Option<u32> {
    let digits: String = name
        .split_whitespace()
        .skip_while(|word| !word.eq_ignore_ascii_case("RX"))
        .nth(1)
        .unwrap_or("")
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    match digits
        .len()
        .checked_sub(3)
        .and_then(|_| digits.chars().next())
    {
        Some('9') => Some(4),
        Some('7') => Some(3),
        Some('6') => Some(2),
        _ => None,
    }
}

/// victory-amd v2026.11.30.7: its launcher's settings (`release/VIctory.ps1`:
/// the proven base, then the tier for the PC's VRAM, RAM and threads), with
/// its options as the launcher here has them: the console asked for, the
/// size for the card, 30 fps locked or uncapped, the FPS counter, ray
/// tracing, borderless or windowed. AMD's FSR and frame generation only with
/// AMD's DLLs in `fidelityfx` beside it (not bundled): else the game's own
/// upscaler.
fn victory_amd(
    w: &Wanted,
    cache: &Path,
    data: &Path,
    game_dir: &Path,
    dir: &Path,
) -> (Vec<OsString>, Vec<(String, String)>) {
    let mut env = pairs(&[
        ("VICTORY_FSR_PC", "1"),
        ("VICTORY_AMBIENT", "0.75"),
        ("VICTORY_AMBIENT_AIR", "1.5"),
        ("VICTORY_AMBIENT_REFLECT", "1.0"),
        ("VICTORY_SCALAR_SPLITS", "0"),
        ("VICTORY_FRAMEGEN_AHEAD", "1"),
        ("VICTORY_FRAMEGEN_HUDLESS", "1"),
        ("VICTORY_COMPUTE_WAIT_MS", "5000"),
        ("VICTORY_COMPUTE_LATE_WAIT_MS", "400"),
        ("VICTORY_HELPER_PRIORITY", "1"),
        ("VICTORY_SUBMIT_FRAMES", "2"),
        ("VICTORY_CARD_STEPS", "2"),
        ("VICTORY_PLACED_ORDER", "1"),
        ("VICTORY_FETCH_CHECK", "1"),
        ("VICTORY_TEXTURE_NO_WAIT", "1"),
        ("VICTORY_TEXTURE_LOOK_MS", "350"),
        ("VICTORY_RELAY", "2"),
        ("VICTORY_WIDE_BACK", "1"),
        ("VICTORY_WIDE_SPIN", "100"),
        ("VICTORY_CARD_REHASH_RUNS", "1"),
        ("VICTORY_JOIN_COPIES", "1"),
        ("VICTORY_JOIN_BARRIERS", "1"),
        ("VICTORY_UP_QUEUE", "1"),
        ("VICTORY_INDIRECT_WINDOW", "0"),
        ("VICTORY_RELAY_COPY", "1"),
        ("VICTORY_INDIRECT_BATCH", "1"),
        ("VICTORY_MAP_THREADS", "1"),
        ("VICTORY_CARD_AWAKE", "1"),
        ("VICTORY_SHOW_AFTER", "1"),
        ("VICTORY_KEEP_SHOWN", "2"),
        ("VICTORY_TEXTURE_AWAY_MS", "10000"),
        ("VICTORY_THIN", "1"),
        ("VICTORY_THIN_THREADS", "4"),
        ("VICTORY_LAND_THREADS", "3"),
        ("VICTORY_LAND_SKIP", "1"),
        ("VICTORY_JOIN_PARTS", "16"),
        ("VICTORY_UPLOAD_AHEAD", "1"),
        ("VICTORY_HOLES_ONCE", "30"),
        ("VICTORY_FILE_CACHE", "1"),
        ("VICTORY_WC_NO_BACK", "1"),
        ("VICTORY_WC_KEEP_STORES", "1"),
        ("VICTORY_CLOSED_PLAN", "1"),
        ("VICTORY_PORT_JOURNAL", "1"),
        ("VICTORY_PORT_GUARD", "1"),
        ("VICTORY_PORT_DESCRIPTORS", "1"),
        ("VICTORY_SWEEP_ASYNC", "1"),
        ("VICTORY_LIBRARY", "1"),
        ("VICTORY_LIBRARY_STORE_LATER", "1"),
        ("VICTORY_LIBRARY_SAVE_S", "60"),
        ("VICTORY_PIPELINE_BOOK", "1"),
        ("VICTORY_PIPELINE_WORKERS", "4"),
        ("VICTORY_RESIDENCY", "1"),
        ("VICTORY_SEGMENT_TIGHT", "92"),
        ("VICTORY_STAGING_IDLE_MS", "1500"),
        ("VICTORY_WINDOW_IDLE_MS", "2500"),
        ("VICTORY_SCRATCH_SPARE_MB", "128"),
        ("VICTORY_READ_KEEP_MB", "16"),
        ("VICTORY_WAIT_RESIDENT", "textures"),
        ("VICTORY_KEEP_FREED", "0"),
        ("VICTORY_LIST_IDLE_MOST", "1024"),
        ("VICTORY_LIST_IDLE_TRIM_S", "60"),
        ("VICTORY_LATE_WAIT_LISTS", "160"),
        ("VICTORY_BURY_LAG", "4"),
        ("VICTORY_SNAPSHOT_POOL", "32"),
        ("VICTORY_MEMORY_MAP", "0"),
        ("VICTORY_FILE_PHYSICAL", "auto"),
        ("VICTORY_STAGING_BAR", "0"),
        ("VICTORY_SEND_BAR", "0"),
        ("VICTORY_VIEW_HEAP_BITS", "22"),
        ("VICTORY_SKIP_PIPELINES", "240cb516c1af0bc3"),
        ("VICTORY_KBM_PC", "1"),
        ("VICTORY_PANEL", "1"),
        ("VICTORY_PORT_CONSTANTS", "1"),
        ("VICTORY_PORT_ALL", "1"),
        ("VICTORY_CARD_BUFFERS_MIN_MB", "1"),
        ("VICTORY_WINDOW_KB", "512"),
        ("VICTORY_PORT_CBV", "1"),
        ("VICTORY_FSR_4K", "performance"),
        ("VICTORY_FILL_TITLE", "2"),
        ("MIMALLOC_PURGE_DELAY", "0"),
        ("MIMALLOC_ARENA_EAGER_COMMIT", "0"),
        ("VICTORY_WINDOWS_BAR_MB", "1024"),
        ("VICTORY_CARD_WINDOWS_MB", "2560"),
    ]);
    let mut set = |name: &str, value: String| match env.iter_mut().find(|(k, _)| k == name) {
        Some(entry) => entry.1 = value,
        None => env.push((name.to_owned(), value)),
    };
    // Quality by the card's memory.
    let tier: &[(&str, &str)] = if w.vram_gb >= 16 {
        &[
            ("VICTORY_TEXTURE_MAX", "1024"),
            ("VICTORY_CARD_BUFFERS_MB", "512"),
        ]
    } else if w.vram_gb >= 12 {
        &[
            ("VICTORY_TEXTURE_MAX", "1024"),
            ("VICTORY_TEXTURE_ROOM_PERCENT", "75"),
            ("VICTORY_TEXTURE_KEEP_PERCENT", "60"),
            ("VICTORY_CARD_BUFFERS_MB", "1024"),
            ("VICTORY_CARD_WINDOWS_MB", "768"),
            ("VICTORY_CARD_WINDOWS_PERCENT", "70"),
            ("VICTORY_CARD_ROOM_FOR_TARGETS_MB", "2560"),
        ]
    } else {
        // 8 GB cards (RX 7600, RX 6600).
        &[
            ("VICTORY_TEXTURE_MAX", "512"),
            ("VICTORY_TEXTURE_KEEP_PERCENT", "40"),
            ("VICTORY_TEXTURE_ROOM_PERCENT", "65"),
            ("VICTORY_TEXTURE_STAGE_MB", "64"),
            ("VICTORY_CARD_BUFFERS_MIN_KB", "128"),
            ("VICTORY_CARD_BUFFERS_MB", "768"),
            ("VICTORY_CARD_ROOM_FOR_TARGETS_MB", "2048"),
            ("VICTORY_SEGMENT_TIGHT", "85"),
            ("VICTORY_WINDOW_BUDGET_MB", "96"),
            ("VICTORY_CARD_WINDOWS_MB", "384"),
            ("VICTORY_CARD_WINDOWS_PERCENT", "65"),
        ]
    };
    for (name, value) in tier {
        set(name, (*value).to_owned());
    }
    // RAM: the lean pools everywhere, the title's memory backed by a file
    // under 24 GB.
    set(
        "VICTORY_FILE_PHYSICAL",
        if w.ram_gb < 24 { "1" } else { "0" }.to_owned(),
    );
    for (name, value) in [
        ("VICTORY_LIST_IDLE_MOST", "128"),
        ("VICTORY_LIST_IDLE_TRIM_S", "30"),
        ("VICTORY_LATE_WAIT_LISTS", "128"),
        ("VICTORY_SNAPSHOT_POOL", "24"),
        ("VICTORY_STAGING_MAX_MB", "96"),
        ("VICTORY_STAGING_IDLE_MS", "1000"),
        ("VICTORY_WINDOW_IDLE_MS", "2000"),
        ("VICTORY_CARD_WINDOW_IDLE_MS", "30000"),
        ("VICTORY_READ_KEEP_MB", "8"),
        ("VICTORY_SEND_SPARE_MB", "128"),
        ("VICTORY_SCRATCH_SPARE_MB", "128"),
    ] {
        set(name, value.to_owned());
    }
    // Threads by the processor.
    let t = w.threads;
    set("VICTORY_PIPELINE_WORKERS", (t / 4).clamp(2, 6).to_string());
    if t >= 16 {
        set("VICTORY_THIN_THREADS", "8".into());
        set("VICTORY_LAND_THREADS", "4".into());
    } else if t >= 12 {
        set("VICTORY_THIN_THREADS", "6".into());
    }
    if t < 12 {
        set("VICTORY_THIN_THREADS", "4".into());
        set("VICTORY_LAND_THREADS", "2".into());
        set("VICTORY_JOIN_PARTS", "12".into());
    }
    if t <= 12 {
        set("VICTORY_HELPER_PRIORITY", "0".into());
        set("VICTORY_SUBMIT_FRAMES", "1".into());
    }
    // The console, and the size for the window (the profile's own inside).
    let console = if w.series_s { "series-s" } else { "series-x" };
    let display = if w.vram_gb >= 16 {
        "2560x1440"
    } else {
        "1920x1080"
    };
    set("VICTORY_DISPLAY_MODE", display.into());
    // AMD's PC upscaler and frame generation need AMD's DLLs; Series S's FSR
    // only knows 1080p, so the game's own upscaler runs there.
    let fidelityfx = dir.join("fidelityfx");
    let has_fsr = std::fs::read_dir(&fidelityfx).is_ok_and(|mut files| {
        files.any(|f| {
            f.is_ok_and(|f| {
                f.file_name()
                    .to_string_lossy()
                    .starts_with("amd_fidelityfx")
            })
        })
    });
    if !has_fsr {
        set("VICTORY_FSR_4K", "0".into());
        set("VICTORY_FSR_PC", "0".into());
    } else if w.series_s {
        set("VICTORY_FSR_4K", "0".into());
    }
    if has_fsr && radeon_generation(w.gpu_name).is_none() {
        set("VICTORY_FSR_VERSION", "3".into());
    }
    set("VICTORY_FIDELITYFX_FRAMEGEN", "0".into());
    set(
        "VICTORY_FRAME_INTERVAL_MS",
        if w.unlocked_fps { "16.667" } else { "33.333" }.into(),
    );
    set("VICTORY_VSYNC", "0".into());
    set("VICTORY_ALLOW_TEARING", "1".into());
    if w.ray_tracing {
        set("VICTORY_BVH_BUILDER", "1".into());
    }
    set(
        "VICTORY_WINDOW_MODE",
        if w.fullscreen {
            "borderless"
        } else {
            "windowed"
        }
        .into(),
    );
    if !w.fps_counter {
        set("VICTORY_PANEL", "0".into());
    }
    set("VICTORY_GAME_DIR", path_string(game_dir));
    set("VICTORY_CACHE_DIR", path_string(cache));
    set("VICTORY_DATA_DIR", path_string(data));
    set("VICTORY_FIDELITYFX_DIR", path_string(&fidelityfx));
    set("VICTORY_LOG", "info".into());
    let args = vec![
        "run".into(),
        "--console".into(),
        console.into(),
        w.exe.into(),
        "--execute".into(),
    ];
    (args, env)
}

/// Darner v2026.12.02.02: its own `play`, with everything of its (cache,
/// saves, logs, NVIDIA's files) under one folder of Hyper30X's
/// (`DARNER_HOME`: by default it goes to %LOCALAPPDATA%). DLSS on an NVIDIA
/// card, off on another; the size, the console and the frame rate as asked.
fn darner(w: &Wanted, data: &Path) -> (Vec<OsString>, Vec<(String, String)>) {
    let res = match w.output {
        Some((width, _)) if width >= 3840 => "4k",
        Some((width, _)) if width <= 1920 => "1080to1440",
        _ => "1440",
    };
    let dlss = if w.vendor == Some(NVIDIA) {
        "quality"
    } else {
        "off"
    };
    let mut args: Vec<OsString> = vec![
        "play".into(),
        w.exe.into(),
        "--res".into(),
        res.into(),
        "--dlss".into(),
        dlss.into(),
        "--fps".into(),
        if w.unlocked_fps { "1000" } else { "30" }.into(),
        "--set".into(),
        format!("DARNER_PANEL={}", u8::from(w.fps_counter)).into(),
        "--set".into(),
        format!("DARNER_FULLSCREEN={}", u8::from(w.fullscreen)).into(),
    ];
    if w.series_s {
        args.push("--series-s".into());
    }
    if w.ray_tracing {
        args.extend(["--set".into(), "DARNER_BVH_BUILDER=1".into()]);
    }
    (args, vec![("DARNER_HOME".into(), path_string(data))])
}

/// Where the files of the cards' and Windows' makers go once the player
/// downloads them (`crate::extras::KITS`): no copy of Hyper30X brings them.
pub fn kits(data_dir: &Path) -> PathBuf {
    data_dir.join("componentes")
}

/// The kit `engine` cannot start without, if it is not in `data_dir`:
/// vodka, and Hyper NVIDIA with it, makes its device with Microsoft's Direct3D 12 Agility alone.
pub fn lacks(engine: &Engine, data_dir: &Path) -> Option<&'static crate::extras::Extra> {
    let here = kits(data_dir).join(DIRECT3D).is_file();
    (engine.program == "vodka.exe" && !here).then(|| crate::extras::by_id("d3d12"))?
}

/// Microsoft's Direct3D 12 Agility: its place in the kits, and beside a
/// program that asks for it.
const DIRECT3D: &str = r"D3D12\D3D12Core.dll";

/// What every engine of larp's family reads (its `LARP_*` switches; a fork
/// leaves the ones it does not know alone).
fn larp_family(w: &Wanted, cache: &Path, data: &Path) -> Vec<(String, String)> {
    let mut env = pairs(&[
        ("LARP_FRAME_RATE", if w.unlocked_fps { "60" } else { "30" }),
        (
            "LARP_DISPLAY_MODE",
            if w.fullscreen {
                "borderless"
            } else {
                "windowed"
            },
        ),
        (
            "LARP_PERF_OVERLAY",
            if w.fps_counter { "mini" } else { "off" },
        ),
        ("LARP_LANGUAGE", w.language),
    ]);
    env.push(("LARP_CACHE_DIR".into(), path_string(cache)));
    env.push(("LARP_DATA_DIR".into(), path_string(data)));
    if let Some((width, height)) = w.output {
        env.push(("LARP_RESOLUTION".into(), format!("{width}x{height}")));
    }
    let kits = kits(w.data_dir);
    for (name, folder, file) in [
        ("LARP_FSR_PATH", "fsr", "amd_fidelityfx_loader_dx12.dll"),
        ("LARP_DLSS_PATH", "dlss", "nvngx_dlss.dll"),
        ("LARP_STREAMLINE_DIR", "streamline", "sl.interposer.dll"),
        ("LARP_XESS_PATH", "xess", "libxess.dll"),
        ("LARP_SDL_PATH", "sdl3", "SDL3.dll"),
    ] {
        let folder = kits.join(folder);
        if folder.join(file).is_file() {
            env.push((name.into(), path_string(&folder)));
        }
    }
    env
}

/// larp 1.3.1: the command of its package's `launch.ps1`, past the first
/// screens as there.
fn larp(w: &Wanted, cache: &Path, data: &Path) -> (Vec<OsString>, Vec<(String, String)>) {
    let console = if w.series_s { "series-s" } else { "series-x" };
    let args = vec![
        "run".into(),
        w.exe.into(),
        "--execute".into(),
        "--console".into(),
        console.into(),
        "--".into(),
        "-skipToIIS".into(),
    ];
    (args, larp_family(w, cache, data))
}

/// Hyper AMD: larp's start and, when asked for, the two switches that have
/// threads of its own translate the title's lists and hand them to the card.
/// On a Ryzen 9 5950X with an RX 6950 XT, one spot of the streets at Series
/// S: 32.3 FPS without them, one frame like the next; 33.8 to 38.7 with them,
/// and in three starts of four one frame long and one short. larp calls both
/// experimental, so they are the player's choice.
fn hyper_amd(w: &Wanted, cache: &Path, data: &Path) -> (Vec<OsString>, Vec<(String, String)>) {
    let (args, mut env) = larp(w, cache, data);
    if w.extra_threads {
        env.extend(pairs(&[
            ("LARP_DEFER_LISTS", "1"),
            ("LARP_SUBMIT_AHEAD", "1"),
        ]));
    }
    (args, env)
}

/// MiniXS 2.1.2: its own `play`, which picks its memory budgets for the card
/// by itself, with its logs and kits here (`VICTORY_HOME`: by default
/// `%LOCALAPPDATA%\victory`) and its menu's changes kept from MiniXS's own
/// launcher.
fn minixs(w: &Wanted, cache: &Path, data: &Path) -> (Vec<OsString>, Vec<(String, String)>) {
    let mut args: Vec<OsString> = vec!["play".into(), w.exe.into()];
    if w.series_s {
        args.push("--series-s".into());
    }
    args.extend(["--".into(), "-skipToIIS".into()]);
    let mut env = larp_family(w, cache, data);
    env.push(("VICTORY_HOME".into(), path_string(data)));
    env.push(("LARP_LAUNCHER_SYNC".into(), "0".into()));
    env.push(("LARP_HW_RT".into(), u8::from(w.ray_tracing).to_string()));
    (args, env)
}

/// vodka 0.6.3: larp's command, with its own switch for ray tracing (`off`:
/// the rays hit nothing), and the folder of the mods, which larp and MiniXS
/// find by themselves.
fn vodka(
    w: &Wanted,
    cache: &Path,
    data: &Path,
    dir: &Path,
) -> (Vec<OsString>, Vec<(String, String)>) {
    let (args, mut env) = larp(w, cache, data);
    let rays = if w.ray_tracing { "hardware" } else { "off" };
    env.push(("LARP_RT".into(), rays.into()));
    let mods = dir.parent().unwrap_or(dir).join("mods");
    env.push(("LARP_MODS_DIR".into(), path_string(&mods)));
    (args, env)
}

/// The engine of 4PlayersCoop (the Mods page downloads it): larp's command,
/// with what its `launch-coop.ps1` sets. Its build for AMD cards has its
/// shaders beside it, and what `amd-options.ps1` sets by itself.
fn coop(
    w: &Wanted,
    cache: &Path,
    data: &Path,
    dir: &Path,
) -> (Vec<OsString>, Vec<(String, String)>) {
    let (args, mut env) = larp(w, cache, data);
    env.extend(pairs(&[
        ("LARP_DS_TRIGGERS", "1"),
        ("LARP_PROMPTS", "auto"),
        ("LARP_NO_MODS", "1"),
        ("LARP_CONTROLS", "pad"),
        ("VICTORY_SCRIPTHOOK", "1"),
    ]));
    let runtime = dir.join("runtime");
    env.push(("VICTORY_SCRIPTHOOK_DIR".into(), path_string(&runtime)));
    let shaders = dir.join("shader-replace-coop-amd");
    if shaders.is_dir() {
        env.push(("LARP_SHADER_REPLACE".into(), path_string(&shaders)));
        env.extend(pairs(&[
            ("LARP_FSR_FG_PROXY", "1"),
            ("LARP_D3D12_DRED", "1"),
        ]));
    }
    (args, env)
}

/// Whether `engine` is larp or was born of it.
fn of_larp(engine: &Engine) -> bool {
    engine.mods || engine.id == COOP
}

/// Leaves all as `engine` expects it before `start` runs: Microsoft's
/// Direct3D 12 Agility, once the player has downloaded it, beside the
/// program (`D3D12\D3D12Core.dll`), the only place Windows takes it from
/// and only for larp's family, which asks for it. 4PlayersCoop's note of how
/// its last start went goes, as its own script does. The first time on a
/// Hyper with a program of its own, the game goes on where the Hyper inside
/// this program left it.
pub fn ready(engine: &Engine, start: &Start, w: &Wanted) -> std::io::Result<()> {
    if engine.id == COOP {
        let _ = std::fs::remove_file(start.dir.join(r"runtime\shvi\probe_status.txt"));
    }
    if engine.id.starts_with("hyper-") {
        carry_saves(w.data_dir, &start.data)?;
    }
    let (kit, beside) = (kits(w.data_dir).join(DIRECT3D), start.dir.join(DIRECT3D));
    if !of_larp(engine) || !kit.is_file() {
        return Ok(());
    }
    let ours = std::fs::read(&kit)?;
    if std::fs::read(&beside).is_ok_and(|there| there == ours) {
        return Ok(());
    }
    std::fs::create_dir_all(start.dir.join("D3D12"))?;
    std::fs::write(&beside, ours)
}

/// Copies each title's saves in `from` (`<title id>\saves`) to `to`, where
/// there are none of it yet. The engines keep them alike; the ones in `from`
/// stay as they are.
fn carry_saves(from: &Path, to: &Path) -> std::io::Result<()> {
    let Ok(titles) = std::fs::read_dir(from) else {
        return Ok(());
    };
    for title in titles.flatten() {
        let name = title.file_name().to_string_lossy().into_owned();
        let saves = title.path().join("saves");
        let own = to.join(&name);
        let is_title = name.len() == 8 && name.chars().all(|c| c.is_ascii_hexdigit());
        if !is_title || !saves.is_dir() || own.join("saves").exists() {
            continue;
        }
        // Under another name until it is whole: one cut short is not taken
        // for the player's.
        let partial = own.join("saves.partial");
        if partial.exists() {
            std::fs::remove_dir_all(&partial)?;
        }
        copy_folder(&saves, &partial)?;
        std::fs::rename(&partial, own.join("saves"))?;
    }
    Ok(())
}

fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (there, kind) = (to.join(entry.file_name()), entry.file_type()?);
        if kind.is_dir() {
            copy_folder(&entry.path(), &there)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), there)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wanted<'a>(exe: &'a Path, dirs: &'a Path) -> Wanted<'a> {
        Wanted {
            exe,
            series_s: false,
            output: Some((1920, 1080)),
            unlocked_fps: false,
            ray_tracing: false,
            fullscreen: true,
            fps_counter: true,
            low_memory: true,
            extra_threads: false,
            vram_gb: 16,
            ram_gb: 32,
            threads: 32,
            gpu_name: "AMD Radeon RX 6950 XT",
            vendor: Some(AMD),
            language: "es",
            cache_dir: dirs,
            data_dir: dirs,
        }
    }

    fn value<'a>(start: &'a Start, name: &str) -> Option<&'a str> {
        start
            .env
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    #[test]
    fn ids_are_one_of_each_and_hyper_is_the_default() {
        for (i, e) in ENGINES.iter().enumerate() {
            assert!(ENGINES[i + 1..].iter().all(|o| o.id != e.id), "{}", e.id);
        }
        let all = |_: &Engine| true;
        assert_eq!(default_with(Some(AMD), all).id, "hyper-amd");
        assert_eq!(default_with(Some(NVIDIA), all).id, "hyper-nvidia");
        assert_eq!(default_with(None, all).id, "hyper-amd");
        assert_eq!(
            chosen_with(Some("belobug"), Some(NVIDIA), all).id,
            "belobug"
        );
        assert_eq!(
            chosen_with(Some("otro"), Some(NVIDIA), all).id,
            "hyper-nvidia"
        );
        assert!(suits(by_id("victory-amd").unwrap(), Some(AMD)));
        assert!(!suits(by_id("belobug").unwrap(), Some(NVIDIA)));
    }

    #[test]
    fn a_mods_engine_is_not_one_to_choose() {
        assert!(choices().all(|e| e.id != "coop"));
        assert_eq!(choices().count(), ENGINES.len() - 1);
        // A config of the version that let it be chosen.
        let all = |_: &Engine| true;
        assert_eq!(chosen_with(Some("coop"), Some(AMD), all).id, "hyper-amd");
        assert_eq!(
            chosen_with(Some("coop"), Some(NVIDIA), all).id,
            "hyper-nvidia"
        );
        assert!(by_id("coop").is_some());
    }

    #[test]
    fn without_its_engines_hyper_is_the_one_inside_this_program() {
        // `Hyper30X.exe` copied alone, with no `motores` beside it.
        let alone = |e: &Engine| e.builtin;
        for vendor in [Some(AMD), Some(NVIDIA), None] {
            assert_eq!(default_with(vendor, alone).id, "hyper-clasico");
            // What a config of before 1.5.0 says.
            for id in ["hyper-amd", "hyper-nvidia"] {
                assert_eq!(
                    chosen_with(Some(id), vendor, alone).id,
                    "hyper-clasico",
                    "{id}"
                );
            }
        }
        // Another's stays chosen: the start says it is not here.
        assert_eq!(chosen_with(Some("belobug"), Some(AMD), alone).id, "belobug");
        // Every one has an engine in it.
        assert_eq!(ENGINES.iter().filter(|e| e.builtin).count(), 1);
        let classic = by_id("hyper-clasico").unwrap();
        assert!(suits(classic, Some(AMD)) && suits(classic, Some(NVIDIA)));
    }

    #[test]
    fn only_the_engine_inside_is_prepared() {
        let prepared: Vec<_> = ENGINES.iter().filter(|e| prepares(e)).collect();
        assert_eq!(prepared.len(), 1);
        assert_eq!(prepared[0].id, "hyper-clasico");
    }

    #[test]
    fn hyper_amd_starts_as_larp_and_hyper_nvidia_as_vodka() {
        let w = wanted(Path::new(EXE), Path::new(DATA));
        for (hyper, base, program) in [
            ("hyper-amd", "larp-amd", "larp.exe"),
            ("hyper-nvidia", "vodka", "vodka.exe"),
        ] {
            let engine = by_id(hyper).unwrap();
            assert_eq!(engine.program, program);
            assert!(engine.mods && of_larp(engine) && !engine.builtin);
            assert_eq!(engine.own_keys, by_id(base).unwrap().own_keys);
            assert_eq!(engine.cards, by_id(base).unwrap().cards);
            let dir = Path::new(r"D:\H\motores").join(hyper);
            let (ours, theirs) = (start_of(hyper, &w, &dir), start_of(base, &w, &dir));
            assert_eq!(texts(&ours), texts(&theirs));
            // The same, each with folders of its own.
            let renamed: Vec<(String, String)> = theirs
                .env
                .iter()
                .map(|(k, v)| {
                    let own = format!(r"motores\{hyper}");
                    (k.clone(), v.replace(&format!(r"motores\{base}"), &own))
                })
                .collect();
            assert_eq!(ours.env, renamed);
        }
    }

    /// Both or neither: the first alone is faster but uneven.
    #[test]
    fn hyper_amd_takes_threads_for_itself_when_asked() {
        let with = |id: &str, extra_threads: bool| {
            let w = Wanted {
                extra_threads,
                ..wanted(Path::new(EXE), Path::new(DATA))
            };
            let start = start_of(id, &w, Path::new(r"D:\H\motores\x"));
            ["LARP_DEFER_LISTS", "LARP_SUBMIT_AHEAD"].map(|name| value(&start, name) == Some("1"))
        };
        assert_eq!(with("hyper-amd", true), [true, true]);
        assert_eq!(with("hyper-amd", false), [false, false]);
        for other in ["larp-amd", "larp-nvidia", "hyper-nvidia", "vodka", "minixs"] {
            assert_eq!(with(other, true), [false, false], "{other}");
        }
    }

    #[test]
    fn extra_threads_are_offered_where_they_are_used() {
        let offered: Vec<&str> = ENGINES
            .iter()
            .filter(|e| has_extra_threads(e))
            .map(|e| e.id)
            .collect();
        assert_eq!(offered, ["hyper-amd"]);
    }

    /// The switch is shown only where it changes the engine's start.
    #[test]
    fn engines_that_always_trace_rays_are_told_apart() {
        for engine in ENGINES.iter().filter(|e| !e.builtin) {
            let with = |ray_tracing| {
                let w = Wanted {
                    ray_tracing,
                    ..wanted(Path::new(EXE), Path::new(DATA))
                };
                let start = start_of(engine.id, &w, Path::new(r"D:\H\motores\x"));
                (texts(&start), start.env)
            };
            let ignored = with(true) == with(false);
            assert_eq!(always_traces_rays(engine), ignored, "{}", engine.id);
        }
        assert!(!always_traces_rays(by_id("hyper-clasico").unwrap()));
    }

    #[test]
    fn a_program_windows_cannot_run_is_none() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("larp.exe");
        assert!(!runs(&file));
        // Cut off as it was copied, or another thing with its name.
        std::fs::write(&file, b"").unwrap();
        assert!(!runs(&file));
        std::fs::write(&file, b"<html>no</html>").unwrap();
        assert!(!runs(&file));
        assert!(runs(&std::env::current_exe().unwrap()));
    }

    #[test]
    fn belobug_starts_with_its_play_script_settings() {
        let (exe, dirs) = (
            Path::new(r"D:\Juego\game_scarlett_master.exe"),
            Path::new(r"D:\Datos"),
        );
        let engine = by_id("belobug").unwrap();
        let start = start_at(engine, &wanted(exe, dirs), "victory.exe".into(), ".".into());
        assert_eq!(value(&start, "VICTORY_THIN"), Some("1"));
        assert_eq!(value(&start, "VICTORY_JOIN_PARTS"), Some("8"));
        assert_eq!(value(&start, "VICTORY_OUTPUT"), Some("1920x1080"));
        assert_eq!(value(&start, "VICTORY_PANEL"), Some("1"));
        // Under 64 GB, Belobug's own low-memory switches; with more, none.
        assert_eq!(value(&start, "VICTORY_LATE_WAIT_LISTS"), Some("64"));
        let roomy = Wanted {
            low_memory: false,
            ..wanted(exe, dirs)
        };
        let start = start_at(engine, &roomy, "victory.exe".into(), ".".into());
        assert_eq!(value(&start, "VICTORY_RESIDENCY"), None);
        assert_eq!(value(&start, "VICTORY_GAME_DIR"), Some(r"D:\Juego"));
        assert_eq!(
            value(&start, "VICTORY_CACHE_DIR"),
            Some(r"D:\Datos\motores\belobug")
        );
        assert_eq!(
            start.args,
            ["run", r"D:\Juego\game_scarlett_master.exe", "--execute"]
        );
    }

    #[test]
    fn victory_amd_takes_its_launchers_tier_for_the_pc() {
        let (exe, dirs) = (
            Path::new(r"D:\Juego\game_scarlett_master.exe"),
            Path::new(r"D:\Datos"),
        );
        let engine = by_id("victory-amd").unwrap();
        // An RX 6950 XT, 32 GB, 32 threads, Series X, no AMD DLLs.
        let big = start_at(
            engine,
            &wanted(exe, dirs),
            "victory.exe".into(),
            "sin-dlls".into(),
        );
        assert_eq!(value(&big, "VICTORY_TEXTURE_MAX"), Some("1024"));
        assert_eq!(value(&big, "VICTORY_THIN_THREADS"), Some("8"));
        assert_eq!(value(&big, "VICTORY_FILE_PHYSICAL"), Some("0"));
        assert_eq!(value(&big, "VICTORY_FSR_4K"), Some("0"));
        assert_eq!(value(&big, "VICTORY_DISPLAY_MODE"), Some("2560x1440"));
        assert_eq!(value(&big, "VICTORY_FRAME_INTERVAL_MS"), Some("33.333"));
        assert_eq!(big.args[..3], ["run", "--console", "series-x"]);
        // An RX 7600 of 8 GB, 16 GB, 12 threads, Series S.
        let small_pc = Wanted {
            series_s: true,
            vram_gb: 8,
            ram_gb: 16,
            threads: 12,
            gpu_name: "AMD Radeon RX 7600",
            ..wanted(exe, dirs)
        };
        let small = start_at(engine, &small_pc, "victory.exe".into(), "sin-dlls".into());
        assert_eq!(value(&small, "VICTORY_TEXTURE_MAX"), Some("512"));
        assert_eq!(value(&small, "VICTORY_CARD_BUFFERS_MIN_KB"), Some("128"));
        assert_eq!(value(&small, "VICTORY_FILE_PHYSICAL"), Some("1"));
        assert_eq!(value(&small, "VICTORY_SUBMIT_FRAMES"), Some("1"));
        assert_eq!(value(&small, "VICTORY_DISPLAY_MODE"), Some("1920x1080"));
        assert_eq!(small.args[..3], ["run", "--console", "series-s"]);
        // No variable twice.
        for (i, (name, _)) in small.env.iter().enumerate() {
            assert!(
                small.env[i + 1..].iter().all(|(other, _)| other != name),
                "{name}"
            );
        }
    }

    #[test]
    fn darner_plays_without_dlss_on_an_amd_card() {
        let (exe, dirs) = (
            Path::new(r"D:\Juego\game_scarlett_master.exe"),
            Path::new(r"D:\Datos"),
        );
        let start = start_at(
            by_id("darner").unwrap(),
            &wanted(exe, dirs),
            "darner.exe".into(),
            ".".into(),
        );
        let args: Vec<_> = start
            .args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args[..2], ["play", r"D:\Juego\game_scarlett_master.exe"]);
        assert!(args.windows(2).any(|p| p == ["--dlss", "off"]));
        assert!(args.windows(2).any(|p| p == ["--res", "1080to1440"]));
        assert!(args.windows(2).any(|p| p == ["--set", "DARNER_PANEL=1"]));
        assert!(
            args.windows(2)
                .any(|p| p == ["--set", "DARNER_FULLSCREEN=1"])
        );
        assert_eq!(
            value(&start, "DARNER_HOME"),
            Some(r"D:\Datos\motores\darner")
        );
    }

    #[test]
    fn darner_uses_dlss_on_an_nvidia_card() {
        let (exe, dirs) = (
            Path::new(r"D:\Juego\game_scarlett_master.exe"),
            Path::new(r"D:\Datos"),
        );
        let nvidia = Wanted {
            vendor: Some(NVIDIA),
            ..wanted(exe, dirs)
        };
        let start = start_at(
            by_id("darner").unwrap(),
            &nvidia,
            "darner.exe".into(),
            ".".into(),
        );
        assert!(start.args.windows(2).any(|p| p == ["--dlss", "quality"]));
    }

    #[test]
    fn the_old_victory_nvidia_choice_is_darner() {
        assert_eq!(chosen(Some("victory-nvidia"), Some(AMD)).id, "darner");
        assert!(by_id("victory-nvidia").is_some_and(|e| e.id == "darner"));
    }

    #[test]
    fn darner_suits_both_cards() {
        let darner = by_id("darner").unwrap();
        assert!(suits(darner, Some(AMD)) && suits(darner, Some(NVIDIA)));
    }

    #[test]
    fn each_engine_names_its_program() {
        let root = root().unwrap();
        assert_eq!(
            program(by_id("darner").unwrap()),
            Some(root.join("darner").join("darner.exe"))
        );
        assert_eq!(
            program(by_id("belobug").unwrap()),
            Some(root.join("belobug").join("victory.exe"))
        );
        for (id, exe) in [
            ("larp-amd", "larp.exe"),
            ("larp-nvidia", "larp.exe"),
            ("minixs", "MiniXS.exe"),
            ("vodka", "vodka.exe"),
        ] {
            assert_eq!(
                program(by_id(id).unwrap()),
                Some(root.join(id).join(exe)),
                "{id}"
            );
        }
    }

    #[test]
    fn leftover_switches_of_every_engine_are_cleared() {
        for name in [
            "HYPER30X_FAST",
            "VICTORY_THIN",
            "DARNER_PANEL",
            "LARP_FRAME_RATE",
            "MIMALLOC_PURGE_DELAY",
        ] {
            assert!(leftover(name), "{name}");
        }
        assert!(!leftover("PATH"));
        assert!(!leftover("LOCALAPPDATA"));
    }

    #[test]
    fn darner_keeps_its_menu_key() {
        assert_eq!(by_id("darner").unwrap().own_keys, [0x70]);
        assert!(
            ENGINES
                .iter()
                .filter(|e| e.builtin)
                .all(|e| e.own_keys.is_empty())
        );
    }

    /// The start of `id` as the launcher asks for it, its program in `dir`.
    fn start_of(id: &str, wanted: &Wanted, dir: &Path) -> Start {
        let engine = by_id(id).unwrap();
        start_at(engine, wanted, dir.join(engine.program), dir.to_path_buf())
    }

    fn texts(start: &Start) -> Vec<String> {
        start
            .args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    const EXE: &str = r"D:\Juego\game_scarlett_master.exe";
    const DATA: &str = r"D:\Datos";

    #[test]
    fn larp_runs_with_the_launchers_choices() {
        let w = wanted(Path::new(EXE), Path::new(DATA));
        let start = start_of("larp-amd", &w, Path::new("."));
        assert_eq!(
            texts(&start),
            [
                "run",
                EXE,
                "--execute",
                "--console",
                "series-x",
                "--",
                "-skipToIIS"
            ]
        );
        for (name, want) in [
            ("LARP_RESOLUTION", "1920x1080"),
            ("LARP_FRAME_RATE", "30"),
            ("LARP_DISPLAY_MODE", "borderless"),
            ("LARP_PERF_OVERLAY", "mini"),
            ("LARP_LANGUAGE", "es"),
            ("LARP_CACHE_DIR", r"D:\Datos\motores\larp-amd"),
            ("LARP_DATA_DIR", r"D:\Datos\motores\larp-amd"),
        ] {
            assert_eq!(value(&start, name), Some(want), "{name}");
        }
        let other = Wanted {
            series_s: true,
            output: None,
            unlocked_fps: true,
            fullscreen: false,
            fps_counter: false,
            language: "en",
            ..w
        };
        let start = start_of("larp-nvidia", &other, Path::new("."));
        assert_eq!(texts(&start)[4], "series-s");
        assert_eq!(value(&start, "LARP_RESOLUTION"), None);
        assert_eq!(value(&start, "LARP_FRAME_RATE"), Some("60"));
        assert_eq!(value(&start, "LARP_DISPLAY_MODE"), Some("windowed"));
        assert_eq!(value(&start, "LARP_PERF_OVERLAY"), Some("off"));
        assert_eq!(value(&start, "LARP_LANGUAGE"), Some("en"));
        assert_eq!(
            value(&start, "LARP_DATA_DIR"),
            Some(r"D:\Datos\motores\larp-nvidia")
        );
    }

    #[test]
    fn minixs_plays_with_its_own_command_and_keeps_its_files_here() {
        let w = wanted(Path::new(EXE), Path::new(DATA));
        let start = start_of("minixs", &w, Path::new("."));
        assert_eq!(texts(&start), ["play", EXE, "--", "-skipToIIS"]);
        // Its logs and kits go under its home, %LOCALAPPDATA%\victory if unset.
        assert_eq!(
            value(&start, "VICTORY_HOME"),
            Some(r"D:\Datos\motores\minixs")
        );
        // Its F10 menu writes to MiniXS's own launcher, which is not here.
        assert_eq!(value(&start, "LARP_LAUNCHER_SYNC"), Some("0"));
        assert_eq!(value(&start, "LARP_HW_RT"), Some("0"));
        assert_eq!(value(&start, "LARP_RESOLUTION"), Some("1920x1080"));
        let traced = Wanted {
            series_s: true,
            ray_tracing: true,
            ..w
        };
        let start = start_of("minixs", &traced, Path::new("."));
        assert_eq!(
            texts(&start),
            ["play", EXE, "--series-s", "--", "-skipToIIS"]
        );
        assert_eq!(value(&start, "LARP_HW_RT"), Some("1"));
    }

    #[test]
    fn vodka_runs_like_larp_with_its_own_ray_tracing_switch() {
        let nvidia = Wanted {
            vendor: Some(NVIDIA),
            ..wanted(Path::new(EXE), Path::new(DATA))
        };
        let start = start_of("vodka", &nvidia, Path::new("."));
        assert_eq!(texts(&start)[..4], ["run", EXE, "--execute", "--console"]);
        assert_eq!(value(&start, "LARP_RT"), Some("off"));
        assert_eq!(
            value(&start, "LARP_CACHE_DIR"),
            Some(r"D:\Datos\motores\vodka")
        );
        let traced = Wanted {
            ray_tracing: true,
            ..nvidia
        };
        let start = start_of("vodka", &traced, Path::new("."));
        assert_eq!(value(&start, "LARP_RT"), Some("hardware"));
    }

    #[test]
    fn larps_family_is_told_where_the_makers_files_are_once_downloaded() {
        let data = tempfile::tempdir().unwrap();
        let w = wanted(Path::new(EXE), data.path());
        let start = start_of("larp-amd", &w, Path::new("."));
        for name in [
            "LARP_FSR_PATH",
            "LARP_DLSS_PATH",
            "LARP_STREAMLINE_DIR",
            "LARP_XESS_PATH",
            "LARP_SDL_PATH",
        ] {
            assert_eq!(value(&start, name), None, "{name}");
        }
        let kits = kits(data.path());
        for (folder, file) in [
            ("fsr", "amd_fidelityfx_loader_dx12.dll"),
            ("dlss", "nvngx_dlss.dll"),
            ("streamline", "sl.interposer.dll"),
            ("xess", "libxess.dll"),
            ("sdl3", "SDL3.dll"),
        ] {
            std::fs::create_dir_all(kits.join(folder)).unwrap();
            std::fs::write(kits.join(folder).join(file), b"").unwrap();
        }
        for id in ["larp-amd", "larp-nvidia", "minixs", "vodka"] {
            let start = start_of(id, &w, Path::new("."));
            for (name, folder) in [
                ("LARP_FSR_PATH", "fsr"),
                ("LARP_DLSS_PATH", "dlss"),
                ("LARP_STREAMLINE_DIR", "streamline"),
                ("LARP_XESS_PATH", "xess"),
                ("LARP_SDL_PATH", "sdl3"),
            ] {
                assert_eq!(
                    value(&start, name),
                    Some(&*kits.join(folder).to_string_lossy()),
                    "{id} {name}"
                );
            }
        }
    }

    #[test]
    fn the_coop_mod_starts_as_its_author_starts_it() {
        let dir = tempfile::tempdir().unwrap();
        let w = wanted(Path::new(EXE), Path::new(DATA));
        let start = start_of("coop", &w, dir.path());
        assert_eq!(texts(&start)[..3], ["run", EXE, "--execute"]);
        for (name, want) in [
            ("VICTORY_SCRIPTHOOK", "1"),
            ("LARP_NO_MODS", "1"),
            ("LARP_CONTROLS", "pad"),
            ("LARP_PROMPTS", "auto"),
            ("LARP_DS_TRIGGERS", "1"),
            ("LARP_DATA_DIR", r"D:\Datos\motores\coop"),
        ] {
            assert_eq!(value(&start, name), Some(want), "{name}");
        }
        let runtime = path_string(&dir.path().join("runtime"));
        assert_eq!(value(&start, "VICTORY_SCRIPTHOOK_DIR"), Some(&*runtime));
        assert_eq!(value(&start, "LARP_SHADER_REPLACE"), None);
        // Its build for AMD cards brings its own shaders.
        let shaders = dir.path().join("shader-replace-coop-amd");
        std::fs::create_dir(&shaders).unwrap();
        let start = start_of("coop", &w, dir.path());
        assert_eq!(
            value(&start, "LARP_SHADER_REPLACE"),
            Some(&*path_string(&shaders))
        );
        assert_eq!(value(&start, "LARP_FSR_FG_PROXY"), Some("1"));
    }

    #[test]
    fn the_coop_mod_forgets_how_the_last_start_went() {
        // Its own script deletes it: the mod reads it.
        let dir = tempfile::tempdir().unwrap();
        let w = wanted(Path::new(EXE), dir.path());
        let start = start_of("coop", &w, &dir.path().join("coop"));
        let status = start.dir.join(r"runtime\shvi\probe_status.txt");
        std::fs::create_dir_all(status.parent().unwrap()).unwrap();
        std::fs::write(&status, "ready").unwrap();
        ready(by_id("coop").unwrap(), &start, &w).unwrap();
        assert!(!status.exists());
    }

    #[test]
    fn a_new_hyper_starts_from_a_copy_of_the_saves_of_the_one_before() {
        let data = tempfile::tempdir().unwrap();
        let w = wanted(Path::new(EXE), data.path());
        let old = data.path().join(r"7952987A\saves\0009\SARC0015");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("v2"), b"partida").unwrap();
        std::fs::write(data.path().join(r"7952987A\crashes.log"), b"x").unwrap();
        let of = |id: &str| data.path().join("motores").join(id);
        let play = |id: &str| {
            let start = start_of(id, &w, &data.path().join("programa"));
            ready(by_id(id).unwrap(), &start, &w).unwrap();
        };
        // Only the saves, and the ones before stay where they were.
        play("hyper-amd");
        let new = of("hyper-amd").join(r"7952987A\saves\0009\SARC0015\v2");
        assert_eq!(std::fs::read(&new).unwrap(), b"partida");
        assert!(!of("hyper-amd").join(r"7952987A\crashes.log").exists());
        assert!(old.join("v2").is_file());
        // From then on they are its own: never written over.
        std::fs::write(&new, b"mas alla").unwrap();
        std::fs::write(old.join("v2"), b"otra").unwrap();
        play("hyper-amd");
        assert_eq!(std::fs::read(&new).unwrap(), b"mas alla");
        // Other authors' engines begin anew.
        play("larp-amd");
        assert!(!of("larp-amd").join("7952987A").exists());
    }

    #[test]
    fn vodka_lacks_microsofts_direct3d_until_it_is_downloaded() {
        let data = tempfile::tempdir().unwrap();
        let of = |id: &str| lacks(by_id(id).unwrap(), data.path()).map(|kit| kit.id);
        assert_eq!(of("vodka"), Some("d3d12"));
        assert_eq!(of("hyper-nvidia"), Some("d3d12"));
        for id in ["larp-amd", "larp-nvidia", "minixs", "darner", "hyper-amd"] {
            assert_eq!(of(id), None, "{id}");
        }
        let kit = kits(data.path()).join("D3D12");
        std::fs::create_dir_all(&kit).unwrap();
        std::fs::write(kit.join("D3D12Core.dll"), b"agility").unwrap();
        assert_eq!(of("vodka"), None);
    }

    #[test]
    fn vodka_is_told_where_the_mods_are() {
        // larp and MiniXS look in `..\\mods` by themselves; vodka does not.
        let w = wanted(Path::new(EXE), Path::new(DATA));
        let start = start_of("vodka", &w, Path::new(r"D:\H\motores\vodka"));
        assert_eq!(value(&start, "LARP_MODS_DIR"), Some(r"D:\H\motores\mods"));
    }

    #[test]
    fn the_players_direct3d_goes_beside_the_program_that_starts() {
        // Windows only looks for it there.
        let dir = tempfile::tempdir().unwrap();
        let (vodka, belobug) = (by_id("vodka").unwrap(), by_id("belobug").unwrap());
        let w = wanted(Path::new(EXE), dir.path());
        let start = start_of("vodka", &w, &dir.path().join("motores").join("vodka"));
        let beside = start.dir.join("D3D12").join("D3D12Core.dll");
        // None downloaded: nothing to put, and nothing is wrong.
        ready(vodka, &start, &w).unwrap();
        assert!(!beside.exists());
        let kit = kits(dir.path()).join("D3D12");
        std::fs::create_dir_all(&kit).unwrap();
        std::fs::write(kit.join("D3D12Core.dll"), b"agility").unwrap();
        ready(vodka, &start, &w).unwrap();
        assert_eq!(std::fs::read(&beside).unwrap(), b"agility");
        // A newer one takes its place.
        std::fs::write(kit.join("D3D12Core.dll"), b"agility 2").unwrap();
        ready(vodka, &start, &w).unwrap();
        assert_eq!(std::fs::read(&beside).unwrap(), b"agility 2");
        // The engines of VIctory's line do not ask for it.
        let start = start_of("belobug", &w, &dir.path().join("motores").join("belobug"));
        ready(belobug, &start, &w).unwrap();
        assert!(!start.dir.join("D3D12").exists());
    }

    #[test]
    fn larps_family_is_told_where_the_players_keys_are() {
        let w = wanted(Path::new(EXE), Path::new(DATA));
        for (id, name, file) in [
            ("larp-amd", "LARP_CONTROLS_INI", "controls.ini"),
            ("larp-nvidia", "LARP_CONTROLS_INI", "controls.ini"),
            ("minixs", "LARP_CONTROLS_INI", "controls.ini"),
            ("vodka", "LARP_MNK_BINDINGS", "bindings.ini"),
            ("hyper-amd", "LARP_CONTROLS_INI", "controls.ini"),
            ("hyper-nvidia", "LARP_MNK_BINDINGS", "bindings.ini"),
        ] {
            let start = start_of(id, &w, Path::new("."));
            assert_eq!(
                value(&start, name),
                Some(&*format!(r"{DATA}\motores\{id}\{file}")),
                "{id}"
            );
        }
        let darner = start_of("darner", &w, Path::new("."));
        assert_eq!(value(&darner, "LARP_CONTROLS_INI"), None);
    }

    #[test]
    fn each_of_larps_family_is_offered_for_its_cards() {
        let suited = |id: &str, vendor| suits(by_id(id).unwrap(), Some(vendor));
        assert!(suited("larp-amd", AMD) && !suited("larp-amd", NVIDIA));
        assert!(suited("larp-nvidia", NVIDIA) && !suited("larp-nvidia", AMD));
        assert!(suited("minixs", AMD) && suited("minixs", NVIDIA));
        assert!(suited("vodka", NVIDIA) && !suited("vodka", AMD));
    }

    #[test]
    fn no_engine_is_given_a_variable_twice() {
        let w = wanted(Path::new(EXE), Path::new(DATA));
        for engine in ENGINES.iter().filter(|e| !e.builtin) {
            let start = start_of(engine.id, &w, Path::new("."));
            for (i, (name, _)) in start.env.iter().enumerate() {
                assert!(
                    start.env[i + 1..].iter().all(|(other, _)| other != name),
                    "{}: {name}",
                    engine.id
                );
            }
        }
    }

    #[test]
    fn radeons_are_told_apart_by_their_number() {
        assert_eq!(radeon_generation("AMD Radeon RX 6950 XT"), Some(2));
        assert_eq!(radeon_generation("AMD Radeon RX 7600"), Some(3));
        assert_eq!(radeon_generation("AMD Radeon RX 9070 XT"), Some(4));
        assert_eq!(radeon_generation("AMD Radeon(TM) Graphics"), None);
        assert_eq!(radeon_generation("NVIDIA GeForce RTX 4070"), None);
    }
}
