//! A keyboard on the screen, to write with the controller (a search, the
//! profile's name): letters and digits, ñ, capitals, space, delete and
//! accept. The PC's keyboard writes in it too.
//!
//! A writes the key with the focus, X deletes, Y writes a space, Menu
//! accepts, B deletes (and leaves when there is nothing left to delete).

use eframe::egui::{self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Sense, vec2};

use super::super::gamepad::Press;
use super::super::i18n::tr;
use super::super::theme::{self, TEXT, mix};

/// What came of the writing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done(String),
    Cancelled,
}

/// The letter rows; below them, [`SPECIALS`].
pub const ROWS: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjklñ", "zxcvbnm"];

/// The last row: its keys and how many letters wide each is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Special {
    Shift,
    Space,
    Delete,
    Accept,
}

const SPECIALS: [(Special, &str, f32); 4] = [
    (Special::Shift, "Mayús", 2.0),
    (Special::Space, "Espacio", 4.0),
    (Special::Delete, "Borrar", 2.0),
    (Special::Accept, "Aceptar", 2.0),
];

/// The keyboard, its text and its focus.
#[derive(Clone, Debug)]
pub struct Keyboard {
    pub text: String,
    max: usize,
    row: usize,
    col: usize,
    shift: bool,
    /// Whether the last `update` took the focus to another key.
    pub moved: bool,
    /// Whether the last `show` took a click on a key.
    pub clicked: bool,
}

impl Keyboard {
    /// Writing from `text`, at most `max` characters.
    pub fn new(text: &str, max: usize) -> Self {
        Keyboard {
            text: text.chars().take(max).collect(),
            max,
            row: 0,
            col: 0,
            shift: false,
            moved: false,
            clicked: false,
        }
    }

    /// The presses and what the PC's keyboard `typed`; the outcome, once.
    pub fn update(&mut self, presses: &[Press], typed: &[String]) -> Option<Outcome> {
        let key = (self.row, self.col);
        let outcome = self.hear(presses, typed);
        self.moved = (self.row, self.col) != key;
        outcome
    }

    /// What `update` does with the presses and the text.
    fn hear(&mut self, presses: &[Press], typed: &[String]) -> Option<Outcome> {
        for text in typed {
            for c in text.chars() {
                self.push(c);
            }
        }
        for &press in presses {
            match press {
                Press::Up => {
                    self.row = self.row.saturating_sub(1);
                    self.fit();
                }
                Press::Down => {
                    self.row = (self.row + 1).min(ROWS.len());
                    self.fit();
                }
                Press::Left => self.col = self.col.saturating_sub(1),
                Press::Right => {
                    self.col += 1;
                    self.fit();
                }
                Press::Accept => {
                    if let Some(outcome) = self.press_key() {
                        return Some(outcome);
                    }
                }
                Press::X => {
                    self.text.pop();
                }
                Press::Y => self.push(' '),
                Press::Menu => return Some(Outcome::Done(self.text.clone())),
                Press::Back => {
                    if self.text.pop().is_none() {
                        return Some(Outcome::Cancelled);
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// How many keys row `row` has.
    fn row_len(row: usize) -> usize {
        ROWS.get(row).map_or(SPECIALS.len(), |r| r.chars().count())
    }

    /// Keeps the focus on a key of its row.
    fn fit(&mut self) {
        self.col = self.col.min(Self::row_len(self.row) - 1);
    }

    fn push(&mut self, c: char) {
        if !c.is_control() && self.text.chars().count() < self.max {
            self.text.push(c);
        }
    }

    /// The key with the focus pressed.
    fn press_key(&mut self) -> Option<Outcome> {
        if let Some(row) = ROWS.get(self.row) {
            let c = row.chars().nth(self.col)?;
            if self.shift {
                // One capital (ñ's is Ñ), then small letters again.
                if let Some(capital) = c.to_uppercase().next() {
                    self.push(capital);
                }
                self.shift = false;
            } else {
                self.push(c);
            }
            return None;
        }
        match SPECIALS[self.col].0 {
            Special::Shift => self.shift = !self.shift,
            Special::Space => self.push(' '),
            Special::Delete => {
                self.text.pop();
            }
            Special::Accept => return Some(Outcome::Done(self.text.clone())),
        }
        None
    }

    /// Draws the keys in `rect` and takes the clicks on them; the outcome,
    /// once.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        accent: Color32,
        quiet: bool,
    ) -> Option<Outcome> {
        self.clicked = false;
        let painter = ui.painter().clone();
        let gap = rect.width() * 0.008;
        let rows = ROWS.len() + 1;
        let key_h = (rect.height() - gap * (rows as f32 - 1.0)) / rows as f32;
        let unit = (rect.width() - gap * 9.0) / 10.0;
        let font = theme::semibold((key_h * 0.42).min(unit * 0.5));
        let mut outcome = None;
        for row in 0..rows {
            let keys: Vec<(String, f32)> = match ROWS.get(row) {
                Some(letters) => letters
                    .chars()
                    .map(|c| {
                        let shown = if self.shift {
                            c.to_uppercase().collect()
                        } else {
                            c.to_string()
                        };
                        (shown, 1.0)
                    })
                    .collect(),
                None => SPECIALS
                    .iter()
                    .map(|&(_, label, span)| (tr(label).to_owned(), span))
                    .collect(),
            };
            let spans: f32 = keys.iter().map(|k| k.1).sum();
            let width = spans * unit + (spans - 1.0) * gap;
            let mut x = rect.left() + (rect.width() - width) / 2.0;
            let y = rect.top() + row as f32 * (key_h + gap);
            for (col, (label, span)) in keys.into_iter().enumerate() {
                let r = Rect::from_min_size(
                    Pos2::new(x, y),
                    vec2(unit * span + gap * (span - 1.0), key_h),
                );
                x = r.right() + gap;
                let response = ui.interact(r, Id::new(("teclado", row, col)), Sense::click());
                if response.clicked() && !quiet {
                    self.clicked = true;
                    self.row = row;
                    self.col = col;
                    outcome = self.press_key().or(outcome);
                }
                let focused = self.row == row && self.col == col;
                let held = row == ROWS.len() && col == 0 && self.shift;
                let fill = if focused {
                    accent
                } else if held {
                    mix(Color32::from_rgb(0x2A, 0x2D, 0x35), accent, 0.4)
                } else {
                    Color32::from_rgb(0x2A, 0x2D, 0x35)
                };
                painter.rect_filled(r, CornerRadius::same(4), fill);
                painter.text(r.center(), Align2::CENTER_CENTER, label, font.clone(), TEXT);
            }
        }
        outcome
    }
}

/// Whether the game `name` is what `query` looks for: capitals, accents
/// and the spaces around not minded.
pub fn matches(query: &str, name: &str) -> bool {
    crate::consola::name_key(name).contains(&crate::consola::name_key(query.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_with_the_pad_and_accepting() {
        let mut keys = Keyboard::new("", 15);
        // From "1" (row 0), down to "q", right to "w".
        assert_eq!(
            keys.update(&[Press::Down, Press::Right, Press::Accept], &[]),
            None
        );
        assert_eq!(keys.text, "w");
        keys.update(&[Press::Y, Press::Accept], &[]);
        assert_eq!(keys.text, "w w");
        assert_eq!(
            keys.update(&[Press::Menu], &[]),
            Some(Outcome::Done("w w".into()))
        );
    }

    #[test]
    fn b_deletes_then_cancels_when_empty() {
        let mut keys = Keyboard::new("ab", 15);
        assert_eq!(keys.update(&[Press::Back], &[]), None);
        assert_eq!(keys.text, "a");
        assert_eq!(keys.update(&[Press::X], &[]), None);
        assert_eq!(keys.text, "");
        assert_eq!(keys.update(&[Press::Back], &[]), Some(Outcome::Cancelled));
    }

    #[test]
    fn the_text_stops_at_its_maximum() {
        let mut keys = Keyboard::new(&"a".repeat(14), 15);
        keys.update(&[], &["bcd".to_owned()]);
        assert_eq!(keys.text.chars().count(), 15);
        assert!(keys.text.ends_with('b'));
    }

    #[test]
    fn physical_keys_type_too_with_enye() {
        let mut keys = Keyboard::new("", 15);
        keys.update(&[], &["Ñ".to_owned(), "a".to_owned()]);
        assert_eq!(keys.text, "Ña");
    }

    #[test]
    fn search_ignores_case_and_accents() {
        assert!(matches("gta", "GTA VI"));
        assert!(matches("accion", "Acción total"));
        assert!(matches("", "Lo que sea"));
        assert!(!matches("forza", "GTA VI"));
    }
}
