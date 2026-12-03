//! A yes or no over the page, for what cannot be taken back (closing a
//! game, taking one off the library, deleting a capture): it starts on no.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind, vec2,
};

use super::super::gamepad::Press;
use super::super::i18n::tr;
use super::super::theme::{self, BORDER, MUTED, TEXT, mix};
use super::motion::{self, Glide, Spot};

/// A question with its yes (left) and no (right, "Cancelar").
#[derive(Clone, Debug)]
pub struct Confirm {
    pub title: String,
    pub detail: String,
    /// What the yes does ("Cerrar", "Quitar"…).
    pub yes: String,
    focus_yes: bool,
    /// Its own frame, travelling between yes and no.
    pub(super) ring: Glide,
    /// Whether its frame went somewhere new in the last `show`.
    pub(super) moved: bool,
}

impl Confirm {
    /// Its texts already in the launcher's language.
    pub fn new(
        title: impl Into<String>,
        detail: impl Into<String>,
        yes: impl Into<String>,
    ) -> Self {
        Confirm {
            title: title.into(),
            detail: detail.into(),
            yes: yes.into(),
            focus_yes: false,
            ring: Glide::default(),
            moved: false,
        }
    }

    /// The answer, once given: left and right move between yes and no, A
    /// answers, B is no.
    pub fn update(&mut self, presses: &[Press]) -> Option<bool> {
        for press in presses {
            match press {
                Press::Left => self.focus_yes = true,
                Press::Right => self.focus_yes = false,
                Press::Accept => return Some(self.focus_yes),
                Press::Back => return Some(false),
                _ => {}
            }
        }
        None
    }

    /// Draws it over `screen` (dimmed) and takes the presses and a click;
    /// the answer, once given.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        screen: Rect,
        s: f32,
        accent: Color32,
        presses: &[Press],
    ) -> Option<bool> {
        let mut answer = self.update(presses);
        let painter = ui.painter().clone();
        painter.rect_filled(screen, CornerRadius::ZERO, Color32::from_black_alpha(170));
        let panel = Rect::from_center_size(screen.center(), vec2(640.0 * s, 270.0 * s));
        painter.rect(
            panel,
            CornerRadius::same(round(8.0 * s)),
            Color32::from_rgb(0x1E, 0x20, 0x24),
            Stroke::new(1.0_f32, BORDER),
            StrokeKind::Inside,
        );
        let left = panel.left() + 36.0 * s;
        painter.text(
            Pos2::new(left, panel.top() + 34.0 * s),
            Align2::LEFT_TOP,
            &self.title,
            theme::semibold(26.0 * s),
            TEXT,
        );
        let detail = painter.layout(
            self.detail.clone(),
            theme::regular(17.0 * s),
            MUTED,
            panel.width() - 72.0 * s,
        );
        painter.galley(Pos2::new(left, panel.top() + 82.0 * s), detail, MUTED);
        let width = 220.0 * s;
        let gap = 16.0 * s;
        let top = panel.bottom() - 36.0 * s - 56.0 * s;
        let corner = round(6.0 * s);
        let button = Color32::from_rgb(0x2A, 0x2D, 0x35);
        let mut buttons = Vec::with_capacity(2);
        for (i, (label, yes)) in [(self.yes.as_str(), true), (tr("Cancelar"), false)]
            .into_iter()
            .enumerate()
        {
            let r = Rect::from_min_size(
                Pos2::new(left + i as f32 * (width + gap), top),
                vec2(width, 56.0 * s),
            );
            let response = ui.interact(r, Id::new(("confirmar", i)), Sense::click());
            if response.hovered() && ui.ctx().input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
                self.focus_yes = yes;
            }
            if response.clicked() {
                answer = Some(yes);
            }
            painter.rect(
                r,
                CornerRadius::same(corner),
                button,
                Stroke::new(1.0_f32, BORDER),
                StrokeKind::Outside,
            );
            buttons.push((r, label, yes));
        }
        // The highlight travels with the frame, under the words.
        let slot = painter.add(egui::Shape::Noop);
        for &(r, label, _) in &buttons {
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                theme::semibold(19.0 * s),
                TEXT,
            );
        }
        let now = super::page_time(ui);
        self.moved = false;
        if let Some(&(r, _, _)) = buttons.iter().find(|&&(_, _, yes)| yes == self.focus_yes) {
            let spot = Spot {
                rect: r,
                round: f32::from(corner),
            };
            self.moved = self.ring.aim(spot, now);
        }
        if let Some((spot, alpha, _)) = self.ring.at(now) {
            let fill = mix(button, accent, 0.35).gamma_multiply(alpha);
            painter.set(slot, egui::Shape::rect_filled(spot.rect, spot.round, fill));
            motion::paint_ring(&painter, spot, alpha, 3.0 * s, accent);
        }
        answer
    }
}

fn round(px: f32) -> u8 {
    px.round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask() -> Confirm {
        Confirm::new(
            "¿Cerrar el juego?",
            "Lo que no hayas guardado se pierde.",
            "Cerrar",
        )
    }

    #[test]
    fn the_dialog_starts_on_no_and_b_says_no() {
        assert_eq!(ask().update(&[Press::Accept]), Some(false));
        assert_eq!(ask().update(&[Press::Back]), Some(false));
        assert_eq!(ask().update(&[Press::Left, Press::Accept]), Some(true));
        assert_eq!(
            ask().update(&[Press::Left, Press::Right, Press::Accept]),
            Some(false)
        );
        assert_eq!(ask().update(&[Press::Down]), None);
    }
}
