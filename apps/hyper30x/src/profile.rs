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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Fast,
    Safe,
}

impl Profile {
    /// Its switches: the common ones and its own.
    pub fn switches(self) -> impl Iterator<Item = &'static (&'static str, &'static str)> {
        COMMON.iter().chain(match self {
            Profile::Fast => FAST,
            Profile::Safe => SAFE,
        })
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
        Some(other) => (Profile::Fast, Some(other.to_owned())),
    }
}

/// Picks the profile and sets each of its switches that `is_set` says the
/// user has not set, through `set`.
pub fn apply_with(
    asked: Option<&str>,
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
    for &(name, value) in profile.switches() {
        if is_set(name) {
            applied.kept.push(name);
        } else {
            set(name, value);
            applied.set.push(name);
        }
    }
    applied
}

/// [`apply_with`] on the process environment.
///
/// # Safety
///
/// Changes the process environment: call it while no other thread runs
/// (first thing in `main`).
pub unsafe fn apply(asked: Option<&str>) -> Applied {
    apply_with(
        asked,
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
    fn no_switch_is_in_two_lists() {
        let all: Vec<_> = COMMON
            .iter()
            .chain(FAST)
            .chain(SAFE)
            .map(|(n, _)| *n)
            .collect();
        for (i, n) in all.iter().enumerate() {
            assert!(!all[i + 1..].contains(n), "{n}");
        }
    }
}
