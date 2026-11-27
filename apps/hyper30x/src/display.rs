//! The title's picture: over the whole screen or in a window
//! (`[pantalla] completa`, `HYPER30X_FULLSCREEN`, `lifecycle` in the HLE
//! crate), and its output size (`[pantalla] resolucion`, `HYPER30X_OUTPUT`).
//! `auto` takes the largest of the title's sizes that fits the screen, but
//! never less than 1920x1080, the smallest output the base was played at
//! (1280x720 and 1664x936 are there to pick, untested): a smaller screen is
//! no longer drawn at 3840x2160 and shrunk (the title renders at two thirds
//! of its output: 4 times fewer pixels).

use hyper30x_loader::resolution::{MODES, parse_output};

/// The title's own output size on a Series X: no switch needed for it.
const CONSOLE: (u32, u32) = (3840, 2160);

/// The smallest output `auto` takes.
pub const TESTED: (u32, u32) = (1920, 1080);

/// The largest output the title starts with in the Series S profile (the
/// real console's output for it). Above it, its render targets do not fit
/// the Series S memory and it ends within seconds of starting: a write to
/// address 0, or its own assert after an allocation was refused
/// (`E_INVALIDARG`), 2560x1440 and 3840x2160 alike.
pub const SERIES_S_MOST: (u32, u32) = (1920, 1080);

/// `output` for the console asked for: in the Series S profile a size above
/// [`SERIES_S_MOST`] is held to it. Also whether it was.
pub fn for_console(output: Option<(u32, u32)>, series_s: bool) -> (Option<(u32, u32)>, bool) {
    let area = |(w, h): (u32, u32)| u64::from(w) * u64::from(h);
    match output {
        Some(size) if series_s && area(size) > area(SERIES_S_MOST) => (Some(SERIES_S_MOST), true),
        other => (other, false),
    }
}

/// Whether `args` (the command line after the program) ask for the Series S
/// profile (`--console series-s`).
pub fn asks_series_s(args: &[std::ffi::OsString]) -> bool {
    args.windows(2)
        .any(|w| w[0].as_os_str() == "--console" && w[1].as_os_str() == "series-s")
        || args.iter().any(|a| a.as_os_str() == "--console=series-s")
}

/// The output size `setting` asks for on `screen`: `auto` (or nothing) the
/// largest title size that fits it and is at least [`TESTED`]; `None` for
/// an unknown setting or an unknown screen.
pub fn output_for(setting: Option<&str>, screen: Option<(u32, u32)>) -> Option<(u32, u32)> {
    match setting.map(str::trim) {
        None | Some("") | Some("auto") => {
            let (w, h) = screen?;
            MODES
                .iter()
                .filter(|&&(mw, mh)| mw <= w && mh <= h && mw * mh >= TESTED.0 * TESTED.1)
                .max_by_key(|&&(mw, mh)| mw * mh)
                .copied()
                .or(Some(TESTED))
        }
        Some(spec) => parse_output(spec),
    }
}

/// The primary screen's size in pixels (the process must be DPI aware for
/// real pixels: [`dpi_aware`]).
#[cfg(windows)]
pub fn screen() -> Option<(u32, u32)> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    // SAFETY: plain queries.
    let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    (w > 0 && h > 0).then_some((w as u32, h as u32))
}

#[cfg(not(windows))]
pub fn screen() -> Option<(u32, u32)> {
    None
}

/// Real pixels for this process's windows and screen sizes (a scaled
/// desktop no longer stretches the title's window).
#[cfg(windows)]
pub fn dpi_aware() {
    use windows_sys::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
    };
    // SAFETY: a plain call, before any window of ours exists.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

#[cfg(not(windows))]
pub fn dpi_aware() {}

/// What [`apply`] chose.
#[derive(Debug, PartialEq, Eq)]
pub struct Chosen {
    pub output: Option<(u32, u32)>,
    pub fullscreen: bool,
    /// The size asked for was above what the Series S profile starts with.
    pub capped: bool,
}

/// Puts the display settings in the environment where the user has not
/// set them: `HYPER30X_OUTPUT` (left out for the console's own 3840x2160)
/// and `HYPER30X_FULLSCREEN`. For the Series S profile (`series_s`) a size
/// above [`SERIES_S_MOST`] is held to it, a size the user set too: the
/// title would not start.
///
/// # Safety
///
/// Changes the process environment: call it while no other thread runs.
pub unsafe fn apply(config: &hyper30x_core::Config, series_s: bool) -> Chosen {
    let set = |name: &str| std::env::var_os(name).is_some();
    let asked = match std::env::var("HYPER30X_OUTPUT") {
        Ok(spec) => parse_output(&spec),
        Err(_) => output_for(config.resolution.as_deref(), screen()),
    };
    let (output, capped) = for_console(asked, series_s);
    if (!set("HYPER30X_OUTPUT") || capped)
        && let Some((w, h)) = output.filter(|&o| o != CONSOLE)
    {
        // SAFETY: the caller guarantees no other thread runs.
        unsafe { std::env::set_var("HYPER30X_OUTPUT", format!("{w}x{h}")) };
    }
    let fullscreen = match std::env::var("HYPER30X_FULLSCREEN") {
        Ok(v) => v.trim() != "0",
        Err(_) => config.fullscreen.unwrap_or(true),
    };
    if !set("HYPER30X_FULLSCREEN") {
        // SAFETY: as above.
        unsafe { std::env::set_var("HYPER30X_FULLSCREEN", if fullscreen { "1" } else { "0" }) };
    }
    Chosen {
        output,
        fullscreen,
        capped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_takes_the_largest_size_that_fits() {
        assert_eq!(output_for(None, Some((1280, 720))), Some((1920, 1080)));
        assert_eq!(
            output_for(Some("auto"), Some((1280, 960))),
            Some((1920, 1080))
        );
        assert_eq!(
            output_for(Some("auto"), Some((1920, 1200))),
            Some((1920, 1080))
        );
        assert_eq!(
            output_for(Some("auto"), Some((2560, 1440))),
            Some((2560, 1440))
        );
        assert_eq!(
            output_for(Some("auto"), Some((7680, 4320))),
            Some((3840, 2160))
        );
        assert_eq!(
            output_for(Some("auto"), Some((800, 600))),
            Some((1920, 1080))
        );
        assert_eq!(output_for(Some("auto"), None), None);
    }

    #[test]
    fn series_s_starts_with_1080p_at_most() {
        let s = |size| for_console(Some(size), true);
        assert_eq!(s((3840, 2160)), (Some((1920, 1080)), true));
        assert_eq!(s((2560, 1440)), (Some((1920, 1080)), true));
        assert_eq!(s((1920, 1080)), (Some((1920, 1080)), false));
        assert_eq!(s((1280, 720)), (Some((1280, 720)), false));
        assert_eq!(
            for_console(Some((3840, 2160)), false),
            (Some((3840, 2160)), false)
        );
        assert_eq!(for_console(None, true), (None, false));
    }

    #[test]
    fn the_series_s_profile_is_asked_on_the_command_line() {
        let args = |list: &[&str]| {
            list.iter()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>()
        };
        assert!(asks_series_s(&args(&[
            "run",
            "x.exe",
            "--execute",
            "--console",
            "series-s"
        ])));
        assert!(asks_series_s(&args(&[
            "run",
            "x.exe",
            "--console=series-s"
        ])));
        assert!(!asks_series_s(&args(&[
            "run",
            "x.exe",
            "--console",
            "series-x"
        ])));
        assert!(!asks_series_s(&args(&["run", "x.exe"])));
    }

    #[test]
    fn a_named_size_must_be_the_titles() {
        assert_eq!(
            output_for(Some("1920x1080"), Some((1280, 720))),
            Some((1920, 1080))
        );
        assert_eq!(
            output_for(Some("1280x720"), Some((3840, 2160))),
            Some((1280, 720))
        );
        assert_eq!(output_for(Some("1000x1000"), Some((1280, 720))), None);
    }
}
