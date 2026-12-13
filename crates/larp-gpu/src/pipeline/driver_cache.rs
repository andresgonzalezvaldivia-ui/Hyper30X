//! Whether the driver still has the machine code its cached blobs stand for.
//!
//! AMD's blobs are under a kilobyte: a name for code the driver keeps in a
//! cache of its own (`%LOCALAPPDATA%\AMD\DxcCache`, a set of files for each
//! program name, 4 GB for this title), which it trims when the system disk
//! fills and the player empties with "Reset Shader Cache". The blob is then
//! still taken, and the driver compiles the pipeline again inside the
//! creation: 2 s each, one after another at the draws that ask for them (a
//! minute's freeze seen entering the world), where the same from its cache
//! takes 0.3 ms. So before a start passes over the pipelines that have a
//! blob, the first few are made from theirs and timed ([`Probe`]).
//!
//! Making them all again takes as long as a first start, so it is done once:
//! a note beside the blobs ([`Note`]) has a start that follows an
//! interrupted one go on with it, and one that finds the code gone right
//! after it was all made (a cache too small to hold it) play instead.

use std::path::PathBuf;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

/// How many are made to find out.
const SAMPLE: usize = 24;
/// How many of those must have had a blob for their times to say anything.
const ENOUGH: usize = 8;
/// A creation from a blob that takes longer compiled: 0.3 to 1.5 ms with
/// the code there, 11 ms the longest of 45 in play.
const SLOW: Duration = Duration::from_millis(40);
/// The note's file, beside the blobs.
const FILE: &str = "driver-cache.txt";

/// What an earlier start left to say; no file is nothing to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Note {
    /// It was making every pipeline again.
    Making,
    /// It had made them all, and no start since found the code there.
    Made,
}

impl Note {
    fn read(file: &Option<PathBuf>) -> Option<Note> {
        match std::fs::read_to_string(file.as_ref()?).ok()?.trim() {
            "making" => Some(Note::Making),
            "made" => Some(Note::Made),
            _ => None,
        }
    }

    /// Not written, the next start only looks again.
    fn write(file: &Option<PathBuf>, note: Option<Note>) {
        let Some(file) = file else { return };
        let _ = match note {
            Some(Note::Making) => std::fs::write(file, "making\n"),
            Some(Note::Made) => std::fs::write(file, "made\n"),
            None => std::fs::remove_file(file),
        };
    }
}

/// What to do with a pipeline made only for its blob.
pub(super) enum Answer<'a> {
    /// One of the sample: made from its blob, if it has one, and timed.
    Try(Ticket<'a>),
    /// Passed over if its blob is on disk.
    PassOver,
    /// Made, blob or not: the driver lost what the blobs stand for.
    MakeAgain,
}

pub(super) struct Probe {
    state: Mutex<State>,
    told: Condvar,
}

#[derive(Default)]
struct State {
    /// The note's file, and what it said when this start began.
    begun: bool,
    file: Option<PathBuf>,
    note: Option<Note>,
    given: usize,
    back: usize,
    /// Of those back, the ones made from a blob, and the slow ones of them.
    loaded: usize,
    slow: usize,
    /// Whether all are made again, once known.
    again: Option<bool>,
}

impl State {
    /// The sample is back.
    fn decide(&mut self) {
        let lost = self.loaded >= ENOUGH && 2 * self.slow >= self.loaded;
        let again = lost && self.note != Some(Note::Made);
        self.again = Some(again);
        if lost {
            tracing::warn!(
                sampled = self.loaded,
                compiled_again = self.slow,
                "pipeline blobs: the driver no longer has the code they stand for (its shader cache was emptied or \
                 trimmed, or the system disk is full): {}",
                if again {
                    "every pipeline is made again now, not in play"
                } else {
                    "the last start made them all again and it was lost again, so they are made in play as they come"
                }
            );
        }
        if again {
            self.set(Some(Note::Making));
        } else if !lost && self.loaded >= ENOUGH && self.note.is_some() {
            self.set(None);
        }
    }

    fn set(&mut self, note: Option<Note>) {
        self.note = note;
        Note::write(&self.file, note);
    }
}

/// One of the sample being made; back when dropped.
pub(super) struct Ticket<'a> {
    probe: &'a Probe,
    took: Option<Duration>,
}

impl Ticket<'_> {
    /// The driver took `time` to make it from its blob (`None`: without one).
    pub(super) fn took(mut self, time: Option<Duration>) {
        self.took = time;
    }
}

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        let mut state = self.probe.lock();
        state.back += 1;
        state.loaded += usize::from(self.took.is_some());
        state.slow += usize::from(self.took.is_some_and(|t| t >= SLOW));
        if state.back == SAMPLE {
            state.decide();
            self.probe.told.notify_all();
        }
    }
}

impl Probe {
    pub(super) const fn new() -> Probe {
        Probe {
            state: Mutex::new(State {
                begun: false,
                file: None,
                note: None,
                given: 0,
                back: 0,
                loaded: 0,
                slow: 0,
                again: None,
            }),
            told: Condvar::new(),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// For the next pipeline made only for its blob, the note in `folder`
    /// (the blobs'): past the sample, waits for it. Those that wait are
    /// given out after the whole sample was, and each of it comes back
    /// ([`Ticket`]'s drop).
    pub(super) fn ask(&self, folder: impl FnOnce() -> Option<PathBuf>) -> Answer<'_> {
        let mut state = self.lock();
        if !state.begun {
            state.begun = true;
            state.file = folder().map(|folder| folder.join(FILE));
            state.note = Note::read(&state.file);
            if state.note == Some(Note::Making) {
                tracing::info!(
                    "pipeline blobs: the last start was making every pipeline again: going on with it"
                );
                state.again = Some(true);
            }
        }
        if state.again.is_none() && state.given < SAMPLE {
            state.given += 1;
            return Answer::Try(Ticket {
                probe: self,
                took: None,
            });
        }
        while state.again.is_none() {
            state = self.told.wait(state).unwrap_or_else(|e| e.into_inner());
        }
        if state.again == Some(true) {
            Answer::MakeAgain
        } else {
            Answer::PassOver
        }
    }

    /// Every pipeline queued before the title gets its input is made.
    pub(super) fn all_made(&self) {
        let mut state = self.lock();
        if state.again == Some(true) && state.note == Some(Note::Making) {
            state.set(Some(Note::Made));
        }
    }
}

/// This start's.
pub(super) static PROBE: Probe = Probe::new();

#[cfg(test)]
mod tests {
    use super::*;

    const FAST: Option<Duration> = Some(Duration::from_micros(400));
    const COMPILED: Option<Duration> = Some(Duration::from_millis(900));

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Scratch {
            let dir = std::env::temp_dir()
                .join(format!("larp-driver-cache-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }

        /// A start whose sample takes `times`: whether the rest is passed
        /// over, and how many of the sample it took to know.
        fn start(
            &self,
            times: impl IntoIterator<Item = Option<Duration>>,
            to_the_end: bool,
        ) -> (bool, usize) {
            let probe = Probe::new();
            let mut tried = 0;
            let mut times = times.into_iter();
            let passed = loop {
                match probe.ask(|| Some(self.0.clone())) {
                    Answer::Try(ticket) => {
                        ticket.took(times.next().expect("the sample did not end"))
                    }
                    Answer::PassOver => break true,
                    Answer::MakeAgain => break false,
                }
                tried += 1;
            };
            if to_the_end {
                probe.all_made();
            }
            (passed, tried)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn blobs_the_driver_makes_at_once_are_passed_over() {
        let folder = Scratch::new("fast");
        assert_eq!(folder.start([FAST; SAMPLE], true), (true, SAMPLE));
        // A few are slow with the code there too: a cold disk, a busy start.
        assert!(
            folder
                .start(
                    (0..SAMPLE).map(|i| if i % 3 == 0 { COMPILED } else { FAST }),
                    true
                )
                .0
        );
        assert!(
            std::fs::read_dir(&folder.0).unwrap().next().is_none(),
            "nothing to say leaves no note"
        );
    }

    #[test]
    fn blobs_the_driver_compiles_again_are_all_made() {
        assert_eq!(
            Scratch::new("slow").start([COMPILED; SAMPLE], true),
            (false, SAMPLE)
        );
        assert!(
            !Scratch::new("mixed")
                .start(
                    (0..SAMPLE).map(|i| if i % 3 == 0 { FAST } else { COMPILED }),
                    true
                )
                .0
        );
    }

    /// A first start: there are no blobs, so nothing to learn, and passing
    /// over is what it was (none is on disk).
    #[test]
    fn a_start_without_blobs_learns_nothing() {
        let folder = Scratch::new("first");
        assert!(folder.start([None; SAMPLE], true).0);
        assert!(
            folder
                .start(
                    (0..SAMPLE).map(|i| if i < ENOUGH - 1 { COMPILED } else { None }),
                    true
                )
                .0
        );
    }

    /// Closed before it ended: the sample, made first, would be fast now and
    /// the rest not.
    #[test]
    fn an_interrupted_one_goes_on_at_the_next_start() {
        let folder = Scratch::new("interrupted");
        assert!(!folder.start([COMPILED; SAMPLE], false).0);
        assert_eq!(folder.start([FAST; SAMPLE], true), (false, 0));
        assert_eq!(folder.start([FAST; SAMPLE], true), (true, SAMPLE));
        assert!(
            std::fs::read_dir(&folder.0).unwrap().next().is_none(),
            "the code was there: the note is gone"
        );
    }

    /// A cache that cannot hold it all would have every start last as long
    /// as the first.
    #[test]
    fn it_is_not_made_again_start_after_start() {
        let folder = Scratch::new("small");
        assert!(!folder.start([COMPILED; SAMPLE], true).0);
        assert!(folder.start([COMPILED; SAMPLE], true).0);
        assert!(folder.start([COMPILED; SAMPLE], true).0);
        // Once the code was found there, a later loss is made good again.
        assert!(folder.start([FAST; SAMPLE], true).0);
        assert!(!folder.start([COMPILED; SAMPLE], true).0);
    }

    /// The others wait for the sample, whoever makes it, and one whose maker
    /// never said how long it took does not hold them.
    #[test]
    fn the_others_wait_for_the_sample() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let probe = Probe::new();
        let (tried, again) = (AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|s| {
            for _ in 0..12 {
                s.spawn(|| {
                    for _ in 0..50 {
                        match probe.ask(|| None) {
                            Answer::Try(ticket) => {
                                std::thread::sleep(Duration::from_millis(2));
                                if tried.fetch_add(1, Ordering::Relaxed) % 4 == 0 {
                                    drop(ticket);
                                } else {
                                    ticket.took(COMPILED);
                                }
                            }
                            Answer::MakeAgain => {
                                assert_eq!(tried.load(Ordering::Relaxed), SAMPLE);
                                again.fetch_add(1, Ordering::Relaxed);
                            }
                            Answer::PassOver => panic!("passed over"),
                        }
                    }
                });
            }
        });
        assert_eq!(again.into_inner(), 12 * 50 - SAMPLE);
    }
}
