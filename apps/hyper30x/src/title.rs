//! Whether an exe is an Xbox title: the GDK's manifest (`MicrosoftGame.config`
//! beside it) lists it among the game's executables. Hyper30X runs Xbox
//! Series titles; a Windows program picked by mistake (a launcher, a tool)
//! is turned away before it starts.

use std::path::{Path, PathBuf};

/// What the manifest says of a title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XboxTitle {
    /// What the console shows (`ShellVisuals`'s `DefaultDisplayName`, else
    /// the executable's file name).
    pub name: String,
    pub title_id: u32,
    /// Who published it (`PublisherDisplayName`).
    pub publisher: Option<String>,
    /// The title's own images, in the user's copy.
    pub visuals: Visuals,
}

/// The images the manifest's `ShellVisuals` names, each only if its file is
/// there: read when shown, never copied.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Visuals {
    /// `Square480x480Logo`.
    pub logo: Option<PathBuf>,
    /// `Square150x150Logo`.
    pub tile: Option<PathBuf>,
    /// `SplashScreenImage`, 1920x1080.
    pub splash: Option<PathBuf>,
    /// `StoreLogo`.
    pub store_logo: Option<PathBuf>,
    /// `BackgroundColor`, `#RRGGBB`.
    pub background: Option<[u8; 3]>,
}

/// The title `exe` is, or why it is none.
pub fn check(exe: &Path) -> Result<XboxTitle, String> {
    let file = exe
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| "Eso no es un archivo.".to_owned())?;
    let folder = exe.parent().unwrap_or(Path::new("."));
    let Ok(manifest) = std::fs::read_to_string(folder.join("MicrosoftGame.config")) else {
        return Err(format!(
            "{file} no es un juego de Xbox: no hay MicrosoftGame.config en su carpeta. \
             Elige el exe del juego, en la carpeta de tu copia del juego de Xbox Series."
        ));
    };
    let executables = attribute(&manifest, "Executable", "Name");
    if !executables
        .iter()
        .any(|name| name.eq_ignore_ascii_case(&file))
    {
        return Err(if executables.is_empty() {
            format!("{file}: el MicrosoftGame.config de su carpeta no nombra ningún ejecutable.")
        } else {
            format!(
                "{file} no es el juego: es otro programa de esa carpeta. El juego de Xbox es {}.",
                executables.join(", ")
            )
        });
    }
    let name = attribute(&manifest, "ShellVisuals", "DefaultDisplayName")
        .into_iter()
        .find(|n| !n.trim().is_empty())
        .unwrap_or(file);
    let title_id = hyper30x_hle::runtime::Title::from_manifest(&manifest).id;
    let publisher = attribute(&manifest, "ShellVisuals", "PublisherDisplayName")
        .into_iter()
        .find(|p| !p.trim().is_empty());
    Ok(XboxTitle {
        name,
        title_id,
        publisher,
        visuals: visuals(&manifest, folder),
    })
}

/// The images `ShellVisuals` names, found in `folder`.
fn visuals(manifest: &str, folder: &Path) -> Visuals {
    let image = |attr: &str| {
        attribute(manifest, "ShellVisuals", attr)
            .into_iter()
            .find(|v| !v.trim().is_empty())
            .map(|v| folder.join(v.trim()))
            .filter(|path| path.is_file())
    };
    Visuals {
        logo: image("Square480x480Logo"),
        tile: image("Square150x150Logo"),
        splash: image("SplashScreenImage"),
        store_logo: image("StoreLogo"),
        background: attribute(manifest, "ShellVisuals", "BackgroundColor")
            .first()
            .and_then(|c| parse_color(c)),
    }
}

/// `#RRGGBB` as its three bytes.
fn parse_color(text: &str) -> Option<[u8; 3]> {
    let hex = text.trim().strip_prefix('#')?;
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

/// The value of attribute `name` on every `<tag ...>` element, comments
/// left out, the predefined entities decoded.
fn attribute(xml: &str, tag: &str, name: &str) -> Vec<String> {
    let mut text = xml.to_owned();
    while let Some(start) = text.find("<!--") {
        let end = text[start..]
            .find("-->")
            .map_or(text.len(), |e| start + e + 3);
        text.replace_range(start..end, "");
    }
    let mut out = Vec::new();
    let open = format!("<{tag}");
    let mut rest = text.as_str();
    while let Some(at) = rest.find(&open) {
        rest = &rest[at + open.len()..];
        // `<Executable` and not `<ExecutableList`.
        if !rest.starts_with(|c: char| c.is_whitespace() || c == '/' || c == '>') {
            continue;
        }
        let element = &rest[..rest.find('>').unwrap_or(rest.len())];
        if let Some(value) = value_of(element, name) {
            out.push(value);
        }
    }
    out
}

/// `name="value"` (or with single quotes) inside an element's tag.
fn value_of(element: &str, name: &str) -> Option<String> {
    let mut rest = element;
    loop {
        let at = rest.find(name)?;
        let before = rest[..at].chars().next_back();
        let after = rest[at + name.len()..].trim_start();
        rest = &rest[at + name.len()..];
        if !before.is_some_and(char::is_whitespace) {
            continue;
        }
        let Some(after) = after.strip_prefix('=') else {
            continue;
        };
        let after = after.trim_start();
        let quote = after.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        let body = &after[1..];
        let value = &body[..body.find(quote)?];
        return Some(
            [
                ("&lt;", "<"),
                ("&gt;", ">"),
                ("&quot;", "\""),
                ("&apos;", "'"),
                ("&amp;", "&"),
            ]
            .iter()
            .fold(value.to_owned(), |v, (entity, c)| v.replace(entity, c)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r##"<?xml version="1.0" encoding="utf-8"?>
<Game configVersion="1">
  <Identity Name="Studio.Game" Publisher="CN=x" Version="1.0.2.1"/>
  <!-- <Executable Name="old.exe"/> -->
  <ExecutableList>
    <Executable Name="game_scarlett_master.exe" Id="Game" TargetDeviceFamily="Scarlett" />
  </ExecutableList>
  <ShellVisuals DefaultDisplayName="Un Juego &amp; Más" PublisherDisplayName="Estudio"
    Square480x480Logo="logo480.png" SplashScreenImage="splash.png"
    BackgroundColor="#1A2B3C" Description="d"/>
  <TitleId>7952987A</TitleId>
</Game>"##;

    /// The manifest and one of the two images it names (synthetic bytes).
    fn folder() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("MicrosoftGame.config"), MANIFEST).unwrap();
        std::fs::write(dir.path().join("logo480.png"), b"not a picture").unwrap();
        dir
    }

    #[test]
    fn the_shell_visuals_point_at_the_games_own_images() {
        let dir = folder();
        let title = check(&dir.path().join("game_scarlett_master.exe")).unwrap();
        assert_eq!(title.visuals.logo, Some(dir.path().join("logo480.png")));
        assert_eq!(title.publisher.as_deref(), Some("Estudio"));
        assert_eq!(title.visuals.background, Some([0x1A, 0x2B, 0x3C]));
    }

    #[test]
    fn a_missing_image_is_left_out() {
        let dir = folder();
        let title = check(&dir.path().join("game_scarlett_master.exe")).unwrap();
        assert_eq!(title.visuals.splash, None);
        assert_eq!(title.visuals.tile, None);
    }

    #[test]
    fn the_background_colour_is_read() {
        assert_eq!(parse_color("#1A2B3C"), Some([0x1A, 0x2B, 0x3C]));
        assert_eq!(parse_color("#000000"), Some([0, 0, 0]));
        assert_eq!(parse_color("rojo"), None);
        assert_eq!(parse_color("#12345"), None);
    }

    #[test]
    fn the_listed_executable_is_the_title() {
        let dir = folder();
        let title = check(&dir.path().join("Game_Scarlett_Master.EXE")).unwrap();
        assert_eq!(title.name, "Un Juego & Más");
        assert_eq!(title.title_id, 0x7952_987A);
    }

    #[test]
    fn another_program_beside_it_is_turned_away() {
        let dir = folder();
        let why = check(&dir.path().join("XboxPCLauncher.exe")).unwrap_err();
        assert!(why.contains("game_scarlett_master.exe"), "{why}");
        // Commented out entries do not count.
        assert!(check(&dir.path().join("old.exe")).is_err());
    }

    #[test]
    fn a_folder_without_a_manifest_is_no_xbox_game() {
        let dir = tempfile::tempdir().unwrap();
        let why = check(&dir.path().join("notepad.exe")).unwrap_err();
        assert!(why.contains("MicrosoftGame.config"), "{why}");
    }
}
