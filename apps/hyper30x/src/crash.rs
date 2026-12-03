//! When the game ends with an error: what its code means, the last entry of
//! its `crashes.log`, and a report the launcher puts on the clipboard, so it
//! can be pasted wherever help is asked for.

use std::path::Path;

/// What an exit code says, in a few words.
pub fn meaning(code: u32) -> &'static str {
    match code {
        0x887A_0005 => "la GPU se cayó (dispositivo eliminado)",
        0x887A_0006 => "la GPU se colgó",
        0x887A_0007 => "la GPU se reinició (el driver u otra aplicación)",
        0x887A_0020 => "error interno del driver de la GPU",
        0x8007_000E | 0xC000_0017 => "sin memoria",
        0x8007_05AF | 1455 => "sin memoria virtual (sube el archivo de paginación)",
        0xC000_0005 => "acceso a memoria no válido",
        0xC000_00FD => "desbordamiento de pila",
        0xC000_0409 => "fallo detenido por el propio programa",
        101 => "error interno de Hyper30X",
        1 => "error al arrancar (mira la consola)",
        _ => "error desconocido",
    }
}

/// Whether the code is the GPU giving up: worth the safe profile.
pub fn is_gpu(code: u32) -> bool {
    matches!(code, 0x887A_0005 | 0x887A_0006 | 0x887A_0007 | 0x887A_0020)
}

/// The last entry of a `crashes.log` (entries are separated by blank lines),
/// at most `max` characters of it; none when it says it was written before
/// `since` (seconds since 1970: the game that ended had not started yet).
pub fn last_entry(log: &Path, max: usize, since: u64) -> Option<String> {
    let text = std::fs::read_to_string(log).ok()?;
    let entry = text
        .replace("\r\n", "\n")
        .split("\n\n")
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .last()?
        .to_owned();
    // "unix time 1795830813, process 37652": when it was written.
    let written = entry
        .strip_prefix("unix time ")
        .and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|digits| digits.parse::<u64>().ok());
    if written.is_some_and(|at| at < since) {
        return None;
    }
    Some(if entry.chars().count() > max {
        let cut: String = entry.chars().take(max).collect();
        format!("{cut}…")
    } else {
        entry
    })
}

/// The report the clipboard gets.
pub fn report(code: u32, context: &[(&str, String)], last: Option<&str>) -> String {
    let mut text = format!(
        "Hyper30X {}: el juego terminó con el código {code:#010X} ({})\n",
        env!("CARGO_PKG_VERSION"),
        meaning(code)
    );
    for (name, value) in context {
        text.push_str(&format!("{name}: {value}\n"));
    }
    if let Some(last) = last {
        text.push_str("\ncrashes.log (última entrada):\n");
        text.push_str(last);
        text.push('\n');
    }
    text
}

/// Puts `text` on the clipboard.
#[cfg(windows)]
pub fn copy_to_clipboard(text: &str) -> bool {
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows_sys::Win32::System::Memory::{
        GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock,
    };
    const CF_UNICODETEXT: u32 = 13;
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // SAFETY: the clipboard is opened and closed here; the memory handed to
    // it is a movable global block of the text's size, which it then owns.
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }
        EmptyClipboard();
        let memory = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
        let to = if memory.is_null() {
            std::ptr::null_mut()
        } else {
            GlobalLock(memory) as *mut u16
        };
        let done = !to.is_null() && {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), to, wide.len());
            GlobalUnlock(memory);
            !SetClipboardData(CF_UNICODETEXT, memory).is_null()
        };
        CloseClipboard();
        done
    }
}

#[cfg(not(windows))]
pub fn copy_to_clipboard(_: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_codes_have_names() {
        assert_eq!(
            meaning(0x887A_0005),
            "la GPU se cayó (dispositivo eliminado)"
        );
        assert!(is_gpu(0x887A_0005) && is_gpu(0x887A_0007) && !is_gpu(0xC000_0005));
        assert_eq!(meaning(0x1234_5678), "error desconocido");
    }

    #[test]
    fn the_last_entry_is_taken_and_cut() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("crashes.log");
        std::fs::write(&log, "unix time 1\nfirst\n\nunix time 2\nsecond one\n\n").unwrap();
        assert_eq!(
            last_entry(&log, 100, 0).as_deref(),
            Some("unix time 2\nsecond one")
        );
        assert_eq!(last_entry(&log, 6, 0).as_deref(), Some("unix t…"));
        assert_eq!(last_entry(&dir.path().join("none.log"), 100, 0), None);
    }

    #[test]
    fn an_entry_from_before_the_game_started_is_left_out() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("crashes.log");
        std::fs::write(
            &log,
            "unix time 100, process 1\nold\n\nunix time 200, process 2\nnew\n",
        )
        .unwrap();
        assert_eq!(
            last_entry(&log, 100, 150).as_deref(),
            Some("unix time 200, process 2\nnew")
        );
        // Days old, of another game: not this one's.
        assert_eq!(last_entry(&log, 100, 250), None);
        // An entry that does not say when: kept.
        std::fs::write(&log, "something else\n").unwrap();
        assert_eq!(
            last_entry(&log, 100, 250).as_deref(),
            Some("something else")
        );
    }

    #[test]
    fn the_report_names_the_code_and_the_context() {
        let text = report(0x887A_0005, &[("GPU", "RX".into())], Some("entry"));
        assert!(text.contains("0x887A0005"), "{text}");
        assert!(text.contains("GPU: RX") && text.contains("entry"), "{text}");
    }
}
