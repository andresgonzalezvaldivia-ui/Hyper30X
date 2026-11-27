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
}

/// Puts the display settings in the environment where the user has not
/// set them: `HYPER30X_OUTPUT` (left out for the console's own 3840x2160)
/// and `HYPER30X_FULLSCREEN`.
///
/// # Safety
///
/// Changes the process environment: call it while no other thread runs.
pub unsafe fn apply(config: &hyper30x_core::Config) -> Chosen {
    let set = |name: &str| std::env::var_os(name).is_some();
    let output = match std::env::var("HYPER30X_OUTPUT") {
        Ok(spec) => parse_output(&spec),
        Err(_) => output_for(config.resolution.as_deref(), screen()),
    };
    if !set("HYPER30X_OUTPUT")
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
    Chosen { output, fullscreen }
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
