//! Where the user's files live.
//!
//! Resolution order for each value: environment variable, then the config
//! file (`HYPER30X_CONFIG`, else `hyper30x.toml` in the current folder, beside
//! the executable or in `%LOCALAPPDATA%\Hyper30X\`), then the default.
//! See `hyper30x.example.toml` at the repository root.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::policy::ensure_outside_repo;

#[derive(Debug, Default, Clone)]
pub struct Config {
    /// The user's dump of the title.
    pub game_dir: Option<PathBuf>,
    /// Folder containing the PC FidelityFX upscaler for the optional FSR profile.
    pub fidelityfx_dir: Option<PathBuf>,
    /// Root for all derived data. Always outside the repository.
    pub cache_dir: PathBuf,
    /// What titles write and must keep (persistent local storage). Never
    /// inside the cache, which may be deleted at any time.
    pub data_dir: PathBuf,
    /// Other titles used to exercise platform-level code.
    pub test_titles: Vec<PathBuf>,
    /// The config file that was read, if any.
    pub source: Option<PathBuf>,
    /// The performance profile asked for (`HYPER30X_PERFIL`, else
    /// `[rendimiento].perfil`): `rapido` or `seguro`; `None` is the default.
    pub profile: Option<String>,
    /// `[teclas]`: action id to key name (`crate::keys`).
    pub keys: BTreeMap<String, String>,
    /// `[raton].sensibilidad`.
    pub mouse_sensitivity: Option<f32>,
    /// `[raton].invertir_y`.
    pub invert_y: Option<bool>,
    /// `[pantalla].completa`: the title's window over the whole screen.
    pub fullscreen: Option<bool>,
    /// `[pantalla].resolucion`: `auto` (the screen's) or one of the title's
    /// output sizes, `1280x720` to `3840x2160`.
    pub resolution: Option<String>,
    /// `[rendimiento].mas_fps`: the title may go above 30 fps.
    pub unlocked_fps: Option<bool>,
    /// `[rendimiento].series_s`: the Series S profile (1080p, faster).
    pub series_s: Option<bool>,
    /// `[rendimiento].trazado_rayos`: the title's ray-traced indirect light.
    pub ray_tracing: Option<bool>,
    /// `[rendimiento].hilos_extra`: Hyper AMD takes threads of the processor
    /// for itself: more FPS, not always even.
    pub extra_threads: Option<bool>,
    /// `[lanzador].abrir_en_big_picture`: the launcher opens in Big Picture
    /// (full screen, for a controller); `None` is the default, no: the
    /// desktop window. (The `big_picture` key of 1.0 and before, which the
    /// launcher wrote as yes for everyone, is read and left out.)
    pub big_picture: Option<bool>,
    /// `[lanzador].idioma`: the launcher's language, `es` or `en`; `None`
    /// is the system's.
    pub language: Option<String>,
    /// `[lanzador].motor`: the engine the game runs on (`crate::engines`);
    /// `None` is the one for the PC's card.
    pub engine: Option<String>,
    /// `[pantalla].contador_fps`: the FPS counter on the picture from the
    /// start (F3 in the game hides and shows it); `None` is the default, yes.
    pub fps_counter: Option<bool>,
    /// `[mando].usar`: an Xbox controller plugged in plays (the keyboard and
    /// mouse always do); `None` is the default, yes.
    pub controller: Option<bool>,
    /// `[pantalla].desenfoque_movimiento`: the title's motion blur, which the
    /// launcher writes into the title's own settings before it starts;
    /// `None` is the default, off (at the frame rates of a PC it smears).
    pub motion_blur: Option<bool>,
    /// `[lanzador].cerrar_al_jugar`: the programs (their exe names) the
    /// launcher closes when the game starts, as the setup chose them.
    pub close_while_playing: Vec<String>,
}

/// What the launcher saves into the config file.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub profile: Option<String>,
    pub keys: BTreeMap<String, String>,
    pub mouse_sensitivity: f32,
    pub invert_y: bool,
    pub fullscreen: bool,
    pub resolution: String,
    pub unlocked_fps: bool,
    pub series_s: bool,
    pub ray_tracing: bool,
    pub extra_threads: bool,
    pub big_picture: bool,
    pub motion_blur: bool,
    pub language: String,
    pub engine: String,
    pub fps_counter: bool,
    pub controller: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileConfig {
    #[serde(default)]
    paths: FilePaths,
    #[serde(default, rename = "rendimiento")]
    performance: FilePerformance,
    #[serde(default, rename = "teclas")]
    keys: BTreeMap<String, String>,
    #[serde(default, rename = "raton")]
    mouse: FileMouse,
    #[serde(default, rename = "pantalla")]
    display: FileDisplay,
    #[serde(default, rename = "lanzador")]
    launcher: FileLauncher,
    #[serde(default, rename = "mando")]
    controller: FileController,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileLauncher {
    /// 1.0's key, written as yes for everyone: read and left out.
    #[serde(rename = "big_picture")]
    _old_big_picture: Option<bool>,
    #[serde(rename = "abrir_en_big_picture")]
    big_picture: Option<bool>,
    #[serde(rename = "idioma")]
    language: Option<String>,
    #[serde(rename = "motor")]
    engine: Option<String>,
    #[serde(default, rename = "cerrar_al_jugar")]
    close_while_playing: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileDisplay {
    #[serde(rename = "completa")]
    fullscreen: Option<bool>,
    #[serde(rename = "resolucion")]
    resolution: Option<String>,
    #[serde(rename = "desenfoque_movimiento")]
    motion_blur: Option<bool>,
    #[serde(rename = "contador_fps")]
    fps_counter: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileController {
    usar: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FileMouse {
    #[serde(rename = "sensibilidad")]
    sensitivity: Option<f32>,
    #[serde(rename = "invertir_y")]
    invert_y: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FilePerformance {
    #[serde(rename = "perfil")]
    profile: Option<String>,
    #[serde(rename = "mas_fps")]
    unlocked_fps: Option<bool>,
    #[serde(rename = "series_s")]
    series_s: Option<bool>,
    #[serde(rename = "trazado_rayos")]
    ray_tracing: Option<bool>,
    #[serde(rename = "hilos_extra")]
    extra_threads: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FilePaths {
    game_dir: Option<PathBuf>,
    fidelityfx_dir: Option<PathBuf>,
    cache_dir: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    #[serde(default)]
    test_titles: Vec<PathBuf>,
}

impl Config {
    /// Loads configuration from the environment and the config file.
    pub fn load() -> Result<Self> {
        let explicit = explicit_config_path(|k| std::env::var_os(k));
        // The folder it runs in, the executable's own (a portable copy, or a
        // start from another folder), then the user folder's.
        let path = explicit.clone().unwrap_or_else(|| {
            let here = PathBuf::from("hyper30x.toml");
            let beside_exe = std::env::current_exe()
                .ok()
                .and_then(|exe| Some(exe.parent()?.join("hyper30x.toml")));
            [
                Some(here.clone()),
                beside_exe,
                default_dir("hyper30x.toml").ok(),
            ]
            .into_iter()
            .flatten()
            .find(|p| p.is_file())
            .unwrap_or(here)
        });
        let file = if path.is_file() {
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("reading {}", path.display()))?;
            Some((path, text))
        } else if let Some(p) = explicit {
            anyhow::bail!(
                "HYPER30X_CONFIG points at {}, which does not exist",
                p.display()
            );
        } else {
            None
        };
        let (source, parsed) = match file {
            Some((path, text)) => {
                let parsed: FileConfig =
                    toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
                (Some(path), parsed)
            }
            None => (None, FileConfig::default()),
        };
        let mut cfg = Self::resolve(parsed.paths, source, |k| std::env::var_os(k))?;
        cfg.profile = profile(
            std::env::var_os("HYPER30X_PERFIL"),
            parsed.performance.profile,
        );
        cfg.keys = parsed.keys;
        cfg.mouse_sensitivity = parsed.mouse.sensitivity;
        cfg.invert_y = parsed.mouse.invert_y;
        cfg.fullscreen = parsed.display.fullscreen;
        cfg.unlocked_fps = parsed.performance.unlocked_fps;
        cfg.series_s = parsed.performance.series_s;
        cfg.ray_tracing = parsed.performance.ray_tracing;
        cfg.extra_threads = parsed.performance.extra_threads;
        cfg.resolution = parsed.display.resolution;
        cfg.big_picture = parsed.launcher.big_picture;
        cfg.language = parsed.launcher.language;
        cfg.engine = parsed.launcher.engine;
        cfg.fps_counter = parsed.display.fps_counter;
        cfg.controller = parsed.controller.usar;
        cfg.motion_blur = parsed.display.motion_blur;
        cfg.close_while_playing = parsed.launcher.close_while_playing;
        Ok(cfg)
    }

    /// The file the launcher saves to: the one that was read, else
    /// `%LOCALAPPDATA%\Hyper30X\hyper30x.toml`.
    pub fn settings_file(&self) -> Result<PathBuf> {
        match &self.source {
            // `hyper30x.toml` found in the current folder.
            Some(path) if path.is_relative() => Ok(std::env::current_dir()?.join(path)),
            Some(path) => Ok(path.clone()),
            None => default_dir("hyper30x.toml"),
        }
    }

    fn resolve(
        file: FilePaths,
        source: Option<PathBuf>,
        env: impl Fn(&str) -> Option<std::ffi::OsString>,
    ) -> Result<Self> {
        let env_path = |k: &str| env(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let test_titles = match env("HYPER30X_TEST_TITLES") {
            Some(v) if !v.is_empty() => std::env::split_paths(&v)
                .filter(|p| !p.as_os_str().is_empty())
                .collect(),
            _ => file.test_titles,
        };
        let cache_dir = env_path("HYPER30X_CACHE_DIR")
            .or(file.cache_dir)
            .map_or_else(|| default_dir("cache"), Ok)?;
        let data_dir = env_path("HYPER30X_DATA_DIR")
            .or(file.data_dir)
            .map_or_else(|| default_dir("data"), Ok)?;
        Ok(Config {
            game_dir: env_path("HYPER30X_GAME_DIR").or(file.game_dir),
            fidelityfx_dir: env_path("HYPER30X_FIDELITYFX_DIR").or(file.fidelityfx_dir),
            cache_dir,
            data_dir,
            test_titles,
            source,
            profile: None,
            keys: BTreeMap::new(),
            mouse_sensitivity: None,
            invert_y: None,
            fullscreen: None,
            resolution: None,
            unlocked_fps: None,
            series_s: None,
            ray_tracing: None,
            extra_threads: None,
            big_picture: None,
            language: None,
            engine: None,
            fps_counter: None,
            controller: None,
            motion_blur: None,
            close_while_playing: Vec::new(),
        })
    }

    /// The game directory, or a helpful error if it is not configured.
    pub fn require_game_dir(&self) -> Result<&Path> {
        self.game_dir.as_deref().context(
            "no game directory configured: set HYPER30X_GAME_DIR or [paths].game_dir in \
             hyper30x.toml (see hyper30x.example.toml)",
        )
    }

    /// Returns `<cache>/<sub>`, creating it, after checking the asset policy.
    pub fn cache_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.cache_dir, sub)
    }

    /// Returns `<data>/<sub>`, creating it, after checking the asset policy.
    pub fn data_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.data_dir, sub)
    }
}

/// The config file explicitly named by the environment, if any. An empty
/// `HYPER30X_CONFIG` means unset, like the other path variables.
fn explicit_config_path(env: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    env("HYPER30X_CONFIG")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// The config file at `path` as a table; empty when there is none.
fn read_table(path: &Path) -> Result<toml::Table> {
    match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).with_context(|| format!("parsing {}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(toml::Table::new()),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Writes `table` as the config file at `path`, creating its folder.
fn write_table(path: &Path, table: &toml::Table) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    let text = format!(
        "# Hyper30X: ajustes guardados por el lanzador (ver hyper30x.example.toml).\n\n{}",
        toml::to_string_pretty(table)?
    );
    let partial = path.with_extension("toml.partial");
    std::fs::write(&partial, text).with_context(|| format!("writing {}", partial.display()))?;
    std::fs::rename(&partial, path).with_context(|| format!("writing {}", path.display()))
}

/// `[lanzador]` of `table`, made when missing (another value there is
/// replaced by a table).
fn launcher_table(table: &mut toml::Table) -> &mut toml::Table {
    let entry = table
        .entry("lanzador")
        .or_insert_with(|| toml::Value::Table(toml::Table::new()));
    if !entry.is_table() {
        *entry = toml::Value::Table(toml::Table::new());
    }
    entry.as_table_mut().expect("made a table above")
}

/// Writes the programs to close when the game starts
/// (`[lanzador].cerrar_al_jugar`) into the config file at `path`, keeping
/// everything else in it; none removes the key.
pub fn save_close_while_playing(path: &Path, programs: &[String]) -> Result<()> {
    let mut table = read_table(path)?;
    let launcher = launcher_table(&mut table);
    if programs.is_empty() {
        launcher.remove("cerrar_al_jugar");
    } else {
        launcher.insert(
            "cerrar_al_jugar".into(),
            toml::Value::Array(
                programs
                    .iter()
                    .map(|p| toml::Value::String(p.clone()))
                    .collect(),
            ),
        );
    }
    write_table(path, &table)
}

/// Writes `settings` into the config file at `path` (`[rendimiento]`,
/// `[raton]`, `[teclas]`), keeping its other tables such as `[paths]` and
/// the other keys of `[lanzador]`; creates the file and its folder when
/// missing. Comments are not kept.
pub fn save_settings(path: &Path, settings: &Settings) -> Result<()> {
    use toml::{Table, Value};
    let mut table = read_table(path)?;
    let mut performance = Table::new();
    if let Some(profile) = &settings.profile {
        performance.insert("perfil".into(), Value::String(profile.clone()));
    }
    performance.insert("mas_fps".into(), Value::Boolean(settings.unlocked_fps));
    performance.insert("series_s".into(), Value::Boolean(settings.series_s));
    performance.insert("trazado_rayos".into(), Value::Boolean(settings.ray_tracing));
    performance.insert("hilos_extra".into(), Value::Boolean(settings.extra_threads));
    table.insert("rendimiento".into(), Value::Table(performance));
    let mut mouse = Table::new();
    let sensitivity = (f64::from(settings.mouse_sensitivity) * 100.0).round() / 100.0;
    mouse.insert("sensibilidad".into(), Value::Float(sensitivity));
    mouse.insert("invertir_y".into(), Value::Boolean(settings.invert_y));
    table.insert("raton".into(), Value::Table(mouse));
    let mut display = Table::new();
    display.insert("completa".into(), Value::Boolean(settings.fullscreen));
    display.insert(
        "resolucion".into(),
        Value::String(settings.resolution.clone()),
    );
    display.insert(
        "desenfoque_movimiento".into(),
        Value::Boolean(settings.motion_blur),
    );
    display.insert("contador_fps".into(), Value::Boolean(settings.fps_counter));
    table.insert("pantalla".into(), Value::Table(display));
    let mut controller = Table::new();
    controller.insert("usar".into(), Value::Boolean(settings.controller));
    table.insert("mando".into(), Value::Table(controller));
    let launcher = launcher_table(&mut table);
    launcher.remove("big_picture");
    launcher.insert(
        "abrir_en_big_picture".into(),
        Value::Boolean(settings.big_picture),
    );
    launcher.insert("idioma".into(), Value::String(settings.language.clone()));
    launcher.insert("motor".into(), Value::String(settings.engine.clone()));
    let keys: Table = settings
        .keys
        .iter()
        .map(|(id, key)| (id.clone(), Value::String(key.clone())))
        .collect();
    table.insert("teclas".into(), Value::Table(keys));
    write_table(path, &table)
}

/// The profile: a non-empty environment value, else the file's; trimmed and
/// lower-cased.
fn profile(env: Option<std::ffi::OsString>, file: Option<String>) -> Option<String> {
    env.map(|v| v.to_string_lossy().into_owned())
        .filter(|v| !v.trim().is_empty())
        .or(file)
        .map(|v| v.trim().to_lowercase())
}

fn subdir(root: &Path, sub: &str) -> Result<PathBuf> {
    let dir = root.join(sub);
    ensure_outside_repo(&dir)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    Ok(dir)
}

/// `%LOCALAPPDATA%/Hyper30X/<name>` (elsewhere the XDG or home cache).
fn default_dir(name: &str) -> Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_CACHE_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .context(
            "cannot determine a user directory; set HYPER30X_CACHE_DIR and HYPER30X_DATA_DIR",
        )?;
    Ok(base.join("Hyper30X").join(name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    #[test]
    fn environment_overrides_file() {
        let file = FilePaths {
            game_dir: Some("from-file".into()),
            cache_dir: Some("cache-from-file".into()),
            ..Default::default()
        };
        let env = |k: &str| (k == "HYPER30X_GAME_DIR").then(|| OsString::from("from-env"));
        let cfg = Config::resolve(file, None, env).unwrap();
        assert_eq!(cfg.game_dir.unwrap(), PathBuf::from("from-env"));
        assert_eq!(cfg.cache_dir, PathBuf::from("cache-from-file"));
    }

    #[test]
    fn empty_env_values_are_ignored() {
        let file = FilePaths {
            game_dir: Some("from-file".into()),
            ..Default::default()
        };
        let env = |k: &str| (k == "HYPER30X_GAME_DIR").then(OsString::new);
        let cfg = Config::resolve(file, None, env).unwrap();
        assert_eq!(cfg.game_dir.unwrap(), PathBuf::from("from-file"));
    }

    #[test]
    fn empty_test_titles_env_is_ignored() {
        let file = FilePaths {
            test_titles: vec!["from-file".into()],
            ..Default::default()
        };
        let env = |k: &str| (k == "HYPER30X_TEST_TITLES").then(OsString::new);
        let cfg = Config::resolve(file, None, env).unwrap();
        assert_eq!(cfg.test_titles, vec![PathBuf::from("from-file")]);
    }

    #[test]
    fn test_titles_env_splits_paths() {
        let value = std::env::join_paths(["first", "second"]).unwrap();
        let file = FilePaths::default();
        let env = |k: &str| (k == "HYPER30X_TEST_TITLES").then(|| value.clone());
        let cfg = Config::resolve(file, None, env).unwrap();
        assert_eq!(
            cfg.test_titles,
            vec![PathBuf::from("first"), PathBuf::from("second")]
        );
    }

    #[test]
    fn empty_config_env_is_ignored() {
        let empty = |k: &str| (k == "HYPER30X_CONFIG").then(OsString::new);
        assert_eq!(explicit_config_path(empty), None);
        let set = |k: &str| (k == "HYPER30X_CONFIG").then(|| OsString::from("custom.toml"));
        assert_eq!(
            explicit_config_path(set),
            Some(PathBuf::from("custom.toml"))
        );
    }

    #[test]
    fn example_config_parses() {
        let text = include_str!("../../../hyper30x.example.toml");
        let parsed: FileConfig = toml::from_str(text).unwrap();
        assert!(parsed.paths.game_dir.is_some());
        assert_eq!(parsed.performance.profile.as_deref(), Some("rapido"));
        assert_eq!(
            (
                parsed.performance.unlocked_fps,
                parsed.performance.series_s,
                parsed.performance.ray_tracing
            ),
            (Some(false), Some(false), Some(false))
        );
        assert_eq!(parsed.launcher.big_picture, Some(false));
        assert_eq!(parsed.launcher.language.as_deref(), Some("es"));
        assert_eq!(parsed.launcher.engine.as_deref(), Some("hyper-amd"));
        assert_eq!(parsed.display.motion_blur, Some(false));
        assert_eq!(parsed.display.fps_counter, Some(true));
        assert_eq!(parsed.controller.usar, Some(true));
    }

    /// 1.0 wrote `big_picture = true` for everyone: it parses, and the
    /// launcher opens in its desktop window all the same.
    #[test]
    fn the_old_big_picture_key_is_left_out() {
        let parsed: FileConfig = toml::from_str("[lanzador]\nbig_picture = true\n").unwrap();
        assert_eq!(parsed.launcher.big_picture, None);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hyper30x.toml");
        std::fs::write(&path, "[lanzador]\nbig_picture = true\n").unwrap();
        save_settings(&path, &settings_for_tests()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("big_picture = true"), "{text}");
        let parsed: FileConfig = toml::from_str(&text).unwrap();
        assert_eq!(parsed.launcher.big_picture, Some(false));
    }

    fn settings_for_tests() -> Settings {
        Settings {
            profile: Some("ultra".into()),
            keys: BTreeMap::new(),
            mouse_sensitivity: 1.0,
            invert_y: false,
            fullscreen: true,
            resolution: "auto".into(),
            unlocked_fps: false,
            series_s: false,
            ray_tracing: false,
            extra_threads: false,
            big_picture: false,
            motion_blur: false,
            language: "es".into(),
            engine: "hyper-amd".into(),
            fps_counter: true,
            controller: true,
        }
    }

    #[test]
    fn saved_settings_keep_the_paths_and_read_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hyper30x.toml");
        std::fs::write(&path, "[paths]\ncache_dir = 'D:\\x\\cache'\n").unwrap();
        let settings = Settings {
            profile: Some("seguro".into()),
            keys: BTreeMap::from([("saltar".into(), "X".into())]),
            mouse_sensitivity: 1.25,
            invert_y: true,
            fullscreen: false,
            resolution: "1280x720".into(),
            unlocked_fps: true,
            series_s: false,
            ray_tracing: true,
            extra_threads: true,
            big_picture: false,
            motion_blur: true,
            language: "en".into(),
            engine: "belobug".into(),
            fps_counter: false,
            controller: false,
        };
        save_settings(&path, &settings).unwrap();
        let parsed: FileConfig = toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(parsed.paths.cache_dir, Some(PathBuf::from("D:\\x\\cache")));
        assert_eq!(parsed.performance.profile.as_deref(), Some("seguro"));
        assert_eq!(parsed.keys.get("saltar").map(String::as_str), Some("X"));
        assert_eq!(
            (parsed.mouse.sensitivity, parsed.mouse.invert_y),
            (Some(1.25), Some(true))
        );
        assert_eq!(parsed.display.fullscreen, Some(false));
        assert_eq!(
            (
                parsed.performance.unlocked_fps,
                parsed.performance.series_s,
                parsed.performance.ray_tracing
            ),
            (Some(true), Some(false), Some(true))
        );
        assert_eq!(parsed.performance.extra_threads, Some(true));
        assert_eq!(parsed.display.resolution.as_deref(), Some("1280x720"));
        assert_eq!(parsed.launcher.big_picture, Some(false));
        assert_eq!(parsed.display.motion_blur, Some(true));
        assert_eq!(
            (
                parsed.launcher.language.as_deref(),
                parsed.launcher.engine.as_deref(),
                parsed.display.fps_counter,
                parsed.controller.usar
            ),
            (Some("en"), Some("belobug"), Some(false), Some(false))
        );
        // A missing file is made, folder and all.
        let fresh = dir.path().join("nuevo").join("hyper30x.toml");
        save_settings(&fresh, &settings).unwrap();
        assert!(fresh.is_file());
    }

    #[test]
    fn the_programs_to_close_are_saved_beside_the_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hyper30x.toml");
        std::fs::write(&path, "[paths]\ncache_dir = 'D:\\x\\cache'\n").unwrap();
        let programs = vec!["steam.exe".to_owned(), "wallpaper64.exe".to_owned()];
        save_close_while_playing(&path, &programs).unwrap();
        let read = |path: &Path| -> FileConfig {
            toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
        };
        assert_eq!(read(&path).launcher.close_while_playing, programs);
        // The launcher's own save keeps them, and they keep its settings.
        let settings = Settings {
            big_picture: true,
            ..settings_for_tests()
        };
        save_settings(&path, &settings).unwrap();
        let parsed = read(&path);
        assert_eq!(parsed.launcher.close_while_playing, programs);
        assert_eq!(parsed.launcher.big_picture, Some(true));
        assert_eq!(parsed.paths.cache_dir, Some(PathBuf::from("D:\\x\\cache")));
        // None: the key goes.
        save_close_while_playing(&path, &[]).unwrap();
        let parsed = read(&path);
        assert!(parsed.launcher.close_while_playing.is_empty());
        assert_eq!(parsed.launcher.big_picture, Some(true));
        assert_eq!(parsed.performance.profile.as_deref(), Some("ultra"));
    }

    #[test]
    fn profile_env_overrides_file() {
        let file = Some("rapido".to_owned());
        assert_eq!(
            profile(Some(" Seguro ".into()), file.clone()).as_deref(),
            Some("seguro")
        );
        assert_eq!(
            profile(Some("".into()), file.clone()).as_deref(),
            Some("rapido")
        );
        assert_eq!(profile(None, None), None);
    }

    #[test]
    fn cache_inside_repo_is_refused() {
        let inside = Path::new(env!("CARGO_MANIFEST_DIR")).join("cache");
        let cfg = Config {
            cache_dir: inside,
            ..Default::default()
        };
        assert!(cfg.cache_subdir("x").is_err());
    }

    #[test]
    fn data_inside_repo_is_refused() {
        let inside = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let cfg = Config {
            data_dir: inside,
            ..Default::default()
        };
        assert!(cfg.data_subdir("x").is_err());
    }
}
