//! The GPU Hyper30X runs on.
//!
//! `D3D12CreateDevice` without an adapter takes the system's first one: the
//! card the main screen hangs off, which on a laptop with switchable graphics
//! is usually the integrated GPU. Here DXGI is asked for its adapters by GPU
//! preference, high performance first (a laptop's dedicated NVIDIA or AMD
//! card), and the first hardware one that runs Direct3D 12 at feature level
//! 12_0 is taken. The executable also exports `NvOptimusEnablement` and
//! `AmdPowerXpressRequestHighPerformance`, so that the drivers' switchable
//! graphics put the whole process on that card.

/// PCI vendor ids.
pub const NVIDIA: u32 = 0x10DE;
pub const AMD: u32 = 0x1002;
pub const INTEL: u32 = 0x8086;
const MICROSOFT: u32 = 0x1414;

/// A GPU as the console and the log name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gpu {
    pub name: String,
    pub vendor: u32,
    /// Dedicated video memory.
    pub memory_mb: u64,
}

/// The vendor's name.
pub fn vendor_name(vendor: u32) -> &'static str {
    match vendor {
        NVIDIA => "NVIDIA",
        AMD => "AMD",
        INTEL => "Intel",
        MICROSOFT => "Microsoft",
        _ => "otro fabricante",
    }
}

/// The adapter the host device is made on: the first hardware adapter by
/// high-performance preference that makes a feature level 12_0 device.
#[cfg(windows)]
pub(crate) fn preferred() -> Option<(windows::Win32::Graphics::Dxgi::IDXGIAdapter1, Gpu)> {
    use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
    use windows::Win32::Graphics::Direct3D12::{D3D12CreateDevice, ID3D12Device};
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory2, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_CREATE_FACTORY_FLAGS,
        DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, IDXGIAdapter1, IDXGIFactory6,
    };
    // SAFETY: plain DXGI queries; the support check makes no device.
    unsafe {
        let factory: IDXGIFactory6 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).ok()?;
        // DXGI_ERROR_NOT_FOUND past the last adapter ends the walk.
        for index in 0u32.. {
            let adapter: IDXGIAdapter1 = factory
                .EnumAdapterByGpuPreference(index, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE)
                .ok()?;
            let Ok(desc) = adapter.GetDesc1() else {
                continue;
            };
            if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let none: *mut Option<ID3D12Device> = std::ptr::null_mut();
            if D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, none).is_err() {
                continue;
            }
            let len = desc
                .Description
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(desc.Description.len());
            let gpu = Gpu {
                name: String::from_utf16_lossy(&desc.Description[..len])
                    .trim()
                    .to_owned(),
                vendor: desc.VendorId,
                memory_mb: (desc.DedicatedVideoMemory >> 20) as u64,
            };
            return Some((adapter, gpu));
        }
        None
    }
}

/// The GPU Hyper30X will run on, `None` when DXGI finds no hardware one.
#[cfg(windows)]
pub fn preferred_gpu() -> Option<Gpu> {
    preferred().map(|(_, gpu)| gpu)
}

#[cfg(not(windows))]
pub fn preferred_gpu() -> Option<Gpu> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendors_have_names() {
        assert_eq!(vendor_name(0x10DE), "NVIDIA");
        assert_eq!(vendor_name(0x1002), "AMD");
        assert_eq!(vendor_name(0x8086), "Intel");
        assert_eq!(vendor_name(0x1234), "otro fabricante");
    }

    /// A machine with a GPU names it; one without (a CI runner) has none.
    #[test]
    fn the_preferred_gpu_has_a_name() {
        if let Some(gpu) = preferred_gpu() {
            assert!(!gpu.name.is_empty(), "{gpu:?}");
        }
    }
}
