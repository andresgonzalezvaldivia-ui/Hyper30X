//! While a game runs, what the launcher hears though its window is not in
//! front: the controller's centre button (or Back + Start held), the guide's
//! and the capture's keys, the controller coming and going and its battery
//! running low, and — while the overlay over the game takes input — the
//! navigation keys and the controller's presses.
//!
//! Two threads: one reads the controller 60 times a second; the other owns
//! the keys (`RegisterHotKey`, bound to it: no key is read in a loop).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use eframe::egui;

use super::gamepad::{self, Battery, Hold, Pad, Press};
use crate::consola::PadPrefs;

/// What was heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Global {
    /// Open or close the guide.
    Guide,
    /// Take a capture.
    Capture,
    /// A press for the overlay, while it takes input.
    Press(Press),
    PadOn,
    PadOff,
    BatteryLow,
    /// This key is taken by another program: it cannot be the guide's or
    /// the capture's.
    KeyTaken(u8),
}

/// The keys taken while the overlay takes input (virtual-key codes), and
/// the press each is.
const NAVIGATION: [(u32, Press); 11] = [
    (0x26, Press::Up),
    (0x28, Press::Down),
    (0x25, Press::Left),
    (0x27, Press::Right),
    (0x0D, Press::Accept),
    (0x1B, Press::Back),
    (0x08, Press::Back),
    (0x21, Press::Lb),
    (0x22, Press::Rb),
    (0x09, Press::Menu),
    (0x2E, Press::Y),
];
const GUIDE_ID: i32 = 1;
const CAPTURE_ID: i32 = 2;
const NAVIGATION_ID: i32 = 10;
/// `WM_APP + 1`: the keys thread takes (1) or lets go of (0) the
/// navigation keys.
const WM_NAVIGATION: u32 = 0x8001;
/// How often the controller is read.
const TICK: Duration = Duration::from_millis(16);

/// Whether a battery going from `before` to `now` is news: it just got low.
pub fn battery_notice(before: Option<Battery>, now: Option<Battery>) -> bool {
    let low = |b: Option<Battery>| matches!(b, Some(Battery::Low | Battery::Empty));
    low(now) && !low(before)
}

/// The two threads while a game runs; dropped when it ends.
pub struct GlobalInput {
    stop: Arc<AtomicBool>,
    /// The controller's presses go to the overlay.
    navigation: Arc<AtomicBool>,
    heard: Receiver<Global>,
    /// The keys thread, to tell it things.
    keys_thread: Option<u32>,
}

impl GlobalInput {
    /// Starts listening, as `prefs` say; `own_keys` are the engine's own
    /// (left to it).
    pub fn start(ctx: &egui::Context, prefs: &PadPrefs, own_keys: &[u8]) -> GlobalInput {
        let stop = Arc::new(AtomicBool::new(false));
        let navigation = Arc::new(AtomicBool::new(false));
        let (tell, heard) = channel();
        {
            let (stop, navigation, tell, ctx) =
                (stop.clone(), navigation.clone(), tell.clone(), ctx.clone());
            let (button, combo) = (prefs.guia_boton_central, prefs.guia_atras_menu);
            let _ = std::thread::Builder::new()
                .name("hyper30x-mando".into())
                .spawn(move || pad_thread(&stop, &navigation, button, combo, &tell, &ctx));
        }
        let keys_thread = start_keys_thread(hotkeys(prefs, own_keys), tell, ctx.clone());
        GlobalInput {
            stop,
            navigation,
            heard,
            keys_thread,
        }
    }

    /// What was heard since the last call.
    pub fn take(&self) -> Vec<Global> {
        self.heard.try_iter().collect()
    }

    /// The overlay takes input (or not): the navigation keys are taken
    /// from everything else, and the controller's presses come here.
    pub fn set_navigation(&self, on: bool) {
        if self.navigation.swap(on, Ordering::Relaxed) != on
            && let Some(thread) = self.keys_thread
        {
            post(thread, WM_NAVIGATION, usize::from(on));
        }
    }
}

impl Drop for GlobalInput {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.keys_thread {
            // WM_QUIT.
            post(thread, 0x0012, 0);
        }
    }
}

/// The guide's and the capture's hotkeys (id, key), but for the keys the
/// engine uses itself.
fn hotkeys(prefs: &PadPrefs, own_keys: &[u8]) -> Vec<(i32, u8)> {
    [
        (GUIDE_ID, prefs.tecla_guia),
        (CAPTURE_ID, prefs.tecla_captura),
    ]
    .into_iter()
    .filter(|(_, vk)| !own_keys.contains(vk))
    .collect()
}

/// Reads the controller until told to stop.
fn pad_thread(
    stop: &AtomicBool,
    navigation: &AtomicBool,
    button: bool,
    combo: bool,
    tell: &Sender<Global>,
    ctx: &egui::Context,
) {
    let mut pad = Pad::default();
    let mut hold = Hold::default();
    let mut was_connected: Option<bool> = None;
    let mut battery_before = None;
    while !stop.load(Ordering::Relaxed) {
        let mut heard = Vec::new();
        let presses = pad.poll();
        let down = pad.held();
        if button && presses.contains(&Press::Guide) {
            heard.push(Global::Guide);
        }
        let both = gamepad::START | gamepad::BACK;
        if combo && hold.update(down & both == both, Instant::now()) {
            heard.push(Global::Guide);
        }
        if navigation.load(Ordering::Relaxed) {
            heard.extend(
                presses
                    .iter()
                    .filter(|p| **p != Press::Guide)
                    .map(|&p| Global::Press(p)),
            );
        }
        let connected = pad.connected();
        if let Some(was) = was_connected
            && was != connected
        {
            heard.push(if connected {
                Global::PadOn
            } else {
                Global::PadOff
            });
        }
        was_connected = Some(connected);
        let battery = pad.battery();
        if battery_notice(battery_before, battery) {
            heard.push(Global::BatteryLow);
        }
        battery_before = battery;
        if !heard.is_empty() {
            for item in heard {
                let _ = tell.send(item);
            }
            ctx.request_repaint();
        }
        std::thread::sleep(TICK);
    }
}

/// Tells thread `thread` `message` with `value`.
#[cfg(windows)]
fn post(thread: u32, message: u32, value: usize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW;
    // SAFETY: a plain call; a thread that is gone makes it fail.
    unsafe { PostThreadMessageW(thread, message, value, 0) };
}

#[cfg(not(windows))]
fn post(_thread: u32, _message: u32, _value: usize) {}

/// Starts the keys thread; its id, once its message queue is there.
#[cfg(windows)]
fn start_keys_thread(
    hotkeys: Vec<(i32, u8)>,
    tell: Sender<Global>,
    ctx: egui::Context,
) -> Option<u32> {
    let (id_tell, id) = channel();
    std::thread::Builder::new()
        .name("hyper30x-teclas".into())
        .spawn(move || keys_thread(&hotkeys, &tell, &ctx, &id_tell))
        .ok()?;
    id.recv_timeout(Duration::from_secs(2)).ok()
}

#[cfg(not(windows))]
fn start_keys_thread(
    _hotkeys: Vec<(i32, u8)>,
    _tell: Sender<Global>,
    _ctx: egui::Context,
) -> Option<u32> {
    None
}

/// The guide's and the capture's keys, and the navigation keys while the
/// overlay takes input: each a hotkey of this thread's.
#[cfg(windows)]
fn keys_thread(
    hotkeys: &[(i32, u8)],
    tell: &Sender<Global>,
    ctx: &egui::Context,
    id: &Sender<u32>,
) {
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, WM_HOTKEY,
    };
    // SAFETY: a plain structure the calls fill in.
    let mut message: MSG = unsafe { std::mem::zeroed() };
    // SAFETY: making this thread's message queue before its id is told.
    unsafe { PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_NOREMOVE) };
    // SAFETY: a plain query.
    let _ = id.send(unsafe { GetCurrentThreadId() });
    for &(hotkey, vk) in hotkeys {
        // SAFETY: a hotkey of this thread's, no window.
        if unsafe { RegisterHotKey(std::ptr::null_mut(), hotkey, MOD_NOREPEAT, u32::from(vk)) } == 0
        {
            let _ = tell.send(Global::KeyTaken(vk));
        }
    }
    let mut navigating = false;
    // SAFETY: room for the message; this thread's own queue.
    while unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) } > 0 {
        let heard = match message.message {
            WM_HOTKEY => match message.wParam as i32 {
                GUIDE_ID => Some(Global::Guide),
                CAPTURE_ID => Some(Global::Capture),
                id => NAVIGATION
                    .get((id - NAVIGATION_ID) as usize)
                    .map(|&(_, press)| Global::Press(press)),
            },
            WM_NAVIGATION => {
                let on = message.wParam != 0;
                if on != navigating {
                    navigating = on;
                    for (i, &(vk, _)) in NAVIGATION.iter().enumerate() {
                        let hotkey = NAVIGATION_ID + i as i32;
                        // SAFETY: hotkeys of this thread's, no window; a key
                        // another program holds just stays its.
                        unsafe {
                            if on {
                                RegisterHotKey(std::ptr::null_mut(), hotkey, 0, vk);
                            } else {
                                UnregisterHotKey(std::ptr::null_mut(), hotkey);
                            }
                        }
                    }
                }
                None
            }
            _ => None,
        };
        if let Some(heard) = heard {
            let _ = tell.send(heard);
            ctx.request_repaint();
        }
    }
    // SAFETY: this thread's hotkeys, let go as it ends.
    unsafe {
        for hotkey in [GUIDE_ID, CAPTURE_ID]
            .into_iter()
            .chain((0..NAVIGATION.len() as i32).map(|i| NAVIGATION_ID + i))
        {
            UnregisterHotKey(std::ptr::null_mut(), hotkey);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_low_battery_is_told_once() {
        assert!(!battery_notice(None, Some(Battery::Full)));
        assert!(battery_notice(Some(Battery::Full), Some(Battery::Low)));
        assert!(!battery_notice(Some(Battery::Low), Some(Battery::Low)));
        assert!(!battery_notice(Some(Battery::Low), Some(Battery::Empty)));
        assert!(battery_notice(Some(Battery::Medium), Some(Battery::Empty)));
        assert!(!battery_notice(Some(Battery::Low), Some(Battery::Wired)));
        assert!(battery_notice(None, Some(Battery::Low)));
    }

    #[test]
    fn an_engines_own_key_is_left_to_it() {
        let prefs = PadPrefs::default();
        assert_eq!(hotkeys(&prefs, &[]), [(GUIDE_ID, 0x70), (CAPTURE_ID, 0x7B)]);
        // VIctory-NVIDIA's menu is F1.
        assert_eq!(hotkeys(&prefs, &[0x70]), [(CAPTURE_ID, 0x7B)]);
    }

    #[test]
    fn every_navigation_key_is_its_own() {
        let mut keys: Vec<u32> = NAVIGATION.iter().map(|k| k.0).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), NAVIGATION.len());
        // F1 to F12 stay free for the guide's and the capture's keys.
        assert!(keys.iter().all(|k| !(0x70..=0x7B).contains(k)));
    }
}
