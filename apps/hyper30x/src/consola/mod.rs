//! Big Picture's own data, in `consola.toml` in the data folder (not in
//! `hyper30x.toml`, whose reader refuses keys it does not know, so that an
//! older Hyper30X still reads its settings): the player's profile, the
//! library of games with their play time, the milestones earned, the last
//! sessions, the guide's controller and keys, the sounds, and what choosing
//! a game does.
//!
//! The saved structures name their fields as the file's keys, in Spanish.

pub mod milestones;
pub mod notices;
pub mod when;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The history keeps this many sessions, the newest.
pub const HISTORY: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Console {
    #[serde(rename = "perfil")]
    pub player: Player,
    #[serde(rename = "mando")]
    pub pad: PadPrefs,
    #[serde(rename = "sonido")]
    pub sound: SoundPrefs,
    #[serde(rename = "interfaz")]
    pub ui: UiPrefs,
    #[serde(rename = "juegos")]
    pub games: Vec<Game>,
    #[serde(rename = "hitos")]
    pub earned: Vec<Earned>,
    #[serde(rename = "historial")]
    pub history: Vec<Session>,
}

/// The player: the name the games are given, the picture, and the home's
/// colour and background.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Player {
    pub nombre: String,
    /// A copy of the chosen picture in the data folder, or the initial.
    pub imagen: Option<PathBuf>,
    pub color: Accent,
    pub fondo: Background,
    /// With `fondo = "imagen"`.
    pub imagen_fondo: Option<PathBuf>,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            nombre: "Jugador".to_owned(),
            imagen: None,
            color: Accent::Azul,
            fondo: Background::Arte,
            imagen_fondo: None,
        }
    }
}

/// The colour of what is chosen: Hyper30X's blue, or another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Azul,
    Verde,
    Rojo,
    Naranja,
    Morado,
    Rosa,
    Cian,
    Blanco,
}

impl Accent {
    pub const ALL: [Accent; 8] = [
        Accent::Azul,
        Accent::Verde,
        Accent::Rojo,
        Accent::Naranja,
        Accent::Morado,
        Accent::Rosa,
        Accent::Cian,
        Accent::Blanco,
    ];

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Accent::Azul => [0x3D, 0x84, 0xF5],
            Accent::Verde => [0x3F, 0xB9, 0x50],
            Accent::Rojo => [0xE5, 0x4B, 0x4B],
            Accent::Naranja => [0xF0, 0x8A, 0x24],
            Accent::Morado => [0x8E, 0x63, 0xE8],
            Accent::Rosa => [0xE0, 0x5F, 0xA8],
            Accent::Cian => [0x2B, 0xB8, 0xC9],
            Accent::Blanco => [0xEC, 0xEE, 0xF2],
        }
    }
}

/// What fills the home behind the games.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Background {
    /// The chosen game's own picture.
    #[default]
    Arte,
    /// The colour, plain.
    Color,
    /// A picture of the player's.
    Imagen,
}

/// How the guide opens: the controller's centre button, Back + Start held,
/// and the two keys (virtual-key codes).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PadPrefs {
    pub guia_boton_central: bool,
    pub guia_atras_menu: bool,
    pub tecla_guia: u8,
    pub tecla_captura: u8,
}

impl Default for PadPrefs {
    fn default() -> Self {
        PadPrefs {
            guia_boton_central: true,
            guia_atras_menu: true,
            tecla_guia: 0x70,    // F1
            tecla_captura: 0x7B, // F12
        }
    }
}

/// Big Picture's sounds: on or off, and how loud, from 0 to 100.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundPrefs {
    pub activados: bool,
    /// From 0 to 100; any whole number in the file is read as the nearest.
    #[serde(deserialize_with = "any_volume")]
    pub volumen: u8,
}

/// A volume written by hand (`300`, `-5`) is read as the nearest one, so the
/// rest of the file is not lost with it.
fn any_volume<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    Ok(i64::deserialize(d)?.clamp(0, 100) as u8)
}

impl Default for SoundPrefs {
    fn default() -> Self {
        SoundPrefs {
            activados: true,
            volumen: 70,
        }
    }
}

impl SoundPrefs {
    /// The volume, from 0 to 100, whatever the file says.
    pub fn volume(&self) -> u8 {
        self.volumen.min(100)
    }

    /// Ten up, up to 100.
    pub fn louder(self) -> Self {
        SoundPrefs {
            volumen: (self.volume() + 10).min(100),
            ..self
        }
    }

    /// Ten down, down to 0.
    pub fn quieter(self) -> Self {
        SoundPrefs {
            volumen: self.volume().saturating_sub(10),
            ..self
        }
    }
}

/// How Big Picture behaves.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiPrefs {
    /// Choosing a game opens its page; off, the game starts right away.
    pub pagina_del_juego: bool,
}

impl Default for UiPrefs {
    fn default() -> Self {
        UiPrefs {
            pagina_del_juego: true,
        }
    }
}

/// A game of the library and what was played of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Game {
    pub exe: PathBuf,
    pub title_id: u32,
    pub nombre: String,
    /// When it was added, in seconds since 1970.
    pub anadido: u64,
    /// When a session of it last ended.
    pub ultima_vez: Option<u64>,
    pub segundos: u64,
    pub sesiones: u32,
    pub sesion_mas_larga: u64,
    pub capturas: u32,
    /// The Hyper30X build that prepared it (`system::build_id`).
    pub preparado: Option<String>,
}

/// A milestone earned, and when.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Earned {
    pub title_id: u32,
    pub id: String,
    pub fecha: u64,
}

/// A session: when it started and how long it lasted.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub title_id: u32,
    pub inicio: u64,
    pub segundos: u64,
}

/// How [`load`] found the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loaded {
    /// There was none.
    New,
    Read,
    /// It could not be read: kept as `consola.toml.roto`, a new one started.
    Broken,
    /// It is there but could not be read now (another program holds it):
    /// left as it is, not to be written over until the next start.
    Unreadable,
}

/// The file in `data_dir`.
pub fn path(data_dir: &Path) -> PathBuf {
    data_dir.join("consola.toml")
}

/// The console saved in `data_dir`, or a new one.
pub fn load(data_dir: &Path) -> (Console, Loaded) {
    let file = path(data_dir);
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return (Console::default(), Loaded::New);
        }
        // Not text: broken.
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
            return (Console::default(), set_aside(&file));
        }
        Err(_) => return (Console::default(), Loaded::Unreadable),
    };
    match toml::from_str(&text) {
        Ok(console) => (console, Loaded::Read),
        Err(_) => (Console::default(), set_aside(&file)),
    }
}

/// Keeps a file that could not be read as `consola.toml.roto`; one that
/// cannot be moved stays where it is, not to be written over.
fn set_aside(file: &Path) -> Loaded {
    let aside = file.with_extension("toml.roto");
    let _ = std::fs::remove_file(&aside);
    match std::fs::rename(file, aside) {
        Ok(()) => Loaded::Broken,
        Err(_) => Loaded::Unreadable,
    }
}

/// A game of `segundos` that started at `inicio` has ended at `now`: its
/// session is recorded, and the milestones it earned are told.
pub fn finish_game(
    console: &mut Console,
    title_id: u32,
    inicio: u64,
    segundos: u64,
    prepared: bool,
    now: u64,
) -> Vec<notices::Notice> {
    console.record_session(title_id, inicio, segundos);
    let name = console
        .game(title_id)
        .map(|g| g.nombre.clone())
        .unwrap_or_default();
    milestones::grant(console, title_id, prepared, now)
        .into_iter()
        .map(|m| milestones::notice(m, &name))
        .collect()
}

/// `name` to sort and search by: small letters, vowels without accents, ñ
/// as an n that comes after every other n.
pub fn name_key(name: &str) -> String {
    let mut key = String::with_capacity(name.len());
    for c in name.to_lowercase().chars() {
        match c {
            'á' | 'à' | 'ä' | 'â' => key.push('a'),
            'é' | 'è' | 'ë' | 'ê' => key.push('e'),
            'í' | 'ì' | 'ï' | 'î' => key.push('i'),
            'ó' | 'ò' | 'ö' | 'ô' => key.push('o'),
            'ú' | 'ù' | 'ü' | 'û' => key.push('u'),
            'ñ' => key.push_str("n~"),
            c => key.push(c),
        }
    }
    key
}

/// Seconds since 1970, now.
pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Console {
    /// Writes it whole into `data_dir`, through a file renamed over the old
    /// one, so that a cut never leaves it half written.
    pub fn save(&self, data_dir: &Path) -> anyhow::Result<()> {
        let file = path(data_dir);
        hyper30x_core::ensure_outside_repo(&file)?;
        std::fs::create_dir_all(data_dir)?;
        let text = toml::to_string(self)?;
        let temp = file.with_extension("toml.tmp");
        std::fs::write(&temp, text)?;
        std::fs::rename(&temp, &file)?;
        Ok(())
    }

    /// Adds a game, or points the one with the same title at `exe`; its
    /// index.
    pub fn add_game(&mut self, exe: &Path, title_id: u32, nombre: &str, now: u64) -> usize {
        if let Some(at) = self.games.iter().position(|g| g.title_id == title_id) {
            let game = &mut self.games[at];
            game.exe = exe.to_owned();
            game.nombre = nombre.to_owned();
            return at;
        }
        self.games.push(Game {
            exe: exe.to_owned(),
            title_id,
            nombre: nombre.to_owned(),
            anadido: now,
            ..Game::default()
        });
        self.games.len() - 1
    }

    /// Takes a game off the library; its milestones and sessions stay.
    pub fn remove_game(&mut self, title_id: u32) {
        self.games.retain(|g| g.title_id != title_id);
    }

    pub fn game(&self, title_id: u32) -> Option<&Game> {
        self.games.iter().find(|g| g.title_id == title_id)
    }

    fn game_mut(&mut self, title_id: u32) -> Option<&mut Game> {
        self.games.iter_mut().find(|g| g.title_id == title_id)
    }

    /// The games, the last played first, then those never played, the last
    /// added first.
    pub fn recent(&self) -> Vec<&Game> {
        let mut games: Vec<&Game> = self.games.iter().collect();
        games.sort_by_key(|g| std::cmp::Reverse((g.ultima_vez.is_some(), g.ultima_vez, g.anadido)));
        games
    }

    /// The games by name as Spanish sorts them: capitals and accents not
    /// minded, ñ after n.
    pub fn by_name(&self) -> Vec<&Game> {
        let mut games: Vec<&Game> = self.games.iter().collect();
        games.sort_by_key(|g| name_key(&g.nombre));
        games
    }

    /// A session of `segundos` that started at `inicio`: the game's time,
    /// and the history (the last [`HISTORY`]).
    pub fn record_session(&mut self, title_id: u32, inicio: u64, segundos: u64) {
        if let Some(game) = self.game_mut(title_id) {
            game.segundos += segundos;
            game.sesiones += 1;
            game.sesion_mas_larga = game.sesion_mas_larga.max(segundos);
            game.ultima_vez = Some(inicio + segundos);
        }
        self.history.push(Session {
            title_id,
            inicio,
            segundos,
        });
        let extra = self.history.len().saturating_sub(HISTORY);
        self.history.drain(..extra);
    }

    pub fn record_capture(&mut self, title_id: u32) {
        if let Some(game) = self.game_mut(title_id) {
            game.capturas += 1;
        }
    }

    /// The game was prepared by Hyper30X build `build`.
    pub fn set_prepared(&mut self, title_id: u32, build: &str) {
        if let Some(game) = self.game_mut(title_id) {
            game.preparado = Some(build.to_owned());
        }
    }

    /// Whether build `build` prepared the game.
    pub fn is_prepared(&self, title_id: u32, build: &str) -> bool {
        self.game(title_id)
            .is_some_and(|g| g.preparado.as_deref() == Some(build))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game_exe(dir: &Path, name: &str) -> PathBuf {
        let exe = dir.join(name);
        std::fs::write(&exe, b"synthetic").unwrap();
        exe
    }

    #[test]
    fn a_missing_file_is_a_new_console() {
        let dir = tempfile::tempdir().unwrap();
        let (console, loaded) = load(dir.path());
        assert_eq!(loaded, Loaded::New);
        assert_eq!(console, Console::default());
        assert_eq!(console.player.nombre, "Jugador");
        assert_eq!(console.player.color, Accent::Azul);
        assert_eq!(console.pad.tecla_guia, 0x70);
        assert_eq!(console.pad.tecla_captura, 0x7B);
        assert!(console.pad.guia_boton_central && console.pad.guia_atras_menu);
    }

    #[test]
    fn a_console_file_from_1_2_0_gets_the_new_defaults() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("consola.toml"),
            "[perfil]\nnombre = \"Ana\"\n",
        )
        .unwrap();
        let (console, loaded) = load(dir.path());
        assert_eq!(loaded, Loaded::Read);
        assert!(console.sound.activados);
        assert_eq!(console.sound.volume(), 70);
        assert!(console.ui.pagina_del_juego);
    }

    #[test]
    fn the_volume_moves_in_tens_and_stays_in_range() {
        let p = SoundPrefs {
            activados: true,
            volumen: 90,
        };
        assert_eq!(p.louder().volumen, 100);
        assert_eq!(p.louder().louder().volumen, 100);
        let silent = SoundPrefs {
            activados: true,
            volumen: 0,
        };
        assert_eq!(silent.quieter().volumen, 0);
        let usual = SoundPrefs {
            activados: true,
            volumen: 70,
        };
        assert_eq!(usual.quieter().volumen, 60);
    }

    #[test]
    fn a_volume_out_of_range_is_clamped() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("consola.toml"), "[sonido]\nvolumen = 250\n").unwrap();
        assert_eq!(load(dir.path()).0.sound.volume(), 100);
    }

    #[test]
    fn a_volume_no_byte_holds_keeps_the_rest_of_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("consola.toml");
        std::fs::write(
            &file,
            "[perfil]\nnombre = \"Ana\"\n[sonido]\nvolumen = 300\n",
        )
        .unwrap();
        let (console, loaded) = load(dir.path());
        assert_eq!(loaded, Loaded::Read);
        assert_eq!(console.player.nombre, "Ana");
        assert_eq!(console.sound.volume(), 100);
        std::fs::write(&file, "[sonido]\nvolumen = -5\n").unwrap();
        let (console, loaded) = load(dir.path());
        assert_eq!(loaded, Loaded::Read);
        assert_eq!(console.sound.volume(), 0);
    }

    #[test]
    fn the_console_survives_a_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let mut console = Console::default();
        console.add_game(&game_exe(dir.path(), "a.exe"), 1, "Ñandú", 100);
        console.add_game(&game_exe(dir.path(), "b.exe"), 2, "Otro", 200);
        console.record_session(1, 300, 60);
        console.earned.push(Earned {
            title_id: 1,
            id: "primera_partida".into(),
            fecha: 360,
        });
        console.player.color = Accent::Verde;
        console.save(dir.path()).unwrap();
        let (again, loaded) = load(dir.path());
        assert_eq!(loaded, Loaded::Read);
        assert_eq!(again, console);
    }

    #[test]
    fn a_corrupt_file_is_kept_aside_and_a_new_one_started() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(path(dir.path()), "{{{").unwrap();
        let (console, loaded) = load(dir.path());
        assert_eq!(loaded, Loaded::Broken);
        assert_eq!(console, Console::default());
        let kept = std::fs::read_to_string(dir.path().join("consola.toml.roto")).unwrap();
        assert_eq!(kept, "{{{");
    }

    #[cfg(windows)]
    #[test]
    fn a_file_another_program_holds_is_left_alone() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = tempfile::tempdir().unwrap();
        let file = path(dir.path());
        std::fs::write(&file, "[perfil]\nnombre = \"Ana\"\n").unwrap();
        // Held sharing nothing, as a program scanning it might.
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&file)
            .unwrap();
        let (_, loaded) = load(dir.path());
        assert_eq!(loaded, Loaded::Unreadable);
        drop(held);
        assert!(!file.with_extension("toml.roto").exists());
        assert_eq!(load(dir.path()).0.player.nombre, "Ana");
    }

    #[test]
    fn the_same_game_twice_is_one_entry() {
        let dir = tempfile::tempdir().unwrap();
        let mut console = Console::default();
        console.add_game(&game_exe(dir.path(), "old.exe"), 7, "Juego", 1);
        let at = console.add_game(&game_exe(dir.path(), "new.exe"), 7, "Juego", 2);
        assert_eq!(console.games.len(), 1);
        assert_eq!(at, 0);
        assert_eq!(console.games[0].exe, dir.path().join("new.exe"));
    }

    #[test]
    fn sessions_add_up_and_the_history_keeps_200() {
        let mut console = Console::default();
        console.add_game(Path::new("x.exe"), 1, "Juego", 0);
        for i in 0..201 {
            console.record_session(1, 1_000 + i * 100, 60);
        }
        let game = console.game(1).unwrap();
        assert_eq!(game.segundos, 12_060);
        assert_eq!(game.sesiones, 201);
        assert_eq!(console.history.len(), 200);
        assert_eq!(console.history[0].inicio, 1_100, "the oldest is gone");
    }

    #[test]
    fn the_longest_session_is_kept() {
        let mut console = Console::default();
        console.add_game(Path::new("x.exe"), 1, "Juego", 0);
        for seconds in [100, 900, 300] {
            console.record_session(1, 10, seconds);
        }
        assert_eq!(console.game(1).unwrap().sesion_mas_larga, 900);
    }

    #[test]
    fn recent_first_then_never_played_by_when_added() {
        let mut console = Console::default();
        console.add_game(Path::new("a.exe"), 1, "A", 10);
        console.add_game(Path::new("b.exe"), 2, "B", 20);
        console.add_game(Path::new("c.exe"), 3, "C", 30);
        console.add_game(Path::new("d.exe"), 4, "D", 40);
        console.record_session(1, 500, 10);
        console.record_session(3, 900, 10);
        let order: Vec<u32> = console.recent().iter().map(|g| g.title_id).collect();
        assert_eq!(order, [3, 1, 4, 2]);
    }

    #[test]
    fn sorting_by_recent_and_by_name() {
        let mut console = Console::default();
        for (i, name) in ["Zeta", "ñu", "Nube", "árbol", "Oso"].iter().enumerate() {
            console.add_game(Path::new("x.exe"), i as u32, name, i as u64);
        }
        let names: Vec<&str> = console
            .by_name()
            .iter()
            .map(|g| g.nombre.as_str())
            .collect();
        assert_eq!(names, ["árbol", "Nube", "ñu", "Oso", "Zeta"]);
        console.record_session(4, 100, 10);
        assert_eq!(console.recent()[0].nombre, "Oso");
    }

    #[test]
    fn a_game_whose_exe_is_gone_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let mut console = Console::default();
        let exe = game_exe(dir.path(), "game.exe");
        console.add_game(&exe, 5, "Juego", 1);
        console.save(dir.path()).unwrap();
        std::fs::remove_file(&exe).unwrap();
        let (again, _) = load(dir.path());
        assert_eq!(again.game(5).map(|g| g.exe.clone()), Some(exe));
    }

    #[test]
    fn ending_a_game_records_it_and_tells_new_milestones() {
        let mut console = Console::default();
        console.add_game(Path::new("x.exe"), 1, "Ñandú", 0);
        let told = finish_game(&mut console, 1, 100, 60, false, 160);
        assert_eq!(told.len(), 1, "{told:?}");
        assert_eq!(told[0].kind, notices::NoticeKind::Milestone);
        assert!(told[0].detail.contains("Ñandú"), "{told:?}");
        assert_eq!(console.games[0].sesiones, 1);
    }

    #[test]
    fn preparation_counts_for_its_build_only() {
        let mut console = Console::default();
        console.add_game(Path::new("x.exe"), 9, "Juego", 0);
        console.set_prepared(9, "1.2.0 10");
        assert!(console.is_prepared(9, "1.2.0 10"));
        assert!(!console.is_prepared(9, "1.2.0 11"));
        assert!(!console.is_prepared(8, "1.2.0 10"));
    }
}
