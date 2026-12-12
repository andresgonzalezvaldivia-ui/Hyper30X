//! The keys the player changed in Teclas (`[teclas]`), for the engines of
//! larp's family, which read theirs from a file: larp and MiniXS from
//! `controls.ini`, vodka from `bindings.ini`.
//!
//! Each keeps its authors' layout for the game, GTA V's keys on a PC, and
//! only what the player changed goes over it, by what it does in the game
//! and not by the button of the pad: larp's layout is for the game's
//! `Default` controls (A jumps, the left stick runs), vodka's for its
//! `Classic` ones (A runs, X jumps). The file is written when the player's
//! keys are not the ones it was written for, so that what they change in
//! the engine's own menu (F10) stays.

use std::path::{Path, PathBuf};

use hyper30x_core::keys::{self, Action, Bindings, Group, vk};

/// When a control of an engine's layout acts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    Any,
    OnFoot,
    Wheel,
}

/// A control of an engine's file and the keys its authors give it.
struct Control {
    name: &'static str,
    at: At,
    keys: &'static [u8],
}

struct Layout {
    /// The variable that names the file, and the file.
    variable: &'static str,
    file: &'static str,
    /// The line that says whose layout it is: the line, the player's, the
    /// engine's own.
    profile: Option<(&'static str, &'static str, &'static str)>,
    /// What the file says besides the keys, where it does not say it yet.
    settings: &'static [(&'static str, &'static str)],
    controls: &'static [Control],
    /// What each of the launcher's actions is: its control and the key of
    /// the layout it takes the place of (0: none, the control gets one more).
    actions: &'static [(&'static str, &'static str, u8)],
}

const SHIFT: u8 = 0x10;
const CTRL: u8 = 0x11;
const ALT: u8 = 0x12;

const fn any(name: &'static str, keys: &'static [u8]) -> Control {
    Control {
        name,
        at: At::Any,
        keys,
    }
}

const fn wheel(name: &'static str, keys: &'static [u8]) -> Control {
    Control {
        name,
        at: At::Wheel,
        keys,
    }
}

/// larp 1.3.1's Classic PC layout (`CLASSIC_PRESET`, its default).
static LARP: Layout = Layout {
    variable: "LARP_CONTROLS_INI",
    file: "controls.ini",
    profile: Some(("profile", "custom", "classic")),
    // Classic PC drives with the keyboard; a custom layout has to say so.
    settings: &[("keyboard_driving", "1")],
    controls: &[
        any("move_up", b"W"),
        any("move_down", b"S"),
        any("move_left", b"A"),
        any("move_right", b"D"),
        Control {
            name: "walk",
            at: At::OnFoot,
            keys: b"G",
        },
        any("sprint", &[vk::SPACE]),
        any("jump", b"B"),
        any("crouch", &[SHIFT]),
        any("reload", &[CTRL]),
        any("enter_vehicle", b"FE"),
        any("interact", &[]),
        any("weapon_wheel", &[vk::TAB]),
        any("cover", &[b'Q', vk::MOUSE_MIDDLE]),
        any("look_behind", b"C"),
        any("focus", &[vk::CAPITAL]),
        any("confirm", &[vk::ENTER]),
        any("cancel", &[vk::BACK]),
        any("view", b"VM"),
        any("menu", &[vk::ESC]),
        any("pause", b"P"),
        any("map", &[]),
        any("dpad_up", &[vk::UP, b'T']),
        any("dpad_down", &[vk::DOWN]),
        any("dpad_left", &[vk::LEFT]),
        any("dpad_right", &[vk::RIGHT]),
        any("aim_key", b"Z"),
        any("shoot_key", b"X"),
        wheel("handbrake", &[vk::SPACE]),
        any("right_stick_mouse", &[ALT]),
        wheel("horn", b"G"),
        wheel("radio_wheel", b"Q"),
        wheel("headlights", b"H"),
        any("left_stick_drag", &[vk::MOUSE_X1]),
        any("right_stick_drag", &[b'R', vk::MOUSE_X2]),
        // The pilot's seat: W and S the throttle, A and D the rudder; the
        // numeric keypad, or IJKL, the stick.
        wheel("flight_throttle_up", &[b'W', 0x6B]),
        wheel("flight_throttle_down", &[b'S', 0x6D]),
        wheel("flight_yaw_left", &[b'A', 0x67]),
        wheel("flight_yaw_right", &[b'D', 0x69]),
        wheel("flight_pitch_down", &[0x68, b'I']),
        wheel("flight_pitch_up", &[0x65, b'K']),
        wheel("flight_roll_left", &[0x64, b'J']),
        wheel("flight_roll_right", &[0x66, b'L']),
        wheel("flight_fire", &[vk::SPACE, 0x60]),
        wheel("flight_gear", b"G"),
    ],
    // Its names are older than the game's Default controls: `sprint` is A
    // (jump), `crouch` the left stick (run), `reload` B (crouch), `jump` X
    // (hit).
    actions: &[
        ("avanzar", "move_up", b'W'),
        ("retroceder", "move_down", b'S'),
        ("izquierda", "move_left", b'A'),
        ("derecha", "move_right", b'D'),
        ("disparar", "shoot_key", b'X'),
        ("apuntar", "aim_key", b'Z'),
        ("correr", "crouch", SHIFT),
        ("saltar", "sprint", vk::SPACE),
        ("recargar", "jump", 0),
        ("subir", "enter_vehicle", b'F'),
        ("interactuar", "enter_vehicle", b'E'),
        ("cubrirse", "cover", b'Q'),
        ("sigilo", "reload", CTRL),
        ("mirar_atras", "look_behind", b'C'),
        ("mirar_atras_raton", "look_behind", 0),
        ("radar", "dpad_down", 0),
        ("freno_mano", "handbrake", vk::SPACE),
        ("claxon", "horn", b'G'),
        ("luces", "headlights", b'H'),
        ("radio", "radio_wheel", b'Q'),
        ("habilidad", "focus", vk::CAPITAL),
        ("pausa", "menu", vk::ESC),
        ("pausa_p", "pause", b'P'),
        ("mapa", "view", b'M'),
        ("camara", "view", b'V'),
        ("armas", "weapon_wheel", vk::TAB),
        ("telefono", "dpad_up", vk::UP),
        ("abajo", "dpad_down", vk::DOWN),
        ("izquierda_menu", "dpad_left", vk::LEFT),
        ("derecha_menu", "dpad_right", vk::RIGHT),
        ("aceptar", "confirm", vk::ENTER),
        ("volver", "cancel", vk::BACK),
    ],
};

/// Where MiniXS 2.1.2's Classic PC layout is not larp's.
static MINIXS: &[Control] = &[
    any("jump", &[vk::MOUSE_MIDDLE, b'B']),
    any("cover", b"Q"),
    any("right_stick_drag", &[vk::MOUSE_X2]),
];

/// The `bindings.ini` vodka 0.6.3 writes when it finds none.
static VODKA: Layout = Layout {
    variable: "LARP_MNK_BINDINGS",
    file: "bindings.ini",
    profile: None,
    settings: &[
        ("Sensitivity", "0.135"),
        ("NativeAim", "1"),
        ("AimSensitivity", "0.0015"),
        ("InvertY", "0"),
        ("MenuMouse", "1"),
        ("Prompts", "auto"),
        ("KeyboardDriving", "1"),
        ("VehicleAutoCenter", "auto"),
        ("NativeActions", "1"),
        ("WheelWeaponSwitch", "1"),
        ("Sprint", "none"),
        ("SprintMode", "tap"),
    ],
    controls: &[
        wheel("Headlights", b"H"),
        any("QuickThrow", b"G"),
        any("SwitchShoulder", b"X"),
        any("Dive", &[CTRL]),
        wheel("VehicleAim", &[vk::MOUSE_RIGHT]),
        wheel("Handbrake", &[vk::SPACE]),
        wheel("AircraftYawLeft", b"Q"),
        wheel("AircraftYawRight", b"E"),
        any("Focus", &[vk::CAPITAL, vk::MOUSE_X1]),
        any("RightStickMouse", &[ALT]),
        any("MoveUp", b"W"),
        any("MoveDown", b"S"),
        any("MoveLeft", b"A"),
        any("MoveRight", b"D"),
        any("RT", &[vk::MOUSE_LEFT]),
        any("LT", &[vk::MOUSE_RIGHT]),
        any("A", &[SHIFT, vk::ENTER]),
        any("B", &[b'R', vk::BACK]),
        any("X", &[vk::SPACE, b'X']),
        any("Y", b"F"),
        any("LB", &[vk::TAB]),
        any("RB", &[b'Q', vk::MOUSE_X2]),
        any("LS", &[CTRL]),
        any("RS", &[b'C', vk::MOUSE_MIDDLE]),
        any("Menu", &[vk::ESC]),
        any("View", b"V"),
        any("DpadUp", &[vk::UP]),
        any("DpadDown", &[vk::DOWN]),
        any("DpadLeft", &[vk::LEFT]),
        any("DpadRight", &[b'E', vk::RIGHT]),
        any("LookUp", b"I"),
        any("LookDown", b"K"),
        any("LookLeft", b"J"),
        any("LookRight", b"L"),
    ],
    actions: &[
        ("avanzar", "MoveUp", b'W'),
        ("retroceder", "MoveDown", b'S'),
        ("izquierda", "MoveLeft", b'A'),
        ("derecha", "MoveRight", b'D'),
        ("disparar", "RT", vk::MOUSE_LEFT),
        ("apuntar", "LT", vk::MOUSE_RIGHT),
        ("correr", "A", SHIFT),
        ("saltar", "X", vk::SPACE),
        ("recargar", "B", b'R'),
        ("subir", "Y", b'F'),
        ("interactuar", "DpadRight", b'E'),
        ("cubrirse", "RB", b'Q'),
        ("sigilo", "LS", CTRL),
        ("mirar_atras", "RS", b'C'),
        ("mirar_atras_raton", "RS", vk::MOUSE_MIDDLE),
        ("radar", "DpadDown", 0),
        ("freno_mano", "Handbrake", vk::SPACE),
        ("luces", "Headlights", b'H'),
        ("habilidad", "Focus", vk::CAPITAL),
        ("pausa", "Menu", vk::ESC),
        ("pausa_p", "Menu", 0),
        ("mapa", "Menu", 0),
        ("camara", "View", b'V'),
        ("armas", "LB", vk::TAB),
        ("telefono", "DpadUp", vk::UP),
        ("abajo", "DpadDown", vk::DOWN),
        ("izquierda_menu", "DpadLeft", vk::LEFT),
        ("derecha_menu", "DpadRight", vk::RIGHT),
        ("aceptar", "A", vk::ENTER),
        ("volver", "B", vk::BACK),
    ],
};

/// The layout of `engine`, with the controls it has another way.
fn layout(engine: &str) -> Option<(&'static Layout, &'static [Control])> {
    match engine {
        "hyper-amd" | "larp-amd" | "larp-nvidia" => Some((&LARP, &[])),
        "minixs" => Some((&LARP, MINIXS)),
        "hyper-nvidia" | "vodka" => Some((&VODKA, &[])),
        _ => None,
    }
}

/// The file `engine` reads its keys from, in `data`, and the variable that
/// tells it; `None` for an engine without one.
pub fn file(engine: &str, data: &Path) -> Option<(&'static str, PathBuf)> {
    let (layout, _) = layout(engine)?;
    Some((layout.variable, data.join(layout.file)))
}

/// Puts the keys the player changed in `engine`'s file, in `data`, if it was
/// not written for these same ones. With none changed the engine's own
/// layout is put back, where the launcher changed it.
pub fn save(engine: &str, data: &Path, keys: &Bindings) -> std::io::Result<()> {
    let (Some((layout, own)), Some((_, path))) = (layout(engine), file(engine, data)) else {
        return Ok(());
    };
    let text = match std::fs::read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let text = text.trim_start_matches('\u{FEFF}');
    let written_for = text.lines().find(|line| line.starts_with(STAMP));
    let stamp = stamp(keys);
    if written_for == stamp.as_deref() {
        return Ok(());
    }
    std::fs::create_dir_all(data)?;
    std::fs::write(&path, put(text, layout, own, keys, stamp.as_deref()))
}

/// Starts the line that says which of the player's keys the file has.
const STAMP: &str = "# Hyper30X:";

/// The keys the player changed, as that line; `None` with none changed.
fn stamp(keys: &Bindings) -> Option<String> {
    let changed: Vec<String> = changed(keys)
        .map(|(action, key)| format!(" {}={}", action.id, key_name(key)))
        .collect();
    (!changed.is_empty()).then(|| format!("{STAMP}{}", changed.concat()))
}

fn changed(keys: &Bindings) -> impl Iterator<Item = (&'static Action, u8)> + '_ {
    keys.iter().filter(|(action, key)| action.default != *key)
}

/// A key as the engines read it: its letter or digit, else its code.
fn key_name(key: u8) -> String {
    match key {
        b'0'..=b'9' | b'A'..=b'Z' => char::from(key).to_string(),
        _ => format!("0x{key:02X}"),
    }
}

/// Whether two codes are one key: either Shift is Shift.
fn same(a: u8, b: u8) -> bool {
    let plain = |key| match key {
        0xA0 | 0xA1 => SHIFT,
        0xA2 | 0xA3 => CTRL,
        0xA4 | 0xA5 => ALT,
        _ => key,
    };
    plain(a) == plain(b)
}

/// The keys of `control` with the player's over the engine's.
fn held(layout: &Layout, control: &Control, keys: &Bindings) -> Vec<u8> {
    let action_of = |key: u8| {
        let named = |(_, name, k): &&(&str, &str, u8)| *name == control.name && *k == key;
        let (id, ..) = layout.actions.iter().find(named)?;
        keys::find(id)
    };
    let meet = |group| {
        !matches!(
            (group, control.at),
            (Group::OnFoot, At::Wheel) | (Group::Vehicle, At::OnFoot)
        )
    };
    let mut held: Vec<u8> = control
        .keys
        .iter()
        .copied()
        .filter(|&key| match action_of(key) {
            // Its action has another key now.
            Some(action) if keys.get(action.id) != Some(action.default) => false,
            // The player's too, as it was.
            Some(action) if same(action.default, key) => true,
            // The engine's alone: not where the player put something else.
            _ => !changed(keys).any(|(action, new)| same(new, key) && meet(action.group)),
        })
        .collect();
    let mut player = layout
        .actions
        .iter()
        .filter(|(_, name, _)| *name == control.name)
        .filter_map(|(id, ..)| Some((keys::find(id)?, keys.get(id)?)));
    for (_, key) in player
        .clone()
        .filter(|(action, key)| action.default != *key)
    {
        if !held.contains(&key) {
            held.insert(0, key);
        }
    }
    if held.is_empty() && !control.keys.is_empty() {
        // Left without a key: the launcher's own for it, unless it is a
        // button of the mouse (the engine has those itself).
        held.extend(
            player
                .find(|(_, key)| *key > vk::MOUSE_X2)
                .map(|(_, key)| key),
        );
    }
    held
}

/// `text`, the engine's file, with the layout's lines as `keys` leave them
/// and every other line as it was.
fn put(
    text: &str,
    layout: &Layout,
    own: &'static [Control],
    keys: &Bindings,
    stamp: Option<&str>,
) -> String {
    let mut lines: Vec<(&str, String)> = Vec::new();
    if let Some((name, player, engine)) = layout.profile {
        let whose = if stamp.is_some() { player } else { engine };
        lines.push((name, whose.to_owned()));
    }
    for control in layout.controls {
        let control = own
            .iter()
            .find(|c| c.name == control.name)
            .unwrap_or(control);
        let names: Vec<String> = held(layout, control, keys)
            .into_iter()
            .map(key_name)
            .collect();
        let value = if names.is_empty() {
            "none".to_owned()
        } else {
            names.join(", ")
        };
        lines.push((control.name, value));
    }
    let name_of = |line: &str| {
        let code = line.split([';', '#']).next().unwrap_or("");
        code.split_once('=').map(|(name, _)| name.trim().to_owned())
    };
    let mut out: Vec<String> = stamp.map(str::to_owned).into_iter().collect();
    let mut there: Vec<String> = Vec::new();
    for line in text.lines().filter(|line| !line.starts_with(STAMP)) {
        let Some(name) = name_of(line) else {
            out.push(line.to_owned());
            continue;
        };
        let seen = there.iter().any(|n| n.eq_ignore_ascii_case(&name));
        match lines.iter().find(|(n, _)| n.eq_ignore_ascii_case(&name)) {
            Some(_) if seen => {}
            Some((n, value)) => out.push(format!("{n} = {value}")),
            None => out.push(line.to_owned()),
        }
        there.push(name);
    }
    let settings = layout.settings.iter().map(|(n, v)| (*n, (*v).to_owned()));
    for (name, value) in settings.chain(lines) {
        if !there.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            out.push(format!("{name} = {value}"));
        }
    }
    out.push(String::new());
    out.join("\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyper30x_core::keys::vk;

    fn with(changes: &[(&str, u8)]) -> Bindings {
        let mut keys = Bindings::default();
        for (id, key) in changes {
            keys.set(id, *key);
        }
        keys
    }

    /// The keys `control` has in the file `save` leaves for `engine`.
    fn control(text: &str, control: &str) -> String {
        let mut found = text.lines().filter_map(|line| {
            let (name, value) = line.split_once('=')?;
            (name.trim() == control).then(|| value.trim().to_owned())
        });
        let value = found.next().unwrap_or_else(|| panic!("no {control}"));
        assert_eq!(found.next(), None, "{control} twice");
        value
    }

    fn saved(engine: &str, changes: &[(&str, u8)]) -> String {
        let dir = tempfile::tempdir().unwrap();
        save(engine, dir.path(), &with(changes)).unwrap();
        std::fs::read_to_string(file(engine, dir.path()).unwrap().1).unwrap()
    }

    #[test]
    fn with_no_key_changed_the_engine_keeps_its_own_layout() {
        for engine in ["larp-amd", "larp-nvidia", "minixs", "vodka"] {
            let dir = tempfile::tempdir().unwrap();
            save(engine, dir.path(), &Bindings::default()).unwrap();
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        }
    }

    #[test]
    fn only_larps_family_has_such_a_file() {
        let data = Path::new("datos");
        assert_eq!(
            file("larp-amd", data),
            Some(("LARP_CONTROLS_INI", data.join("controls.ini")))
        );
        assert_eq!(
            file("vodka", data),
            Some(("LARP_MNK_BINDINGS", data.join("bindings.ini")))
        );
        assert_eq!(file("belobug", data), None);
        assert!(save("belobug", data, &with(&[("correr", b'N')])).is_ok());
        assert!(!data.exists());
    }

    #[test]
    fn a_changed_key_does_the_same_thing_in_larp() {
        let text = saved("larp-amd", &[("correr", b'N'), ("sigilo", b'B')]);
        // Running is the left stick there, and crouching B.
        assert_eq!(control(&text, "crouch"), "N");
        assert_eq!(control(&text, "reload"), "B");
        // Its melee was on B: one press does one thing, and the launcher's
        // own key for it, R, takes its place.
        assert_eq!(control(&text, "jump"), "R");
        // The rest as larp has it, its driving keys with it.
        assert_eq!(control(&text, "sprint"), "0x20");
        assert_eq!(control(&text, "enter_vehicle"), "F, E");
        assert_eq!(control(&text, "profile"), "custom");
        assert_eq!(control(&text, "keyboard_driving"), "1");
    }

    #[test]
    fn a_changed_key_does_the_same_thing_in_vodka() {
        let text = saved("vodka", &[("correr", b'N'), ("recargar", b'T')]);
        // Running is A there, with Enter to accept; reloading B.
        assert_eq!(control(&text, "A"), "N, 0x0D");
        assert_eq!(control(&text, "B"), "T, 0x08");
        assert_eq!(control(&text, "X"), "0x20, X");
        // Its own settings come with the file: without them it reads others.
        assert_eq!(control(&text, "NativeAim"), "1");
        assert_eq!(control(&text, "Sensitivity"), "0.135");
        assert_eq!(control(&text, "Handbrake"), "0x20");
    }

    #[test]
    fn one_of_a_controls_keys_changes_and_the_other_stays() {
        let text = saved("larp-nvidia", &[("subir", b'X')]);
        assert_eq!(control(&text, "enter_vehicle"), "X, E");
        // X shot as well, beside the mouse.
        assert_eq!(control(&text, "shoot_key"), "none");
    }

    #[test]
    fn two_keys_changed_for_each_other_are_swapped() {
        let text = saved("minixs", &[("correr", vk::SPACE), ("saltar", vk::LSHIFT)]);
        assert_eq!(control(&text, "crouch"), "0x20");
        assert_eq!(control(&text, "sprint"), "0xA0");
        // The handbrake is the player's own key too, and only at the wheel.
        assert_eq!(control(&text, "handbrake"), "0x20");
        // MiniXS's layout, not larp's, where they differ.
        assert_eq!(control(&text, "cover"), "Q");
        assert_eq!(control(&text, "jump"), "0x04, B");
    }

    #[test]
    fn a_key_at_the_wheel_leaves_the_ones_on_foot_alone() {
        let text = saved("larp-amd", &[("claxon", b'X'), ("recargar", b'G')]);
        assert_eq!(control(&text, "horn"), "X");
        assert_eq!(control(&text, "shoot_key"), "none");
        // On foot G walked slowly; in the plane it is still the gear.
        assert_eq!(control(&text, "jump"), "G, B");
        assert_eq!(control(&text, "walk"), "none");
        assert_eq!(control(&text, "flight_gear"), "G");
    }

    #[test]
    fn what_the_player_set_in_the_engines_menu_stays() {
        let dir = tempfile::tempdir().unwrap();
        let (_, path) = file("larp-amd", dir.path()).unwrap();
        std::fs::write(
            &path,
            "; mine\r\nsensitivity = 2.5\r\nkeyboard_driving = 0\r\ncrouch = SHIFT\r\n",
        )
        .unwrap();
        let keys = with(&[("correr", b'N')]);
        save("larp-amd", dir.path(), &keys).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(control(&text, "sensitivity"), "2.5");
        assert_eq!(control(&text, "keyboard_driving"), "0");
        assert_eq!(control(&text, "crouch"), "N");
        assert!(text.contains("; mine"));

        // The same keys again: the menu's later changes stay as they are.
        let edited = text.replace("crouch = N", "crouch = K");
        std::fs::write(&path, &edited).unwrap();
        save("larp-amd", dir.path(), &keys).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), edited);
        // Other keys: written again.
        save("larp-amd", dir.path(), &with(&[("correr", b'U')])).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(control(&text, "crouch"), "U");
        assert_eq!(control(&text, "sensitivity"), "2.5");
    }

    #[test]
    fn the_default_keys_again_put_the_engines_layout_back() {
        let dir = tempfile::tempdir().unwrap();
        let (_, path) = file("larp-amd", dir.path()).unwrap();
        save("larp-amd", dir.path(), &with(&[("correr", b'N')])).unwrap();
        save("larp-amd", dir.path(), &Bindings::default()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(control(&text, "crouch"), "0x10");
        assert_eq!(control(&text, "profile"), "classic");
        // And a file that is only the player's is left alone.
        std::fs::write(&path, "crouch = K\n").unwrap();
        save("larp-amd", dir.path(), &Bindings::default()).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "crouch = K\n");
    }

    #[test]
    fn every_action_named_is_one_and_its_control_is_in_the_layout() {
        for layout in [&LARP, &VODKA] {
            for (id, name, key) in layout.actions {
                assert!(keys::find(id).is_some(), "{id}");
                let control = layout.controls.iter().find(|c| c.name == *name);
                let control = control.unwrap_or_else(|| panic!("no {name}"));
                assert!(*key == 0 || control.keys.contains(key), "{id}: {name}");
            }
        }
    }
}
