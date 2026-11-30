//! The keyboard and mouse actions Hyper30X maps onto the pad, with GTA V's PC
//! keys as the defaults, and the names keys are saved under.
//!
//! A key is a Windows virtual-key code; the mouse buttons are theirs too
//! (left 0x01, right 0x02, middle 0x04, side buttons 0x05 and 0x06). The
//! `[teclas]` table of `hyper30x.toml` maps an action's id to a key name
//! ([`key_id`]); what each action does on the pad lives with the input code
//! (`hyper30x-hle`, `gameinput::controls`).

use std::collections::BTreeMap;

/// When an action is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    OnFoot,
    Vehicle,
    Always,
}

impl Group {
    pub const ALL: [Group; 3] = [Group::OnFoot, Group::Vehicle, Group::Always];

    pub fn label(self) -> &'static str {
        match self {
            Group::OnFoot => "A pie",
            Group::Vehicle => "Vehículo",
            Group::Always => "Siempre",
        }
    }
}

/// A control of the Xbox pad: the one an action works, as the launcher
/// shows the keys (by control, not by action). What the input code does is
/// `hyper30x-hle`'s `gameinput::controls`; a test there keeps the two alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Pad {
    A,
    B,
    X,
    Y,
    LeftTrigger,
    RightTrigger,
    LeftBumper,
    RightBumper,
    Up,
    Down,
    Left,
    Right,
    StickUp,
    StickDown,
    StickLeft,
    StickRight,
    LeftStickClick,
    RightStickClick,
    /// Both sticks pressed at once.
    BothStickClicks,
    View,
    Menu,
    /// Nothing on the pad: Hyper30X's own (the set of keys, the mouse).
    Own,
}

impl Pad {
    /// In the order the launcher lists them.
    pub const ALL: [Pad; 22] = [
        Pad::A,
        Pad::B,
        Pad::X,
        Pad::Y,
        Pad::LeftTrigger,
        Pad::RightTrigger,
        Pad::LeftBumper,
        Pad::RightBumper,
        Pad::Up,
        Pad::Down,
        Pad::Left,
        Pad::Right,
        Pad::StickUp,
        Pad::StickDown,
        Pad::StickLeft,
        Pad::StickRight,
        Pad::LeftStickClick,
        Pad::RightStickClick,
        Pad::BothStickClicks,
        Pad::View,
        Pad::Menu,
        Pad::Own,
    ];

    /// What is printed on it, or its sign.
    pub fn short(self) -> &'static str {
        match self {
            Pad::A => "A",
            Pad::B => "B",
            Pad::X => "X",
            Pad::Y => "Y",
            Pad::LeftTrigger => "LT",
            Pad::RightTrigger => "RT",
            Pad::LeftBumper => "LB",
            Pad::RightBumper => "RB",
            Pad::Up | Pad::StickUp => "↑",
            Pad::Down | Pad::StickDown => "↓",
            Pad::Left | Pad::StickLeft => "←",
            Pad::Right | Pad::StickRight => "→",
            Pad::LeftStickClick => "L3",
            Pad::RightStickClick => "R3",
            Pad::BothStickClicks => "L3+R3",
            Pad::View => "Vista",
            Pad::Menu => "Menú",
            Pad::Own => "PC",
        }
    }

    /// Its name on the pad.
    pub fn name(self) -> &'static str {
        match self {
            Pad::A => "Botón A",
            Pad::B => "Botón B",
            Pad::X => "Botón X",
            Pad::Y => "Botón Y",
            Pad::LeftTrigger => "Gatillo izquierdo",
            Pad::RightTrigger => "Gatillo derecho",
            Pad::LeftBumper => "Parachoques izquierdo",
            Pad::RightBumper => "Parachoques derecho",
            Pad::Up => "Cruceta arriba",
            Pad::Down => "Cruceta abajo",
            Pad::Left => "Cruceta izquierda",
            Pad::Right => "Cruceta derecha",
            Pad::StickUp => "Stick izquierdo arriba",
            Pad::StickDown => "Stick izquierdo abajo",
            Pad::StickLeft => "Stick izquierdo a la izquierda",
            Pad::StickRight => "Stick izquierdo a la derecha",
            Pad::LeftStickClick => "Pulsar el stick izquierdo",
            Pad::RightStickClick => "Pulsar el stick derecho",
            Pad::BothStickClicks => "Pulsar los dos sticks",
            Pad::View => "Vista",
            Pad::Menu => "Menú",
            Pad::Own => "Del emulador",
        }
    }

    /// What it is for on an Xbox, in general.
    pub fn hint(self) -> &'static str {
        match self {
            Pad::A => "Aceptar / saltar",
            Pad::B => "Cancelar / atrás",
            Pad::X => "Acción secundaria",
            Pad::Y => "Acción especial",
            Pad::LeftTrigger | Pad::RightTrigger => "Gatillo",
            Pad::LeftBumper | Pad::RightBumper => "Parachoques",
            Pad::Up | Pad::Down | Pad::Left | Pad::Right => "Seleccionar opciones",
            Pad::StickUp | Pad::StickDown | Pad::StickLeft | Pad::StickRight => "Stick izquierdo",
            Pad::LeftStickClick | Pad::RightStickClick | Pad::BothStickClicks => "L3 / R3",
            Pad::View => "Abrir menú",
            Pad::Menu => "Opciones",
            Pad::Own => "No es del mando",
        }
    }
}

/// One rebindable action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    /// The id it is saved under.
    pub id: &'static str,
    /// What the launcher shows.
    pub label: &'static str,
    pub group: Group,
    /// GTA V's PC key.
    pub default: u8,
    /// The control of the pad it works.
    pub pad: Pad,
}

pub mod vk {
    pub const MOUSE_LEFT: u8 = 0x01;
    pub const MOUSE_RIGHT: u8 = 0x02;
    pub const MOUSE_MIDDLE: u8 = 0x04;
    pub const MOUSE_X1: u8 = 0x05;
    pub const MOUSE_X2: u8 = 0x06;
    pub const BACK: u8 = 0x08;
    pub const TAB: u8 = 0x09;
    pub const ENTER: u8 = 0x0D;
    pub const CAPITAL: u8 = 0x14;
    pub const ESC: u8 = 0x1B;
    pub const SPACE: u8 = 0x20;
    pub const LEFT: u8 = 0x25;
    pub const UP: u8 = 0x26;
    pub const RIGHT: u8 = 0x27;
    pub const DOWN: u8 = 0x28;
    pub const F2: u8 = 0x71;
    pub const LSHIFT: u8 = 0xA0;
    pub const LCONTROL: u8 = 0xA2;
    pub const RCONTROL: u8 = 0xA3;
    pub const LMENU: u8 = 0xA4;
}

const fn action(
    id: &'static str,
    label: &'static str,
    group: Group,
    default: u8,
    pad: Pad,
) -> Action {
    Action {
        id,
        label,
        group,
        default,
        pad,
    }
}

use Group::{Always, OnFoot, Vehicle};

/// Every action, in the order the launcher lists them.
pub const ACTIONS: &[Action] = &[
    action("avanzar", "Avanzar", OnFoot, b'W', Pad::StickUp),
    action("retroceder", "Retroceder", OnFoot, b'S', Pad::StickDown),
    action("izquierda", "Izquierda", OnFoot, b'A', Pad::StickLeft),
    action("derecha", "Derecha", OnFoot, b'D', Pad::StickRight),
    action(
        "disparar",
        "Disparar",
        OnFoot,
        vk::MOUSE_LEFT,
        Pad::RightTrigger,
    ),
    action(
        "apuntar",
        "Apuntar",
        OnFoot,
        vk::MOUSE_RIGHT,
        Pad::LeftTrigger,
    ),
    action("correr", "Correr", OnFoot, vk::LSHIFT, Pad::A),
    action("saltar", "Saltar", OnFoot, vk::SPACE, Pad::X),
    action("recargar", "Recargar / golpe", OnFoot, b'R', Pad::B),
    action("subir", "Subir al vehículo", OnFoot, b'F', Pad::Y),
    action("cubrirse", "Cubrirse", OnFoot, b'Q', Pad::RightBumper),
    action(
        "sigilo",
        "Sigilo",
        OnFoot,
        vk::LCONTROL,
        Pad::LeftStickClick,
    ),
    action(
        "mirar_atras",
        "Mirar atrás",
        OnFoot,
        b'C',
        Pad::RightStickClick,
    ),
    action("interactuar", "Interactuar", OnFoot, b'E', Pad::Right),
    action("radar", "Radar / personajes", OnFoot, b'Z', Pad::Down),
    action("acelerar", "Acelerar", Vehicle, b'W', Pad::RightTrigger),
    action(
        "frenar",
        "Frenar / marcha atrás",
        Vehicle,
        b'S',
        Pad::LeftTrigger,
    ),
    action(
        "girar_izquierda",
        "Girar a la izquierda",
        Vehicle,
        b'A',
        Pad::StickLeft,
    ),
    action(
        "girar_derecha",
        "Girar a la derecha",
        Vehicle,
        b'D',
        Pad::StickRight,
    ),
    action(
        "freno_mano",
        "Freno de mano",
        Vehicle,
        vk::SPACE,
        Pad::RightBumper,
    ),
    action("impulso", "Pedalear / impulso", Vehicle, vk::LSHIFT, Pad::A),
    action("camara_cine", "Cámara cinemática", Vehicle, b'R', Pad::B),
    action("bajar", "Bajar del vehículo", Vehicle, b'F', Pad::Y),
    action("claxon", "Claxon", Vehicle, b'E', Pad::LeftStickClick),
    action("luces", "Luces", Vehicle, b'H', Pad::Right),
    action("radio", "Radio", Vehicle, b'Q', Pad::Left),
    action(
        "mirar_atras_vehiculo",
        "Mirar atrás",
        Vehicle,
        b'C',
        Pad::RightStickClick,
    ),
    action(
        "disparar_vehiculo",
        "Disparar",
        Vehicle,
        vk::MOUSE_LEFT,
        Pad::RightBumper,
    ),
    action(
        "apuntar_vehiculo",
        "Apuntar",
        Vehicle,
        vk::MOUSE_RIGHT,
        Pad::LeftBumper,
    ),
    action(
        "habilidad",
        "Habilidad especial",
        Always,
        vk::CAPITAL,
        Pad::BothStickClicks,
    ),
    action("pausa", "Pausa", Always, vk::ESC, Pad::Menu),
    action("pausa_p", "Pausa (otra tecla)", Always, b'P', Pad::Menu),
    action("mapa", "Mapa", Always, b'M', Pad::Menu),
    action("camara", "Cambiar cámara", Always, b'V', Pad::View),
    action("armas", "Rueda de armas", Always, vk::TAB, Pad::LeftBumper),
    action("telefono", "Teléfono / arriba", Always, vk::UP, Pad::Up),
    action("abajo", "Abajo", Always, vk::DOWN, Pad::Down),
    action(
        "izquierda_menu",
        "Izquierda en menús",
        Always,
        vk::LEFT,
        Pad::Left,
    ),
    action(
        "derecha_menu",
        "Derecha en menús",
        Always,
        vk::RIGHT,
        Pad::Right,
    ),
    action("aceptar", "Aceptar", Always, vk::ENTER, Pad::A),
    action("volver", "Volver", Always, vk::BACK, Pad::B),
    action(
        "mirar_atras_raton",
        "Mirar atrás (ratón)",
        Always,
        vk::MOUSE_MIDDLE,
        Pad::RightStickClick,
    ),
    action(
        "cambiar_modo",
        "Cambiar a pie / vehículo",
        Always,
        vk::F2,
        Pad::Own,
    ),
    action(
        "soltar_raton",
        "Soltar / bloquear el ratón",
        Always,
        vk::RCONTROL,
        Pad::Own,
    ),
];

/// The action with this id.
pub fn find(id: &str) -> Option<&'static Action> {
    ACTIONS.iter().find(|a| a.id == id)
}

/// The keys of `group` by the control of the pad each works, in the pad's
/// order: `Stick izq. ↑W ↓S ←A →D · A Shift izq. · B R · …` (the emulator's
/// own keys left out).
pub fn by_control(bindings: &Bindings, group: Group) -> Vec<String> {
    let mut stick = Vec::new();
    let mut parts = Vec::new();
    for pad in Pad::ALL {
        if pad == Pad::Own {
            continue;
        }
        let keys: Vec<String> = bindings
            .iter()
            .filter(|(a, _)| a.group == group && a.pad == pad)
            .map(|(_, key)| key_label(key))
            .collect();
        if keys.is_empty() {
            continue;
        }
        match pad {
            Pad::StickUp | Pad::StickDown | Pad::StickLeft | Pad::StickRight => {
                stick.push(format!("{}{}", pad.short(), keys.join("/")))
            }
            Pad::Up | Pad::Down | Pad::Left | Pad::Right => {
                parts.push(format!("Cruceta {} {}", pad.short(), keys.join(", ")))
            }
            _ => parts.push(format!("{} {}", pad.short(), keys.join(", "))),
        }
    }
    if !stick.is_empty() {
        parts.insert(0, format!("Stick izq. {}", stick.join(" ")));
    }
    parts
}

/// Named keys: saved name and what the launcher shows.
const NAMED: &[(u8, &str, &str)] = &[
    (0x01, "MouseLeft", "Clic izquierdo"),
    (0x02, "MouseRight", "Clic derecho"),
    (0x04, "MouseMiddle", "Clic central"),
    (0x05, "Mouse4", "Ratón lateral 1"),
    (0x06, "Mouse5", "Ratón lateral 2"),
    (0x08, "Backspace", "Retroceso"),
    (0x09, "Tab", "Tab"),
    (0x0D, "Enter", "Enter"),
    (0x13, "Pause", "Pausa"),
    (0x14, "CapsLock", "Bloq Mayús"),
    (0x1B, "Esc", "Esc"),
    (0x20, "Space", "Espacio"),
    (0x21, "PageUp", "Re Pág"),
    (0x22, "PageDown", "Av Pág"),
    (0x23, "End", "Fin"),
    (0x24, "Home", "Inicio"),
    (0x25, "Left", "Flecha izquierda"),
    (0x26, "Up", "Flecha arriba"),
    (0x27, "Right", "Flecha derecha"),
    (0x28, "Down", "Flecha abajo"),
    (0x2D, "Insert", "Insert"),
    (0x2E, "Delete", "Supr"),
    (0x6A, "NumMultiply", "Num *"),
    (0x6B, "NumAdd", "Num +"),
    (0x6D, "NumSubtract", "Num -"),
    (0x6E, "NumDecimal", "Num ."),
    (0x6F, "NumDivide", "Num /"),
    (0xA0, "LShift", "Shift izq."),
    (0xA1, "RShift", "Shift der."),
    (0xA2, "LCtrl", "Ctrl izq."),
    (0xA3, "RCtrl", "Ctrl der."),
    (0xA4, "LAlt", "Alt izq."),
    (0xA5, "RAlt", "Alt Gr"),
];

/// The name a key is saved under: a name from the table, a digit, a letter,
/// `NumN`, `FN`, else `VK_XX`.
pub fn key_id(vk: u8) -> String {
    if let Some(&(_, id, _)) = NAMED.iter().find(|(k, _, _)| *k == vk) {
        return id.to_owned();
    }
    match vk {
        b'0'..=b'9' | b'A'..=b'Z' => (vk as char).to_string(),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        _ => format!("VK_{vk:02X}"),
    }
}

/// What the launcher shows for a key (layout-dependent keys get a generic
/// name here; the launcher may ask Windows for the character).
pub fn key_label(vk: u8) -> String {
    if let Some(&(_, _, label)) = NAMED.iter().find(|(k, _, _)| *k == vk) {
        return label.to_owned();
    }
    match vk {
        b'0'..=b'9' | b'A'..=b'Z' => (vk as char).to_string(),
        0x60..=0x69 => format!("Num {}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        _ => format!("Tecla {vk:#04x}"),
    }
}

/// The key a saved name stands for (case does not matter).
pub fn parse_key(name: &str) -> Option<u8> {
    let name = name.trim();
    if let Some(&(vk, _, _)) = NAMED
        .iter()
        .find(|(_, id, _)| id.eq_ignore_ascii_case(name))
    {
        return Some(vk);
    }
    let upper = name.to_ascii_uppercase();
    if let [c] = upper.as_bytes()
        && (c.is_ascii_digit() || c.is_ascii_uppercase())
    {
        return Some(*c);
    }
    if let Some(hex) = upper.strip_prefix("VK_") {
        return u8::from_str_radix(hex, 16).ok().filter(|&vk| vk != 0);
    }
    if let Some(n) = upper.strip_prefix("NUM").and_then(|n| n.parse::<u8>().ok())
        && n <= 9
    {
        return Some(0x60 + n);
    }
    if let Some(n) = upper.strip_prefix('F').and_then(|n| n.parse::<u8>().ok())
        && (1..=24).contains(&n)
    {
        return Some(0x6F + n);
    }
    None
}

/// The key of every action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bindings {
    keys: Vec<u8>,
}

impl Default for Bindings {
    fn default() -> Self {
        Bindings {
            keys: ACTIONS.iter().map(|a| a.default).collect(),
        }
    }
}

impl Bindings {
    /// The defaults with a saved `[teclas]` table on top; entries that name
    /// no action or no key are returned as warnings and left out.
    pub fn from_table(table: &BTreeMap<String, String>) -> (Bindings, Vec<String>) {
        let mut bindings = Bindings::default();
        let mut warnings = Vec::new();
        for (id, name) in table {
            let Some(index) = ACTIONS.iter().position(|a| a.id == id) else {
                warnings.push(format!("[teclas] {id}: no es ninguna acción"));
                continue;
            };
            // Hyper30X 0.3.0 saved every key, the old default of this one
            // (left Alt) with them: the default now (right Ctrl) applies.
            if id == "soltar_raton" && name.trim().eq_ignore_ascii_case("LAlt") {
                continue;
            }
            match parse_key(name) {
                Some(vk) => bindings.keys[index] = vk,
                None => warnings.push(format!("[teclas] {id} = \"{name}\": tecla desconocida")),
            }
        }
        (bindings, warnings)
    }

    /// The `[teclas]` table that saves these bindings: the actions whose key
    /// is not GTA V's, so that a changed default reaches every other one.
    pub fn to_table(&self) -> BTreeMap<String, String> {
        ACTIONS
            .iter()
            .zip(&self.keys)
            .filter(|(a, vk)| a.default != **vk)
            .map(|(a, &vk)| (a.id.to_owned(), key_id(vk)))
            .collect()
    }

    /// The key of action `id` (its default for an unknown id: none).
    pub fn get(&self, id: &str) -> Option<u8> {
        ACTIONS
            .iter()
            .position(|a| a.id == id)
            .map(|i| self.keys[i])
    }

    pub fn set(&mut self, id: &str, vk: u8) {
        if let Some(i) = ACTIONS.iter().position(|a| a.id == id) {
            self.keys[i] = vk;
        }
    }

    /// Every action with its key.
    pub fn iter(&self) -> impl Iterator<Item = (&'static Action, u8)> + '_ {
        ACTIONS.iter().zip(self.keys.iter().copied())
    }

    /// Actions that share a key while they are active together (one group
    /// with itself, or with "always"): the later of each pair.
    pub fn clashes(&self) -> Vec<(&'static Action, &'static Action)> {
        let all: Vec<_> = self.iter().collect();
        let mut out = Vec::new();
        for (i, &(a, ka)) in all.iter().enumerate() {
            for &(b, kb) in &all[i + 1..] {
                let together = a.group == b.group || a.group == Always || b.group == Always;
                if ka == kb && together {
                    out.push((a, b));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique() {
        for (i, a) in ACTIONS.iter().enumerate() {
            assert!(ACTIONS[i + 1..].iter().all(|b| b.id != a.id), "{}", a.id);
        }
    }

    #[test]
    fn every_key_name_reads_back() {
        for vk in 1..=0xFEu8 {
            assert_eq!(parse_key(&key_id(vk)), Some(vk), "{vk:#x} = {}", key_id(vk));
        }
        assert_eq!(parse_key("lshift"), Some(vk::LSHIFT));
        assert_eq!(parse_key(" f2 "), Some(vk::F2));
        assert_eq!(parse_key("num7"), Some(0x67));
        assert_eq!(parse_key("nada"), None);
    }

    #[test]
    fn the_keys_read_as_the_pads_controls() {
        let b = Bindings::default();
        let on_foot = by_control(&b, Group::OnFoot);
        assert_eq!(on_foot[0], "Stick izq. ↑W ↓S ←A →D");
        assert!(on_foot.contains(&"A Shift izq.".to_owned()), "{on_foot:?}");
        assert!(on_foot.contains(&"X Espacio".to_owned()), "{on_foot:?}");
        assert!(
            on_foot.contains(&"RT Clic izquierdo".to_owned()),
            "{on_foot:?}"
        );
        let vehicle = by_control(&b, Group::Vehicle);
        assert!(vehicle.contains(&"RT W".to_owned()), "{vehicle:?}");
        assert!(
            vehicle.contains(&"RB Espacio, Clic izquierdo".to_owned()),
            "{vehicle:?}"
        );
        let always = by_control(&b, Group::Always);
        assert!(always.contains(&"Menú Esc, P, M".to_owned()), "{always:?}");
        assert!(
            always.contains(&"Cruceta ↑ Flecha arriba".to_owned()),
            "{always:?}"
        );
        // The emulator's own keys are no control of the pad.
        assert!(
            !always
                .iter()
                .any(|p| p.contains("F2") || p.contains("Ctrl der.")),
            "{always:?}"
        );
        // Every control the launcher lists has a name and a sign.
        for pad in Pad::ALL {
            assert!(!pad.name().is_empty() && !pad.short().is_empty());
        }
    }

    #[test]
    fn gta_v_defaults() {
        let b = Bindings::default();
        assert_eq!(b.get("correr"), Some(vk::LSHIFT));
        assert_eq!(b.get("disparar"), Some(vk::MOUSE_LEFT));
        assert_eq!(b.get("habilidad"), Some(vk::CAPITAL));
        assert_eq!(b.get("soltar_raton"), Some(vk::RCONTROL));
        assert!(b.to_table().is_empty(), "GTA V's keys save as nothing");
        assert!(b.clashes().is_empty(), "{:?}", b.clashes());
    }

    #[test]
    fn a_saved_table_changes_only_what_it_names() {
        let table = BTreeMap::from([
            ("saltar".to_owned(), "X".to_owned()),
            ("volar".to_owned(), "Y".to_owned()),
            ("correr".to_owned(), "???".to_owned()),
        ]);
        let (b, warnings) = Bindings::from_table(&table);
        assert_eq!(b.get("saltar"), Some(b'X'));
        assert_eq!(b.get("correr"), Some(vk::LSHIFT));
        assert_eq!(warnings.len(), 2);
        let (again, none) = Bindings::from_table(&b.to_table());
        assert_eq!(again, b);
        assert!(none.is_empty());
    }

    #[test]
    fn the_old_mouse_key_of_a_full_table_gives_way() {
        let old = BTreeMap::from([
            ("soltar_raton".to_owned(), "LAlt".to_owned()),
            ("saltar".to_owned(), "Space".to_owned()),
        ]);
        let (b, warnings) = Bindings::from_table(&old);
        assert!(warnings.is_empty());
        assert_eq!(b.get("soltar_raton"), Some(vk::RCONTROL));
        assert_eq!(b, Bindings::default());
    }

    #[test]
    fn a_key_on_two_actions_at_once_is_a_clash() {
        let mut b = Bindings::default();
        b.set("saltar", b'Q'); // cover is Q too, on foot
        let clashes = b.clashes();
        assert_eq!(clashes.len(), 1);
        assert_eq!((clashes[0].0.id, clashes[0].1.id), ("saltar", "cubrirse"));
        // Q in a vehicle is the radio, which is never active on foot.
        b.set("saltar", vk::SPACE);
        b.set("freno_mano", b'Z');
        assert!(b.clashes().is_empty());
    }
}
