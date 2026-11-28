//! The programs the launcher closes when a game starts
//! (`[lanzador].cerrar_al_jugar`, which the setup fills): game launchers and
//! Wallpaper Engine (its wallpapers stopped, and played again when the game
//! ends). Only these known programs, never another, and never ended by
//! force: each is asked to close as with its X, or with its own command for
//! it (`steam -shutdown`); one that does not close is left running. None is
//! uninstalled.
//!
//! They are found by their windows (a launcher in the tray still has hidden
//! ones), not by listing every process.

use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How a program is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Its own command to quit, given to its exe.
    Argument(&'static str),
    /// Its windows asked to close, as with their X.
    Close,
    /// Wallpaper Engine: `-control stop`, then `-control play` after.
    Wallpaper,
}

/// A program the setup offers to close.
#[derive(Debug, PartialEq, Eq)]
pub struct Known {
    /// Its exe.
    pub exe: &'static str,
    pub name: &'static str,
    pub how: How,
}

const fn known(exe: &'static str, name: &'static str, how: How) -> Known {
    Known { exe, name, how }
}

/// Game launchers (a game in Hyper30X never needs one) and the animated
/// wallpaper.
pub const KNOWN: &[Known] = &[
    known("steam.exe", "Steam", How::Argument("-shutdown")),
    known("EpicGamesLauncher.exe", "Epic Games Launcher", How::Close),
    known("EADesktop.exe", "EA app", How::Close),
    known("Battle.net.exe", "Battle.net", How::Close),
    known("upc.exe", "Ubisoft Connect", How::Close),
    known("GalaxyClient.exe", "GOG Galaxy", How::Close),
    known("CurseForge.exe", "CurseForge", How::Close),
    known("wallpaper64.exe", "Wallpaper Engine", How::Wallpaper),
    known("wallpaper32.exe", "Wallpaper Engine", How::Wallpaper),
];

/// The known program of exe `name` (any case).
pub fn find(name: &str) -> Option<&'static Known> {
    KNOWN.iter().find(|k| k.exe.eq_ignore_ascii_case(name))
}

/// A known program running now.
#[derive(Debug)]
pub struct Running {
    pub known: &'static Known,
    /// Its exe, where Windows says it is.
    pub path: PathBuf,
    pub pids: Vec<u32>,
    /// Bytes of memory its processes with windows have to themselves.
    pub memory: u64,
}

/// The known programs running now, the heaviest first.
pub fn running() -> Vec<Running> {
    let mut found: Vec<Running> = Vec::new();
    for pid in os::window_processes() {
        let Some(path) = os::image(pid) else { continue };
        let Some(known) = path.file_name().and_then(|n| find(&n.to_string_lossy())) else {
            continue;
        };
        let memory = os::private_memory(pid).unwrap_or(0);
        match found.iter_mut().find(|r| std::ptr::eq(r.known, known)) {
            Some(r) => {
                r.pids.push(pid);
                r.memory += memory;
            }
            None => found.push(Running {
                known,
                path,
                pids: vec![pid],
                memory,
            }),
        }
    }
    found.sort_by_key(|r| std::cmp::Reverse(r.memory));
    found
}

/// What closing did.
#[derive(Debug, Default)]
pub struct Closed {
    /// The names of those closed (or stopped).
    pub closed: Vec<&'static str>,
    /// Those still running.
    pub left: Vec<&'static str>,
    /// The Wallpaper Engine exes whose wallpapers were stopped, to play them
    /// again (`resume`).
    pub stopped: Vec<PathBuf>,
}

/// How long a program has to close.
const GRACE: Duration = Duration::from_secs(8);

/// Closes those of `names` (exe names, of known programs only) running now.
pub fn close(names: &[String]) -> Closed {
    let chosen: Vec<&'static Known> = names.iter().filter_map(|n| find(n)).collect();
    let mut done = Closed::default();
    let mut waiting: Vec<(&'static Known, Vec<u32>)> = Vec::new();
    for program in running() {
        if !chosen.iter().any(|k| std::ptr::eq(*k, program.known)) {
            continue;
        }
        match program.known.how {
            How::Wallpaper => {
                if quiet(&program.path, &["-control", "stop"]) {
                    done.stopped.push(program.path.clone());
                    done.closed.push(program.known.name);
                } else {
                    done.left.push(program.known.name);
                }
            }
            How::Argument(argument) => {
                if !quiet(&program.path, &[argument]) {
                    os::close_windows(&program.pids);
                }
                waiting.push((program.known, program.pids));
            }
            How::Close => {
                os::close_windows(&program.pids);
                waiting.push((program.known, program.pids));
            }
        }
    }
    let start = Instant::now();
    while !waiting.is_empty() {
        waiting.retain(|(known, pids)| {
            let alive = pids.iter().any(|&pid| os::alive(pid));
            if !alive {
                done.closed.push(known.name);
            }
            alive
        });
        if waiting.is_empty() || start.elapsed() >= GRACE {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    done.left
        .extend(waiting.iter().map(|(known, _)| known.name));
    done.closed.dedup();
    done
}

/// Plays again the wallpapers `close` stopped.
pub fn resume(stopped: &[PathBuf]) {
    for exe in stopped {
        quiet(exe, &["-control", "play"]);
    }
}

/// Runs `exe` with `args` without a window: whether it started.
fn quiet(exe: &std::path::Path, args: &[&str]) -> bool {
    let mut command = std::process::Command::new(exe);
    command.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // `CREATE_NO_WINDOW`.
        command.creation_flags(0x0800_0000);
    }
    command.spawn().is_ok()
}

#[cfg(windows)]
mod os {
    use std::path::PathBuf;

    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, STILL_ACTIVE};
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        PROCESS_VM_READ, QueryFullProcessImageNameW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE,
    };

    /// The windows at the top: each one's process.
    fn windows() -> Vec<(HWND, u32)> {
        unsafe extern "system" fn each(window: HWND, found: LPARAM) -> i32 {
            // SAFETY: `found` is the list `windows` passes, alive through
            // the enumeration.
            let found = unsafe { &mut *(found as *mut Vec<(HWND, u32)>) };
            let mut pid = 0u32;
            // SAFETY: a window the enumeration gave and room for its process.
            unsafe { GetWindowThreadProcessId(window, &mut pid) };
            found.push((window, pid));
            1
        }
        let mut found: Vec<(HWND, u32)> = Vec::new();
        // SAFETY: the callback writes to `found` only while this call runs.
        unsafe { EnumWindows(Some(each), &mut found as *mut Vec<(HWND, u32)> as LPARAM) };
        found
    }

    /// The processes with a window at the top, each once.
    pub fn window_processes() -> Vec<u32> {
        let mut pids: Vec<u32> = windows().into_iter().map(|(_, pid)| pid).collect();
        pids.sort_unstable();
        pids.dedup();
        pids
    }

    /// The bytes of memory process `pid` has to itself.
    pub fn private_memory(pid: u32) -> Option<u64> {
        // SAFETY: a process handle opened and closed here, the counters sized.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid);
            if process.is_null() {
                return None;
            }
            let mut counters = PROCESS_MEMORY_COUNTERS_EX {
                cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
                ..Default::default()
            };
            let ok = GetProcessMemoryInfo(
                process,
                (&raw mut counters).cast::<PROCESS_MEMORY_COUNTERS>(),
                counters.cb,
            ) != 0;
            CloseHandle(process);
            ok.then_some(counters.PrivateUsage as u64)
        }
    }

    /// Process `pid`'s exe.
    pub fn image(pid: u32) -> Option<PathBuf> {
        // SAFETY: a process handle opened and closed here, the name sized.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return None;
            }
            let mut name = [0u16; 1024];
            let mut len = name.len() as u32;
            let ok = QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                name.as_mut_ptr(),
                &mut len,
            ) != 0;
            CloseHandle(process);
            ok.then(|| PathBuf::from(String::from_utf16_lossy(&name[..len as usize])))
        }
    }

    /// Whether process `pid` still runs.
    pub fn alive(pid: u32) -> bool {
        // SAFETY: a process handle opened and closed here.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return false;
            }
            let mut code = 0u32;
            let alive = GetExitCodeProcess(process, &mut code) != 0 && code == STILL_ACTIVE as u32;
            CloseHandle(process);
            alive
        }
    }

    /// Asks every top-level window of these processes to close, as with
    /// its X.
    pub fn close_windows(pids: &[u32]) {
        for (window, pid) in windows() {
            if pids.contains(&pid) {
                // SAFETY: posting to a window; no reply is waited for.
                unsafe { PostMessageW(window, WM_CLOSE, 0, 0) };
            }
        }
    }
}

#[cfg(not(windows))]
mod os {
    use std::path::PathBuf;

    pub fn window_processes() -> Vec<u32> {
        Vec::new()
    }

    pub fn private_memory(_: u32) -> Option<u64> {
        None
    }

    pub fn image(_: u32) -> Option<PathBuf> {
        None
    }

    pub fn alive(_: u32) -> bool {
        false
    }

    pub fn close_windows(_: &[u32]) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_programs_are_found() {
        assert_eq!(find("STEAM.EXE").map(|k| k.name), Some("Steam"));
        assert_eq!(find("wallpaper64.exe").map(|k| k.how), Some(How::Wallpaper));
        for never in ["explorer.exe", "Hyper30X.exe", "RadeonSoftware.exe", ""] {
            assert!(find(never).is_none(), "{never}");
        }
        // Each exe once.
        for (i, a) in KNOWN.iter().enumerate() {
            assert!(
                KNOWN[i + 1..]
                    .iter()
                    .all(|b| !a.exe.eq_ignore_ascii_case(b.exe)),
                "{}",
                a.exe
            );
        }
    }

    #[test]
    fn closing_what_does_not_run_closes_nothing() {
        let done = close(&["no-such-program.exe".to_owned()]);
        assert!(done.closed.is_empty() && done.left.is_empty() && done.stopped.is_empty());
        assert!(running().iter().all(|r| !r.pids.is_empty()));
    }
}
