//! The performance profile: the settings the base is played with (its
//! `scripts/play.ps1`), on in both profiles, plus its newest and fastest
//! ways in the fast profile (the default) or two of them turned off in the
//! safe one (`HYPER30X_PERFIL=seguro`, or `[rendimiento] perfil = "seguro"`
//! in `hyper30x.toml`). A switch the user set stays as the user set it.

/// Both profiles (each described where it is read).
pub const COMMON: &[(&str, &str)] = &[
    ("HYPER30X_TEXTURE_NO_WAIT", "1"),
    ("HYPER30X_RELAY", "2"),
    ("HYPER30X_WIDE_BACK", "1"),
    ("HYPER30X_CARD_REHASH_RUNS", "1"),
    ("HYPER30X_JOIN_COPIES", "1"),
    ("HYPER30X_INDIRECT_WINDOW", "1"),
    ("HYPER30X_RELAY_COPY", "1"),
    ("HYPER30X_CARD_STEPS", "2"),
    ("HYPER30X_INDIRECT_BATCH", "2"),
    ("HYPER30X_MAP_THREADS", "1"),
    ("HYPER30X_TITLE_PRIORITIES", "0"),
    ("HYPER30X_CARD_AWAKE", "1"),
    ("HYPER30X_SHOW_AFTER", "1"),
    ("HYPER30X_AMBIENT", "0.8"),
    ("HYPER30X_D3D12_DRED", "light"),
    // The pipelines the title creates are written down, for `prepare`.
    ("HYPER30X_PIPELINE_BOOK", "1"),
    // On a Ryzen of two dies alike (5900X, 5950X, 7950X, 9950X...) the
    // threads a frame waits for, and their helpers, on the first die: on a
    // 5950X with its memory at 2133 MHz, Series X at 1080p, the slowest
    // tenth of the frames went from 175 to 144 ms and the frames over 100 ms
    // from 41 % to 30 %. Nothing on other processors.
    ("HYPER30X_ONE_COMPLEX", "1"),
    // (The copies of title buffers of 64 KiB and more in the card's memory
    // are no switch of the profile: the GPU crate's default on cards of more
    // than 12 GiB, `shadow::least_on_card`, where they were measured; smaller
    // cards keep the base's size.)
];

/// The fast profile adds the newest ways: list calls written down and
/// carried out by threads of ours, submissions joined eight at a time,
/// uploads sent ahead.
pub const FAST: &[(&str, &str)] = &[
    ("HYPER30X_THIN", "1"),
    ("HYPER30X_JOIN_PARTS", "8"),
    ("HYPER30X_UPLOAD_AHEAD", "1"),
];

/// The safe profile leaves those out and turns two more off: the first
/// thing to try when something goes wrong.
pub const SAFE: &[(&str, &str)] = &[("HYPER30X_UNDER_WIDE", "0"), ("HYPER30X_LAND_ECHO", "0")];

/// The ultra profile is the fast one with the base's renderer patches, off
/// there while they are tested (measured on an RX 7900 XTX: 57-75 ms a frame
/// to about 45): the constants heap read in place, descriptor tables that
/// report their slots, constant buffers read in place, the write guards'
/// shared lock and the heaps' records asked for at submit. On an RX 6950 XT
/// with a Ryzen 9 5950X, Series X at 1080p, six minutes of play without a
/// fault: 13.0 fps on average against 11.7, frames over 100 ms 14 % against
/// 41 %, the heaviest frames 22 % faster. The launcher recommends it.
pub const ULTRA: &[(&str, &str)] = &[
    ("HYPER30X_PORT_CONSTANTS", "1"),
    ("HYPER30X_PORT_DESCRIPTORS", "1"),
    ("HYPER30X_PORT_CBV", "1"),
    ("HYPER30X_PORT_GUARD", "1"),
    ("HYPER30X_PORT_JOURNAL", "1"),
];

/// What the Hyper NVIDIA engine leaves out of a profile: the renderer
/// patches that read the title's memory in place, across the bus, which on
/// NVIDIA cards fell to 3 fps (VIctory-NVIDIA ffe92c57: "port constants off
/// unless set (in-place memory read over the bus: 3 fps)").
pub const NOT_ON_NVIDIA: &[&str] = &["HYPER30X_PORT_CONSTANTS", "HYPER30X_PORT_CBV"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Fast,
    Safe,
    Ultra,
}

impl Profile {
    /// Its switches: the common ones and its own.
    pub fn switches(self) -> impl Iterator<Item = &'static (&'static str, &'static str)> {
        let (own, more): (&[_], &[_]) = match self {
            Profile::Fast => (FAST, &[]),
            Profile::Safe => (SAFE, &[]),
            Profile::Ultra => (FAST, ULTRA),
        };
        COMMON.iter().chain(own).chain(more)
    }
}

/// What [`apply`] did.
#[derive(Debug, PartialEq, Eq)]
pub struct Applied {
    pub profile: Profile,
    /// Switches the profile set.
    pub set: Vec<&'static str>,
    /// Switches left as the user had set them.
    pub kept: Vec<&'static str>,
    /// A profile name that was not understood (the fast profile is used).
    pub unknown: Option<String>,
}

/// The profile `asked` names; an unknown name gets the default, reported.
pub fn choose(asked: Option<&str>) -> (Profile, Option<String>) {
    match asked.map(str::trim) {
        None | Some("") | Some("rapido") | Some("rápido") | Some("fast") => (Profile::Fast, None),
        Some("seguro") | Some("safe") => (Profile::Safe, None),
        Some("ultra") => (Profile::Ultra, None),
        Some(other) => (Profile::Fast, Some(other.to_owned())),
    }
}

/// Picks the profile and sets each of its switches that `is_set` says the
/// user has not set, through `set`; for the Hyper NVIDIA engine (`nvidia`)
/// without [`NOT_ON_NVIDIA`].
pub fn apply_with(
    asked: Option<&str>,
    nvidia: bool,
    is_set: impl Fn(&str) -> bool,
    mut set: impl FnMut(&str, &str),
) -> Applied {
    let (profile, unknown) = choose(asked);
    let mut applied = Applied {
        profile,
        set: Vec::new(),
        kept: Vec::new(),
        unknown,
    };
    let wanted = |name: &&str| !(nvidia && NOT_ON_NVIDIA.contains(name));
    for &(name, value) in profile.switches().filter(|(name, _)| wanted(name)) {
        if is_set(name) {
            applied.kept.push(name);
        } else {
            set(name, value);
            applied.set.push(name);
        }
    }
    applied
}

/// The extras a run takes from the config file, where the environment does
/// not set them: more than 30 fps and ray tracing (`[rendimiento]`), the FPS
/// counter (`[pantalla].contador_fps`, yes unless set to no) and, set to no,
/// the controller (`[mando].usar`). (The Series S profile is the `--console
/// series-s` the launcher passes.)
///
/// # Safety
///
/// Changes the process environment: call it while no other thread runs.
pub unsafe fn apply_extras(config: &hyper30x_core::Config) -> Vec<&'static str> {
    let mut set = Vec::new();
    let wanted = [
        (config.unlocked_fps, "HYPER30X_FRAME_INTERVAL_MS", "16.667"),
        (config.ray_tracing, "HYPER30X_BVH_BUILDER", "1"),
        (
            Some(config.fps_counter.unwrap_or(true)),
            "HYPER30X_PANEL",
            "1",
        ),
        (config.controller.map(|on| !on), "HYPER30X_MANDO", "0"),
    ];
    for (on, name, value) in wanted {
        if on == Some(true) && std::env::var_os(name).is_none() {
            // SAFETY: the caller guarantees no other thread runs.
            unsafe { std::env::set_var(name, value) };
            set.push(name);
        }
    }
    set
}

/// Memory under which a PC is taken for one with less than the 64 GB the
/// base is played with (a 64 GB PC shows about 63.9).
pub const LESS_THAN_64_GB: u64 = 60 << 30;

/// Whether `memory` is less than the 64 GB the base is played with: the
/// process goes from about 10 to 18 GB in seconds at the start of play, 40
/// to 46 GB later (docs/findings.md).
pub fn low_memory(memory: Option<u64>) -> bool {
    memory.is_some_and(|bytes| bytes < LESS_THAN_64_GB)
}

/// The low-memory mode, with less than 64 GB: the savings with which the
/// game got through the start of play on an RX 6950 XT with 32 GB, where
/// with the base's settings the GPU was reset within seconds every time
/// (docs/cierre-al-empezar.md). The budgets of the fork tuned on 32 GB PCs
/// (codec-d/cool_fox: idle memory let go under pressure), lists that have
/// run reset 4 submissions later instead of 64, at most 64 lists in the air
/// instead of 256, and windows of title memory cut on a 256 KiB grid from
/// the first byte read instead of whole 4 MiB cells.
pub const LOW_MEMORY: &[(&str, &str)] = &[
    ("HYPER30X_RESIDENCY", "1"),
    ("HYPER30X_BURY_LAG", "4"),
    ("HYPER30X_LATE_WAIT_LISTS", "64"),
    ("HYPER30X_WINDOW_KB", "256"),
    ("HYPER30X_WINDOW_TAILS", "1"),
];

/// Whether the low-memory mode is on: with less than 64 GB, unless
/// `HYPER30X_POCA_MEMORIA` (`asked`) is `0` (off) or `1` (on whatever the
/// memory).
pub fn saves_memory(memory: Option<u64>, asked: Option<&str>) -> bool {
    match asked.map(str::trim) {
        Some("0") => false,
        Some("1") => true,
        _ => low_memory(memory),
    }
}

/// If `on`, sets each switch of [`LOW_MEMORY`] that `is_set` says the user
/// has not set, through `set`; the ones set.
pub fn apply_low_memory_with(
    on: bool,
    is_set: impl Fn(&str) -> bool,
    mut set: impl FnMut(&str, &str),
) -> Vec<&'static str> {
    let mut done = Vec::new();
    if on {
        for &(name, value) in LOW_MEMORY {
            if !is_set(name) {
                set(name, value);
                done.push(name);
            }
        }
    }
    done
}

/// Threads for the pass over the view heap's slots
/// (`HYPER30X_VIEW_THREADS`) and for landing what shaders wrote
/// (`HYPER30X_LAND_THREADS`), for a processor of `logical` threads: a quarter
/// of them, from 4 (the base's, sized on an i9-12900K's eight fast cores)
/// to 8. On a Ryzen 9 5950X (32 threads: 8 of each), Series X at 1080p,
/// ultra, in the heaviest frames: 14.2 fps against 12.2, the slowest tenth
/// 74 ms against 155, the lists' wait for the slot pass from 22 ms a frame
/// to 3-14.
pub fn helper_threads(logical: usize) -> usize {
    (logical / 4).clamp(4, 8)
}

/// Sets [`helper_threads`] for this processor where the user has not.
///
/// # Safety
///
/// Changes the process environment: call it while no other thread runs.
pub unsafe fn apply_threads() -> Vec<&'static str> {
    let logical = std::thread::available_parallelism().map_or(4, |n| n.get());
    let n = helper_threads(logical).to_string();
    let mut set = Vec::new();
    for name in ["HYPER30X_VIEW_THREADS", "HYPER30X_LAND_THREADS"] {
        if std::env::var_os(name).is_none() {
            // SAFETY: the caller guarantees no other thread runs.
            unsafe { std::env::set_var(name, &n) };
            set.push(name);
        }
    }
    set
}

/// [`apply_low_memory_with`] on the process environment, for a PC with
/// `memory` bytes.
///
/// # Safety
///
/// Changes the process environment: call it while no other thread runs.
pub unsafe fn apply_low_memory(memory: Option<u64>) -> Vec<&'static str> {
    let asked = std::env::var("HYPER30X_POCA_MEMORIA").ok();
    apply_low_memory_with(
        saves_memory(memory, asked.as_deref()),
        |name| std::env::var_os(name).is_some(),
        // SAFETY: the caller guarantees no other thread runs.
        |name, value| unsafe { std::env::set_var(name, value) },
    )
}

/// [`apply_with`] on the process environment.
///
/// # Safety
///
/// Changes the process environment: call it while no other thread runs
/// (first thing in `main`).
pub unsafe fn apply(asked: Option<&str>, nvidia: bool) -> Applied {
    apply_with(
        asked,
        nvidia,
        |name| std::env::var_os(name).is_some(),
        // SAFETY: the caller guarantees no other thread reads or writes
        // the environment meanwhile.
        |name, value| unsafe { std::env::set_var(name, value) },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fast_profile_is_the_default() {
        assert_eq!(choose(None), (Profile::Fast, None));
        assert_eq!(choose(Some(" rapido ")), (Profile::Fast, None));
        assert_eq!(choose(Some("seguro")), (Profile::Safe, None));
        assert_eq!(
            choose(Some("turbo")),
            (Profile::Fast, Some("turbo".to_owned()))
        );
    }

    #[test]
    fn the_users_own_switches_stay() {
        let mut written = Vec::new();
        let applied = apply_with(
            None,
            false,
            |name| name == "HYPER30X_JOIN_PARTS",
            |name, value| written.push((name.to_owned(), value.to_owned())),
        );
        assert_eq!(applied.kept, ["HYPER30X_JOIN_PARTS"]);
        assert_eq!(applied.set.len(), COMMON.len() + FAST.len() - 1);
        assert_eq!(written.len(), applied.set.len());
        assert!(
            written
                .iter()
                .all(|(name, _)| name != "HYPER30X_JOIN_PARTS")
        );
        assert!(written.contains(&("HYPER30X_THIN".to_owned(), "1".to_owned())));
    }

    #[test]
    fn the_safe_profile_leaves_the_newest_ways_out() {
        let mut written = Vec::new();
        let applied = apply_with(
            Some("seguro"),
            false,
            |_| false,
            |n, v| written.push((n.to_owned(), v.to_owned())),
        );
        assert_eq!(applied.profile, Profile::Safe);
        assert_eq!(applied.set.len(), COMMON.len() + SAFE.len());
        assert!(
            written
                .iter()
                .all(|(n, _)| !FAST.iter().any(|(f, _)| f == n))
        );
        assert!(written.contains(&("HYPER30X_LAND_ECHO".to_owned(), "0".to_owned())));
    }

    #[test]
    fn ultra_is_fast_with_the_renderer_patches() {
        assert_eq!(choose(Some("ultra")), (Profile::Ultra, None));
        let all: Vec<_> = Profile::Ultra.switches().map(|(n, _)| *n).collect();
        assert_eq!(all.len(), COMMON.len() + FAST.len() + ULTRA.len());
        assert!(all.contains(&"HYPER30X_THIN") && all.contains(&"HYPER30X_PORT_CBV"));
    }

    #[test]
    fn hyper_nvidia_leaves_the_patches_that_read_across_the_bus_out() {
        let mut written = Vec::new();
        let applied = apply_with(
            Some("ultra"),
            true,
            |_| false,
            |n, v| written.push((n.to_owned(), v.to_owned())),
        );
        assert_eq!(
            applied.set.len(),
            COMMON.len() + FAST.len() + ULTRA.len() - NOT_ON_NVIDIA.len()
        );
        assert!(
            written
                .iter()
                .all(|(n, _)| !NOT_ON_NVIDIA.contains(&n.as_str()))
        );
        assert!(written.contains(&("HYPER30X_PORT_JOURNAL".to_owned(), "1".to_owned())));
        // On AMD, all of ultra.
        let amd = apply_with(Some("ultra"), false, |_| false, |_, _| {});
        assert!(amd.set.contains(&"HYPER30X_PORT_CONSTANTS"));
    }

    #[test]
    fn less_than_64_gb_is_low_memory() {
        assert!(low_memory(Some(32 << 30)));
        assert!(!low_memory(Some(64 << 30)));
        assert!(!low_memory(None));
    }

    #[test]
    fn the_low_memory_mode_is_on_below_64_gb_unless_asked() {
        assert!(saves_memory(Some(32 << 30), None));
        assert!(saves_memory(Some(32 << 30), Some("auto")));
        assert!(!saves_memory(Some(64 << 30), None));
        assert!(!saves_memory(Some(32 << 30), Some("0")));
        assert!(saves_memory(Some(64 << 30), Some(" 1 ")));
        assert!(!saves_memory(None, None));
    }

    #[test]
    fn helper_threads_follow_the_processor() {
        assert_eq!(helper_threads(32), 8); // Ryzen 9 5950X, 7950X, 9950X
        assert_eq!(helper_threads(24), 6); // Ryzen 9 5900X, i9-12900K
        assert_eq!(helper_threads(16), 4); // eight cores: as the base
        assert_eq!(helper_threads(8), 4);
        assert_eq!(helper_threads(64), 8);
    }

    #[test]
    fn the_low_memory_mode_keeps_the_users_switches() {
        let mut written = Vec::new();
        let set = apply_low_memory_with(
            true,
            |name| name == "HYPER30X_BURY_LAG",
            |n, v| written.push((n.to_owned(), v.to_owned())),
        );
        assert_eq!(set.len(), LOW_MEMORY.len() - 1);
        assert!(!set.contains(&"HYPER30X_BURY_LAG"));
        assert!(written.contains(&("HYPER30X_WINDOW_KB".to_owned(), "256".to_owned())));
        assert!(apply_low_memory_with(false, |_| false, |_, _| panic!("off")).is_empty());
    }

    #[test]
    fn no_switch_is_in_two_lists() {
        let all: Vec<_> = COMMON
            .iter()
            .chain(FAST)
            .chain(SAFE)
            .chain(ULTRA)
            .chain(LOW_MEMORY)
            .map(|(n, _)| *n)
            .collect();
        for (i, n) in all.iter().enumerate() {
            assert!(!all[i + 1..].contains(n), "{n}");
        }
    }
}
