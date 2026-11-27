//! The first connected controller, for Big Picture: what was pressed since
//! the last look, the left stick counting as the cross, and a held
//! direction repeating like a held key.
//!
//! Asking XInput about a slot with nothing in it is slow (it looks for the
//! device each time), so with no controller the slots are asked once a
//! second, and with one only its own slot is.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Up,
    Down,
    Left,
    Right,
    /// A (or Start).
    Accept,
    /// B (or Back).
    Back,
}

const UP: u16 = 0x0001;
const DOWN: u16 = 0x0002;
const LEFT: u16 = 0x0004;
const RIGHT: u16 = 0x0008;
const START: u16 = 0x0010;
const BACK: u16 = 0x0020;
const A: u16 = 0x1000;
const B: u16 = 0x2000;

/// How far the stick must go to count, of 32767.
const DEAD_ZONE: i16 = 16_000;
/// A held direction repeats after this, then every `REPEAT`.
const FIRST_REPEAT: Duration = Duration::from_millis(400);
const REPEAT: Duration = Duration::from_millis(120);
/// With no controller, how often the slots are asked again.
const RESCAN: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Pad {
    /// The slot of the controller in use.
    slot: Option<u32>,
    /// When to look for one again, with none.
    next_scan: Option<Instant>,
    /// The buttons (and stick directions) down at the last look.
    buttons: u16,
    /// The direction held, since when, and whether it repeated already.
    held: Option<(Press, Instant, bool)>,
    /// The next look only learns what is down: the window just got the
    /// focus back, and a button still down is not a new press.
    fresh: bool,
}

impl Pad {
    pub fn connected(&self) -> bool {
        self.slot.is_some()
    }

    /// The window lost the focus: what is down when it comes back is not
    /// pressed then.
    pub fn forget(&mut self) {
        self.fresh = true;
        self.held = None;
    }

    /// What was pressed since the last call.
    pub fn poll(&mut self) -> Vec<Press> {
        let Some(now) = self.read() else {
            self.buttons = 0;
            self.held = None;
            return Vec::new();
        };
        if std::mem::take(&mut self.fresh) {
            self.buttons = now;
            return Vec::new();
        }
        let pressed = now & !self.buttons;
        self.buttons = now;
        let mut out: Vec<Press> = [
            (UP, Press::Up),
            (DOWN, Press::Down),
            (LEFT, Press::Left),
            (RIGHT, Press::Right),
            (A | START, Press::Accept),
            (B | BACK, Press::Back),
        ]
        .into_iter()
        .filter(|&(mask, _)| pressed & mask != 0)
        .map(|(_, press)| press)
        .collect();
        let direction = [
            (UP, Press::Up),
            (DOWN, Press::Down),
            (LEFT, Press::Left),
            (RIGHT, Press::Right),
        ]
        .into_iter()
        .find(|&(mask, _)| now & mask != 0)
        .map(|(_, press)| press);
        self.held = match (direction, self.held) {
            (Some(dir), Some((was, since, repeating))) if dir == was => {
                let wait = if repeating { REPEAT } else { FIRST_REPEAT };
                if since.elapsed() >= wait {
                    out.push(dir);
                    Some((dir, Instant::now(), true))
                } else {
                    Some((was, since, repeating))
                }
            }
            (Some(dir), _) => Some((dir, Instant::now(), false)),
            (None, _) => None,
        };
        out
    }

    /// The buttons down now, the stick as the cross; `None` without a
    /// controller.
    fn read(&mut self) -> Option<u16> {
        if let Some(slot) = self.slot {
            if let Some(state) = state(slot) {
                return Some(state);
            }
            self.slot = None;
        }
        if self.next_scan.is_some_and(|at| Instant::now() < at) {
            return None;
        }
        self.next_scan = Some(Instant::now() + RESCAN);
        let (slot, state) = (0..4).find_map(|slot| Some((slot, state(slot)?)))?;
        self.slot = Some(slot);
        // A controller just connected: what is down is not a press.
        self.fresh = true;
        Some(state)
    }
}

/// The buttons of the controller in `slot`, the left stick past the dead
/// zone counted as the cross.
#[cfg(windows)]
fn state(slot: u32) -> Option<u16> {
    use windows_sys::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};
    // SAFETY: a plain structure the call fills in.
    let mut state: XINPUT_STATE = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer.
    if unsafe { XInputGetState(slot, &mut state) } != 0 {
        return None;
    }
    let pad = state.Gamepad;
    let mut buttons = pad.wButtons;
    if pad.sThumbLX < -DEAD_ZONE {
        buttons |= LEFT;
    }
    if pad.sThumbLX > DEAD_ZONE {
        buttons |= RIGHT;
    }
    if pad.sThumbLY > DEAD_ZONE {
        buttons |= UP;
    }
    if pad.sThumbLY < -DEAD_ZONE {
        buttons |= DOWN;
    }
    Some(buttons)
}

#[cfg(not(windows))]
fn state(_slot: u32) -> Option<u16> {
    None
}
