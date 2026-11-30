//! Hyper30X: keyboard and mouse drive the stand-in pad with GTA V's PC
//! keys, translated to the buttons GTA V uses on an Xbox pad. Active only
//! while no XInput pad is connected.
//!
//! The actions and their keys are `hyper30x_core::keys`; the user changes
//! them in the launcher (`[teclas]` of `hyper30x.toml`). Here each action
//! gets what it does on the pad ([`OUTPUTS`]).
//!
//! Two sets, as in GTA V: on foot and in a vehicle. Entering or leaving a
//! vehicle (`F`) flips between them; `cambiar_modo` (`F2`) flips without
//! pressing anything on the pad, for when the guess went wrong (no vehicle
//! near, a cutscene took you out).
//!
//! Mouse: `HYPER30X_MOUSE_SENS` (else `[raton].sensibilidad`, default 1.0)
//! scales it, `HYPER30X_INVERT_Y=1` (else `[raton].invertir_y`) inverts it.

pub(super) use hyper30x_core::keys::vk;
use hyper30x_core::keys::{Bindings, Group};

use super::{
    A, B, DOWN, KeyState, LEFT, LEFT_SHOULDER, LEFT_STICK, MENU, PadState, RIGHT, RIGHT_SHOULDER,
    RIGHT_STICK, UP, VIEW, X, Y,
};

/// Mouse since the last poll: movement in pixels, buttons held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Mouse {
    pub dx: f32,
    pub dy: f32,
    pub left: bool,
    pub right: bool,
    pub middle: bool,
    pub x1: bool,
    pub x2: bool,
}

/// What an action does on the pad.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Out {
    Buttons(u32),
    /// The left stick's x or y.
    StickX(f32),
    StickY(f32),
    LeftTrigger,
    RightTrigger,
    /// Nothing on the pad (flipping the set, letting the mouse go).
    Nothing,
}

/// What each action does: GTA V's pad layout.
const OUTPUTS: &[(&str, Out)] = &[
    ("avanzar", Out::StickY(1.0)),
    ("retroceder", Out::StickY(-1.0)),
    ("izquierda", Out::StickX(-1.0)),
    ("derecha", Out::StickX(1.0)),
    ("disparar", Out::RightTrigger),
    ("apuntar", Out::LeftTrigger),
    ("correr", Out::Buttons(A)),
    ("saltar", Out::Buttons(X)),
    ("recargar", Out::Buttons(B)),
    ("subir", Out::Buttons(Y)),
    ("cubrirse", Out::Buttons(RIGHT_SHOULDER)),
    ("sigilo", Out::Buttons(LEFT_STICK)),
    ("mirar_atras", Out::Buttons(RIGHT_STICK)),
    ("interactuar", Out::Buttons(RIGHT)),
    ("radar", Out::Buttons(DOWN)),
    ("acelerar", Out::RightTrigger),
    ("frenar", Out::LeftTrigger),
    ("girar_izquierda", Out::StickX(-1.0)),
    ("girar_derecha", Out::StickX(1.0)),
    ("freno_mano", Out::Buttons(RIGHT_SHOULDER)),
    ("impulso", Out::Buttons(A)),
    ("camara_cine", Out::Buttons(B)),
    ("bajar", Out::Buttons(Y)),
    ("claxon", Out::Buttons(LEFT_STICK)),
    ("luces", Out::Buttons(RIGHT)),
    ("radio", Out::Buttons(LEFT)),
    ("mirar_atras_vehiculo", Out::Buttons(RIGHT_STICK)),
    ("disparar_vehiculo", Out::Buttons(RIGHT_SHOULDER)),
    ("apuntar_vehiculo", Out::Buttons(LEFT_SHOULDER)),
    ("habilidad", Out::Buttons(LEFT_STICK | RIGHT_STICK)),
    ("pausa", Out::Buttons(MENU)),
    ("pausa_p", Out::Buttons(MENU)),
    ("mapa", Out::Buttons(MENU)),
    ("camara", Out::Buttons(VIEW)),
    ("armas", Out::Buttons(LEFT_SHOULDER)),
    ("telefono", Out::Buttons(UP)),
    ("abajo", Out::Buttons(DOWN)),
    ("izquierda_menu", Out::Buttons(LEFT)),
    ("derecha_menu", Out::Buttons(RIGHT)),
    ("aceptar", Out::Buttons(A)),
    ("volver", Out::Buttons(B)),
    ("mirar_atras_raton", Out::Buttons(RIGHT_STICK)),
    ("cambiar_modo", Out::Nothing),
    ("soltar_raton", Out::Nothing),
];

/// The actions that flip on foot / vehicle when pressed.
const FLIPS: [&str; 3] = ["subir", "bajar", "cambiar_modo"];

/// Pixels a poll (8 ms) for a full stick at sensitivity 1.
const FULL_STICK_PIXELS: f32 = 12.0;
/// Share of the new mouse reading taken each poll; smooths the 8 ms steps.
const SMOOTHING: f32 = 0.5;

pub(super) struct Controls {
    pub vehicle: bool,
    /// Every action: its group, key and what it does.
    active: Vec<(Group, u8, Out)>,
    /// The keys that flip the set, with their groups.
    flips: Vec<(Group, u8)>,
    flip_held: bool,
    /// The key that lets the mouse go (read by the hub).
    pub release: u8,
    look: (f32, f32),
    sensitivity: f32,
    invert_y: bool,
}

impl Default for Controls {
    fn default() -> Self {
        Controls::new(1.0, false)
    }
}

impl Controls {
    /// GTA V's keys.
    pub fn new(sensitivity: f32, invert_y: bool) -> Self {
        Controls::with(&Bindings::default(), sensitivity, invert_y)
    }

    pub fn with(bindings: &Bindings, sensitivity: f32, invert_y: bool) -> Self {
        let output = |id: &str| {
            OUTPUTS
                .iter()
                .find(|(o, _)| *o == id)
                .map_or(Out::Nothing, |&(_, out)| out)
        };
        Controls {
            vehicle: false,
            active: bindings
                .iter()
                .map(|(action, key)| (action.group, key, output(action.id)))
                .collect(),
            flips: bindings
                .iter()
                .filter(|(action, _)| FLIPS.contains(&action.id))
                .map(|(action, key)| (action.group, key))
                .collect(),
            flip_held: false,
            release: bindings.get("soltar_raton").unwrap_or(vk::LMENU),
            look: (0.0, 0.0),
            sensitivity,
            invert_y,
        }
    }

    /// The user's keys and mouse settings (`hyper30x.toml`, the environment).
    pub fn load() -> Self {
        let config = hyper30x_core::Config::load().unwrap_or_else(|e| {
            tracing::warn!("Hyper30X: no pude leer la configuracion ({e:#}); teclas de GTA V");
            hyper30x_core::Config::default()
        });
        let (bindings, warnings) = Bindings::from_table(&config.keys);
        for warning in warnings {
            tracing::warn!("Hyper30X: {warning}");
        }
        let changed = bindings.iter().filter(|(a, key)| a.default != *key).count();
        let sensitivity = std::env::var("HYPER30X_MOUSE_SENS")
            .ok()
            .and_then(|v| v.trim().parse::<f32>().ok())
            .or(config.mouse_sensitivity)
            .filter(|s| s.is_finite() && *s > 0.0)
            .unwrap_or(1.0);
        let invert_y = match std::env::var("HYPER30X_INVERT_Y") {
            Ok(v) => v.trim() == "1",
            Err(_) => config.invert_y.unwrap_or(false),
        };
        tracing::info!(
            changed,
            sensitivity,
            invert_y,
            "Hyper30X: teclas de GTA V{}",
            if changed > 0 {
                ", con cambios tuyos"
            } else {
                ""
            }
        );
        Controls::with(&bindings, sensitivity, invert_y)
    }

    /// The stand-in pad for these keys and mouse; flips the set when a flip
    /// key goes down.
    pub fn pad(&mut self, keys: &[KeyState], mouse: Mouse) -> PadState {
        let held = |key: u8| match key {
            vk::MOUSE_LEFT => mouse.left,
            vk::MOUSE_RIGHT => mouse.right,
            vk::MOUSE_MIDDLE => mouse.middle,
            vk::MOUSE_X1 => mouse.x1,
            vk::MOUSE_X2 => mouse.x2,
            _ => keys.iter().any(|k| k.virtual_key == key),
        };
        let in_play = |vehicle: bool, group: Group| {
            group == Group::Always
                || group
                    == if vehicle {
                        Group::Vehicle
                    } else {
                        Group::OnFoot
                    }
        };

        let flip = self
            .flips
            .iter()
            .any(|&(group, key)| in_play(self.vehicle, group) && held(key));
        if flip && !self.flip_held {
            self.vehicle = !self.vehicle;
            tracing::info!(
                "Hyper30X: controles {}",
                if self.vehicle { "de vehiculo" } else { "a pie" }
            );
        }
        self.flip_held = flip;

        let scale = self.sensitivity / FULL_STICK_PIXELS;
        let target = (
            (mouse.dx * scale).clamp(-1.0, 1.0),
            (-mouse.dy * scale * if self.invert_y { -1.0 } else { 1.0 }).clamp(-1.0, 1.0),
        );
        let ease = |old: f32, new: f32| {
            let v = old + (new - old) * SMOOTHING;
            if v.abs() < 0.01 { 0.0 } else { v }
        };
        self.look = (ease(self.look.0, target.0), ease(self.look.1, target.1));

        let mut pad = PadState {
            right_x: self.look.0,
            right_y: self.look.1,
            ..Default::default()
        };
        let (mut x, mut y) = (0.0f32, 0.0f32);
        for &(group, key, out) in &self.active {
            if !in_play(self.vehicle, group) || !held(key) {
                continue;
            }
            match out {
                Out::Buttons(bits) => pad.buttons |= bits,
                Out::StickX(v) => x += v,
                Out::StickY(v) => y += v,
                Out::LeftTrigger => pad.left_trigger = 1.0,
                Out::RightTrigger => pad.right_trigger = 1.0,
                Out::Nothing => {}
            }
        }
        pad.left_x = x.clamp(-1.0, 1.0);
        pad.left_y = y.clamp(-1.0, 1.0);
        pad
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(list: &[u8]) -> Vec<KeyState> {
        list.iter()
            .map(|&virtual_key| KeyState {
                virtual_key,
                ..Default::default()
            })
            .collect()
    }

    #[test]
    fn every_action_does_something_named() {
        for action in hyper30x_core::keys::ACTIONS {
            assert!(
                OUTPUTS.iter().any(|(id, _)| *id == action.id),
                "{} has no output",
                action.id
            );
        }
        for (id, _) in OUTPUTS {
            assert!(hyper30x_core::keys::find(id).is_some(), "{id} is no action");
        }
        for id in FLIPS {
            assert!(hyper30x_core::keys::find(id).is_some(), "{id} is no action");
        }
    }

    #[test]
    fn on_foot_is_gta_v_pc() {
        let mut c = Controls::default();
        let pad = c.pad(
            &keys(&[b'W', b'D', vk::LSHIFT, vk::SPACE, b'R']),
            Mouse {
                left: true,
                right: true,
                ..Default::default()
            },
        );
        assert_eq!(pad.buttons, A | X | B);
        assert_eq!((pad.left_x, pad.left_y), (1.0, 1.0));
        assert_eq!((pad.left_trigger, pad.right_trigger), (1.0, 1.0));
        assert!(!c.vehicle);
    }

    #[test]
    fn f_enters_the_vehicle_set_once_per_press() {
        let mut c = Controls::default();
        let pad = c.pad(&keys(b"F"), Mouse::default());
        assert_eq!(pad.buttons, Y);
        assert!(c.vehicle);
        // Still held: no second flip.
        c.pad(&keys(b"F"), Mouse::default());
        assert!(c.vehicle);
        c.pad(&[], Mouse::default());

        let pad = c.pad(&keys(&[b'W', b'A', vk::SPACE]), Mouse::default());
        assert_eq!((pad.right_trigger, pad.left_trigger), (1.0, 0.0));
        assert_eq!((pad.left_x, pad.left_y), (-1.0, 0.0));
        assert_eq!(pad.buttons, RIGHT_SHOULDER);

        // F2 flips back without pressing Y.
        let pad = c.pad(&keys(&[vk::F2]), Mouse::default());
        assert_eq!(pad.buttons, 0);
        assert!(!c.vehicle);
    }

    #[test]
    fn the_mouse_is_the_right_stick() {
        let mut c = Controls::new(1.0, false);
        let mut pad = PadState::default();
        for _ in 0..20 {
            pad = c.pad(
                &[],
                Mouse {
                    dx: 100.0,
                    dy: -100.0,
                    ..Default::default()
                },
            );
        }
        assert!(pad.right_x > 0.99 && pad.right_y > 0.99);
        for _ in 0..20 {
            pad = c.pad(&[], Mouse::default());
        }
        assert_eq!((pad.right_x, pad.right_y), (0.0, 0.0));

        let mut inverted = Controls::new(1.0, true);
        for _ in 0..20 {
            pad = inverted.pad(
                &[],
                Mouse {
                    dy: -100.0,
                    ..Default::default()
                },
            );
        }
        assert!(pad.right_y < -0.99);
    }

    #[test]
    fn the_rest_of_gta_v_pc() {
        let mut c = Controls::default();
        let caps = keys(&[vk::CAPITAL]);
        assert_eq!(
            c.pad(&caps, Mouse::default()).buttons,
            LEFT_STICK | RIGHT_STICK
        );
        assert_eq!(c.pad(&keys(b"Z"), Mouse::default()).buttons, DOWN);
        c.pad(&keys(&[vk::F2]), Mouse::default());
        assert!(c.vehicle);
        assert_eq!(c.pad(&keys(b"R"), Mouse::default()).buttons, B);
        assert_eq!(c.pad(&keys(&[vk::LSHIFT]), Mouse::default()).buttons, A);
        assert_eq!(
            c.pad(&caps, Mouse::default()).buttons,
            LEFT_STICK | RIGHT_STICK
        );
        let middle = Mouse {
            middle: true,
            ..Default::default()
        };
        assert_eq!(c.pad(&[], middle).buttons, RIGHT_STICK);
    }

    #[test]
    fn menus_work_in_both_sets() {
        let mut c = Controls::default();
        let menu = keys(&[vk::ESC, vk::ENTER, vk::UP, vk::TAB]);
        assert_eq!(
            c.pad(&menu, Mouse::default()).buttons,
            MENU | A | UP | LEFT_SHOULDER
        );
        c.pad(&keys(&[vk::F2]), Mouse::default());
        assert_eq!(
            c.pad(&menu, Mouse::default()).buttons,
            MENU | A | UP | LEFT_SHOULDER
        );
    }

    #[test]
    fn the_users_keys_win() {
        let mut bindings = Bindings::default();
        bindings.set("saltar", b'X');
        bindings.set("disparar", vk::MOUSE_X1);
        bindings.set("bajar", b'G');
        bindings.set("soltar_raton", vk::F2 + 1);
        let mut c = Controls::with(&bindings, 1.0, false);
        assert_eq!(c.release, vk::F2 + 1);
        assert_eq!(c.pad(&keys(&[vk::SPACE]), Mouse::default()).buttons, 0);
        assert_eq!(c.pad(&keys(b"X"), Mouse::default()).buttons, X);
        let side = Mouse {
            x1: true,
            ..Default::default()
        };
        assert_eq!(c.pad(&[], side).right_trigger, 1.0);
        // F gets in, but only G gets out now.
        c.pad(&keys(b"F"), Mouse::default());
        assert!(c.vehicle);
        c.pad(&[], Mouse::default());
        c.pad(&keys(b"F"), Mouse::default());
        assert!(c.vehicle);
        c.pad(&keys(b"G"), Mouse::default());
        assert!(!c.vehicle);
    }

    /// The launcher lists the keys by the control of the pad each action
    /// works (`hyper30x_core::keys::Pad`): what it shows must be what is
    /// done here.
    #[test]
    fn the_launcher_shows_each_action_on_the_control_it_works() {
        use hyper30x_core::keys::{ACTIONS, Pad};
        for action in ACTIONS {
            let out = OUTPUTS
                .iter()
                .find(|(id, _)| *id == action.id)
                .map_or(Out::Nothing, |&(_, out)| out);
            let pad = match out {
                Out::Buttons(b) if b == A => Pad::A,
                Out::Buttons(b) if b == B => Pad::B,
                Out::Buttons(b) if b == X => Pad::X,
                Out::Buttons(b) if b == Y => Pad::Y,
                Out::Buttons(b) if b == LEFT_SHOULDER => Pad::LeftBumper,
                Out::Buttons(b) if b == RIGHT_SHOULDER => Pad::RightBumper,
                Out::Buttons(b) if b == UP => Pad::Up,
                Out::Buttons(b) if b == DOWN => Pad::Down,
                Out::Buttons(b) if b == LEFT => Pad::Left,
                Out::Buttons(b) if b == RIGHT => Pad::Right,
                Out::Buttons(b) if b == LEFT_STICK => Pad::LeftStickClick,
                Out::Buttons(b) if b == RIGHT_STICK => Pad::RightStickClick,
                Out::Buttons(b) if b == LEFT_STICK | RIGHT_STICK => Pad::BothStickClicks,
                Out::Buttons(b) if b == VIEW => Pad::View,
                Out::Buttons(b) if b == MENU => Pad::Menu,
                Out::Buttons(b) => panic!("{}: buttons {b:#x} the launcher has no control for", action.id),
                Out::StickY(v) if v > 0.0 => Pad::StickUp,
                Out::StickY(_) => Pad::StickDown,
                Out::StickX(v) if v > 0.0 => Pad::StickRight,
                Out::StickX(_) => Pad::StickLeft,
                Out::LeftTrigger => Pad::LeftTrigger,
                Out::RightTrigger => Pad::RightTrigger,
                Out::Nothing => Pad::Own,
            };
            assert_eq!(action.pad, pad, "{}", action.id);
        }
    }
}
