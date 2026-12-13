//! The launcher's language: Spanish, the one it is written in, or English
//! (the Config page, `[lanzador].idioma`; unset, the system's). Every text
//! the launcher shows is written in Spanish; [`tr`] gives its English when
//! that is the language chosen, and the Spanish where there is none yet.
//! [`trf`] does the same for a text with `{name}` places in it.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

impl Lang {
    /// Its code in the config file.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Es => "es",
            Lang::En => "en",
        }
    }

    /// The language a code names (`es`, `en`, or their names).
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_lowercase().as_str() {
            "es" | "español" | "espanol" | "spanish" => Some(Lang::Es),
            "en" | "english" | "inglés" | "ingles" => Some(Lang::En),
            _ => None,
        }
    }

    /// The language `code` names, else the system's.
    pub fn or_system(code: Option<&str>) -> Self {
        code.and_then(Self::from_code).unwrap_or_else(Self::system)
    }

    /// The system's: Spanish where Windows shows Spanish, else English.
    pub fn system() -> Self {
        #[cfg(windows)]
        {
            // SAFETY: a plain query.
            let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
            // The primary language is the low ten bits; 0x0A is Spanish.
            if id & 0x3ff == 0x0a {
                Lang::Es
            } else {
                Lang::En
            }
        }
        #[cfg(not(windows))]
        Lang::Es
    }
}

static ENGLISH: AtomicBool = AtomicBool::new(false);

/// Makes `lang` the language of every text from now on.
pub fn set(lang: Lang) {
    ENGLISH.store(lang == Lang::En, Ordering::Relaxed);
}

/// The language chosen.
pub fn current() -> Lang {
    if ENGLISH.load(Ordering::Relaxed) {
        Lang::En
    } else {
        Lang::Es
    }
}

/// `es` in the language chosen.
pub fn tr(es: &str) -> &str {
    tr_in(current(), es)
}

/// `template` in the language chosen, each `{name}` in it replaced by the
/// value given for that name.
pub fn trf(template: &str, values: &[(&str, &dyn std::fmt::Display)]) -> String {
    trf_in(current(), template, values)
}

/// [`tr`] in `lang`.
fn tr_in(lang: Lang, es: &str) -> &str {
    match lang {
        Lang::Es => es,
        Lang::En => table().get(es).copied().unwrap_or(es),
    }
}

/// The English of `es`, if it has one (for the tests of what is shown).
#[cfg(test)]
pub fn english(es: &str) -> Option<&'static str> {
    table().get(es).copied()
}

/// [`trf`] in `lang`.
fn trf_in(lang: Lang, template: &str, values: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut text = tr_in(lang, template).to_owned();
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), &value.to_string());
    }
    text
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| PAIRS.iter().copied().collect())
}

/// Each text in Spanish and in English.
const PAIRS: &[(&str, &str)] = &[
    // The pages.
    ("Jugar", "Play"),
    ("En juego", "Playing"),
    ("Elige primero el juego.", "Choose the game first."),
    ("Motor", "Engine"),
    ("Teclas", "Keys"),
    ("Versiones", "Releases"),
    ("Config", "Settings"),
    ("Versión {v}", "Version {v}"),
    (
        "Pantalla completa, para jugar con mando",
        "Full screen, to play with a controller",
    ),
    ("Cambios sin guardar", "Unsaved changes"),
    ("Preparando el juego", "Preparing the game"),
    ("Juego en marcha", "Game running"),
    // Play.
    ("Rendimiento", "Performance"),
    (
        "Ajustes recomendados para este PC",
        "Recommended settings for this PC",
    ),
    (
        "En uso: perfil ultra, la resolución de tu pantalla, Series X, sin trazado de rayos ni desenfoque de movimiento.",
        "In use: ultra profile, your screen's resolution, Series X, no ray tracing or motion blur.",
    ),
    (
        "Perfil ultra, la resolución de tu pantalla, Series X, sin trazado de rayos ni desenfoque de movimiento: lo que mejor va aquí.",
        "Ultra profile, your screen's resolution, Series X, no ray tracing or motion blur: what runs best here.",
    ),
    ("En uso", "In use"),
    ("Aplicar", "Apply"),
    ("Perfil", "Profile"),
    ("Rápido", "Fast"),
    ("Ultra", "Ultra"),
    ("Seguro", "Safe"),
    ("Hilos extra", "Extra threads"),
    ("Más FPS, a veces a tirones", "More FPS, sometimes uneven"),
    (
        "Más FPS con un procesador de 16 hilos o más, pero a veces a tirones. Apágalo si la gráfica se cuelga.",
        "More FPS with a processor of 16 threads or more, but sometimes uneven. Turn it off if the graphics card hangs.",
    ),
    ("Más de 30 FPS", "More than 30 FPS"),
    (
        "Menús y vídeos a 60; en la calle depende de la GPU.",
        "Menus and videos at 60; in the streets it depends on the GPU.",
    ),
    ("Perfil Series S", "Series S profile"),
    (
        "1080p y menos memoria: el más ligero con 32 GB de RAM.",
        "1080p and less memory: the lightest with 32 GB of RAM.",
    ),
    ("Trazado de rayos", "Ray tracing"),
    (
        "Luz indirecta en interiores; un tercio más lento.",
        "Indirect light indoors; a third slower.",
    ),
    ("Tarjeta gráfica", "Graphics card"),
    (
        "Ninguna con Direct3D 12 nivel 12_0",
        "None with Direct3D 12 feature level 12_0",
    ),
    ("Pantalla", "Display"),
    ("Preparación", "Preparation"),
    ("Estado del PC", "PC status"),
    ("JUEGO", "GAME"),
    ("título", "title"),
    ("Juego", "Game"),
    ("Ningún juego elegido", "No game chosen"),
    (
        "Elige el exe del juego de Xbox, el que está junto a MicrosoftGame.config.",
        "Choose the Xbox game's exe, the one next to MicrosoftGame.config.",
    ),
    ("Cambiar…", "Change…"),
    ("Elegir juego…", "Choose game…"),
    ("Elegido: {exe}", "Chosen: {exe}"),
    (
        "No pude abrir el selector: {e}",
        "Could not open the file picker: {e}",
    ),
    ("Pantalla completa", "Full screen"),
    (
        "En el juego, F11 o Alt+Enter la cambian.",
        "In the game, F11 or Alt+Enter switch it.",
    ),
    ("Resolución", "Resolution"),
    (
        "Con el perfil Series S el juego usa 1920x1080: con más no arranca.",
        "With the Series S profile the game uses 1920x1080: it does not start with more.",
    ),
    (
        "Mucho más grande que tu pantalla ({screen}): cuesta mucho más cada frame y no se ve mejor. La automática va más rápida.",
        "Much bigger than your screen ({screen}): each frame costs much more and it looks no better. Automatic is faster.",
    ),
    (
        "Tu pantalla: {screen}. El juego dibuja a 2/3 de la elegida: menos resolución, más FPS.",
        "Your screen: {screen}. The game draws at 2/3 of the one chosen: less resolution, more FPS.",
    ),
    ("Automática ({auto})", "Automatic ({auto})"),
    ("3840x2160 (la de la consola)", "3840x2160 (the console's)"),
    ("{value} (experimental)", "{value} (experimental)"),
    ("Desenfoque de movimiento", "Motion blur"),
    (
        "El del juego. Con los FPS de un PC deja estelas detrás de lo que se mueve: mejor apagado.",
        "The game's own. At a PC's frame rates it leaves trails behind what moves: better off.",
    ),
    ("Shaders y pipelines", "Shaders and pipelines"),
    (
        "Otra ventana de Hyper30X lo está preparando: unos minutos.",
        "Another Hyper30X window is preparing it: a few minutes.",
    ),
    (
        "Traduciendo los shaders y creando los pipelines: unos minutos.",
        "Translating the shaders and making the pipelines: a few minutes.",
    ),
    ("Listo para esta versión.", "Ready for this version."),
    (
        "Sin preparar: la primera partida dará tirones mientras se crean. Una vez al instalar o actualizar Hyper30X o el driver de la GPU.",
        "Not prepared: the first session will stutter while they are made. Once after installing or updating Hyper30X or the GPU driver.",
    ),
    ("Preparando…", "Preparing…"),
    ("Volver a preparar", "Prepare again"),
    ("Preparar", "Prepare"),
    (
        "Preparando el juego: unos minutos.",
        "Preparing the game: a few minutes.",
    ),
    (
        "Preparando el juego en la consola Hyper30X: unos minutos.",
        "Preparing the game in the Hyper30X console: a few minutes.",
    ),
    (
        "No pude preparar el juego: {e}",
        "Could not prepare the game: {e}",
    ),
    (
        "Juego preparado: la próxima partida cargará más rápido.",
        "Game prepared: the next session will load faster.",
    ),
    (
        "La preparación terminó con un error ({status}).",
        "The preparation ended with an error ({status}).",
    ),
    (
        "Espera a que termine la preparación del juego.",
        "Wait for the game's preparation to finish.",
    ),
    (
        "Espera a que termine la preparación.",
        "Wait for the preparation to finish.",
    ),
    (
        "Primero elige el exe del juego.",
        "Choose the game's exe first.",
    ),
    ("Iniciando el juego.", "Starting the game."),
    (
        "El juego arranca en la consola Hyper30X, con todo el registro.",
        "The game starts in the Hyper30X console, with the whole log.",
    ),
    (
        "No pude arrancar el juego: {e}",
        "Could not start the game: {e}",
    ),
    ("El juego terminó.", "The game ended."),
    (
        " Informe copiado al portapapeles.",
        " Report copied to the clipboard.",
    ),
    (
        "Perdí la pista del juego: {e}",
        "Lost track of the game: {e}",
    ),
    ("En marcha", "Running"),
    ("Reintentar en modo seguro", "Retry in safe mode"),
    ("Copiar informe", "Copy report"),
    (
        "Informe copiado al portapapeles.",
        "Report copied to the clipboard.",
    ),
    ("No pude copiar el informe.", "Could not copy the report."),
    ("Cerrado para jugar: {list}.", "Closed to play: {list}."),
    ("Siguen abiertos: {list}.", "Still open: {list}."),
    ("Abriendo el setup.", "Opening the setup."),
    (
        "No pude abrir el setup: {e}",
        "Could not open the setup: {e}",
    ),
    (
        "No sé dónde guardar los ajustes (no hay carpeta de usuario).",
        "I do not know where to save the settings (no user folder).",
    ),
    ("Ajustes guardados en {path}", "Settings saved to {path}"),
    (
        "No pude guardar los ajustes: {e}",
        "Could not save the settings: {e}",
    ),
    (
        "Ajustes recomendados para este PC guardados.",
        "Recommended settings for this PC saved.",
    ),
    (
        "No pude poner el desenfoque de movimiento en los ajustes del juego: {e}",
        "Could not set motion blur in the game's settings: {e}",
    ),
    ("la del juego", "the game's"),
    ("Perfil {name}", "{name} profile"),
    ("más de 30 FPS", "more than 30 FPS"),
    ("trazado de rayos", "ray tracing"),
    ("modo de poca memoria", "low-memory mode"),
    // The PC's state.
    (
        "Menos del mínimo (32 GB): el juego llega a usar 25-30 GB y con esta memoria se cierra al cargar o al empezar. El setup puede ponerte memoria virtual (irá lento); lo que lo arregla es más RAM.",
        "Below the minimum (32 GB): the game uses up to 25-30 GB and with this memory it closes while loading or starting. The setup can give you virtual memory (it will be slow); what fixes it is more RAM.",
    ),
    (
        "El modo de poca memoria va solo, pero el juego llega a usar más de 20 GB: cierra el navegador y los lanzadores de juegos antes de jugar.",
        "The low-memory mode is on by itself, but the game uses more than 20 GB: close the browser and game launchers before playing.",
    ),
    (
        "El modo de poca memoria está apagado (HYPER30X_POCA_MEMORIA=0): al empezar la partida la GPU puede caerse.",
        "The low-memory mode is off (HYPER30X_POCA_MEMORIA=0): the GPU may fail when play starts.",
    ),
    ("Memoria: {gb} GB", "Memory: {gb} GB"),
    ("Memoria: no pude leerla", "Memory: could not read it"),
    (
        "Tarjeta de {gb} GB: menos de lo que usa el juego",
        "{gb} GB card: less than the game uses",
    ),
    (
        "El juego usa unos 10 GB de la tarjeta: con menos se puede cerrar al cargar. Pon el perfil Series S (usa menos) y la resolución en Automática.",
        "The game uses about 10 GB of the card: with less it can close while loading. Use the Series S profile (it uses less) and Automatic resolution.",
    ),
    (
        "Memoria virtual nueva: falta reiniciar",
        "New virtual memory: restart needed",
    ),
    (
        "El setup la dejó en {gb} GB fijos, pero vale desde que reinicies Windows. Hasta entonces el juego se puede quedar sin memoria y cerrarse.",
        "The setup set it to a fixed {gb} GB, but it applies once you restart Windows. Until then the game can run out of memory and close.",
    ),
    (
        "Resolución {res} en una pantalla de {screen}",
        "Resolution {res} on a {screen} screen",
    ),
    (
        "Dibuja y copia mucho más cada frame y no se ve mejor: ponla en Automática (Pantalla → Resolución) para más FPS.",
        "It draws and copies much more each frame and looks no better: set it to Automatic (Display → Resolution) for more FPS.",
    ),
    (
        "Memoria {name} a {speed} MHz",
        "{name} memory at {speed} MHz",
    ),
    (
        "Es la velocidad base de la memoria. Si la tuya es más rápida (lo dice su nombre o su caja, p. ej. 3600), activa su perfil DOCP, XMP o EXPO en la BIOS: el emulador va limitado por la memoria, y en los Ryzen el enlace entre chiplets va a su velocidad.",
        "It is the memory's base speed. If yours is faster (its name or box says so, e.g. 3600), turn on its DOCP, XMP or EXPO profile in the BIOS: the emulator is limited by memory, and on Ryzens the link between chiplets runs at its speed.",
    ),
    (
        "El driver genera un frame entre cada dos y duplica los FPS que ves; los del juego no cambian, y con pocos se nota más retraso y algún borrón al moverse. Solo con el juego a pantalla completa.",
        "The driver makes a frame between every two and doubles the FPS you see; the game's own do not change, and with few there is more lag and some blur when moving. Only with the game full screen.",
    ),
    (
        "AMD Fluid Motion Frames encendido",
        "AMD Fluid Motion Frames on",
    ),
    (
        "AMD Fluid Motion Frames apagado",
        "AMD Fluid Motion Frames off",
    ),
    (
        "{what} Enciéndelo con el setup o en AMD Software → Juegos → Gráficos.",
        "{what} Turn it on with the setup or in AMD Software → Gaming → Graphics.",
    ),
    ("AMD Fluid Motion Frames", "AMD Fluid Motion Frames"),
    (
        "En AMD Software → Juegos → Gráficos. {what}",
        "In AMD Software → Gaming → Graphics. {what}",
    ),
    (
        "Ninguno: el setup te deja elegirlos (lanzadores, el fondo animado…).",
        "None: the setup lets you choose them (launchers, the animated wallpaper…).",
    ),
    (
        " El fondo animado vuelve al terminar.",
        " The animated wallpaper comes back when it ends.",
    ),
    (
        "Programas que se cierran al jugar",
        "Programs closed while playing",
    ),
    ("Abrir el setup", "Open the setup"),
    ("Libre en {drive} {gb} GB", "Free on {drive} {gb} GB"),
    (
        "El driver de la GPU guarda ahí sus shaders: deja al menos 10 GB libres o la carga irá más lenta.",
        "The GPU driver keeps its shaders there: leave at least 10 GB free or loading will be slower.",
    ),
    (
        "Juego preparado con esta versión",
        "Game prepared with this version",
    ),
    (
        "Juego sin preparar con esta versión",
        "Game not prepared with this version",
    ),
    ("Volver a mirar", "Check again"),
    // Keys.
    (
        "Cada control del mando de Xbox y la tecla o el botón del ratón que lo hace: a pie, en vehículo o siempre. Haz clic en una tecla y pulsa la nueva (para un botón del ratón, haz clic con él encima). Clic derecho: la de GTA V.",
        "Each Xbox controller input and the key or mouse button that does it: on foot, in a vehicle or always. Click a key and press the new one (for a mouse button, click with it over the key). Right click: GTA V's.",
    ),
    ("Botones", "Buttons"),
    ("Gatillos y parachoques", "Triggers and bumpers"),
    ("Cruceta", "D-pad"),
    ("Sticks", "Sticks"),
    ("Vista y Menú", "View and Menu"),
    ("Del emulador", "The emulator's"),
    ("Ratón", "Mouse"),
    ("Sensibilidad", "Sensitivity"),
    ("Invertir el eje vertical", "Invert the vertical axis"),
    ("Guardar", "Save"),
    ("Volver a las de GTA V", "Back to GTA V's"),
    (
        "Teclas de GTA V restauradas (falta guardar).",
        "GTA V's keys restored (not saved yet).",
    ),
    ("Cancelar", "Cancel"),
    ("Stick derecho", "Right stick"),
    ("La cámara", "The camera"),
    (
        "El ratón (sensibilidad e inversión, abajo)",
        "The mouse (sensitivity and inversion, below)",
    ),
    ("Pulsa una tecla…", "Press a key…"),
    (
        "La misma tecla que {other}. De GTA V: {gta}. Clic: cambiar · clic derecho: la de GTA V",
        "The same key as {other}. GTA V's: {gta}. Click: change · right click: GTA V's",
    ),
    (
        "De GTA V: {gta}. Clic: cambiar · clic derecho: la de GTA V",
        "GTA V's: {gta}. Click: change · right click: GTA V's",
    ),
    ("A pie", "On foot"),
    ("En vehículo", "In a vehicle"),
    ("Siempre", "Always"),
    // Releases.
    (
        "Lo que trae cada versión de Hyper30X.",
        "What each Hyper30X version brings.",
    ),
    ("Instalada", "Installed"),
    // Config.
    (
        "Idioma, cómo se abre Hyper30X, el juego y dónde guarda lo que necesita.",
        "Language, how Hyper30X opens, the game, and where it keeps what it needs.",
    ),
    ("Idioma", "Language"),
    (
        "El de Hyper30X: menús, botones y avisos.",
        "Hyper30X's own: menus, buttons and messages.",
    ),
    ("Lanzador", "Launcher"),
    ("Abrir en Big Picture", "Open in Big Picture"),
    (
        "A pantalla completa, para jugar con mando; el juego arranca sin consola.",
        "Full screen, to play with a controller; the game starts without its console.",
    ),
    ("Big Picture", "Big Picture"),
    (
        "Ahora, sin cambiar cómo se abre.",
        "Now, without changing how it opens.",
    ),
    ("Abrir", "Open"),
    ("En el juego", "In the game"),
    ("Contador de FPS", "FPS counter"),
    (
        "Arriba a la izquierda desde el principio: FPS, ms por frame, GPU, VRAM, CPU y RAM. F3 lo oculta y lo muestra en el juego.",
        "Top left from the start: FPS, ms per frame, GPU, VRAM, CPU and RAM. F3 hides and shows it in the game.",
    ),
    ("Mando de Xbox", "Xbox controller"),
    (
        "Si hay uno conectado, juega con él (el teclado y el ratón siguen funcionando). Apagado: solo teclado y ratón.",
        "If one is plugged in, it plays (the keyboard and mouse still work). Off: keyboard and mouse only.",
    ),
    ("Archivo de ajustes", "Settings file"),
    (
        "Teclas, ratón, perfil y pantalla.",
        "Keys, mouse, profile and display.",
    ),
    ("Caché", "Cache"),
    (
        "Shaders y pipelines traducidos. Se puede borrar: se rehace.",
        "Translated shaders and pipelines. It can be deleted: it is made again.",
    ),
    ("Partidas", "Saves"),
    (
        "Partidas guardadas, crashes.log y el registro de la última partida. No la borres.",
        "Saved games, crashes.log and the last session's log. Do not delete it.",
    ),
    ("Carpetas", "Folders"),
    ("(sin carpeta de usuario)", "(no user folder)"),
    ("Abrir carpeta", "Open folder"),
    ("No pude abrir {path}: {e}", "Could not open {path}: {e}"),
    ("Para otro disco", "For another drive"),
    (
        "Pon cache_dir y data_dir en [paths] del archivo de ajustes (ver hyper30x.example.toml) y vuelve a abrir Hyper30X.",
        "Put cache_dir and data_dir in [paths] of the settings file (see hyper30x.example.toml) and open Hyper30X again.",
    ),
    // Profiles.
    (
        "Las mejoras de velocidad medidas, sin los parches del renderizador.",
        "The measured speed-ups, without the renderer patches.",
    ),
    (
        "El rápido y los parches del renderizador: medido, un 11-22 % más FPS y un tercio de los tirones. El recomendado.",
        "Fast plus the renderer patches: measured 11-22 % more FPS and a third of the stutter. The recommended one.",
    ),
    (
        "Sin las vías más nuevas: si ves fallos gráficos o cuelgues.",
        "Without the newest paths: if you see graphical glitches or hangs.",
    ),
    // The crash report's rows.
    ("sí", "yes"),
    ("no", "no"),
    ("Requisitos", "Requirements"),
    ("los cumple", "met"),
    ("por debajo del mínimo: {what}", "below the minimum: {what}"),
    ("Modo de poca memoria", "Low-memory mode"),
    ("Libre en el disco del sistema", "Free on the system drive"),
    ("Preparado", "Prepared"),
    // Big Picture.
    ("Iniciando juego…", "Starting game…"),
    ("Entrando…", "Entering…"),
    ("Optimizar", "Optimize"),
    ("Auto: {what}", "Auto: {what}"),
    ("Activado", "On"),
    ("Desactivado", "Off"),
    ("Listo", "Ready"),
    ("Sin preparar", "Not prepared"),
    ("Escritorio", "Desktop"),
    ("Ventana normal", "Normal window"),
    ("Salir", "Exit"),
    ("Cerrar Hyper30X", "Close Hyper30X"),
    ("Elegir juego", "Choose game"),
    ("Elegir", "Choose"),
    ("Flechas", "Arrows"),
    ("Moverse", "Move"),
    (
        "La primera partida de una versión nueva tarda más mientras el driver crea los pipelines.",
        "The first session of a new version takes longer while the driver makes the pipelines.",
    ),
    ("Volver", "Back"),
    ("El juego se cerró", "The game closed"),
    ("El juego terminó", "The game ended"),
    ("El juego está en marcha.", "The game is running."),
    (
        "Elige el exe del juego de Xbox con JUGAR.",
        "Choose the Xbox game's exe with PLAY.",
    ),
    (
        "Sin preparar: la primera partida dará tirones.",
        "Not prepared: the first session will stutter.",
    ),
    ("Listo para jugar.", "Ready to play."),
    ("Mando conectado", "Controller connected"),
    ("Teclado y ratón", "Keyboard and mouse"),
    ("JUGAR", "PLAY"),
    // The Motor page.
    (
        "El motor es el emulador que corre el juego. Los Hyper son los de Hyper30X; los demás son de otros autores, como ellos los publican.",
        "The engine is the emulator the game runs on. The Hyper ones are Hyper30X's own; the others are by other authors, as they publish them.",
    ),
    ("Motores", "Engines"),
    (
        "La base de Hyper30X tal cual, con los ajustes de su scripts/play.ps1 y, con menos de 64 GB de RAM, su modo de poca memoria (sin él, en un PC de 32 GB la GPU se cae al empezar). Su repositorio ya no está en GitHub; esta es su última versión.",
        "Hyper30X's base as it is, with its scripts/play.ps1 settings and, under 64 GB of RAM, its low-memory mode (without it, on a 32 GB PC the GPU fails when play starts). Its repository is no longer on GitHub; this is its last version.",
    ),
    (
        "El de Hyper30X para Radeon RX 6000 o más nueva: el larp AMD de LarpCity con decenas de mejoras posteriores a su versión 1.3.1. Trae las teclas de PC de GTA V, carga los mods y siempre usa trazado de rayos; F10 abre su menú en el juego.",
        "Hyper30X's own for Radeon RX 6000 or newer: LarpCity's larp AMD with dozens of improvements made after its version 1.3.1. It has GTA V's PC keys, loads the mods and always uses ray tracing; F10 opens its menu in the game.",
    ),
    (
        "El de Hyper30X para GeForce RTX: el vodka de skuza con mejoras de larp que le faltaban. Carga los mods; F10 abre su menú en el juego. Necesita Direct3D 12 Agility, de Microsoft. Sin probar en una NVIDIA.",
        "Hyper30X's own for GeForce RTX: skuza's vodka with improvements of larp's it lacked. It loads the mods; F10 opens its menu in the game. It needs Microsoft's Direct3D 12 Agility. Not tried on an NVIDIA card.",
    ),
    (
        "El Hyper de antes, dentro de este programa: con sus perfiles, la preparación y el modo de poca memoria. Va más lento que los nuevos; es el que probar si el tuyo no arranca. Sin mods.",
        "The Hyper of before, inside this program: with its profiles, the preparation and the low-memory mode. Slower than the new ones; the one to try if yours does not start. No mods.",
    ),
    (
        "Para Radeon RX 6000 o más nueva, con ajustes según la VRAM, la RAM y los hilos del PC (los de su lanzador). Va desde 8 GB de VRAM y 16 GB de RAM.",
        "For Radeon RX 6000 or newer, with settings for the PC's VRAM, RAM and threads (its launcher's). Runs from 8 GB of VRAM and 16 GB of RAM.",
    ),
    (
        "El sucesor de VIctory-NVIDIA, para AMD y NVIDIA: en una RX 6950 XT con 32 GB dio unos 17 FPS jugando. Con NVIDIA usa DLSS (con los archivos de NVIDIA, que pide al empezar); menú F1 en el juego.",
        "VIctory-NVIDIA's successor, for AMD and NVIDIA: on an RX 6950 XT with 32 GB it gave about 17 FPS in play. On NVIDIA it uses DLSS (with NVIDIA's files, which it asks for at the start); F1 menu in the game.",
    ),
    (
        "El larp de LarpCity para Radeon RX 6000 o más nueva: en una RX 6950 XT, sus versiones dan de 25 a 30 FPS jugando. Trae las teclas de PC de GTA V y siempre usa trazado de rayos; F10 abre su menú en el juego.",
        "LarpCity's larp for Radeon RX 6000 or newer: on an RX 6950 XT its versions give 25 to 30 FPS in play. It has GTA V's PC keys and always uses ray tracing; F10 opens its menu in the game.",
    ),
    (
        "El larp de LarpCity para GeForce RTX, con DLSS y sus cuadros generados. Trae las teclas de PC de GTA V y siempre usa trazado de rayos; F10 abre su menú en el juego.",
        "LarpCity's larp for GeForce RTX, with DLSS and its generated frames. It has GTA V's PC keys and always uses ray tracing; F10 opens its menu in the game.",
    ),
    (
        "Nace de larp y cuida la memoria: es el que probar con 8 GB de VRAM o 16 GB de RAM. Para AMD y NVIDIA, con las teclas de PC de GTA V; F10 abre su menú en el juego.",
        "Comes from larp and is careful with memory: the one to try with 8 GB of VRAM or 16 GB of RAM. For AMD and NVIDIA, with GTA V's PC keys; F10 opens its menu in the game.",
    ),
    (
        "Nace de larp y va a por los FPS: solo GeForce RTX (en AMD se cierra). Según su autor, un 20 % más que larp en una RTX 3070. Necesita Direct3D 12 Agility, de Microsoft.",
        "Comes from larp and goes for FPS: GeForce RTX only (it closes on AMD). By its author, 20 % more than larp on an RTX 3070. It needs Microsoft's Direct3D 12 Agility.",
    ),
    (
        "{name} lo prepara solo al abrir el juego.",
        "{name} prepares it by itself as the game opens.",
    ),
    ("Solo en Hyper clásico", "Hyper clásico only"),
    (
        "Solo en Hyper clásico: este motor tiene los suyos.",
        "Hyper clásico only: this engine has its own.",
    ),
    (
        "La resolución de tu pantalla, Series X y sin trazado de rayos.",
        "Your screen's resolution, Series X and no ray tracing.",
    ),
    (
        "La resolución de tu pantalla y Series X.",
        "Your screen's resolution and Series X.",
    ),
    ("Este motor lo usa siempre.", "This engine always uses it."),
    ("Recomendado para tu tarjeta", "Recommended for your card"),
    ("En uso", "In use"),
    ("Usar", "Use"),
    ("No incluido en esta copia", "Not included in this copy"),
    ("Solo NVIDIA", "NVIDIA only"),
    ("Solo AMD", "AMD only"),
    ("Código fuente", "Source code"),
    ("Motor elegido: {name}.", "Engine chosen: {name}."),
    ("Con este motor", "With this engine"),
    (
        "El perfil y la preparación son de Hyper clásico. Los otros preparan el juego solos la primera vez (puede tardar media hora) y guardan su caché y sus partidas en su carpeta: cada uno sigue la suya (los Hyper nuevos, la primera vez, la de Hyper clásico). Las teclas que cambies en Teclas llegan también a Hyper AMD, Hyper NVIDIA, larp, MiniXS y vodka; los demás tienen las suyas.",
        "The profile and the preparation are Hyper clásico's. The others prepare the game by themselves the first time (it can take half an hour) and keep their cache and saves in their own folder: each goes on with its own (the new Hypers, the first time, with Hyper clásico's). The keys you change in Keys reach Hyper AMD, Hyper NVIDIA, larp, MiniXS and vodka too; the rest have their own.",
    ),
    ("Carpeta del motor", "Engine folder"),
    (
        "No pude arrancar el motor {name}: {e}",
        "Could not start the {name} engine: {e}",
    ),
    (
        "Iniciando el juego con {name}.",
        "Starting the game with {name}.",
    ),
    (
        "Iniciando el juego con {name}, con sus teclas: no pude pasarle las tuyas ({e}).",
        "Starting the game with {name}, with its own keys: yours could not be passed on ({e}).",
    ),
    // Big Picture: milestones and notices.
    ("Hito conseguido", "Milestone reached"),
    ("{name} en {game}", "{name} in {game}"),
    ("Primera partida", "First game"),
    ("Juega por primera vez", "Play for the first time"),
    ("Juego preparado", "Game prepared"),
    ("Prepara sus shaders", "Prepare its shaders"),
    ("Primera captura", "First capture"),
    ("Haz una captura", "Take a capture"),
    ("Diez horas", "Ten hours"),
    ("Juega 10 horas", "Play for 10 hours"),
    ("Maratón", "Marathon"),
    ("Una sesión de 3 horas", "A 3-hour session"),
    ("Cincuenta horas", "Fifty hours"),
    ("Juega 50 horas", "Play for 50 hours"),
    (
        "consola.toml estaba dañado: lo guardé como consola.toml.roto y empecé uno nuevo.",
        "consola.toml was damaged: I kept it as consola.toml.roto and started a new one.",
    ),
    (
        "No pude guardar consola.toml: {e}",
        "Could not save consola.toml: {e}",
    ),
    (
        "{game}: la próxima partida cargará más rápido.",
        "{game}: the next game will load faster.",
    ),
    // Big Picture's pages.
    ("Inicio", "Home"),
    ("Mis juegos", "My games"),
    ("Buscar", "Search"),
    ("Logros", "Achievements"),
    ("Capturas", "Captures"),
    ("Ajustes", "Settings"),
    ("Controles y teclas", "Controls and keys"),
    // Big Picture's home.
    ("Algo falló", "Something went wrong"),
    ("Juego cerrado.", "Game closed."),
    (
        "No encuentro el juego: elige su exe otra vez.",
        "Can't find the game: choose its exe again.",
    ),
    ("¿Cerrar {game}?", "Close {game}?"),
    (
        "Lo que no hayas guardado se pierde.",
        "Anything you haven't saved will be lost.",
    ),
    ("Cerrar y jugar", "Close and play"),
    ("Elige un juego primero.", "Choose a game first."),
    ("Ya está preparado.", "It's prepared already."),
    ("No encontrado", "Not found"),
    ("Añadir juego", "Add game"),
    ("Personalizar inicio", "Customize home"),
    ("Preparar {game}", "Prepare {game}"),
    // Big Picture: Mis juegos.
    ("Juegos", "Games"),
    ("Historial", "History"),
    ("Administrar", "Manage"),
    ("Ordenar: recientes", "Sort: recent"),
    ("Ordenar: A-Z", "Sort: A-Z"),
    ("Ordenar", "Sort"),
    ("Opciones", "Options"),
    ("Quitar de la lista", "Remove from the list"),
    (
        "¿Quitar {game} de la lista?",
        "Remove {game} from the list?",
    ),
    (
        "Sus hitos y su historial se quedan.",
        "Its milestones and history stay.",
    ),
    ("Quitar", "Remove"),
    (
        "Elige el exe de un juego de Xbox para añadirlo.",
        "Choose an Xbox game's exe to add it.",
    ),
    ("Juegos {n}", "Games {n}"),
    (
        "Tu biblioteca está vacía: añade un juego.",
        "Your library is empty: add a game.",
    ),
    ("Sin jugar", "Not played"),
    ("Todavía no has jugado.", "You haven't played yet."),
    ("{n} sesiones", "{n} sessions"),
    ("{n} capturas", "{n} captures"),
    ("Hoy", "Today"),
    ("Ayer", "Yesterday"),
    ("Menos de 1 min", "Under 1 min"),
    ("ene", "Jan"),
    ("feb", "Feb"),
    ("mar", "Mar"),
    ("abr", "Apr"),
    ("may", "May"),
    ("jun", "Jun"),
    ("jul", "Jul"),
    ("ago", "Aug"),
    ("sep", "Sep"),
    ("oct", "Oct"),
    ("nov", "Nov"),
    ("dic", "Dec"),
    // Big Picture: the keyboard and Buscar.
    ("Mayús", "Shift"),
    ("Espacio", "Space"),
    ("Borrar", "Delete"),
    ("Aceptar", "OK"),
    ("Escribir", "Write"),
    ("Escribir letra", "Type key"),
    ("Retroceso", "Backspace"),
    ("Escribe el nombre de un juego", "Type a game's name"),
    ("Ningún juego se llama así.", "No game has that name."),
    // Big Picture: Perfil and Logros.
    ("Actividad", "Activity"),
    ("Hitos", "Milestones"),
    ("Cambiar nombre", "Change name"),
    ("Cambiar imagen", "Change picture"),
    ("Personalizar", "Customize"),
    (
        "No pude usar esa imagen: {e}",
        "Couldn't use that picture: {e}",
    ),
    ("Hito conseguido: {name}", "Milestone reached: {name}"),
    ("Jugaste {game}", "You played {game}"),
    (
        "Usa de 1 a 15 letras, números o espacios.",
        "Use 1 to 15 letters, digits or spaces.",
    ),
    ("{n} puntos de hitos", "{n} milestone points"),
    ("jugadas", "played"),
    ("juegos", "games"),
    ("capturas", "captures"),
    ("hitos", "milestones"),
    (
        "Todavía no hay nada aquí: juega un rato.",
        "Nothing here yet: play for a while.",
    ),
    ("Tu nombre", "Your name"),
    ("Listas", "Lists"),
    ("Todos", "All"),
    ("Conseguidos", "Earned"),
    ("Por conseguir", "To earn"),
    (
        "Hitos de Hyper30X: horas, sesiones y capturas",
        "Hyper30X milestones: hours, sessions and captures",
    ),
    ("{n} de 6 · {p} / 100 puntos", "{n} of 6 · {p} / 100 points"),
    ("{n} puntos", "{n} points"),
    ("Filtro", "Filter"),
    ("Otro juego", "Another game"),
    // Big Picture: Capturas.
    ("Juego: todos", "Game: all"),
    ("Juego: {game}", "Game: {game}"),
    ("Orden: recientes", "Order: newest"),
    ("Orden: antiguas", "Order: oldest"),
    ("¿Borrar esta captura?", "Delete this capture?"),
    (
        "Va a la papelera de reciclaje.",
        "It goes to the recycle bin.",
    ),
    (
        "Todavía no hay capturas: F12 o la guía las hacen mientras juegas.",
        "No captures yet: F12 or the guide take them while you play.",
    ),
    ("Ver", "View"),
    // Big Picture: Ajustes and Controles.
    ("Ventana de escritorio", "Desktop window"),
    ("Series S", "Series S"),
    ("Preparar juego", "Prepare game"),
    ("Más FPS", "More FPS"),
    ("Usar el mando", "Use the controller"),
    ("Guía con el botón central", "Guide with the centre button"),
    ("Guía con Atrás + Menú", "Guide with Back + Menu"),
    ("Tecla de la guía", "Guide key"),
    ("Tecla de captura", "Capture key"),
    ("Game Bar de Windows", "Windows Game Bar"),
    ("Motores de otros autores", "Other authors' engines"),
    ("Nombre", "Name"),
    ("Imagen", "Picture"),
    ("Color", "Colour"),
    ("Fondo del inicio", "Home background"),
    ("Carpeta de datos", "Data folder"),
    ("Carpeta de caché", "Cache folder"),
    ("Lo que ocupa la caché", "Cache size"),
    ("Borrar la caché", "Clear the cache"),
    ("Versión", "Version"),
    ("Novedades", "What's new"),
    ("Salir de Hyper30X", "Quit Hyper30X"),
    ("El de todo Hyper30X", "For all of Hyper30X"),
    ("Al abrir Hyper30X", "When Hyper30X opens"),
    (
        "Se cambian en la ventana de escritorio",
        "Changed in the desktop window",
    ),
    (
        "Hyper30X en una ventana normal",
        "Hyper30X in a normal window",
    ),
    (
        "Con qué emulador corre el juego",
        "Which emulator runs the game",
    ),
    ("Más FPS o más calidad", "More FPS or more quality"),
    ("A qué tamaño se dibuja", "The size it draws at"),
    ("Pide menos a la GPU", "Asks less of the GPU"),
    (
        "Crea sus shaders antes de jugar",
        "Builds its shaders before playing",
    ),
    (
        "Los ajustes medidos para tu PC",
        "The settings measured for your PC",
    ),
    (
        "Luz más real, un tercio más lento",
        "More real light, a third slower",
    ),
    ("Pasar de 30 FPS", "Go past 30 FPS"),
    ("El del propio juego", "The game's own"),
    ("F11 lo cambia en el juego", "F11 changes it in the game"),
    ("F3 lo oculta en el juego", "F3 hides it in the game"),
    (
        "Un mando de Xbox conectado juega",
        "A connected Xbox controller plays",
    ),
    (
        "El botón del centro del mando",
        "The controller's centre button",
    ),
    ("Mantenidos un momento", "Held for a moment"),
    ("En el teclado", "On the keyboard"),
    (
        "Windows la abre con el botón central: apágalo para que abra la guía",
        "Windows opens it with the centre button: turn that off so it opens the guide",
    ),
    (
        "La guía se ve, pero el juego también recibe lo que pulses y no sabe tu nombre",
        "The guide shows, but the game also gets what you press and doesn't know your name",
    ),
    ("El que ven los juegos", "The one games see"),
    ("La del perfil", "The profile's"),
    (
        "El del marco de lo elegido",
        "The frame around what's chosen",
    ),
    ("Detrás de los juegos", "Behind the games"),
    (
        "Partidas, consola.toml y capturas",
        "Saves, consola.toml and captures",
    ),
    (
        "Lo que Hyper30X crea de los juegos",
        "What Hyper30X builds from the games",
    ),
    ("Compartida por todos los juegos", "Shared by every game"),
    (
        "El próximo arranque será lento",
        "The next start will be slow",
    ),
    ("Lo que trae cada versión", "What each version brings"),
    ("Cierra el lanzador", "Closes the launcher"),
    ("Sí", "Yes"),
    ("No", "No"),
    ("Español", "Español"),
    ("{n} programas", "{n} programs"),
    ("Encendida: abrir Configuración", "On: open Settings"),
    ("Apagada", "Off"),
    ("Elegida", "Chosen"),
    ("La inicial", "The initial"),
    ("Azul", "Blue"),
    ("Verde", "Green"),
    ("Rojo", "Red"),
    ("Naranja", "Orange"),
    ("Morado", "Purple"),
    ("Rosa", "Pink"),
    ("Cian", "Cyan"),
    ("Blanco", "White"),
    ("Arte del juego", "Game art"),
    ("Color liso", "Plain colour"),
    ("Imagen propia", "Own picture"),
    ("Midiendo…", "Measuring…"),
    ("Imágenes", "Images"),
    ("General", "General"),
    ("Mando", "Controller"),
    ("Personalización", "Personalization"),
    ("Almacenamiento", "Storage"),
    ("Sistema", "System"),
    ("Preparando {game}", "Preparing {game}"),
    ("Paso 1 de 2", "Step 1 of 2"),
    (
        "Paso 2 de 2 · {done} de {of}",
        "Step 2 of 2 · {done} of {of}",
    ),
    ("pipelines: {done} de {of}", "pipelines: {done} of {of}"),
    (
        "Otra ventana de Hyper30X lo está preparando.",
        "Another Hyper30X window is preparing it.",
    ),
    ("Esconder (sigue preparando)", "Hide (keeps preparing)"),
    ("Cerrar", "Close"),
    ("Controles", "Controls"),
    ("Detalles", "Details"),
    ("Tus números", "Your numbers"),
    ("Tus capturas", "Your captures"),
    ("Listo para jugar", "Ready to play"),
    ("Consola", "Console"),
    ("Jugado", "Played"),
    ("Sesiones", "Sessions"),
    ("Sesión más larga", "Longest session"),
    ("Carpeta", "Folder"),
    ("Añadido", "Added"),
    ("Última vez", "Last played"),
    ("Nunca", "Never"),
    ("No encuentro el juego", "Can't find the game"),
    ("Preparando… {p} %", "Preparing… {p} %"),
    (
        "Cuando hagas capturas de este juego, saldrán aquí.",
        "When you take captures of this game, they'll show up here.",
    ),
    (
        "Cierra el juego para prepararlo.",
        "Close the game to prepare it.",
    ),
    (
        "Ya se está preparando un juego: espera a que termine.",
        "A game is already being prepared: wait for it to finish.",
    ),
    ("Sonido", "Sound"),
    ("Al elegir un juego", "When you choose a game"),
    ("Qué hace A sobre un juego", "What A does on a game"),
    ("Abrir su página", "Open its page"),
    ("Jugar directo", "Play right away"),
    ("Sonidos de la interfaz", "Interface sounds"),
    (
        "Al moverte, elegir y volver",
        "When you move, choose and go back",
    ),
    ("Volumen", "Volume"),
    ("Izquierda y derecha lo cambian", "Left and right change it"),
    ("¿Borrar la caché?", "Clear the cache?"),
    (
        "El próximo arranque será lento y tendrás que preparar otra vez.",
        "The next start will be slow and you'll have to prepare again.",
    ),
    (
        "Cierra el juego antes de borrar la caché.",
        "Close the game before clearing the cache.",
    ),
    (
        "Caché borrada: prepara los juegos otra vez.",
        "Cache cleared: prepare the games again.",
    ),
    ("Cambiar", "Change"),
    ("Categoría", "Category"),
    (
        "Con el mando, el juego usa sus propios botones. Estas son las teclas del teclado y el ratón.",
        "With the controller, the game uses its own buttons. These are the keyboard and mouse keys.",
    ),
    ("Editar en el escritorio", "Edit on the desktop"),
    // Big Picture: while a game runs.
    ("Mando desconectado", "Controller disconnected"),
    ("Batería baja", "Low battery"),
    (
        "{key} ya la usa otro programa: la guía sigue con el mando.",
        "Another program uses {key}: the guide still opens with the controller.",
    ),
    // Big Picture: the guide and the overlay.
    ("Volver al juego", "Back to the game"),
    ("Capturar pantalla", "Take a capture"),
    ("Cerrar juego", "Close game"),
    ("Ver logros", "See achievements"),
    ("Ver capturas", "See captures"),
    ("Todos los ajustes", "All settings"),
    ("Recientes", "Recent"),
    ("Jugando: {time}", "Playing: {time}"),
    (
        "Pulsa A otra vez para cerrar el juego",
        "Press A again to close the game",
    ),
    (
        "Pulsa A otra vez: se cierra el juego en marcha",
        "Press A again: the running game closes",
    ),
    (
        "A elegir · B volver · LB RB pestañas",
        "A choose · B back · LB RB tabs",
    ),
    (
        "Este motor tiene su propia tecla para el contador.",
        "This engine has its own key for the counter.",
    ),
    ("Captura guardada", "Capture saved"),
    ("Está en Capturas.", "It's in Captures."),
    // Big Picture: the keyboard's keys in the hints.
    ("Supr", "Del"),
    ("RePág AvPág", "PgUp PgDn"),
    // Big Picture: consola.toml held by another program; a new profile's name.
    (
        "No pude leer consola.toml (¿lo tiene abierto otro programa?): no lo cambio hasta que abras Hyper30X otra vez.",
        "I couldn't read consola.toml (is another program holding it?): I won't change it until you open Hyper30X again.",
    ),
    (
        "El motor del mod 4PlayersCoop (un larp anterior): hasta 4 jugadores en la misma pantalla, cada uno con su mando. F8 abre su menú en el juego.",
        "The engine of the 4PlayersCoop mod (an earlier larp): up to 4 players on the same screen, each with their controller. F8 opens its menu in the game.",
    ),
    (
        "su archivo está vacío o dañado; vuelve a instalarlo",
        "its file is empty or damaged; install it again",
    ),
    (
        "Le falta {kit}: descárgalo abajo, en Componentes",
        "It lacks {kit}: download it below, in Components",
    ),
    (
        "{name} necesita {kit}: descárgalo en Motor, en Componentes.",
        "{name} needs {kit}: download it on the Engine page, in Components.",
    ),
    (
        "Se está instalando un mod: prueba en unos segundos.",
        "A mod is being installed: try again in a few seconds.",
    ),
    // The Mods page and the components.
    ("Mods", "Mods"),
    ("El que va más lejos: {name}", "The furthest along: {name}"),
    ("Progreso", "Progress"),
    ("El que va más lejos", "The furthest along"),
    ("Clasificación", "Ranking"),
    (
        "Al 30 % ya se puede jugar. De ahí al 100 cuenta lo bien que va: los FPS, lo que se parece a la consola y la memoria que pide.",
        "At 30% it can be played. From there to 100 it is how well it runs: the FPS, how close it looks to the console and the memory it needs.",
    ),
    ("imagen {n} %", "picture {n}%"),
    ("{n} GB de vídeo", "{n} GB of VRAM"),
    ("{n} GB de RAM", "{n} GB of RAM"),
    ("con trazado de rayos", "with ray tracing"),
    ("sin trazado de rayos", "without ray tracing"),
    ("{n} jugadores", "{n} players"),
    (
        "{name} va el primero. Lo han probado {n} jugadores.",
        "{name} is in front. {n} players have tried it.",
    ),
    (
        "Cómo van los motores de GTA VI en PC, según los jugadores que los prueban en PortWatch VI. Se lee cada 30 minutos.",
        "How the GTA VI engines are doing on PC, by the players who try them on PortWatch VI. Read every 30 minutes.",
    ),
    (
        "{n} jugadores han probado algún motor. Un motor sale aquí cuando lo han probado {enough}.",
        "{n} players have tried an engine. An engine shows here once {enough} have tried it.",
    ),
    ("Nuestro motor", "Our engine"),
    (
        "Cómo va Hyper30X: lo que ya funciona, lo que está en pruebas y lo que falta.",
        "How Hyper30X is doing: what already works, what is being tried and what is missing.",
    ),
    (
        "No es la nota de PortWatch: esa la ponen los jugadores, y a Hyper30X todavía no lo han probado allí.",
        "This is not PortWatch's score: the players give that one, and they have not tried Hyper30X there yet.",
    ),
    (
        "En el mismo sitio de la ciudad, Series S a 1080p, en un Ryzen 9 5950X con una RX 6950 XT y 32 GB.",
        "In the same spot of the city, Series S at 1080p, on a Ryzen 9 5950X with an RX 6950 XT and 32 GB.",
    ),
    ("Hecho", "Done"),
    ("En pruebas", "Being tried"),
    ("Falta", "Missing"),
    ("{done} de {all}", "{done} of {all}"),
    ("cosas hechas", "things done"),
    ("{n} hechas", "{n} done"),
    ("{n} en pruebas", "{n} being tried"),
    ("{n} por hacer", "{n} to do"),
    ("FPS medidos", "FPS measured"),
    (
        "De qué motor nace cada uno",
        "The engine each one starts from",
    ),
    ("En PortWatch", "On PortWatch"),
    ("{score}, puesto {n}", "{score}, number {n}"),
    ("nace de {name}", "starts from {name}"),
    ("El lanzador", "The launcher"),
    ("El programa del juego corre.", "The game's program runs."),
    (
        "Los logos y la pantalla de carga.",
        "The logos and the loading screen.",
    ),
    ("Se llega y responde.", "It is reached and it answers."),
    (
        "La partida carga y la ciudad se dibuja.",
        "The save loads and the city is drawn.",
    ),
    (
        "Nueve minutos andando por la ciudad, en una RX 6950 XT.",
        "Nine minutes walking about the city, on an RX 6950 XT.",
    ),
    ("30 FPS en la calle", "30 FPS in the street"),
    (
        "32 de mediana, en Series S a 1080p.",
        "A median of 32, on Series S at 1080p.",
    ),
    ("Fluido", "Smooth"),
    (
        "Sin Hilos extra, un frame igual que el siguiente.",
        "Without Extra threads, each frame takes as long as the next.",
    ),
    (
        "De 34 a 39 FPS, pero a veces a tirones.",
        "From 34 to 39 FPS, but uneven at times.",
    ),
    (
        "Que la gráfica no se cuelgue",
        "The graphics card not hanging",
    ),
    (
        "Pasó una vez en las pruebas. No se ha repetido y no sabemos por qué fue.",
        "It happened once in the trials. It has not come back and we do not know why it was.",
    ),
    ("Series X a 30 FPS", "Series X at 30 FPS"),
    ("Sin medir todavía.", "Not measured yet."),
    ("La historia entera", "The whole story"),
    (
        "Nadie la ha terminado con este motor.",
        "Nobody has finished it with this engine.",
    ),
    ("Compilado", "Built"),
    (
        "Arranca su programa y pasa sus pruebas.",
        "Its program starts and it passes its tests.",
    ),
    ("Jugar en una GeForce", "Playing on a GeForce"),
    (
        "Aún no lo hemos probado en ninguna.",
        "We have not tried it on one yet.",
    ),
    (
        "Todo con el mando, también encima del juego.",
        "Everything with the controller, over the game too.",
    ),
    ("Diez motores", "Ten engines"),
    (
        "Se cambia de uno a otro en Motor.",
        "Change from one to another on the Engine page.",
    ),
    ("Descargar mods", "Downloading mods"),
    (
        "Bajan de la página de su autor y se instalan solos.",
        "They come from their author's page and install themselves.",
    ),
    ("Jugar con mods", "Playing with mods"),
    (
        "Se cargan varios a la vez; falta probarlos jugando.",
        "Several load at once; they are yet to be tried in the game.",
    ),
    ("Cooperativo de 4", "Co-op for 4"),
    (
        "Con su propio botón; falta probarlo.",
        "With a button of its own; yet to be tried.",
    ),
    (
        "Entrar con Discord o Google",
        "Signing in with Discord or Google",
    ),
    ("Hecho; falta encenderlo.", "Made; yet to be turned on."),
    ("Hyper AMD con Hilos extra", "Hyper AMD with Extra threads"),
    (
        "larp 1.3.1, del que nace",
        "larp 1.3.1, which it starts from",
    ),
    ("larp, de LarpCity", "larp, by LarpCity"),
    ("vodka, de skuza", "vodka, by skuza"),
    (
        "Abre el Discord de Hyper30X en tu navegador",
        "Opens Hyper30X's Discord in your browser",
    ),
    ("Novedades (en inglés)", "News"),
    ("Hecho por 4lwayz", "Made by 4lwayz"),
    ("Abrir la página", "Open the site"),
    ("Leer ahora", "Read now"),
    ("Leyendo PortWatch…", "Reading PortWatch…"),
    (
        "Leído de PortWatch {day} a las {time}.",
        "Read from PortWatch {day} at {time}.",
    ),
    (
        "No pude leer PortWatch: {why}. Pruebo otra vez en unos minutos.",
        "Could not read PortWatch: {why}. Trying again in a few minutes.",
    ),
    (
        "lo que llegó no es lo que esperaba",
        "what came is not what was expected",
    ),
    ("Preparativos", "Groundwork"),
    ("Arranca", "Starts"),
    ("Primera imagen", "First picture"),
    ("Menú", "Menu"),
    ("En el mundo", "In the world"),
    ("Jugable", "Playable"),
    ("Completo", "Complete"),
    ("Descargar", "Download"),
    ("Encender", "Turn on"),
    ("Apagar", "Turn off"),
    ("Encendido", "On"),
    ("Apagado", "Off"),
    ("Actualizar", "Update"),
    ("Pestaña", "Tab"),
    ("¿Quitar {name}?", "Remove {name}?"),
    (
        "Lo que hayas cambiado en sus ajustes se queda.",
        "What you changed in its settings stays.",
    ),
    (
        "Los hacen otros autores. Al pulsar Descargar se bajan de la página de su autor y se instalan solos en su sitio.",
        "Made by other authors. Press Download and they come from their author's page and install themselves where they go.",
    ),
    ("Con el motor elegido", "With the engine chosen"),
    (
        "{name} carga los mods encendidos al jugar",
        "{name} loads the mods that are on when you play",
    ),
    ("{name} no carga mods", "{name} does not load mods"),
    (
        "Esta copia de Hyper30X no trae ninguno que los cargue.",
        "This copy of Hyper30X has none that loads them.",
    ),
    (
        "Elige en Motor uno que sí: {list}.",
        "Choose one that does on the Engine page: {list}.",
    ),
    ("El juego está en marcha", "The game is running"),
    (
        "Puedes descargar mods; para encenderlos o quitarlos, ciérralo antes.",
        "You can download mods; to turn them on or remove them, close it first.",
    ),
    ("Los tuyos", "Your own"),
    ("Carpeta de mods", "Mods folder"),
    (
        "Los motores que cargan mods abren también los .asi y .dll que pongas aquí. Hyper30X no los toca.",
        "The engines that load mods also open the .asi and .dll files you put here. Hyper30X does not touch them.",
    ),
    ("Componentes", "Components"),
    (
        "Los hacen AMD, NVIDIA, Intel y Microsoft, que no dejan repartirlos con otro programa: se bajan de su página oficial, cada uno con su licencia. Los usan larp, MiniXS y vodka.",
        "Made by AMD, NVIDIA, Intel and Microsoft, who do not let others give them away: they come from their official page, each with its licence. larp, MiniXS and vodka use them.",
    ),
    ("Descargar ({size})", "Download ({size})"),
    ("Actualizar ({size})", "Update ({size})"),
    ("Su página", "Its page"),
    ("En cola", "In the queue"),
    ("Instalando", "Installing"),
    ("Instalado", "Installed"),
    (
        "Se instala al cerrar el juego",
        "Installs when the game is closed",
    ),
    ("Tienes la versión {v}.", "You have version {v}."),
    ("Solo uso personal", "Personal use only"),
    ("{name} ya está instalado.", "{name} is installed."),
    ("{name} encendido.", "{name} is on."),
    ("{name} apagado.", "{name} is off."),
    ("{name} quitado.", "{name} removed."),
    (
        "Encendido a la vez que {list}: juntos pueden cerrar el juego. Si pasa, apaga uno.",
        "On together with {list}: the two may crash the game. If that happens, turn one off.",
    ),
    (
        "Descarga de {name} cancelada.",
        "Download of {name} cancelled.",
    ),
    (
        "No pude instalar {name}: {why}.",
        "I couldn't install {name}: {why}.",
    ),
    (
        "No pude cambiar {name}: {e}",
        "I couldn't change {name}: {e}",
    ),
    (
        "no pude conectar con su página; mira tu conexión (error {code})",
        "I couldn't reach its page; check your connection (error {code})",
    ),
    ("su página respondió {code}", "its page answered {code}"),
    (
        "lo que llegó no es el archivo que conozco, y no lo instalo",
        "what came is not the file I know, so I don't install it",
    ),
    ("descarga cancelada", "download cancelled"),
    (
        "el archivo está dañado ({name}), y no lo instalo",
        "the file is damaged ({name}), so I don't install it",
    ),
    (
        "Menú para el modo historia, en español: personaje y ropa, coches, armas, policía, clima y teletransporte. Se abre con F4 o con RB + cruceta a la izquierda.",
        "A menu for story mode: character and clothes, cars, weapons, police, weather and teleport. Opens with F4 or RB + D-pad left.",
    ),
    (
        "Menú de trucos con creador de escenas, scripts y cooperativo por internet con otros que lo tengan. Se abre con Supr o con RB + cruceta abajo (su tecla, F7, la usan los motores).",
        "A trainer menu with a scene maker, scripts and online co-op with others who have it. Opens with Delete or RB + D-pad down (its own key, F7, belongs to the engines).",
    ),
    (
        "Cargador de scripts (Luau y .asi) con su propio menú de trucos. Se abre con F4 o Insert.",
        "A script loader (Luau and .asi) with its own trainer menu. Opens with F4 or Insert.",
    ),
    (
        "Hasta 4 jugadores en la misma pantalla, cada uno con su mando. Trae su propio motor (un larp anterior) y se juega con su botón Jugar; su menú se abre con F8 o RB + cruceta a la izquierda.",
        "Up to 4 players on the same screen, each with their controller. It brings its own engine (an earlier larp) and is played with its Play button; its menu opens with F8 or RB + D-pad left.",
    ),
    (
        "Hasta 4 jugadores en la misma pantalla, cada uno con su mando. Trae su propio motor y se juega con su botón Jugar; su menú se abre con F8 o RB + cruceta a la izquierda. Es la versión de prueba para AMD: a un jugador con una RX 9070 XT se le quedó el PC en negro la primera vez que entró y tuvo que reiniciarlo; la segunda fue bien.",
        "Up to 4 players on the same screen, each with their controller. It brings its own engine and is played with its Play button; its menu opens with F8 or RB + D-pad left. This is the test version for AMD: one player with an RX 9070 XT got a black screen the first time they went in and had to restart the PC; the second time went well.",
    ),
    (
        "El escalado, los cuadros generados y la reconstrucción de rayos de NVIDIA. Solo para GeForce RTX.",
        "NVIDIA's upscaling, generated frames and ray reconstruction. GeForce RTX only.",
    ),
    (
        "El escalado y los cuadros generados de AMD: dibuja el juego más pequeño y lo amplía, para ganar FPS. Vale para cualquier tarjeta.",
        "AMD's upscaling and generated frames: it draws the game smaller and enlarges it, for more FPS. Works on any card.",
    ),
    (
        "El Direct3D 12 más nuevo, con el que sus autores prueban larp, MiniXS y vodka. vodka no arranca sin él.",
        "The newest Direct3D 12, the one larp, MiniXS and vodka are tried with by their authors. vodka does not start without it.",
    ),
    (
        "Reflex y los cuadros generados de DLSS en MiniXS y vodka, con menos retraso. Solo para GeForce RTX 40 o más nueva.",
        "Reflex and DLSS's generated frames in MiniXS and vodka, with less delay. GeForce RTX 40 or newer only.",
    ),
    (
        "El escalado y los cuadros generados de Intel, que también van en AMD. Los usan MiniXS y vodka.",
        "Intel's upscaling and generated frames, which also work on AMD. MiniXS and vodka use them.",
    ),
    (
        "Para jugar con mandos de PlayStation y de Switch en larp, MiniXS y vodka.",
        "To play with PlayStation and Switch controllers in larp, MiniXS and vodka.",
    ),
    ("Jugador", "Player"),
    ("Cuenta", "Account"),
    ("Entra para usar Hyper30X", "Sign in to use Hyper30X"),
    (
        "Se abre la página de Discord o de Google en tu navegador. Hyper30X no ve tu contraseña ni \
         tu correo: solo guarda tu nombre y el número de tu cuenta, en este PC.",
        "Discord's or Google's page opens in your browser. Hyper30X does not see your password or \
         your e-mail: it only keeps your name and your account's number, on this PC.",
    ),
    (
        "Sigue en tu navegador. Cuando aceptes, vuelve aquí.",
        "Go on in your browser. Once you accept, come back here.",
    ),
    ("Entrar con {maker}", "Sign in with {maker}"),
    (
        "No diste permiso en su página. Prueba otra vez.",
        "You did not give permission on their page. Try again.",
    ),
    (
        "Pasaron cinco minutos sin respuesta. Prueba otra vez.",
        "Five minutes went by without an answer. Try again.",
    ),
    (
        "Otro programa usa el puerto 47830, por donde vuelve la respuesta. ¿Hay otro Hyper30X \
         abierto?",
        "Another program uses port 47830, where the answer comes back. Is another Hyper30X open?",
    ),
    (
        "No pude abrir tu navegador.",
        "I could not open your browser.",
    ),
    (
        "Su respuesta no es la que esperaba. Prueba otra vez.",
        "Their answer is not the one I expected. Try again.",
    ),
    (
        "No aceptó a esta copia de Hyper30X: quien la compiló tiene que revisar su aplicación \
         (cuentas.toml).",
        "This copy of Hyper30X was not accepted: whoever built it has to check their application \
         (cuentas.toml).",
    ),
    ("No pude entrar: {why}.", "I could not sign you in: {why}."),
    (
        "Cierra el juego antes de salir de tu cuenta.",
        "Close the game before you sign out.",
    ),
    (
        "No pude salir de tu cuenta: {e}",
        "I could not sign you out: {e}",
    ),
    ("Has entrado con {maker}.", "Signed in with {maker}."),
    ("Salir de la cuenta", "Sign out"),
    ("La que usaste para entrar", "The one you signed in with"),
    ("Esta copia no la pide", "This copy asks for none"),
    ("¿Salir de tu cuenta?", "Sign out?"),
    (
        "Has entrado con {maker} como {name}. Para volver a usar Hyper30X tendrás que entrar otra \
         vez.",
        "You are signed in with {maker} as {name}. To use Hyper30X again you will have to sign in \
         again.",
    ),
    (
        "No has entrado. Puedes cerrar esta página.",
        "You have not signed in. You can close this page.",
    ),
    (
        "Listo. Cierra esta página y vuelve a Hyper30X.",
        "Done. Close this page and go back to Hyper30X.",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_text_is_twice_in_the_table() {
        let mut seen = std::collections::HashSet::new();
        let twice: Vec<_> = PAIRS
            .iter()
            .filter(|(es, en)| !seen.insert(*es) && table()[es] != *en)
            .collect();
        assert!(twice.is_empty(), "{twice:?}");
    }

    #[test]
    fn every_engine_is_described_in_english_too() {
        for engine in crate::engines::ENGINES {
            assert_ne!(tr_in(Lang::En, engine.about), engine.about, "{}", engine.id);
        }
    }

    #[test]
    fn every_mod_and_component_is_described_in_english_too() {
        for extra in crate::extras::MODS.iter().chain(crate::extras::KITS) {
            assert_ne!(tr_in(Lang::En, extra.about), extra.about, "{}", extra.id);
            let spanish = extra.license.starts_with("Solo");
            assert_eq!(
                tr_in(Lang::En, extra.license) != extra.license,
                spanish,
                "{}",
                extra.id
            );
        }
    }

    #[test]
    fn places_are_kept_in_english() {
        for (es, en) in PAIRS {
            assert_eq!(places(es), places(en), "{es}");
        }
    }

    /// The `{name}` places of `text`, sorted.
    fn places(text: &str) -> Vec<String> {
        let mut places = Vec::new();
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            let Some(close) = rest[open..].find('}') else {
                break;
            };
            places.push(rest[open..open + close + 1].to_owned());
            rest = &rest[open + close + 1..];
        }
        places.sort();
        places
    }

    #[test]
    fn spanish_is_left_as_it_is_and_english_found() {
        assert_eq!(tr_in(Lang::En, "Jugar"), "Play");
        assert_eq!(
            tr_in(Lang::En, "un texto sin traducir"),
            "un texto sin traducir"
        );
        assert_eq!(
            trf_in(Lang::En, "Memoria: {gb} GB", &[("gb", &32)]),
            "Memory: 32 GB"
        );
        assert_eq!(tr_in(Lang::Es, "Jugar"), "Jugar");
        assert_eq!(
            trf_in(Lang::Es, "Memoria: {gb} GB", &[("gb", &32)]),
            "Memoria: 32 GB"
        );
    }

    #[test]
    fn languages_are_read_from_their_codes() {
        assert_eq!(Lang::from_code(" EN "), Some(Lang::En));
        assert_eq!(Lang::from_code("es"), Some(Lang::Es));
        assert_eq!(Lang::from_code("fr"), None);
        assert_eq!(Lang::or_system(Some("en")), Lang::En);
    }
}
