//! The executable's Windows side:
//! - exports the switchable-graphics hints (`src/main.rs`): the NVIDIA
//!   (Optimus) and AMD (PowerXpress) drivers of laptops with an integrated and
//!   a dedicated GPU look them up there;
//! - its icon: the logo (`src/logo.rs`) rasterised at the sizes Windows asks
//!   for, written as a resource file the linker takes as it is (no `rc.exe`).
//!
//! And the applications players sign in through (`accounts`).

#[path = "src/logo.rs"]
#[allow(dead_code)]
mod logo;

use std::path::PathBuf;

/// Icon sizes, smallest first.
const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/logo.rs");
    accounts();
    let windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if !(windows && msvc) {
        return;
    }
    for symbol in [
        "NvOptimusEnablement",
        "AmdPowerXpressRequestHighPerformance",
    ] {
        println!("cargo:rustc-link-arg-bins=/EXPORT:{symbol},DATA");
    }
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let res = out.join("hyper30x-icon.res");
    std::fs::write(&res, icon_resources()).expect("writing the icon resource");
    println!("cargo:rustc-link-arg-bins={}", res.display());
}

/// The applications players sign in through (`src/account.rs`), from
/// `cuentas.toml` at the top of the source, which stays out of it. Each line
/// is `name = "value"`; without the file nobody is asked to sign in.
fn accounts() {
    const FILE: &str = "../../cuentas.toml";
    println!("cargo:rerun-if-changed={FILE}");
    let text = std::fs::read_to_string(FILE).unwrap_or_default();
    for line in text.lines().filter(|line| !line.trim().starts_with('#')) {
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let variable = match name.trim() {
            "discord" => "HYPER30X_DISCORD",
            "google" => "HYPER30X_GOOGLE",
            "google_secreto" => "HYPER30X_GOOGLE_SECRETO",
            other => panic!("cuentas.toml: {other}?"),
        };
        let value = value.trim().trim_matches('"').trim();
        if !value.is_empty() {
            println!("cargo:rustc-env={variable}={value}");
        }
    }
}

/// One icon image as Windows stores it: a 32-bit DIB (BGRA, bottom-up, height
/// doubled for the AND mask, which is all zero: the alpha does the work).
fn dib(size: u32) -> Vec<u8> {
    let rgba = logo::rgba(size);
    let mask_row = size.div_ceil(32) * 4;
    let mut out = Vec::new();
    out.extend(40u32.to_le_bytes()); // BITMAPINFOHEADER
    out.extend((size as i32).to_le_bytes());
    out.extend((size as i32 * 2).to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(32u16.to_le_bytes());
    out.extend(0u32.to_le_bytes()); // BI_RGB
    out.extend((size * size * 4 + mask_row * size).to_le_bytes());
    out.extend([0u8; 16]);
    for y in (0..size).rev() {
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            out.extend([rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
        }
    }
    out.resize(out.len() + (mask_row * size) as usize, 0);
    out
}

/// A resource file entry: header (ordinal type and name) and data, padded to
/// four bytes.
fn entry(res: &mut Vec<u8>, kind: u16, name: u16, flags: u16, data: &[u8]) {
    res.extend((data.len() as u32).to_le_bytes());
    res.extend(32u32.to_le_bytes()); // header size
    res.extend(0xFFFFu16.to_le_bytes());
    res.extend(kind.to_le_bytes());
    res.extend(0xFFFFu16.to_le_bytes());
    res.extend(name.to_le_bytes());
    res.extend(0u32.to_le_bytes()); // data version
    res.extend(flags.to_le_bytes());
    res.extend(0u16.to_le_bytes()); // language: neutral
    res.extend(0u32.to_le_bytes()); // version
    res.extend(0u32.to_le_bytes()); // characteristics
    res.extend(data);
    res.resize(res.len().next_multiple_of(4), 0);
}

/// The `.res` file: the empty first entry, one RT_ICON per size, and the
/// RT_GROUP_ICON (id 1) that makes them the executable's icon.
fn icon_resources() -> Vec<u8> {
    const RT_ICON: u16 = 3;
    const RT_GROUP_ICON: u16 = 14;
    let mut res = Vec::new();
    entry(&mut res, 0, 0, 0, &[]);
    let mut group = Vec::new();
    group.extend(0u16.to_le_bytes());
    group.extend(1u16.to_le_bytes()); // icons
    group.extend((SIZES.len() as u16).to_le_bytes());
    for (i, &size) in SIZES.iter().enumerate() {
        let id = i as u16 + 1;
        let image = dib(size);
        entry(&mut res, RT_ICON, id, 0x1010, &image);
        let side = if size >= 256 { 0 } else { size as u8 };
        group.extend([side, side, 0, 0]);
        group.extend(1u16.to_le_bytes()); // planes
        group.extend(32u16.to_le_bytes()); // bits
        group.extend((image.len() as u32).to_le_bytes());
        group.extend(id.to_le_bytes());
    }
    entry(&mut res, RT_GROUP_ICON, 1, 0x1030, &group);
    res
}
