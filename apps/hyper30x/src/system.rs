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
    fn the_machine_answers() {
        if cfg!(windows) {
            assert!(memory().is_some_and(|m| m > 1 << 30));
            assert!(free_space(&system_drive()).is_some());
        }
        assert_eq!(gb(3 << 29), 1.5);
    }
}
