//! The notices Big Picture shows at the top right, over the game too: one
//! at a time, each for a few seconds, in the order they came.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// How long a notice shows.
pub const SHOWN_FOR: Duration = Duration::from_secs(4);

/// What a notice is about (its icon).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    Milestone,
    Capture,
    PadOn,
    PadOff,
    BatteryLow,
    Prepared,
    /// Something the launcher says.
    Info,
    /// Something that went wrong.
    Error,
}

/// A notice, its texts already in the launcher's language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub kind: NoticeKind,
    pub title: String,
    pub detail: String,
}

/// The notices waiting and the one showing, since when.
#[derive(Debug, Default)]
pub struct Notices {
    queue: VecDeque<Notice>,
    current: Option<(Notice, Instant)>,
}

impl Notices {
    pub fn push(&mut self, notice: Notice) {
        self.queue.push_back(notice);
    }

    /// The notice to show at `now`: the one showing for less than
    /// [`SHOWN_FOR`], else the next.
    pub fn current(&mut self, now: Instant) -> Option<&Notice> {
        if self
            .current
            .as_ref()
            .is_some_and(|(_, since)| now.saturating_duration_since(*since) >= SHOWN_FOR)
        {
            self.current = None;
        }
        if self.current.is_none() {
            self.current = self.queue.pop_front().map(|next| (next, now));
        }
        self.current.as_ref().map(|(notice, _)| notice)
    }

    /// Since when the notice showing has shown: each new one shows from an
    /// instant of its own.
    pub fn current_since(&self) -> Option<Instant> {
        self.current.as_ref().map(|(_, since)| *since)
    }

    /// Nothing showing and nothing waiting.
    pub fn is_idle(&self) -> bool {
        self.current.is_none() && self.queue.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notice(title: &str) -> Notice {
        Notice {
            kind: NoticeKind::Capture,
            title: title.to_owned(),
            detail: String::new(),
        }
    }

    #[test]
    fn notices_show_one_at_a_time_for_4_seconds() {
        let mut notices = Notices::default();
        notices.push(notice("uno"));
        notices.push(notice("dos"));
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        assert_eq!(notices.current(t0).map(|n| n.title.as_str()), Some("uno"));
        assert_eq!(
            notices.current(at(3_900)).map(|n| n.title.as_str()),
            Some("uno")
        );
        assert_eq!(
            notices.current(at(4_100)).map(|n| n.title.as_str()),
            Some("dos")
        );
        assert_eq!(notices.current(at(8_200)), None);
        assert!(notices.is_idle());
    }

    #[test]
    fn notices_say_since_when_one_shows() {
        let mut n = Notices::default();
        assert!(n.current_since().is_none());
        n.push(Notice {
            kind: NoticeKind::Info,
            title: "a".into(),
            detail: String::new(),
        });
        let now = Instant::now();
        n.current(now);
        assert_eq!(n.current_since(), Some(now));
    }
}
