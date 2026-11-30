//! AMD's control of its driver's settings, ADLX (`amdadlx64.dll`, which the
//! AMD driver puts in the system folder; its C interface is AMD's ADLX SDK,
//! MIT): AMD Fluid Motion Frames, a global setting of the driver with which
//! it makes a frame between every two a game shows. Read for the PC's
//! state, and turned on or off by the setup with the user's consent.
//!
//! The interfaces are tables of functions, as the SDK's C headers declare
//! them: `IADLXSystem` (slot 7 `Get3DSettingsServices`, no reference count:
//! one for the process), `IADLX3DSettingsServices` (0 `Acquire`, 1
//! `Release`, 2 `QueryInterface`), asked for `IADLX3DSettingsServices1` (17
//! `GetAMDFluidMotionFrames`), and `IADLX3DAMDFluidMotionFrames` (3
//! `IsSupported`, 4 `IsEnabled`, 5 `SetEnabled`). Booleans are bytes; every
//! call answers an `ADLX_RESULT`, 0 to 2 being success.

/// What AMD Fluid Motion Frames is on this PC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Afmf {
    /// No AMD driver with ADLX, or a driver without the setting.
    Unknown,
    /// The driver has the setting, not for this GPU.
    Unsupported,
    Off,
    On,
}

impl Afmf {
    pub fn label(self) -> &'static str {
        match self {
            Afmf::Unknown => "no se puede leer (sin driver de AMD o muy antiguo)",
            Afmf::Unsupported => "tu gráfica no lo admite",
            Afmf::Off => "apagado",
            Afmf::On => "encendido",
        }
    }
}

/// AMD Fluid Motion Frames now.
pub fn afmf() -> Afmf {
    read_afmf().unwrap_or(Afmf::Unknown)
}

/// AMD Fluid Motion Frames now, or why it cannot be read.
pub fn read_afmf() -> Result<Afmf, String> {
    #[cfg(windows)]
    {
        adlx::with_afmf(|object| {
            // SAFETY: the object ADLX gave, its slots as the SDK declares them.
            unsafe { adlx::state(object) }
        })
    }
    #[cfg(not(windows))]
    {
        Err("solo en Windows".to_owned())
    }
}

/// Turns AMD Fluid Motion Frames on or off; what it is after.
pub fn set_afmf(on: bool) -> Result<Afmf, String> {
    #[cfg(windows)]
    {
        adlx::with_afmf(|object| {
            // SAFETY: as in `afmf`.
            unsafe {
                match adlx::state(object)? {
                    Afmf::Unsupported => return Ok(Afmf::Unsupported),
                    Afmf::On if on => return Ok(Afmf::On),
                    Afmf::Off if !on => return Ok(Afmf::Off),
                    _ => {}
                }
                adlx::set(object, on)?;
                adlx::state(object)
            }
        })
    }
    #[cfg(not(windows))]
    {
        let _ = on;
        Err("solo en Windows".to_owned())
    }
}

#[cfg(windows)]
mod adlx {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
    use windows_sys::Win32::System::LibraryLoader::{
        GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
    };

    use super::Afmf;

    /// ADLX_OK, ADLX_ALREADY_ENABLED, ADLX_ALREADY_INITIALIZED.
    fn succeeded(result: i32) -> bool {
        (0..=2).contains(&result)
    }

    /// What `GetProcAddress` gives.
    type Export = unsafe extern "system" fn() -> isize;
    type QueryFullVersion = unsafe extern "C" fn(*mut u64) -> i32;
    type Initialize = unsafe extern "C" fn(u64, *mut *mut c_void) -> i32;
    type Terminate = unsafe extern "C" fn() -> i32;
    type GetObject = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    type QueryInterface =
        unsafe extern "system" fn(*mut c_void, *const u16, *mut *mut c_void) -> i32;
    type Release = unsafe extern "system" fn(*mut c_void) -> i32;
    type GetBool = unsafe extern "system" fn(*mut c_void, *mut u8) -> i32;
    type SetBool = unsafe extern "system" fn(*mut c_void, u8) -> i32;

    /// Slot `index` of the function table of `object`.
    ///
    /// # Safety
    ///
    /// `object` is an ADLX interface whose slot `index` is a function of
    /// type `F`.
    unsafe fn slot<F: Copy>(object: *mut c_void, index: usize) -> F {
        // SAFETY: the table is the object's first word; the caller names a
        // slot of it of type `F` (all function pointers are one word).
        unsafe {
            let table = *(object as *const *const *const c_void);
            std::mem::transmute_copy::<*const c_void, F>(&*table.add(index))
        }
    }

    /// Releases an interface ADLX gave.
    ///
    /// # Safety
    ///
    /// `object` is a reference-counted ADLX interface this code holds.
    unsafe fn release(object: *mut c_void) {
        // SAFETY: slot 1 of every reference-counted interface is `Release`.
        unsafe { slot::<Release>(object, 1)(object) };
    }

    /// ADLX loaded and initialized, until dropped.
    struct Session {
        module: HMODULE,
        terminate: Terminate,
        system: *mut c_void,
    }

    impl Session {
        fn open() -> Result<Self, String> {
            let name: Vec<u16> = "amdadlx64.dll".encode_utf16().chain([0]).collect();
            // The driver's, in the system folder only (not one beside the exe).
            // SAFETY: a NUL-terminated name.
            let module = unsafe {
                LoadLibraryExW(
                    name.as_ptr(),
                    std::ptr::null_mut(),
                    LOAD_LIBRARY_SEARCH_SYSTEM32,
                )
            };
            if module.is_null() {
                return Err("no está amdadlx64.dll (el driver de AMD)".to_owned());
            }
            // SAFETY: NUL-terminated names of functions the DLL exports.
            let find = |n: &[u8]| unsafe { GetProcAddress(module, n.as_ptr()) };
            let (Some(query), Some(init), Some(terminate)) = (
                find(b"ADLXQueryFullVersion\0"),
                find(b"ADLXInitialize\0"),
                find(b"ADLXTerminate\0"),
            ) else {
                // SAFETY: the module loaded above.
                unsafe { FreeLibrary(module) };
                return Err("amdadlx64.dll sin las funciones de ADLX".to_owned());
            };
            // SAFETY: the exports have these C signatures (ADLX.h).
            let (query, init, terminate) = unsafe {
                (
                    std::mem::transmute::<Export, QueryFullVersion>(query),
                    std::mem::transmute::<Export, Initialize>(init),
                    std::mem::transmute::<Export, Terminate>(terminate),
                )
            };
            let mut version = 0u64;
            // SAFETY: a valid out pointer.
            let result = unsafe { query(&mut version) };
            if !succeeded(result) {
                // SAFETY: the module loaded above.
                unsafe { FreeLibrary(module) };
                return Err(format!("ADLXQueryFullVersion: {result}"));
            }
            let mut system = null_mut();
            // SAFETY: the DLL's own version, and a valid out pointer.
            let result = unsafe { init(version, &mut system) };
            if !succeeded(result) || system.is_null() {
                // SAFETY: the module loaded above.
                unsafe { FreeLibrary(module) };
                return Err(format!("ADLXInitialize: {result}"));
            }
            Ok(Session {
                module,
                terminate,
                system,
            })
        }
    }

    impl Drop for Session {
        fn drop(&mut self) {
            // SAFETY: ADLX was initialized by `open`, and every interface
            // taken from it is released by now.
            unsafe {
                (self.terminate)();
                FreeLibrary(self.module);
            }
        }
    }

    /// Calls `f` with the AMD Fluid Motion Frames interface.
    pub(super) fn with_afmf<T>(
        f: impl FnOnce(*mut c_void) -> Result<T, String>,
    ) -> Result<T, String> {
        let session = Session::open()?;
        // SAFETY: the slots of each interface as the SDK's C headers declare
        // them; each interface taken is released before the session ends.
        unsafe {
            let mut services = null_mut();
            let result = slot::<GetObject>(session.system, 7)(session.system, &mut services);
            if !succeeded(result) || services.is_null() {
                return Err(format!("Get3DSettingsServices: {result}"));
            }
            let iid: Vec<u16> = "IADLX3DSettingsServices1"
                .encode_utf16()
                .chain([0])
                .collect();
            let mut services1 = null_mut();
            let result =
                slot::<QueryInterface>(services, 2)(services, iid.as_ptr(), &mut services1);
            release(services);
            if !succeeded(result) || services1.is_null() {
                return Err(format!(
                    "el driver no tiene AMD Fluid Motion Frames en ADLX ({result})"
                ));
            }
            let mut afmf = null_mut();
            let result = slot::<GetObject>(services1, 17)(services1, &mut afmf);
            release(services1);
            if !succeeded(result) || afmf.is_null() {
                return Err(format!("GetAMDFluidMotionFrames: {result}"));
            }
            let out = f(afmf);
            release(afmf);
            drop(session);
            out
        }
    }

    /// Whether it is supported, and on.
    ///
    /// # Safety
    ///
    /// `object` is the AMD Fluid Motion Frames interface.
    pub(super) unsafe fn state(object: *mut c_void) -> Result<Afmf, String> {
        let (mut supported, mut enabled) = (0u8, 0u8);
        // SAFETY: slots 3 and 4, valid out pointers.
        unsafe {
            let result = slot::<GetBool>(object, 3)(object, &mut supported);
            if !succeeded(result) {
                return Err(format!("IsSupported: {result}"));
            }
            if supported == 0 {
                return Ok(Afmf::Unsupported);
            }
            let result = slot::<GetBool>(object, 4)(object, &mut enabled);
            if !succeeded(result) {
                return Err(format!("IsEnabled: {result}"));
            }
        }
        Ok(if enabled != 0 { Afmf::On } else { Afmf::Off })
    }

    /// Turns it on or off.
    ///
    /// # Safety
    ///
    /// `object` is the AMD Fluid Motion Frames interface.
    pub(super) unsafe fn set(object: *mut c_void, on: bool) -> Result<(), String> {
        // SAFETY: slot 5.
        let result = unsafe { slot::<SetBool>(object, 5)(object, u8::from(on)) };
        if succeeded(result) {
            Ok(())
        } else {
            Err(format!("SetEnabled: {result}"))
        }
    }
}
