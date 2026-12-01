//! Captures: the game's monitor copied as it shows (the composed screen,
//! as the tests' screenshots take it), saved as PNG in the data folder,
//! `capturas\<game>\AAAA-MM-DD_HH-MM-SS.png`, listed newest first, and
//! deleted into the recycle bin.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::Context;

/// A capture on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capture {
    pub path: PathBuf,
    /// Its game's folder name.
    pub game: String,
    pub taken: SystemTime,
}

/// A game's name made a folder's: what Windows does not take becomes `_`,
/// the dots and spaces at the end go; nothing left is "Juego".
pub fn folder_name(game: &str) -> String {
    let safe: String = game
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let safe = safe.trim().trim_end_matches(['.', ' ']).trim();
    if safe.is_empty() {
        "Juego".to_owned()
    } else {
        safe.to_owned()
    }
}

/// A capture's file name for its local time.
pub fn file_name(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}_{hour:02}-{minute:02}-{second:02}.png")
}

/// Saves `picture` as `game`'s capture of now, in `captures_dir`; a second
/// one in the same second gets `-2` (`-3`…) rather than replacing it.
pub fn save(
    captures_dir: &Path,
    game: &str,
    picture: &image::RgbaImage,
) -> anyhow::Result<PathBuf> {
    let folder = captures_dir.join(folder_name(game));
    let now = crate::consola::when::now();
    let name = file_name(
        now.year, now.month, now.day, now.hour, now.minute, now.second,
    );
    let mut path = folder.join(&name);
    let mut n = 2;
    while path.exists() {
        path = folder.join(name.replace(".png", &format!("-{n}.png")));
        n += 1;
    }
    hyper30x_core::ensure_outside_repo(&path)?;
    std::fs::create_dir_all(&folder)?;
    picture
        .save_with_format(&path, image::ImageFormat::Png)
        .with_context(|| format!("no pude guardar {}", path.display()))?;
    Ok(path)
}

/// The captures in `captures_dir` (a folder per game), the newest first.
pub fn list(captures_dir: &Path) -> Vec<Capture> {
    let mut found = Vec::new();
    let Ok(games) = std::fs::read_dir(captures_dir) else {
        return found;
    };
    for game in games.flatten().filter(|e| e.path().is_dir()) {
        let name = game.file_name().to_string_lossy().into_owned();
        let Ok(files) = std::fs::read_dir(game.path()) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("png"))
            {
                let taken = file
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                found.push(Capture {
                    path,
                    game: name.clone(),
                    taken,
                });
            }
        }
    }
    found.sort_by_key(|c| std::cmp::Reverse(c.taken));
    found
}

/// The monitor `window` is on, copied as it shows now.
#[cfg(windows)]
pub fn grab(window: isize) -> anyhow::Result<image::RgbaImage> {
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleBitmap,
        CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits,
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, ReleaseDC,
        SRCCOPY, SelectObject,
    };
    // SAFETY: plain queries; a window that is gone gives the nearest
    // monitor.
    let monitor = unsafe { MonitorFromWindow(window as _, MONITOR_DEFAULTTONEAREST) };
    // SAFETY: a plain structure the call fills in, its size set.
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = size_of::<MONITORINFO>() as u32;
    // SAFETY: a monitor Windows gave, room for the answer.
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        anyhow::bail!("no encuentro la pantalla del juego");
    }
    let r = info.rcMonitor;
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let mut pixels = vec![0u8; (w.max(0) * h.max(0) * 4) as usize];
    // SAFETY: the screen's DC, a DC and a bitmap of ours, all let go below;
    // the bitmap's rows are copied into `pixels`, room for all of them.
    let copied = unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let memory = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let before = SelectObject(memory, bitmap);
        let blitted = BitBlt(
            memory,
            0,
            0,
            w,
            h,
            screen,
            r.left,
            r.top,
            SRCCOPY | CAPTUREBLT,
        ) != 0;
        let mut header: BITMAPINFO = std::mem::zeroed();
        header.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            // Negative: the rows from the top.
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        SelectObject(memory, before);
        let rows = GetDIBits(
            memory,
            bitmap,
            0,
            h as u32,
            pixels.as_mut_ptr().cast(),
            &mut header,
            DIB_RGB_COLORS,
        );
        DeleteObject(bitmap);
        DeleteDC(memory);
        ReleaseDC(std::ptr::null_mut(), screen);
        blitted && rows == h
    };
    if !copied {
        anyhow::bail!("no pude copiar la pantalla");
    }
    // Windows gives blue, green, red and nothing: red, green, blue, opaque.
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
        pixel[3] = 255;
    }
    image::RgbaImage::from_raw(w as u32, h as u32, pixels)
        .context("una captura de tamaño imposible")
}

#[cfg(not(windows))]
pub fn grab(_window: isize) -> anyhow::Result<image::RgbaImage> {
    anyhow::bail!("las capturas necesitan Windows")
}

/// Sends `path` to the recycle bin (it can be brought back from there).
#[cfg(windows)]
pub fn to_recycle_bin(path: &Path) -> anyhow::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHFILEOPSTRUCTW,
        SHFileOperationW,
    };
    // The list of files ends with two zeros.
    let from: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    // SAFETY: a plain structure, filled below.
    let mut operation: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
    operation.wFunc = FO_DELETE;
    operation.pFrom = from.as_ptr();
    operation.fFlags = (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI) as u16;
    // SAFETY: `from` lives through the call.
    let result = unsafe { SHFileOperationW(&mut operation) };
    if result != 0 || operation.fAnyOperationsAborted != 0 {
        anyhow::bail!("no pude mandar {} a la papelera ({result})", path.display());
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn to_recycle_bin(path: &Path) -> anyhow::Result<()> {
    std::fs::remove_file(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_names_become_safe_folder_names() {
        assert_eq!(folder_name("A: B/C?"), "A_ B_C_");
        assert_eq!(folder_name("Grand Theft Auto VI"), "Grand Theft Auto VI");
        assert_eq!(folder_name("  ... "), "Juego");
    }

    #[test]
    fn capture_names_sort_by_time() {
        assert_eq!(file_name(2026, 12, 1, 21, 4, 5), "2026-12-01_21-04-05.png");
    }

    #[test]
    fn saving_writes_a_png_and_the_gallery_lists_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        let first = save(dir.path(), "Juego: uno", &image::RgbaImage::new(4, 4)).unwrap();
        let second = save(dir.path(), "Juego: uno", &image::RgbaImage::new(4, 4)).unwrap();
        assert_ne!(
            first, second,
            "a second capture in the same second keeps the first"
        );
        assert!(image::open(&first).is_ok() && image::open(&second).is_ok());
        let listed = list(dir.path());
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].path, second);
        assert_eq!(listed[0].game, "Juego_ uno");
    }
}
