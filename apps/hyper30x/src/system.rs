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

/// The kind of memory fitted, as SMBIOS names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryKind {
    Ddr4,
    Ddr5,
    Other,
}

/// The memory's speed as the firmware set it, in MT/s (the slowest of the
/// modules fitted), and its kind: SMBIOS memory devices (type 17).
#[cfg(windows)]
pub fn memory_speed() -> Option<(u32, MemoryKind)> {
    use windows_sys::Win32::System::SystemInformation::{GetSystemFirmwareTable, RSMB};
    // SAFETY: a size query, then the call into a buffer of that size.
    let size = unsafe { GetSystemFirmwareTable(RSMB, 0, std::ptr::null_mut(), 0) };
    if size == 0 {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];
    // SAFETY: as above.
    let got = unsafe { GetSystemFirmwareTable(RSMB, 0, buffer.as_mut_ptr(), size) };
    if got == 0 || got > size {
        return None;
    }
    // The raw data: four bytes of versions, the table's length, the table.
    smbios_memory_speed(buffer.get(8..got as usize)?)
}

#[cfg(not(windows))]
pub fn memory_speed() -> Option<(u32, MemoryKind)> {
    None
}

/// [`memory_speed`] from an SMBIOS table: of its memory devices with a
/// module fitted, the lowest configured speed (the rated one where the
/// firmware gives none) and the kind of the first.
pub fn smbios_memory_speed(table: &[u8]) -> Option<(u32, MemoryKind)> {
    let word = |s: &[u8], at: usize| {
        s.get(at..at + 2)
            .map(|b| u32::from(u16::from_le_bytes([b[0], b[1]])))
    };
    let mut at = 0;
    let mut found: Option<(u32, MemoryKind)> = None;
    while at + 4 <= table.len() {
        let kind = table[at];
        let len = usize::from(table[at + 1]);
        if len < 4 || at + len > table.len() {
            break;
        }
        let formatted = &table[at..at + len];
        if kind == 17 && len >= 0x17 {
            let fitted = word(formatted, 0x0C).is_some_and(|size| size != 0 && size != 0xFFFF);
            let rated = word(formatted, 0x15).unwrap_or(0);
            let configured = word(formatted, 0x20).filter(|&c| c != 0 && c != 0xFFFF);
            let speed = configured.unwrap_or(rated);
            let memory = match formatted.get(0x12) {
                Some(0x1A) => MemoryKind::Ddr4,
                Some(0x22) => MemoryKind::Ddr5,
                _ => MemoryKind::Other,
            };
            if fitted && speed > 0 {
                found = Some(match found {
                    Some((lowest, first)) => (lowest.min(speed), first),
                    None => (speed, memory),
                });
            }
        }
        if kind == 127 {
            break;
        }
        // The strings after the formatted part end with two zero bytes.
        let mut end = at + len;
        while end + 1 < table.len() && !(table[end] == 0 && table[end + 1] == 0) {
            end += 1;
        }
        at = end + 2;
    }
    found
}

/// Whether memory of `kind` at `speed` MT/s runs at its kind's base speed,
/// what it does with its fast profile (DOCP, XMP, EXPO) off in the BIOS:
/// DDR4 at 2400 or less, DDR5 at 4800 or less.
pub fn memory_at_base_speed(speed: u32, kind: MemoryKind) -> bool {
    match kind {
        MemoryKind::Ddr4 => speed <= 2400,
        MemoryKind::Ddr5 => speed <= 4800,
        MemoryKind::Other => false,
    }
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

    /// A type 17 record (memory device) of SMBIOS 3: size, kind, rated and
    /// configured speeds, then its strings' end.
    fn device(size: u16, kind: u8, rated: u16, configured: u16) -> Vec<u8> {
        let mut record = vec![0u8; 0x28];
        record[0] = 17;
        record[1] = 0x28;
        record[0x0C..0x0E].copy_from_slice(&size.to_le_bytes());
        record[0x12] = kind;
        record[0x15..0x17].copy_from_slice(&rated.to_le_bytes());
        record[0x20..0x22].copy_from_slice(&configured.to_le_bytes());
        record.extend_from_slice(b"F4-4000C18-16GTZN\0\0");
        record
    }

    #[test]
    fn the_memory_speed_is_read_from_the_firmware_tables() {
        // Two DDR4 modules at 2133 and two empty slots, then the end record.
        let mut table = Vec::new();
        for (size, configured) in [(16384, 2133), (0, 0), (16384, 2133), (0, 0)] {
            table.extend(device(size, 0x1A, 2133, configured));
        }
        table.extend_from_slice(&[127, 4, 0, 0, 0, 0]);
        assert_eq!(smbios_memory_speed(&table), Some((2133, MemoryKind::Ddr4)));
        assert!(memory_at_base_speed(2133, MemoryKind::Ddr4));
        // With DOCP on: 3600.
        let fast: Vec<u8> = device(16384, 0x1A, 2133, 3600)
            .into_iter()
            .chain([127, 4, 0, 0, 0, 0])
            .collect();
        assert_eq!(smbios_memory_speed(&fast), Some((3600, MemoryKind::Ddr4)));
        assert!(!memory_at_base_speed(3600, MemoryKind::Ddr4));
        // DDR5 at its base, and EXPO on.
        assert!(memory_at_base_speed(4800, MemoryKind::Ddr5));
        assert!(!memory_at_base_speed(6000, MemoryKind::Ddr5));
        // Nothing fitted, or a table cut short: nothing known.
        assert_eq!(smbios_memory_speed(&device(0, 0x1A, 2133, 0)), None);
        assert_eq!(smbios_memory_speed(&[17, 0x28, 0]), None);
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
