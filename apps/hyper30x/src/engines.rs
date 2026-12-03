//! The engines the game can run on (the launcher's Motor page): Hyper, this
//! program's own, tuned for AMD or for NVIDIA cards, and builds of other
//! authors' forks of VIctory, bundled beside it (`motores\<id>\<its
//! program>`) and started the way their authors start them: Belobug's (its
//! `scripts/play.ps1`), eikkapine's victory-amd (its launcher's settings for
//! the PC, `release/VIctory.ps1`) and TrustNo1's Darner, VIctory-NVIDIA's
//! successor (its own `play`). Each keeps its cache and saves in folders of
//! its own under Hyper30X's (`motores\<id>`), apart from Hyper's and from
//! each other.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use hyper30x_gpu::adapter::{AMD, NVIDIA};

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
}

pub const ENGINES: &[Engine] = &[
    Engine {
        id: "hyper-amd",
        name: "Hyper AMD",
        author: "Hyper30X",
        version: env!("CARGO_PKG_VERSION"),
        cards: Cards::Amd,
        about: "El de Hyper30X: Belobug con las mejoras medidas en un Ryzen 9 5950X con una RX 6950 XT, el modo de poca memoria y las teclas de GTA V.",
        source: "https://github.com/andresgonzalezvaldivia-ui/Hyper30X",
        builtin: true,
        program: "",
        own_keys: &[],
    },
    Engine {
        id: "hyper-nvidia",
        name: "Hyper NVIDIA",
        author: "Hyper30X",
        version: env!("CARGO_PKG_VERSION"),
        cards: Cards::Nvidia,
        about: "El de Hyper30X para NVIDIA: sin los parches que leen la memoria del juego a través del bus (en NVIDIA bajan a 3 FPS, según VIctory-NVIDIA). Sin probar en una NVIDIA.",
        source: "https://github.com/andresgonzalezvaldivia-ui/Hyper30X",
        builtin: true,
        program: "",
        own_keys: &[],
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
    },
];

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
    if cards_of(vendor) == Cards::Nvidia {
        &ENGINES[1]
    } else {
        &ENGINES[0]
    }
}

/// The engine `id` names, else Hyper for the PC's card.
pub fn chosen(id: Option<&str>, vendor: Option<u32>) -> &'static Engine {
    id.and_then(by_id).unwrap_or_else(|| default_for(vendor))
}

/// Whether `engine` is made for the PC's card (an unknown one counts as AMD,
/// what Hyper30X is made for).
pub fn suits(engine: &Engine, vendor: Option<u32>) -> bool {
    engine.cards == Cards::Any
        || engine.cards == cards_of(vendor)
        || (vendor.is_some_and(|v| v != AMD && v != NVIDIA))
}

/// The prefixes of the switches Hyper30X and the engines read.
const SWITCHES: &[&str] = &["HYPER30X_", "VICTORY_", "DARNER_", "MIMALLOC_"];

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
    engine.builtin || program(engine).is_some_and(|p| p.is_file())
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
    /// The PC.
    pub vram_gb: u64,
    pub ram_gb: u64,
    pub threads: usize,
    pub gpu_name: &'a str,
    pub vendor: Option<u32>,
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
}

/// The start of `engine` (one of another author) for what is `wanted`;
/// `None` for Hyper or when it is not bundled.
pub fn start(engine: &Engine, wanted: &Wanted) -> Option<Start> {
    let program = program(engine).filter(|p| p.is_file())?;
    let dir = program.parent()?.to_path_buf();
    Some(start_at(engine, wanted, program, dir))
}

fn start_at(engine: &Engine, wanted: &Wanted, program: PathBuf, dir: PathBuf) -> Start {
    let cache = wanted.cache_dir.join("motores").join(engine.id);
    let data = wanted.data_dir.join("motores").join(engine.id);
    let game_dir = wanted.exe.parent().unwrap_or(Path::new(".")).to_path_buf();
    let (args, env) = match engine.id {
        "belobug" => belobug(wanted, &cache, &data, &game_dir),
        "victory-amd" => victory_amd(wanted, &cache, &data, &game_dir, &dir),
        _ => darner(wanted, &data),
    };
    Start {
        program,
        args,
        env,
        dir,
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
            vram_gb: 16,
            ram_gb: 32,
            threads: 32,
            gpu_name: "AMD Radeon RX 6950 XT",
            vendor: Some(AMD),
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
        assert_eq!(default_for(Some(AMD)).id, "hyper-amd");
        assert_eq!(default_for(Some(NVIDIA)).id, "hyper-nvidia");
        assert_eq!(default_for(None).id, "hyper-amd");
        assert_eq!(chosen(Some("belobug"), Some(NVIDIA)).id, "belobug");
        assert_eq!(chosen(Some("otro"), Some(NVIDIA)).id, "hyper-nvidia");
        assert!(suits(by_id("victory-amd").unwrap(), Some(AMD)));
        assert!(!suits(by_id("belobug").unwrap(), Some(NVIDIA)));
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
    }

    #[test]
    fn leftover_switches_of_every_engine_are_cleared() {
        for name in [
            "HYPER30X_FAST",
            "VICTORY_THIN",
            "DARNER_PANEL",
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

    #[test]
    fn radeons_are_told_apart_by_their_number() {
        assert_eq!(radeon_generation("AMD Radeon RX 6950 XT"), Some(2));
        assert_eq!(radeon_generation("AMD Radeon RX 7600"), Some(3));
        assert_eq!(radeon_generation("AMD Radeon RX 9070 XT"), Some(4));
        assert_eq!(radeon_generation("AMD Radeon(TM) Graphics"), None);
        assert_eq!(radeon_generation("NVIDIA GeForce RTX 4070"), None);
    }
}
