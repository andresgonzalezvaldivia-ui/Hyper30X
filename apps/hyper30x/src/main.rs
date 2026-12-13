//! `Hyper30X`: the command-line front end.
//!
//! Started without arguments (a double click) it opens the launcher window
//! (`gui`): pick the title's exe, the keys, the profile, and play; the game
//! then runs in a console of its own titled Hyper30X with the whole log.
//!
//! Every command reads the user's own files and writes only to stdout or to
//! the user's cache directory (outside the repository).

mod account;
mod amd;
mod census;
mod consola;
mod crash;
mod display;
mod engine_keys;
mod engines;
mod extras;
mod fetch;
mod gui;
mod inspect;
mod logo;
mod our_engine;
mod pc;
mod portwatch;
mod profile;
mod programs;
mod progress;
mod releases;
#[cfg(all(windows, feature = "diagnostics"))]
mod replay;
mod run;
mod screenshot;
mod setup_admin;
mod shader;
mod system;
mod title;
mod translate;
#[cfg(windows)]
mod warm;
mod zip;

/// Switchable graphics: the drivers of laptops with an integrated and a
/// dedicated GPU read these from the executable and run it on the dedicated
/// one (NVIDIA Optimus, AMD PowerXpress). `build.rs` exports them.
#[cfg(windows)]
#[allow(non_upper_case_globals)]
#[unsafe(no_mangle)]
#[used]
pub static NvOptimusEnablement: u32 = 1;
#[cfg(windows)]
#[allow(non_upper_case_globals)]
#[unsafe(no_mangle)]
#[used]
pub static AmdPowerXpressRequestHighPerformance: u32 = 1;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "Hyper30X",
    version,
    about = "Hyper30X: run an Xbox Series title natively on Windows"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
enum Command {
    /// Summarise one PE image: headers, sections, imports, TLS, build id.
    Inspect {
        file: PathBuf,
        /// List every imported function.
        #[arg(long)]
        imports: bool,
        /// List every exported function.
        #[arg(long)]
        exports: bool,
    },
    /// Aggregate the imports of every PE image under the given paths and
    /// show which ones our runtime covers. Defaults to the configured
    /// game and test-title directories.
    Census {
        paths: Vec<PathBuf>,
        /// Do not count host pass-through as covered.
        #[arg(long)]
        strict: bool,
        /// List every missing `dll!function`, most used first.
        #[arg(long)]
        missing: bool,
    },
    /// List the `dll!export` pairs an import library describes.
    LibExports {
        lib: PathBuf,
        /// List every export, not just per-DLL counts.
        #[arg(long)]
        list: bool,
    },
    /// Find shader containers in files or directories (also inside engine
    /// archives, if uncompressed) and report their layout.
    ShaderInfo {
        paths: Vec<PathBuf>,
        /// Print one line per container found and show why paths were skipped.
        #[arg(short, long)]
        verbose: bool,
        /// Also list the decoded native instructions (implies --verbose).
        #[arg(long)]
        disasm: bool,
    },
    /// Run every shader found (containers, SGD5 files) through the
    /// translator and report what it cannot handle yet.
    ///
    /// HYPER30X_HOST_WAVE overrides the host wave width, including with --warm.
    /// HYPER30X_HOST_MAX_WAVE is a compatibility alias. When both values are
    /// valid, HYPER30X_HOST_WAVE takes precedence. Zero means unknown width.
    /// For ordinary translation, HYPER30X_HOST_RDNA=1 selects RDNA float settings.
    Translate {
        paths: Vec<PathBuf>,
        /// Check emitted DXIL with dxil.dll's validator (`HYPER30X_DXIL`,
        /// else the newest Windows SDK's).
        #[arg(long)]
        validate: bool,
        /// Also create a host D3D12 pipeline for each emitted shader.
        #[arg(long)]
        pipelines: bool,
        /// Print one line per program and outcome.
        #[arg(long)]
        list: bool,
        /// Worker threads (default: every logical core).
        #[arg(long)]
        jobs: Option<usize>,
        /// Warm the run's shader cache: a file of shader hashes (the 16
        /// hex digits a run's log names a shader by, anywhere in a line);
        /// the containers with those hashes are translated into the
        /// cache and nothing else is done. Set `HYPER30X_HOST_WAVE` and
        /// `HYPER30X_VIEW_LIMIT` to what the run's log says of the host.
        #[arg(long)]
        warm: Option<PathBuf>,
    },
    /// Translate every shader found (as `translate` finds them) into the
    /// shader cache, so that no run has to: a few minutes, once per version
    /// of the translator. Translations an earlier build of the same version
    /// cached are made again, and those that came out different counted.
    /// In diagnostics builds, HYPER30X_LOG=debug shows skipped paths.
    Shaders {
        paths: Vec<PathBuf>,
        /// Worker threads (default: every logical core).
        #[arg(long)]
        jobs: Option<usize>,
        /// Also write every shader that does not translate to this file,
        /// one line each: hash, where it was found, why.
        #[arg(long)]
        list: Option<PathBuf>,
    },
    /// Make the host pipelines of every pipeline the title ever created
    /// (runs with `HYPER30X_PIPELINE_BOOK=1` write them down), so that the
    /// driver's cache on disk has them before a run needs one: once per change
    /// of the translator or the driver. Goes on where it was stopped.
    #[cfg(windows)]
    Warm {
        /// Processes at once (default: two thirds of the logical cores).
        #[arg(long)]
        jobs: Option<usize>,
        /// At most this many pipelines.
        #[arg(long)]
        limit: Option<usize>,
        /// Those made before too.
        #[arg(long)]
        again: bool,
        /// Only the pipelines earlier runs drew with.
        #[arg(long)]
        used: bool,
        /// (What the processes it starts are given.)
        #[arg(long, hide = true)]
        these: Option<String>,
    },
    /// Prepare, map and bind a title executable; with --execute, run it.
    Run {
        exe: PathBuf,
        /// What unimplemented imports do when called.
        #[arg(long, value_enum, default_value_t = Unimplemented::Trap)]
        unimplemented: Unimplemented,
        /// Disable host pass-through (everything must be implemented by us).
        #[arg(long)]
        strict: bool,
        /// Actually start the title. Without it, stop after binding.
        #[arg(long)]
        execute: bool,
        /// The console model the title sees (device type, memory).
        #[arg(long, value_enum, default_value_t = Console::SeriesX)]
        console: Console,
        /// Arguments for the title, after `--` (it reads the whole command
        /// line; a title that relaunches itself passes some).
        #[arg(last = true)]
        title_args: Vec<String>,
    },
    /// Run a captured frame's GPU work again (diagnostics builds; see
    /// docs/replay.md).
    #[cfg(all(windows, feature = "diagnostics"))]
    Replay(replay::Replay),
    /// Show the resolved configuration and check it.
    Config,
    /// Prepare the title for a quicker start: every shader of its shader
    /// archive translated into the cache (`shaders`), then the pipelines
    /// earlier runs drew with made ahead for the driver (`warm --used`).
    /// Minutes, once per new version of Hyper30X or of the driver; it goes
    /// on where it was stopped.
    Prepare { exe: PathBuf },
    /// AMD Fluid Motion Frames, the AMD driver's frame generation (a frame
    /// made between every two the game shows, for every game in full
    /// screen): whether it is on; --on or --off turns it on or off.
    Afmf {
        #[arg(long, conflicts_with = "off")]
        on: bool,
        #[arg(long)]
        off: bool,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Unimplemented {
    Trap,
    Zero,
}

#[derive(Clone, Copy, ValueEnum)]
enum Console {
    SeriesX,
    SeriesS,
}

/// The launcher's arguments: none (the settings choose its face) or one of
/// `--big-picture` and `--escritorio`; `None` for anything else (a command).
fn launcher_face(args: &[std::ffi::OsString]) -> Option<Option<bool>> {
    match args {
        [] => Some(None),
        [one] if one.as_os_str() == "--big-picture" => Some(Some(true)),
        [one] if one.as_os_str() == "--escritorio" => Some(Some(false)),
        _ => None,
    }
}

/// Whether to open the setup: `--setup`, or no arguments and an exe named
/// as one (`Hyper30X Setup.exe`, a copy of this one).
fn setup_face(args: &[std::ffi::OsString], exe: Option<&std::path::Path>) -> bool {
    match args {
        [one] => one.as_os_str() == "--setup",
        [] => exe
            .and_then(|e| e.file_stem())
            .is_some_and(|stem| stem.to_string_lossy().to_lowercase().contains("setup")),
        _ => false,
    }
}

fn main() -> Result<()> {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    // The setup's administrator part: nothing shown, nothing else done.
    if args.first().is_some_and(|a| a == "--setup-admin") {
        std::process::exit(setup_admin::main(&args[1..]));
    }
    if setup_face(&args, std::env::current_exe().ok().as_deref()) {
        console::release();
        return gui::run_setup();
    }
    // A double click: the launcher window, without the console Windows made.
    if let Some(big_picture) = launcher_face(&args) {
        console::release();
        return gui::run(big_picture);
    }
    display::dpi_aware();
    let config = hyper30x_core::Config::load().unwrap_or_default();
    // On an NVIDIA card, the profile without the patches that read the
    // title's memory over the bus (`profile::NOT_ON_NVIDIA`).
    let nvidia = hyper30x_gpu::adapter::preferred_gpu()
        .is_some_and(|gpu| gpu.vendor == hyper30x_gpu::adapter::NVIDIA);
    // SAFETY: first thing in `main`, before any other thread exists.
    let (applied, chosen) = unsafe {
        (
            profile::apply(config.profile.as_deref(), nvidia),
            display::apply(&config, display::asks_series_s(&args)),
        )
    };
    // SAFETY: as above, still the only thread.
    unsafe {
        profile::apply_extras(&config);
        profile::apply_low_memory(system::memory());
        profile::apply_threads();
    }
    let own_console = console::open();
    let result = start(&applied, &chosen);
    if let Err(e) = &result {
        eprintln!("\nHyper30X: error: {e:#}");
    }
    if own_console {
        console::wait_for_enter();
    }
    result
}

fn start(applied: &profile::Applied, chosen: &display::Chosen) -> Result<()> {
    hyper30x_core::logging::init("info");
    // The audio recorder `run` starts for `HYPER30X_AUDIO_CAPTURE`.
    #[cfg(all(windows, feature = "diagnostics"))]
    if hyper30x_hle::modules::audio::capture::child() {
        return Ok(());
    }
    console::banner();
    console::status(applied, chosen);
    let cli = Cli::parse();
    match cli.command {
        Command::Inspect {
            file,
            imports,
            exports,
        } => inspect::run(&file, imports, exports),
        Command::Census {
            paths,
            strict,
            missing,
        } => census::run(paths, strict, missing),
        Command::LibExports { lib, list } => inspect::lib_exports(&lib, list),
        Command::ShaderInfo {
            paths,
            verbose,
            disasm,
        } => shader::run(paths, verbose || disasm, disasm),
        Command::Translate {
            paths,
            validate,
            pipelines,
            list,
            jobs,
            warm,
        } => {
            // `HYPER30X_VIEW_LIMIT=<null slot>`: translate as on a host whose view heap is capped
            if let Some(n) = std::env::var("HYPER30X_VIEW_LIMIT")
                .ok()
                .and_then(|v| v.parse().ok())
            {
                hyper30x_shader::emit::set_view_heap_limit(n);
            }
            let wave = translate::host_wave::select(
                std::env::var("HYPER30X_HOST_WAVE").ok().as_deref(),
                std::env::var("HYPER30X_HOST_MAX_WAVE").ok().as_deref(),
                |message| eprintln!("{message}"),
            );
            if let Some(file) = warm {
                return translate::warm(paths, &file, jobs, wave);
            }
            translate::run(paths, validate, pipelines, list, jobs, wave)
        }
        Command::Shaders { paths, jobs, list } => translate::precompile(paths, jobs, list),
        #[cfg(windows)]
        Command::Warm {
            jobs,
            limit,
            again,
            used,
            these,
        } => warm::run(jobs, limit, again, used, these),
        Command::Run {
            exe,
            unimplemented,
            strict,
            execute,
            console,
            title_args,
        } => {
            account::let_in()?;
            hyper30x_hle::runtime::set_title_args(title_args);
            run::run(&exe, unimplemented, strict, execute, console)
        }
        #[cfg(all(windows, feature = "diagnostics"))]
        Command::Replay(options) => replay::run(options),
        Command::Config => show_config(),
        Command::Prepare { exe } => prepare(&exe),
        Command::Afmf { on, off } => {
            let now = if on || off {
                amd::set_afmf(on)
            } else {
                amd::read_afmf()
            };
            let now = now.map_err(|e| anyhow::anyhow!("AMD Fluid Motion Frames: {e}"))?;
            println!("AMD Fluid Motion Frames: {}", now.label());
            Ok(())
        }
    }
}

fn show_config() -> Result<()> {
    let cfg = hyper30x_core::Config::load()?;
    let status = |p: &Option<PathBuf>| match p {
        Some(p) if p.exists() => format!("{}", p.display()),
        Some(p) => format!("{}  (does not exist)", p.display()),
        None => "(not set)".to_owned(),
    };
    println!(
        "config file : {}",
        cfg.source
            .as_ref()
            .map_or("(none)".into(), |p| p.display().to_string())
    );
    println!("game_dir    : {}", status(&cfg.game_dir));
    println!("cache_dir   : {}", cfg.cache_dir.display());
    println!("data_dir    : {}", cfg.data_dir.display());
    for t in &cfg.test_titles {
        println!("test_title  : {}", status(&Some(t.clone())));
    }
    for p in cfg
        .game_dir
        .iter()
        .chain(&cfg.test_titles)
        .chain([&cfg.cache_dir, &cfg.data_dir])
    {
        if let Err(e) = hyper30x_core::ensure_outside_repo(p) {
            println!("POLICY VIOLATION: {e}");
        }
    }
    Ok(())
}

/// The file Hyper30X remembers the last chosen exe in.
/// `prepare`: the shaders of the title's shader archive (`shaders.rpf`
/// beside it, else its whole folder), then the pipelines runs drew with.
fn prepare(exe: &std::path::Path) -> Result<()> {
    let cache = hyper30x_core::Config::load().ok().map(|c| c.cache_dir);
    // Named in the cache while it runs: a launcher waits for it.
    let _running = cache.as_deref().and_then(system::Preparing::start);
    let folder = exe.parent().unwrap_or(std::path::Path::new("."));
    let archive = folder.join("shaders.rpf");
    let source = if archive.is_file() {
        archive
    } else {
        folder.to_owned()
    };
    println!(
        "Hyper30X: paso 1 de 2: traduciendo los shaders de {}",
        source.display()
    );
    translate::precompile(vec![source], None, None)?;
    if let Some(cache) = &cache {
        let _ = system::mark_prepared(cache);
    }
    #[cfg(windows)]
    {
        println!("\nHyper30X: paso 2 de 2: creando los pipelines que ya usaste");
        if let Err(e) = warm::run(None, None, false, true, None) {
            println!("Hyper30X: pipelines: {e:#} (se apuntan al jugar; vuelve a preparar despues)");
        }
    }
    println!("\nHyper30X: listo. El juego cargara mas rapido.");
    println!("{}", progress::line(progress::Step::Done));
    Ok(())
}

/// The exe picked last time, if it is still there.
fn last_exe() -> Option<PathBuf> {
    let text = std::fs::read_to_string(last_exe_file()?).ok()?;
    Some(PathBuf::from(text.trim())).filter(|exe| exe.is_file())
}

fn last_exe_file() -> Option<PathBuf> {
    hyper30x_core::Config::load()
        .ok()
        .map(|c| c.data_dir.join("hyper30x-last-exe.txt"))
}

/// Asks for the title's exe in a "Selecciona el exe" window, starting in
/// the folder of the last pick (or `game_dir`). `None` when cancelled.
#[cfg(windows)]
fn pick_exe() -> Result<Option<PathBuf>> {
    let last = last_exe_file().and_then(|f| std::fs::read_to_string(f).ok());
    let start = last
        .as_deref()
        .map(|l| PathBuf::from(l.trim()))
        .and_then(|p| p.parent().map(PathBuf::from))
        .filter(|d| d.is_dir())
        .or_else(|| hyper30x_core::Config::load().ok()?.game_dir);
    println!("Hyper30X: selecciona el exe del juego en la ventana...");
    let exe = open_file(
        "Hyper30X - Selecciona el exe del juego",
        "Ejecutable del juego (*.exe)\0*.exe\0Todos los archivos\0*.*\0\0",
        start,
    );
    if let Some(exe) = &exe {
        remember_exe(exe);
    }
    Ok(exe)
}

/// Asks for a picture (PNG or JPEG): the profile's, the home's background.
/// `None` when cancelled.
#[cfg(windows)]
fn pick_image() -> Result<Option<PathBuf>> {
    Ok(open_file(
        "Hyper30X - Elige una imagen",
        "Imagen (*.png;*.jpg;*.jpeg)\0*.png;*.jpg;*.jpeg\0\0",
        None,
    ))
}

#[cfg(not(windows))]
fn pick_image() -> Result<Option<PathBuf>> {
    anyhow::bail!("the picture picker needs Windows")
}

/// Windows' "open a file" window: `filter` is its pairs, each ended by a
/// NUL, the list by a second; it starts in `start`. `None` when cancelled.
#[cfg(windows)]
fn open_file(title: &str, filter: &str, start: Option<PathBuf>) -> Option<PathBuf> {
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST,
        OPENFILENAMEW,
    };
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let start = start.map(|d| wide(&d.display().to_string()));
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let title = wide(title);
    let mut file = vec![0u16; 4096];
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: file.len() as u32,
        lpstrInitialDir: start.as_ref().map_or(std::ptr::null(), |d| d.as_ptr()),
        lpstrTitle: title.as_ptr(),
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    // SAFETY: every buffer the dialog reads or writes lives through the call.
    if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
        return None;
    }
    let len = file.iter().position(|&c| c == 0).unwrap_or(file.len());
    Some(PathBuf::from(String::from_utf16_lossy(&file[..len])))
}

/// Remembers `exe` as the game chosen last: the launcher opens on it.
fn remember_exe(exe: &std::path::Path) {
    if let Some(f) = last_exe_file() {
        let _ = f.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(f, exe.display().to_string());
    }
}

#[cfg(not(windows))]
fn pick_exe() -> Result<Option<PathBuf>> {
    anyhow::bail!("the exe picker needs Windows; use: Hyper30X run <exe> --execute")
}

/// The console Hyper30X logs to.
mod console {
    /// Gives the process a console titled Hyper30X (creating one when
    /// started without). True when the console is ours alone, i.e. it
    /// closes with us and should wait before it does.
    #[cfg(windows)]
    pub fn open() -> bool {
        use windows_sys::Win32::System::Console::{
            AllocConsole, GetConsoleProcessList, GetConsoleWindow, SetConsoleTitleW,
        };
        // Started by Big Picture: no console window, the log in a file, and
        // nothing to wait for at the end.
        if hidden() {
            return false;
        }
        let title: Vec<u16> = "Hyper30X".encode_utf16().chain([0]).collect();
        let mut ids = [0u32; 2];
        // SAFETY: plain calls; the title is NUL-terminated and the list has room for 2.
        unsafe {
            if GetConsoleWindow().is_null() {
                AllocConsole();
            }
            SetConsoleTitleW(title.as_ptr());
            repair_standard_handles();
            GetConsoleProcessList(ids.as_mut_ptr(), ids.len() as u32) == 1
        }
    }

    /// A standard handle that is no console, file or pipe (a parent handed
    /// down one that names something else: writing to it fails, and a failed
    /// `eprintln!` in a call from the title ends the process) is replaced by
    /// the console's own. A redirection to a file or pipe stays.
    #[cfg(windows)]
    fn repair_standard_handles() {
        use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::Storage::FileSystem::{
            CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TYPE_UNKNOWN, GetFileType,
            OPEN_EXISTING,
        };
        use windows_sys::Win32::System::Console::{
            GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
        };
        for (which, device) in [
            (STD_INPUT_HANDLE, "CONIN$"),
            (STD_OUTPUT_HANDLE, "CONOUT$"),
            (STD_ERROR_HANDLE, "CONOUT$"),
        ] {
            let name: Vec<u16> = device.encode_utf16().chain([0]).collect();
            // SAFETY: plain calls on handles we only query, and a
            // NUL-terminated device name.
            unsafe {
                let handle = GetStdHandle(which);
                let broken = handle.is_null()
                    || handle == INVALID_HANDLE_VALUE
                    || GetFileType(handle) == FILE_TYPE_UNKNOWN;
                if !broken {
                    continue;
                }
                let console = CreateFileW(
                    name.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                );
                if console != INVALID_HANDLE_VALUE {
                    SetStdHandle(which, console);
                }
            }
        }
    }

    #[cfg(not(windows))]
    pub fn open() -> bool {
        false
    }

    /// `HYPER30X_SIN_CONSOLA=1`: the launcher's Big Picture started this run
    /// without a console, its output going to a file.
    pub fn hidden() -> bool {
        std::env::var_os("HYPER30X_SIN_CONSOLA").is_some_and(|v| v == "1")
    }

    /// Lets go of a console Windows made for this process alone (a double
    /// click): the launcher is a window, not a console. A console shared with
    /// a terminal stays.
    #[cfg(windows)]
    pub fn release() {
        use windows_sys::Win32::System::Console::{
            FreeConsole, GetConsoleProcessList, STD_ERROR_HANDLE, STD_INPUT_HANDLE,
            STD_OUTPUT_HANDLE, SetStdHandle,
        };
        let mut ids = [0u32; 2];
        // SAFETY: plain calls; the list has room for 2.
        unsafe {
            if GetConsoleProcessList(ids.as_mut_ptr(), ids.len() as u32) == 1 {
                FreeConsole();
                // The standard handles still name the console just let go:
                // a child given them (the game, Explorer) fails to start
                // (os error 6 or 50). None at all: a child with a console of
                // its own gets that console's.
                for handle in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
                    SetStdHandle(handle, std::ptr::null_mut());
                }
            }
        }
    }

    #[cfg(not(windows))]
    pub fn release() {}

    pub fn banner() {
        println!(
            r"
  _   _                       _____  _____ __  __
 | | | |_   _ _ __   ___ _ __|___ / / _ \ \/ /
 | |_| | | | | '_ \ / _ \ '__| |_ \| | | \  /
 |  _  | |_| | |_) |  __/ |   ___) | |_| /  \
 |_| |_|\__, | .__/ \___|_|  |____/ \___/_/\_\
        |___/|_|          v{}
",
            env!("CARGO_PKG_VERSION")
        );
        for line in key_lines() {
            println!("{line}");
        }
        println!();
    }

    /// The keys as the Xbox pad's controls, the user's own (`[teclas]`).
    fn key_lines() -> Vec<String> {
        use hyper30x_core::keys::{Bindings, Group, by_control, key_label};
        let config = hyper30x_core::Config::load().unwrap_or_default();
        let (bindings, _) = Bindings::from_table(&config.keys);
        let own = |id: &str| bindings.get(id).map_or("?".to_owned(), key_label);
        let mut lines = vec![" Teclas sin mando, como el mando de Xbox (cámbialas en el lanzador, Teclas):".to_owned()];
        for (name, group) in [
            ("A pie", Group::OnFoot),
            ("Vehículo", Group::Vehicle),
            ("Siempre", Group::Always),
        ] {
            lines.extend(wrapped(name, &by_control(&bindings, group)));
        }
        lines.extend(wrapped(
            "Ratón",
            &[
                "stick derecho (la cámara)".to_owned(),
                format!("{} lo suelta y lo vuelve a bloquear", own("soltar_raton")),
            ],
        ));
        lines.extend(wrapped(
            "Además",
            &[
                format!("{} cambia a pie / vehículo si se desincroniza", own("cambiar_modo")),
                "F11 o Alt+Enter: pantalla completa o ventana".to_owned(),
            ],
        ));
        lines
    }

    /// `parts` after `name`, joined by `·` and wrapped under it.
    fn wrapped(name: &str, parts: &[String]) -> Vec<String> {
        const WIDTH: usize = 96;
        let mut lines = Vec::new();
        let mut line = format!("   {name:<9}");
        let indent = " ".repeat(12);
        let mut first = true;
        for part in parts {
            let sep = if first { "" } else { " · " };
            if !first && line.chars().count() + sep.len() + part.chars().count() > WIDTH {
                lines.push(std::mem::replace(&mut line, indent.clone()));
                line.push_str(part);
            } else {
                line.push_str(sep);
                line.push_str(part);
            }
            first = false;
        }
        lines.push(line);
        lines
    }

    /// The GPU in use and the performance profile.
    pub fn status(applied: &crate::profile::Applied, chosen: &crate::display::Chosen) {
        use hyper30x_gpu::adapter::{preferred_gpu, vendor_name};
        match preferred_gpu() {
            Some(gpu) => println!(
                " GPU      {} ({}, {} MB)",
                gpu.name,
                vendor_name(gpu.vendor),
                gpu.memory_mb
            ),
            None => {
                println!(" GPU      ninguna con Direct3D 12 nivel 12_0; se usara la de Windows")
            }
        }
        let (name, other) = match applied.profile {
            crate::profile::Profile::Fast => ("rapido", "HYPER30X_PERFIL=seguro para el seguro"),
            crate::profile::Profile::Safe => ("seguro", "sin las vias mas nuevas"),
            crate::profile::Profile::Ultra => ("ultra", "el rapido y los parches del renderizador"),
        };
        println!(
            " Perfil   {name}: {} ajustes de rendimiento ({other})",
            applied.set.len() + applied.kept.len()
        );
        if !applied.kept.is_empty() {
            println!("          tuyos: {}", applied.kept.join(", "));
        }
        let size = chosen
            .output
            .map_or("la del juego".to_owned(), |(w, h)| format!("{w}x{h}"));
        println!(
            " Pantalla {} · resolucion {size}",
            if chosen.fullscreen {
                "completa"
            } else {
                "en ventana"
            }
        );
        if chosen.capped {
            println!(" Aviso    perfil Series S: 1920x1080 como mucho (con mas no arranca)");
        }
        if let Some(other) = &applied.unknown {
            println!(" Aviso    perfil \"{other}\" desconocido; uso el rapido");
        }
        if let Some(bytes) = crate::system::memory() {
            let gb = crate::system::gb(bytes);
            let asked = std::env::var("HYPER30X_POCA_MEMORIA").ok();
            if crate::profile::saves_memory(Some(bytes), asked.as_deref()) {
                println!(
                    " Equipo   {gb} GB de RAM: modo de poca memoria (HYPER30X_POCA_MEMORIA=0 lo apaga); cierra otros programas"
                );
            } else if crate::profile::low_memory(Some(bytes)) {
                println!(
                    " Equipo   {gb} GB de RAM: modo de poca memoria apagado; el juego usa 30-46 GB"
                );
            } else {
                println!(" Equipo   {gb} GB de RAM");
            }
        }
        println!();
    }

    /// Keeps a console we opened readable after the run ends.
    pub fn wait_for_enter() {
        println!("\nHyper30X: termino. Pulsa Enter para cerrar.");
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
    }
}

/// Paths given on the command line, or the configured game + test titles.
pub(crate) fn default_paths(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    if !paths.is_empty() {
        return Ok(paths);
    }
    let cfg = hyper30x_core::Config::load()?;
    let all: Vec<PathBuf> = cfg.game_dir.into_iter().chain(cfg.test_titles).collect();
    anyhow::ensure!(
        !all.is_empty(),
        "no paths given and none configured (see hyper30x.example.toml)"
    );
    Ok(all)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_launcher_face_comes_from_one_argument() {
        let args = |list: &[&str]| {
            list.iter()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>()
        };
        assert_eq!(super::launcher_face(&args(&[])), Some(None));
        assert_eq!(
            super::launcher_face(&args(&["--big-picture"])),
            Some(Some(true))
        );
        assert_eq!(
            super::launcher_face(&args(&["--escritorio"])),
            Some(Some(false))
        );
        assert_eq!(super::launcher_face(&args(&["run", "x.exe"])), None);
    }

    #[test]
    fn the_setup_opens_by_name_or_by_argument() {
        use std::path::Path;
        let args = |list: &[&str]| {
            list.iter()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>()
        };
        let setup = Some(Path::new(r"D:\Hyper30X\Hyper30X Setup.exe"));
        let launcher = Some(Path::new(r"D:\Hyper30X\Hyper30X.exe"));
        assert!(super::setup_face(&args(&[]), setup));
        assert!(!super::setup_face(&args(&[]), launcher));
        assert!(super::setup_face(&args(&["--setup"]), launcher));
        // A command, or Big Picture asked for, from the setup's copy too.
        assert!(!super::setup_face(&args(&["--big-picture"]), setup));
        assert!(!super::setup_face(&args(&["afmf"]), setup));
        assert!(!super::setup_face(&args(&[]), None));
    }
}
