//! The PC's own settings the setup looks at and, with the user's leave,
//! changes:
//!
//! - The paging files Windows starts with: `PagingFiles` in the registry,
//!   `?:\pagefile.sys` while Windows manages them (one on the system drive,
//!   or on another when that one is full), else one `<path> <initial MB>
//!   <maximum MB>` per drive (`0 0`: a size Windows picks). Memory the title
//!   commits (25 GB and more) counts against RAM and paging files together;
//!   a managed file grows only once it is nearly full, and an allocation
//!   made meanwhile fails.
//! - Whether the firmware is UEFI, whose own setup (the BIOS) a restart can
//!   go straight into (`shutdown /r /fw`), and the restart itself.
//! - The processor, for the memory advice (`Cpu`).
//!
//! `HYPER30X_SETUP_PRUEBA=1` (for trying the setup): the paging files are
//! read from and written to a key of the user's own
//! (`HKCU\Software\Hyper30X\Prueba`), and no restart is made.

use std::path::PathBuf;

/// Where Windows keeps the paging files.
const MEMORY_MANAGEMENT: &str =
    r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";
/// Where the trial keeps them.
const TRIAL_KEY: &str = r"Software\Hyper30X\Prueba";
/// What `PagingFiles` holds while Windows manages them.
pub const AUTOMATIC: &str = r"?:\pagefile.sys";

/// Whether the setup only tries (`HYPER30X_SETUP_PRUEBA=1`).
pub fn trial() -> bool {
    std::env::var_os("HYPER30X_SETUP_PRUEBA").is_some_and(|v| v == "1")
}

/// Whether Windows manages the paging files.
pub fn automatic(entries: &[String]) -> bool {
    matches!(entries, [one] if one.trim().eq_ignore_ascii_case(AUTOMATIC))
}

/// A paging file on `drive`, from `initial` to `maximum` MB.
pub fn entry(drive: char, initial: u32, maximum: u32) -> String {
    format!(
        "{}:\\pagefile.sys {initial} {maximum}",
        drive.to_ascii_uppercase()
    )
}

/// Whether `text` is one entry of `PagingFiles` as Windows writes them:
/// `?:\pagefile.sys`, or a drive's `pagefile.sys` with no size, `0 0`, or
/// an initial and a maximum size in MB, the maximum not under the initial.
pub fn valid_entry(text: &str) -> bool {
    let mut words = text.split(' ');
    let Some(path) = words.next() else {
        return false;
    };
    let sizes: Vec<&str> = words.collect();
    let file = path.len() == 15
        && path.is_char_boundary(1)
        && path[1..].eq_ignore_ascii_case(r":\pagefile.sys")
        && path.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
    if path.eq_ignore_ascii_case(AUTOMATIC) {
        return sizes.is_empty();
    }
    match sizes[..] {
        [] => file,
        [initial, maximum] => match (initial.parse::<u32>(), maximum.parse::<u32>()) {
            (Ok(initial), Ok(maximum)) => file && maximum >= initial,
            _ => false,
        },
        _ => false,
    }
}

/// The paging file the setup proposes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PagePlan {
    pub drive: char,
    /// MB.
    pub initial: u32,
    pub maximum: u32,
}

impl PagePlan {
    pub fn entry(&self) -> String {
        entry(self.drive, self.initial, self.maximum)
    }
}

/// The paging file for a PC with `memory` bytes of RAM and these fixed
/// drives (letter, free bytes): one file on the drive with the most room,
/// half again the RAM from the start (what the title commits beyond the RAM
/// is there without waiting for it to grow) and able to grow to twice the
/// RAM, the start at most a quarter of the drive's free space; none when no
/// drive has room for 8 GB that way.
pub fn plan(memory: u64, drives: &[(char, u64)]) -> Option<PagePlan> {
    const MB: u64 = 1 << 20;
    let &(drive, free) = drives.iter().max_by_key(|(_, free)| *free)?;
    // The RAM in whole GB, as sold (Windows keeps a little of it to itself).
    let memory = memory.div_ceil(1 << 30) << 30;
    let initial = (memory / MB * 3 / 2).min(free / MB / 4);
    if initial < 8 * 1024 {
        return None;
    }
    let maximum = (memory / MB * 2).max(initial).min(free / MB / 3);
    Some(PagePlan {
        drive,
        initial: u32::try_from(initial).ok()?,
        maximum: u32::try_from(maximum.max(initial)).ok()?,
    })
}

/// The fixed drives and the bytes free on each.
#[cfg(windows)]
pub fn fixed_drives() -> Vec<(char, u64)> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    /// `DRIVE_FIXED`.
    const FIXED: u32 = 3;
    // SAFETY: a plain query.
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .filter_map(|i| {
            let letter = char::from(b'A' + i);
            let root: Vec<u16> = format!("{letter}:\\").encode_utf16().chain([0]).collect();
            // SAFETY: a NUL-terminated root.
            let kind = unsafe { GetDriveTypeW(root.as_ptr()) };
            if kind != FIXED {
                return None;
            }
            let free = crate::system::free_space(&PathBuf::from(format!("{letter}:\\")))?;
            Some((letter, free))
        })
        .collect()
}

#[cfg(not(windows))]
pub fn fixed_drives() -> Vec<(char, u64)> {
    Vec::new()
}

/// All the memory the PC can commit now, RAM and paging files together.
#[cfg(windows)]
pub fn commit_limit() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: room for the status, its length set.
    (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some(status.ullTotalPageFile)
}

#[cfg(not(windows))]
pub fn commit_limit() -> Option<u64> {
    None
}

/// The bytes the paging files of `entries` hold from the start (their
/// initial sizes), when each is set by size; none while Windows manages them
/// or for a file of a size Windows picks.
pub fn planned_initial(entries: &[String]) -> Option<u64> {
    if entries.is_empty() || automatic(entries) {
        return None;
    }
    let mut total = 0u64;
    for entry in entries {
        let initial: u64 = entry.split(' ').nth(1)?.parse().ok()?;
        if initial == 0 {
            return None;
        }
        total += initial << 20;
    }
    Some(total)
}

/// Whether the paging files Windows will start with (`entries`) hold more
/// than those it has now (`commit`, RAM and paging files together, less
/// `memory`, the RAM) by more than a GB: set by the setup, they count only
/// from the next start of Windows.
pub fn restart_pending(entries: &[String], commit: u64, memory: u64) -> bool {
    planned_initial(entries)
        .is_some_and(|planned| planned > commit.saturating_sub(memory) + (1 << 30))
}

/// The paging files Windows starts with (the trial's, in a trial).
pub fn paging_files() -> Result<Vec<String>, String> {
    #[cfg(windows)]
    {
        registry::read(trial())
    }
    #[cfg(not(windows))]
    {
        Err("solo en Windows".to_owned())
    }
}

/// Sets the paging files Windows starts with (as administrator; the
/// trial's, in a trial): from the next start of Windows on.
pub fn set_paging_files(entries: &[String]) -> Result<(), String> {
    if entries.is_empty() || !entries.iter().all(|e| valid_entry(e)) {
        return Err(format!("archivo de paginación no válido: {entries:?}"));
    }
    #[cfg(windows)]
    {
        registry::write(trial(), entries)
    }
    #[cfg(not(windows))]
    {
        Err("solo en Windows".to_owned())
    }
}

/// Whether the firmware is UEFI, which a restart can open the setup of.
#[cfg(windows)]
pub fn uefi() -> bool {
    use windows_sys::Win32::System::SystemInformation::{FirmwareTypeUefi, GetFirmwareType};
    let mut kind = 0;
    // SAFETY: room for the answer.
    (unsafe { GetFirmwareType(&mut kind) } != 0) && kind == FirmwareTypeUefi
}

#[cfg(not(windows))]
pub fn uefi() -> bool {
    false
}

/// `shutdown.exe`, from the system folder.
fn shutdown_exe() -> PathBuf {
    std::env::var_os("SystemRoot")
        .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
        .join("System32")
        .join("shutdown.exe")
}

/// Runs `shutdown.exe` with `args` (in a trial, does nothing): whether it
/// did what it was asked.
fn shutdown(args: &[&str]) -> Result<(), String> {
    if trial() {
        return Ok(());
    }
    let mut command = std::process::Command::new(shutdown_exe());
    command.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // `CREATE_NO_WINDOW`.
        command.creation_flags(0x0800_0000);
    }
    let status = command
        .status()
        .map_err(|e| format!("no pude ejecutar shutdown: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("shutdown terminó con {status}"))
    }
}

/// Restarts the PC into the firmware's setup in `seconds` (as
/// administrator), Windows telling the user first.
pub fn restart_into_firmware(seconds: u32) -> Result<(), String> {
    let seconds = seconds.to_string();
    shutdown(&[
        "/r",
        "/fw",
        "/t",
        &seconds,
        "/c",
        "Hyper30X Setup: el PC se reinicia en la BIOS. Sigue los pasos que te muestra el setup.",
    ])
}

/// Calls off a restart on its way.
pub fn cancel_restart() -> Result<(), String> {
    shutdown(&["/a"])
}

/// Restarts the PC now.
pub fn restart_now() -> Result<(), String> {
    shutdown(&["/r", "/t", "0"])
}

/// The processor's maker and family (`cpuid`), for the memory advice: an AMD
/// Zen 2 or 3 (families 0x17 and 0x19, the Ryzen 3000 and 5000 on DDR4)
/// links its chiplets at the memory's clock up to 1800 MHz, DDR4-3600.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cpu {
    pub amd: bool,
    pub family: u32,
}

impl Cpu {
    pub fn this() -> Option<Self> {
        #[cfg(target_arch = "x86_64")]
        {
            // Leaves 0 and 1 are on every x86-64 processor.
            let (vendor, signature) = (
                std::arch::x86_64::__cpuid(0),
                std::arch::x86_64::__cpuid(1).eax,
            );
            let name: Vec<u8> = [vendor.ebx, vendor.edx, vendor.ecx]
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .collect();
            let base = (signature >> 8) & 0xF;
            let family = if base == 0xF {
                base + ((signature >> 20) & 0xFF)
            } else {
                base
            };
            Some(Cpu {
                amd: name == b"AuthenticAMD",
                family,
            })
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            None
        }
    }

    /// Whether it links its chiplets at the memory's clock (Zen 2 and 3).
    pub fn links_at_memory_clock(&self) -> bool {
        self.amd && matches!(self.family, 0x17 | 0x19)
    }
}

#[cfg(windows)]
mod registry {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_SET_VALUE, KEY_WOW64_64KEY, REG_MULTI_SZ,
        REG_OPTION_NON_VOLATILE, RRF_RT_REG_MULTI_SZ, RegCloseKey, RegCreateKeyExW, RegGetValueW,
        RegSetValueExW,
    };

    const VALUE: &str = "PagingFiles";

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    fn place(trial: bool) -> (HKEY, &'static str) {
        if trial {
            (HKEY_CURRENT_USER, super::TRIAL_KEY)
        } else {
            (HKEY_LOCAL_MACHINE, super::MEMORY_MANAGEMENT)
        }
    }

    pub fn read(trial: bool) -> Result<Vec<String>, String> {
        let (root, key) = place(trial);
        let (key, value) = (wide(key), wide(VALUE));
        let mut size = 0u32;
        // SAFETY: a size query of a value named by NUL-terminated strings.
        let result = unsafe {
            RegGetValueW(
                root,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_MULTI_SZ,
                null_mut(),
                null_mut(),
                &mut size,
            )
        };
        if result != ERROR_SUCCESS {
            // A trial starts as Windows does: managing them.
            if trial {
                return Ok(vec![super::AUTOMATIC.to_owned()]);
            }
            return Err(format!("no pude leer {VALUE} ({result})"));
        }
        let mut data = vec![0u16; (size as usize).div_ceil(2) + 2];
        let mut size = (data.len() * 2) as u32;
        // SAFETY: as above, into a buffer of `size` bytes.
        let result = unsafe {
            RegGetValueW(
                root,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_MULTI_SZ,
                null_mut(),
                data.as_mut_ptr().cast::<c_void>(),
                &mut size,
            )
        };
        if result != ERROR_SUCCESS {
            return Err(format!("no pude leer {VALUE} ({result})"));
        }
        data.truncate(size as usize / 2);
        Ok(data
            .split(|&c| c == 0)
            .map(String::from_utf16_lossy)
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect())
    }

    pub fn write(trial: bool, entries: &[String]) -> Result<(), String> {
        let (root, key) = place(trial);
        let key = wide(key);
        let mut handle: HKEY = null_mut();
        // SAFETY: a NUL-terminated key name and room for its handle.
        let result = unsafe {
            RegCreateKeyExW(
                root,
                key.as_ptr(),
                0,
                null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE | KEY_WOW64_64KEY,
                null(),
                &mut handle,
                null_mut(),
            )
        };
        if result != ERROR_SUCCESS {
            return Err(if result == 5 {
                "hace falta ser administrador".to_owned()
            } else {
                format!("no pude abrir la clave del registro ({result})")
            });
        }
        // Each string ends with a zero, the list with one more.
        let data: Vec<u16> = entries
            .iter()
            .flat_map(|e| e.encode_utf16().chain([0]))
            .chain([0])
            .collect();
        let value = wide(VALUE);
        // SAFETY: an open key, a NUL-terminated name and the data's bytes.
        let result = unsafe {
            let result = RegSetValueExW(
                handle,
                value.as_ptr(),
                0,
                REG_MULTI_SZ,
                data.as_ptr().cast::<u8>(),
                (data.len() * 2) as u32,
            );
            RegCloseKey(handle);
            result
        };
        if result == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!("no pude escribir {VALUE} ({result})"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1 << 30;

    #[test]
    fn the_paging_file_goes_where_there_is_room() {
        // 32 GB of RAM, the system drive full, 204 GB free on D:.
        let plan = plan(32 * GB, &[('C', GB * 3 / 2), ('D', 204 * GB)]).unwrap();
        assert_eq!(
            plan,
            PagePlan {
                drive: 'D',
                initial: 48 * 1024,
                maximum: 64 * 1024
            }
        );
        assert_eq!(plan.entry(), r"D:\pagefile.sys 49152 65536");
        // What Windows says a PC with 32 GB has: the same.
        assert_eq!(super::plan(32_675 << 20, &[('D', 204 * GB)]), Some(plan));
        // Little room: a quarter of it to start, a third at the most.
        let small = super::plan(32 * GB, &[('C', 40 * GB)]).unwrap();
        assert_eq!((small.initial, small.maximum), (10 * 1024, 13653));
        // No room for 8 GB that way: none.
        assert_eq!(super::plan(32 * GB, &[('C', 20 * GB)]), None);
        assert_eq!(super::plan(32 * GB, &[]), None);
    }

    #[test]
    fn only_entries_as_windows_writes_them_are_taken() {
        for good in [
            AUTOMATIC,
            r"D:\pagefile.sys 49152 65536",
            r"c:\pagefile.sys 0 0",
            r"C:\pagefile.sys",
        ] {
            assert!(valid_entry(good), "{good}");
        }
        for bad in [
            "",
            r"D:\pagefile.sys 4096",
            r"D:\pagefile.sys 8192 4096",
            r"D:\other.sys 1 2",
            r"D:\pagefile.sys 1 2 3",
            r"?:\pagefile.sys 1 2",
            r"1:\pagefile.sys 1 2",
            r"D:\pagefile.sys -1 2",
            r"D:\pagefile.sys; del 1 2",
        ] {
            assert!(!valid_entry(bad), "{bad}");
        }
        assert!(automatic(&[AUTOMATIC.to_owned()]));
        assert!(!automatic(&[entry('d', 1, 2)]));
        assert_eq!(entry('d', 1, 2), r"D:\pagefile.sys 1 2");
        assert!(set_paging_files(&[]).is_err());
        assert!(set_paging_files(&["x".to_owned()]).is_err());
    }

    #[test]
    fn a_paging_file_set_but_not_started_asks_for_a_restart() {
        let fixed = [entry('D', 49152, 65536)];
        assert_eq!(planned_initial(&fixed), Some(48 * GB));
        // 32 GB of RAM and the managed file of 24 GB still in use: restart.
        assert!(restart_pending(&fixed, 56 * GB, 32 * GB));
        // After the restart: 32 + 48.
        assert!(!restart_pending(&fixed, 80 * GB, 32 * GB));
        // Windows managing them, or a size it picks: nothing to tell.
        let managed = [AUTOMATIC.to_owned()];
        assert_eq!(planned_initial(&managed), None);
        assert!(!restart_pending(&managed, 40 * GB, 32 * GB));
        assert_eq!(planned_initial(&[entry('C', 0, 0)]), None);
        assert_eq!(planned_initial(&[]), None);
    }

    #[test]
    fn the_processor_is_known() {
        if cfg!(target_arch = "x86_64") {
            let cpu = Cpu::this().unwrap();
            assert!(cpu.family >= 6);
        }
        let zen3 = Cpu {
            amd: true,
            family: 0x19,
        };
        assert!(zen3.links_at_memory_clock());
        assert!(
            !Cpu {
                amd: false,
                family: 6
            }
            .links_at_memory_clock()
        );
    }
}
