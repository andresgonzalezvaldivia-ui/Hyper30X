//! What the launcher tells a Hyper engine it started, over a small named
//! shared memory, `Local\Hyper30X-consola-<engine pid>`:
//!
//! * whether Big Picture's guide is open over the game, so that the engine
//!   hands the title a pad at rest and lets the mouse go;
//! * requests to show or hide the FPS counter.
//!
//! The launcher creates it ([`Host`]). The engine opens it by its own pid
//! ([`Guest`], or [`guide_open`] and [`panel_requests`] for the process's
//! own). A guide flag whose launcher is gone counts as closed, so a launcher
//! that dies with the guide open never leaves the game deaf.

use std::sync::atomic::AtomicU32;
#[cfg(windows)]
use std::sync::atomic::Ordering;

/// [`Shared::magic`] once the launcher has filled the memory in.
pub const MAGIC: u32 = 0x4859_4358; // "HYCX"

/// The shared memory's layout, the same in the launcher and the engine.
#[repr(C)]
pub struct Shared {
    /// [`MAGIC`] once filled in.
    pub magic: AtomicU32,
    /// The launcher's process, to tell a flag it left behind dying.
    pub launcher_pid: AtomicU32,
    /// 1 while the guide is open over the game.
    pub guide: AtomicU32,
    /// One more for each "show or hide the FPS counter".
    pub panel_requests: AtomicU32,
}

/// The shared memory's name for the engine process `pid`.
pub fn name(pid: u32) -> String {
    format!("Local\\Hyper30X-consola-{pid}")
}

/// Whether the guide is open over this process's game (an engine's view).
pub fn guide_open() -> bool {
    own().is_some_and(Guest::guide_open)
}

/// How many times the launcher asked this process to show or hide the FPS
/// counter (an engine's view); 0 without a launcher.
pub fn panel_requests() -> u32 {
    own().map_or(0, Guest::panel_requests)
}

/// This process's [`Guest`], looked for at most once a second until found.
fn own() -> Option<&'static Guest> {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    static GUEST: OnceLock<Guest> = OnceLock::new();
    static NEXT_LOOK: Mutex<Option<Instant>> = Mutex::new(None);
    if let Some(guest) = GUEST.get() {
        return Some(guest);
    }
    let mut next = NEXT_LOOK.lock().unwrap_or_else(|e| e.into_inner());
    if next.is_some_and(|at| Instant::now() < at) {
        return None;
    }
    *next = Some(Instant::now() + Duration::from_secs(1));
    let guest = Guest::open(std::process::id())?;
    Some(GUEST.get_or_init(|| guest))
}

/// A view of the shared memory and its handle, unmapped and closed on drop.
#[cfg(windows)]
struct Mapping {
    handle: windows_sys::Win32::Foundation::HANDLE,
    view: windows_sys::Win32::System::Memory::MEMORY_MAPPED_VIEW_ADDRESS,
}

// SAFETY: the handle and the view are process-wide; every access to the
// memory goes through atomics.
#[cfg(windows)]
unsafe impl Send for Mapping {}
// SAFETY: as above.
#[cfg(windows)]
unsafe impl Sync for Mapping {}

#[cfg(windows)]
impl Mapping {
    fn shared(&self) -> &Shared {
        // SAFETY: the view is at least `size_of::<Shared>()` bytes, mapped
        // for as long as `self` lives, and `Shared` is only atomics.
        unsafe { &*(self.view.Value as *const Shared) }
    }

    /// Maps `handle` (taken: closed on failure).
    fn map(handle: windows_sys::Win32::Foundation::HANDLE) -> std::io::Result<Mapping> {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Memory::{FILE_MAP_ALL_ACCESS, MapViewOfFile};
        // SAFETY: a mapping handle of ours; the size is the layout's.
        let view = unsafe { MapViewOfFile(handle, FILE_MAP_ALL_ACCESS, 0, 0, size_of::<Shared>()) };
        if view.Value.is_null() {
            let error = std::io::Error::last_os_error();
            // SAFETY: the handle is ours and used no more.
            unsafe { CloseHandle(handle) };
            return Err(error);
        }
        Ok(Mapping { handle, view })
    }
}

#[cfg(windows)]
impl Drop for Mapping {
    fn drop(&mut self) {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Memory::UnmapViewOfFile;
        // SAFETY: the view and the handle are ours and used no more.
        unsafe {
            UnmapViewOfFile(self.view);
            CloseHandle(self.handle);
        }
    }
}

#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The launcher's side: it makes the memory for the engine it started.
pub struct Host {
    #[cfg(windows)]
    mapping: Mapping,
}

impl Host {
    /// Makes the memory for the engine process `pid`: the guide closed, no
    /// requests yet.
    #[cfg(windows)]
    pub fn create(pid: u32) -> std::io::Result<Host> {
        use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
        use windows_sys::Win32::System::Memory::{CreateFileMappingW, PAGE_READWRITE};
        let name = wide(&name(pid));
        // SAFETY: a mapping backed by the paging file, of the layout's size,
        // named by a terminated wide string that outlives the call.
        let handle = unsafe {
            CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                std::ptr::null(),
                PAGE_READWRITE,
                0,
                size_of::<Shared>() as u32,
                name.as_ptr(),
            )
        };
        if handle.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let mapping = Mapping::map(handle)?;
        let shared = mapping.shared();
        shared
            .launcher_pid
            .store(std::process::id(), Ordering::Relaxed);
        shared.guide.store(0, Ordering::Relaxed);
        shared.magic.store(MAGIC, Ordering::Release);
        Ok(Host { mapping })
    }

    #[cfg(not(windows))]
    pub fn create(_pid: u32) -> std::io::Result<Host> {
        Err(std::io::Error::other("only on Windows"))
    }

    /// Opens or closes the guide over the game.
    pub fn set_guide(&self, open: bool) {
        #[cfg(windows)]
        self.mapping
            .shared()
            .guide
            .store(u32::from(open), Ordering::Release);
        #[cfg(not(windows))]
        let _ = open;
    }

    /// Asks the engine to show or hide its FPS counter.
    pub fn request_panel(&self) {
        #[cfg(windows)]
        self.mapping
            .shared()
            .panel_requests
            .fetch_add(1, Ordering::AcqRel);
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.set_guide(false);
    }
}

/// The engine's side: the memory the launcher made for it.
pub struct Guest {
    #[cfg(windows)]
    mapping: Mapping,
    /// The last look at whether the launcher lives, and when.
    #[cfg(windows)]
    alive: std::sync::Mutex<Option<(std::time::Instant, bool)>>,
}

impl Guest {
    /// The memory made for process `pid`, if a launcher made it.
    #[cfg(windows)]
    pub fn open(pid: u32) -> Option<Guest> {
        use windows_sys::Win32::System::Memory::{FILE_MAP_READ, FILE_MAP_WRITE, OpenFileMappingW};
        let name = wide(&name(pid));
        // SAFETY: a terminated wide string that outlives the call.
        let handle = unsafe { OpenFileMappingW(FILE_MAP_READ | FILE_MAP_WRITE, 0, name.as_ptr()) };
        if handle.is_null() {
            return None;
        }
        let mapping = Mapping::map(handle).ok()?;
        (mapping.shared().magic.load(Ordering::Acquire) == MAGIC).then(|| Guest {
            mapping,
            alive: std::sync::Mutex::new(None),
        })
    }

    #[cfg(not(windows))]
    pub fn open(_pid: u32) -> Option<Guest> {
        None
    }

    /// Whether the guide is open, by a launcher still running.
    pub fn guide_open(&self) -> bool {
        #[cfg(windows)]
        {
            let shared = self.mapping.shared();
            shared.guide.load(Ordering::Acquire) == 1
                && self.launcher_alive(shared.launcher_pid.load(Ordering::Relaxed))
        }
        #[cfg(not(windows))]
        false
    }

    /// How many times the launcher asked to show or hide the FPS counter.
    pub fn panel_requests(&self) -> u32 {
        #[cfg(windows)]
        {
            self.mapping.shared().panel_requests.load(Ordering::Acquire)
        }
        #[cfg(not(windows))]
        0
    }

    /// Whether process `pid` still runs, looked at once a second at most.
    #[cfg(windows)]
    fn launcher_alive(&self, pid: u32) -> bool {
        use std::time::{Duration, Instant};
        let mut alive = self.alive.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((at, answer)) = *alive
            && at.elapsed() < Duration::from_secs(1)
        {
            return answer;
        }
        let answer = process_alive(pid);
        *alive = Some((Instant::now(), answer));
        answer
    }
}

/// Whether process `pid` exists and has not ended.
#[cfg(windows)]
fn process_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    // SAFETY: a plain query; a pid with no process makes it fail.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return false;
    }
    let mut code = 0u32;
    // SAFETY: the handle is ours; room for the code.
    let read = unsafe { GetExitCodeProcess(process, &mut code) } != 0;
    // SAFETY: the handle is ours and used no more.
    unsafe { CloseHandle(process) };
    read && code == STILL_ACTIVE as u32
}

#[cfg(all(test, windows))]
mod tests {
    use std::sync::atomic::Ordering;

    use super::*;

    #[test]
    fn a_host_and_a_guest_share_the_guide_and_the_panel() {
        let pid = std::process::id();
        let host = Host::create(pid).unwrap();
        let guest = Guest::open(pid).unwrap();
        assert!(!guest.guide_open());
        host.set_guide(true);
        assert!(guest.guide_open());
        host.request_panel();
        host.request_panel();
        assert_eq!(guest.panel_requests(), 2);
        drop(host);
        assert!(!guest.guide_open());
    }

    #[test]
    fn a_guide_flag_from_a_dead_launcher_is_ignored() {
        // A name of its own: no process has this pid.
        let pid = u32::MAX - 7;
        let host = Host::create(pid).unwrap();
        host.set_guide(true);
        let guest = Guest::open(pid).unwrap();
        guest
            .mapping
            .shared()
            .launcher_pid
            .store(u32::MAX - 3, Ordering::Relaxed);
        assert!(!guest.guide_open());
    }

    #[test]
    fn nothing_is_open_where_no_launcher_made_it() {
        assert!(Guest::open(u32::MAX - 11).is_none());
        assert_eq!(name(42), r"Local\Hyper30X-consola-42");
    }
}
