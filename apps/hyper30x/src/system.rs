//! What the launcher checks of the PC before a run: the memory (the title
//! takes 30 to 46 GB of private memory), the free space on the system drive
//! (the GPU driver keeps its shader cache there), and whether the title was
//! prepared (`prepare`) by this build.

use std::path::{Path, PathBuf};

/// Physical memory in bytes.
#[cfg(windows)]
pub fn memory() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: room for the status, its length set.
    (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some(status.ullTotalPhys)
}

#[cfg(not(windows))]
pub fn memory() -> Option<u64> {
    None
}

/// Free bytes on the drive that holds `path`.
#[cfg(windows)]
pub fn free_space(path: &Path) -> Option<u64> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain([0])
        .collect();
    let mut free = 0u64;
    // SAFETY: a NUL-terminated path and room for the count.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    (ok != 0).then_some(free)
}

#[cfg(not(windows))]
pub fn free_space(_: &Path) -> Option<u64> {
    None
}

/// The system drive's root (`C:\`).
pub fn system_drive() -> PathBuf {
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_owned());
    PathBuf::from(format!("{drive}\\"))
}

/// Gigabytes, one decimal.
pub fn gb(bytes: u64) -> f64 {
    (bytes as f64 / (1u64 << 30) as f64 * 10.0).round() / 10.0
}

/// The file `prepare` leaves in the cache when it is done.
pub fn prepared_marker(cache_dir: &Path) -> PathBuf {
    cache_dir.join("hyper30x-preparado.txt")
}

/// What identifies this build for the marker: its version and executable.
pub fn build_id() -> String {
    let exe = std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::metadata(p).ok())
        .map_or(0, |m| m.len());
    format!("{} {exe}", env!("CARGO_PKG_VERSION"))
}

/// Whether this build prepared the title (the marker names it).
pub fn prepared(cache_dir: &Path) -> bool {
    std::fs::read_to_string(prepared_marker(cache_dir))
        .is_ok_and(|text| text.lines().next() == Some(build_id().as_str()))
}

/// Leaves the marker: this build prepared the title.
pub fn mark_prepared(cache_dir: &Path) -> std::io::Result<()> {
    std::fs::write(prepared_marker(cache_dir), format!("{}\n", build_id()))
}

/// The file a running `prepare` names its process in, in the cache.
pub fn preparing_marker(cache_dir: &Path) -> PathBuf {
    cache_dir.join("hyper30x-preparando.txt")
}

/// Held while `prepare` runs: its process named in the cache, so that a
/// launcher, also one opened later (Big Picture prepares without a console,
/// and a closed launcher leaves it running), waits for it before the game
/// starts on the same cache. Let go, the file goes.
pub struct Preparing(PathBuf);

impl Preparing {
    pub fn start(cache_dir: &Path) -> Option<Self> {
        std::fs::create_dir_all(cache_dir).ok()?;
        let path = preparing_marker(cache_dir);
        std::fs::write(&path, format!("{}\n", std::process::id())).ok()?;
        Some(Preparing(path))
    }
}

impl Drop for Preparing {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The process of a `prepare` running now, other than this one: the marker
/// names a Hyper30X process still running (a marker left by one that was
/// stopped names none).
pub fn preparing_elsewhere(cache_dir: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(preparing_marker(cache_dir)).ok()?;
    let pid: u32 = text.trim().parse().ok()?;
    (pid != std::process::id() && is_hyper30x(pid)).then_some(pid)
}

/// Whether process `pid` runs, and runs `Hyper30X.exe`.
#[cfg(windows)]
fn is_hyper30x(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    // SAFETY: plain queries of a process handle we open and close here.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return false;
        }
        let mut code = 0u32;
        let alive = GetExitCodeProcess(process, &mut code) != 0 && code == STILL_ACTIVE as u32;
        let mut name = [0u16; 1024];
        let mut len = name.len() as u32;
        let named =
            QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, name.as_mut_ptr(), &mut len)
                != 0;
        CloseHandle(process);
        alive
            && named
            && String::from_utf16_lossy(&name[..len as usize])
                .to_lowercase()
                .ends_with("hyper30x.exe")
    }
}

#[cfg(not(windows))]
fn is_hyper30x(_pid: u32) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marker_names_this_build() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!prepared(dir.path()));
        mark_prepared(dir.path()).unwrap();
        assert!(prepared(dir.path()));
        std::fs::write(prepared_marker(dir.path()), "0.0.0 1\n").unwrap();
        assert!(!prepared(dir.path()), "another build's marker");
    }

    #[test]
    fn a_running_preparation_names_itself_and_goes() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(preparing_elsewhere(dir.path()), None);
        {
            let _running = Preparing::start(dir.path()).unwrap();
            assert!(preparing_marker(dir.path()).is_file());
            // This process itself does not count as another preparation.
            assert_eq!(preparing_elsewhere(dir.path()), None);
        }
        assert!(!preparing_marker(dir.path()).exists());
        // A marker that names no running Hyper30X counts for nothing.
        std::fs::write(preparing_marker(dir.path()), "4294967294\n").unwrap();
        assert_eq!(preparing_elsewhere(dir.path()), None);
        std::fs::write(preparing_marker(dir.path()), "no\n").unwrap();
        assert_eq!(preparing_elsewhere(dir.path()), None);
    }

    #[test]
    fn the_machine_answers() {
        if cfg!(windows) {
            assert!(memory().is_some_and(|m| m > 1 << 30));
            assert!(free_space(&system_drive()).is_some());
        }
        assert_eq!(gb(3 << 29), 1.5);
    }
}
