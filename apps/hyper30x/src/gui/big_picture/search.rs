//! Buscar: the on-screen keyboard on the left, the library's games whose
//! name has what is written on the right (all of them while nothing is).
//! Accepting the text goes to the games; B there comes back to writing.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, vec2,
};

use super::super::gamepad::Press;
use super::super::i18n::tr;
use super::super::sounds::Sound;
use super::super::theme::{self, BORDER, MUTED, TEXT};
use super::keyboard::{Keyboard, Outcome, matches};
use super::motion::Spot;
use super::{Launcher, accent_of, clock, hints, nav, page_time};

/// Games in a row of the results.
const COLUMNS: usize = 3;
/// The longest text searched for.
const LONGEST: usize = 30;

/// The page's own state, kept while Big Picture is open.
#[derive(Debug, Default)]
pub(super) struct SearchState {
    keyboard: Option<Keyboard>,
    /// The focus is on the results (else on the keyboard).
    in_results: bool,
    at: usize,
}

impl Launcher {
    /// Buscar, the whole window; `typed` is what the PC's keyboard wrote.
    pub(super) fn search_page(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
        typed: &[String],
        quiet: bool,
    ) {
        let accent = accent_of(&self.consola);
        let query = self
            .big
            .search
            .keyboard
            .get_or_insert_with(|| Keyboard::new("", LONGEST))
            .text
            .clone();
        let found: Vec<u32> = self
            .consola
            .recent()
            .into_iter()
            .filter(|g| matches(&query, &g.nombre))
            .map(|g| g.title_id)
            .collect();
        let h = rect.height();
        let w = rect.width();
        let margin = 0.042 * w;
        let ring = (0.0046 * h).max(2.0);
        let now = page_time(ui);
        let painter = ui.painter().clone();
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.045 * h),
            Align2::LEFT_TOP,
            tr("Buscar"),
            theme::semibold(0.032 * h),
            TEXT,
        );
        painter.text(
            Pos2::new(rect.right() - margin, rect.top() + 0.05 * h),
            Align2::RIGHT_TOP,
            clock(),
            theme::semibold(0.024 * h),
            TEXT,
        );
        // What is written.
        let field = Rect::from_min_size(
            Pos2::new(rect.left() + margin, rect.top() + 0.13 * h),
            vec2(0.44 * w, 0.065 * h),
        );
        painter.rect(
            field,
            CornerRadius::same(4),
            Color32::from_rgb(0x1E, 0x20, 0x24),
            Stroke::new(1.0_f32, BORDER),
            StrokeKind::Inside,
        );
        let (shown, color) = if query.is_empty() {
            (tr("Escribe el nombre de un juego").to_owned(), MUTED)
        } else {
            (format!("{query}|"), TEXT)
        };
        painter.text(
            Pos2::new(field.left() + 0.016 * h, field.center().y),
            Align2::LEFT_CENTER,
            shown,
            theme::regular(0.024 * h),
            color,
        );
        // The keyboard, or the results.
        let keys = Rect::from_min_size(
            Pos2::new(rect.left() + margin, field.bottom() + 0.03 * h),
            vec2(0.44 * w, 0.42 * h),
        );
        let state = &mut self.big.search;
        let mut outcome = None;
        if state.in_results {
            for &press in presses {
                match press {
                    Press::Back => state.in_results = false,
                    Press::Left if state.at.is_multiple_of(COLUMNS) => state.in_results = false,
                    Press::Accept => {
                        if let Some(&title_id) = found.get(state.at) {
                            outcome = Some(title_id);
                        }
                    }
                    press => state.at = nav::grid_move(state.at, press, found.len(), COLUMNS),
                }
            }
        } else if let Some(keyboard) = &mut state.keyboard {
            let outcome = keyboard.update(presses, typed);
            self.big.moved |= keyboard.moved;
            match outcome {
                Some(Outcome::Done(_)) if !found.is_empty() => {
                    state.in_results = true;
                    state.at = 0;
                }
                Some(Outcome::Cancelled) => {
                    self.big.search = Default::default();
                    self.big.go_back();
                    return;
                }
                _ => {}
            }
        }
        if let Some(keyboard) = &mut self.big.search.keyboard {
            let done = keyboard.show(ui, keys, accent, quiet || self.big.search.in_results);
            if keyboard.clicked {
                self.big.frame_sound.get_or_insert(Sound::Choose);
            }
            if matches!(done, Some(Outcome::Done(_))) && !found.is_empty() {
                self.big.search.in_results = true;
                self.big.search.at = 0;
            }
        }
        self.big.typing = !self.big.search.in_results;
        // The games found.
        let area = Rect::from_min_max(
            Pos2::new(field.right() + 0.03 * w, field.top()),
            Pos2::new(rect.right() - margin, rect.bottom() - 0.09 * h),
        );
        if found.is_empty() {
            painter.text(
                area.center_top() + vec2(0.0, 0.1 * h),
                Align2::CENTER_TOP,
                tr("Ningún juego se llama así."),
                theme::regular(0.022 * h),
                MUTED,
            );
        }
        let gap = 0.02 * h;
        let side = ((area.width() - gap * (COLUMNS as f32 - 1.0)) / COLUMNS as f32).min(0.2 * h);
        let line = side + 0.05 * h;
        let visible = ((area.height() / line).floor() as usize).max(1);
        let at = self.big.search.at.min(found.len().saturating_sub(1));
        let first_row = (at / COLUMNS + 1).saturating_sub(visible);
        for (i, &title_id) in found.iter().enumerate().skip(first_row * COLUMNS) {
            let row = i / COLUMNS - first_row;
            if row >= visible {
                break;
            }
            let tile = Rect::from_min_size(
                Pos2::new(
                    area.left() + (i % COLUMNS) as f32 * (side + gap),
                    area.top() + row as f32 * line,
                ),
                Vec2::splat(side),
            );
            let response = ui.interact(tile, Id::new(("buscar", title_id)), Sense::click());
            if response.clicked() && !quiet {
                self.big.frame_sound.get_or_insert(Sound::Choose);
                outcome = Some(title_id);
            }
            self.paint_game_tile(&painter, tile, title_id);
            if self.big.search.in_results && i == at {
                let spot = Spot {
                    rect: tile.expand(ring * 0.5),
                    round: 4.0,
                };
                self.big.aim(spot, now);
            }
            if let Some(game) = self.consola.game(title_id) {
                painter.text(
                    Pos2::new(tile.left(), tile.bottom() + 0.01 * h),
                    Align2::LEFT_TOP,
                    nav::ellipsize(&game.nombre, 24),
                    theme::regular(0.017 * h),
                    TEXT,
                );
            }
        }
        let keys_hint: &[(&str, &str, &str)] = if self.big.search.in_results {
            &[("A", "Enter", "Jugar"), ("B", "Esc", "Escribir")]
        } else {
            &[
                ("A", "a-z", "Escribir letra"),
                ("X", "Retroceso", "Borrar"),
                ("☰", "Enter", "Buscar"),
            ]
        };
        hints(&painter, rect, s, self.big.pad.connected(), keys_hint);
        if let Some(title_id) = outcome {
            self.choose_game(title_id);
        }
    }
}
