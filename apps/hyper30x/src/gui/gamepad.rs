//! The first connected controller, for Big Picture: what was pressed since
//! the last look, the left stick counting as the cross, and a held
//! direction repeating like a held key.
//!
//! Asking XInput about a slot with nothing in it is slow (it looks for the
//! device each time), so with no controller the slots are asked once a
//! second, and with one only its own slot is.
//!
//! The centre button (the guide) is not in `XInputGetState`'s answer;
//! `XInputGetStateEx` (`xinput1_4.dll`'s ordinal 100) gives it, where there.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Up,
    Down,
    Left,
    Right,
    /// A.
    Accept,
    /// B.
    Back,
    /// Start, ☰.
    Menu,
    /// Back, ⧉.
    View,
    X,
    Y,
    Lb,
    Rb,
    /// The centre button.
    Guide,
}

const UP: u16 = 0x0001;
const DOWN: u16 = 0x0002;
const LEFT: u16 = 0x0004;
const RIGHT: u16 = 0x0008;
pub const START: u16 = 0x0010;
pub const BACK: u16 = 0x0020;
const LB: u16 = 0x0100;
const RB: u16 = 0x0200;
pub const GUIDE: u16 = 0x0400;
const A: u16 = 0x1000;
const B: u16 = 0x2000;
const X_BUTTON: u16 = 0x4000;
const Y_BUTTON: u16 = 0x8000;

/// Each button and what pressing it is.
const PRESSES: [(u16, Press); 13] = [
    (UP, Press::Up),
    (DOWN, Press::Down),
    (LEFT, Press::Left),
    (RIGHT, Press::Right),
    (A, Press::Accept),
    (B, Press::Back),
    (START, Press::Menu),
    (BACK, Press::View),
    (X_BUTTON, Press::X),
    (Y_BUTTON, Press::Y),
    (LB, Press::Lb),
    (RB, Press::Rb),
    (GUIDE, Press::Guide),
];

/// The buttons down in `now` that were up in `before`, as presses.
pub fn presses(before: u16, now: u16) -> Vec<Press> {
    let pressed = now & !before;
    PRESSES
        .iter()
        .filter(|&&(mask, _)| pressed & mask != 0)
        .map(|&(_, press)| press)
        .collect()
}

/// How long Back + Start are held to open the guide.
pub const HOLD: Duration = Duration::from_millis(600);

/// A combination held down: it fires once when it has lasted [`HOLD`], and
/// again only after it is let go.
#[derive(Debug, Default)]
pub struct Hold {
    since: Option<Instant>,
    fired: bool,
}

impl Hold {
    pub fn update(&mut self, down: bool, now: Instant) -> bool {
        if !down {
            self.since = None;
            self.fired = false;
            return false;
        }
        let since = *self.since.get_or_insert(now);
        if !self.fired && now.saturating_duration_since(since) >= HOLD {
            self.fired = true;
            return true;
        }
        false
    }
}

/// A controller's charge, or that it is plugged in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Battery {
    Wired,
    Empty,
    Low,
    Medium,
    Full,
}

/// How often the battery is asked about.
const BATTERY_EVERY: Duration = Duration::from_secs(5);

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
    /// The charge at the last look, and when that was.
    battery: Option<(Instant, Option<Battery>)>,
}

impl Pad {
    pub fn connected(&self) -> bool {
        self.slot.is_some()
    }

    /// The controller's charge as last asked (every few seconds by
    /// [`Pad::poll`]); `None` without one, or when it does not say.
    pub fn battery(&self) -> Option<Battery> {
        self.battery.and_then(|(_, battery)| battery)
    }

    /// The buttons (and stick directions) down at the last [`Pad::poll`].
    pub fn held(&self) -> u16 {
        self.buttons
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
            self.battery = None;
            return Vec::new();
        };
        if let Some(slot) = self.slot
            && self
                .battery
                .is_none_or(|(at, _)| at.elapsed() >= BATTERY_EVERY)
        {
            self.battery = Some((Instant::now(), battery(slot)));
        }
        if std::mem::take(&mut self.fresh) {
            self.buttons = now;
            return Vec::new();
        }
        let mut out = presses(self.buttons, now);
        self.buttons = now;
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

/// `XInputGetStateEx`: `XInputGetState` with the centre button.
#[cfg(windows)]
type GetStateEx = unsafe extern "system" fn(
    u32,
    *mut windows_sys::Win32::UI::Input::XboxController::XINPUT_STATE,
) -> u32;

/// `XInputGetStateEx`, where `xinput1_4.dll` has it (ordinal 100).
#[cfg(windows)]
fn get_state_ex() -> Option<GetStateEx> {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    static EX: std::sync::OnceLock<Option<GetStateEx>> = std::sync::OnceLock::new();
    *EX.get_or_init(|| {
        let name: Vec<u16> = "xinput1_4.dll\0".encode_utf16().collect();
        // SAFETY: a system DLL by its name; ordinal 100 of xinput1_4 is
        // XInputGetStateEx, which takes XInputGetState's arguments.
        unsafe {
            let module = LoadLibraryW(name.as_ptr());
            if module.is_null() {
                return None;
            }
            let address = GetProcAddress(module, 100usize as *const u8)?;
            Some(std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                GetStateEx,
            >(address))
        }
    })
}

/// The charge of the controller in `slot`.
#[cfg(windows)]
fn battery(slot: u32) -> Option<Battery> {
    use windows_sys::Win32::UI::Input::XboxController::{
        BATTERY_DEVTYPE_GAMEPAD, BATTERY_LEVEL_EMPTY, BATTERY_LEVEL_LOW, BATTERY_LEVEL_MEDIUM,
        BATTERY_TYPE_DISCONNECTED, BATTERY_TYPE_WIRED, XINPUT_BATTERY_INFORMATION,
        XInputGetBatteryInformation,
    };
    // SAFETY: a plain structure the call fills in.
    let mut info: XINPUT_BATTERY_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out pointer.
    if unsafe { XInputGetBatteryInformation(slot, BATTERY_DEVTYPE_GAMEPAD, &mut info) } != 0 {
        return None;
    }
    Some(match (info.BatteryType, info.BatteryLevel) {
        (BATTERY_TYPE_DISCONNECTED, _) => return None,
        (BATTERY_TYPE_WIRED, _) => Battery::Wired,
        (_, BATTERY_LEVEL_EMPTY) => Battery::Empty,
        (_, BATTERY_LEVEL_LOW) => Battery::Low,
        (_, BATTERY_LEVEL_MEDIUM) => Battery::Medium,
        _ => Battery::Full,
    })
}

#[cfg(not(windows))]
fn battery(_slot: u32) -> Option<Battery> {
    None
}

/// The buttons of the controller in `slot`, the left stick past the dead
/// zone counted as the cross.
#[cfg(windows)]
fn state(slot: u32) -> Option<u16> {
    use windows_sys::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};
    // SAFETY: a plain structure the call fills in.
    let mut state: XINPUT_STATE = unsafe { std::mem::zeroed() };
    let answer = match get_state_ex() {
        // SAFETY: a valid out pointer; the function takes XInputGetState's
        // arguments.
        Some(ex) => unsafe { ex(slot, &mut state) },
        // SAFETY: a valid out pointer.
        None => unsafe { XInputGetState(slot, &mut state) },
    };
    if answer != 0 {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_is_menu_and_back_is_view_now() {
        assert_eq!(presses(0, START), [Press::Menu]);
        assert_eq!(presses(0, BACK), [Press::View]);
        assert_eq!(presses(0, A), [Press::Accept]);
        assert_eq!(presses(0, B), [Press::Back]);
    }

    #[test]
    fn guide_lb_rb_x_y_are_their_own_presses() {
        assert_eq!(presses(0, GUIDE), [Press::Guide]);
        assert_eq!(presses(0, LB), [Press::Lb]);
        assert_eq!(presses(0, RB), [Press::Rb]);
        assert_eq!(presses(0, X_BUTTON), [Press::X]);
        assert_eq!(presses(0, Y_BUTTON), [Press::Y]);
        // Held from before: no new press.
        assert!(presses(GUIDE, GUIDE).is_empty());
    }

    #[test]
    fn holding_view_and_menu_for_600_ms_opens_the_guide_once() {
        let mut hold = Hold::default();
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        assert!(!hold.update(true, t0));
        assert!(!hold.update(true, at(599)));
        assert!(hold.update(true, at(600)));
        assert!(!hold.update(true, at(2_000)));
        assert!(!hold.update(false, at(2_100)));
        assert!(!hold.update(true, at(3_000)));
        assert!(hold.update(true, at(3_600)));
    }
}
