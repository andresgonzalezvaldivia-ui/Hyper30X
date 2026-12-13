//! The Nuestro motor page: what works of Hyper30X, what is being tried and
//! what is missing (`crate::our_engine`), the frames a second measured, and
//! how the engines ours start from do on PortWatch. How it is drawn is
//! shared with Big Picture's.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Painter, Pos2, Rect, RichText, Sense, vec2,
};

use super::Launcher;
use super::i18n::{tr, trf};
use super::progress_page::{bar_color, paint_bar, percent};
use super::theme::{self, ACCENT, MUTED, OK, PANEL, RAISED, SUBTLE, TEXT, WARNING, mix};
use crate::our_engine::{BASES, Base, GROUPS, MEASURED, Measure, State, counts};
use crate::portwatch::Board;

/// Why there is no score here.
pub(super) const NOTE: &str = "No es la nota de PortWatch: esa la ponen los jugadores, y a Hyper30X \
                               todavía no lo han probado allí.";
/// Where and how the frames a second were measured.
pub(super) const WHERE: &str = "En el mismo sitio de la ciudad, Series S a 1080p, en un Ryzen 9 \
                                5950X con una RX 6950 XT y 32 GB.";
/// The frames a second a whole bar is.
const WHOLE: f32 = 60.0;

/// A state in a word, and its colour.
pub(super) fn word(state: State) -> (&'static str, Color32) {
    match state {
        State::Done => ("Hecho", OK),
        State::Trying => ("En pruebas", WARNING),
        State::Missing => ("Falta", MUTED),
    }
}

/// "12 de 19": the things done, of all.
pub(super) fn done_of_all() -> String {
    let counts = counts();
    let all: usize = counts.iter().sum();
    trf("{done} de {all}", &[("done", &counts[0]), ("all", &all)])
}

/// How many are in each state, told, with the colour of its part of
/// [`paint_parts`].
pub(super) fn legend() -> [(String, Color32); 3] {
    let [done, trying, missing] = counts();
    [
        (trf("{n} hechas", &[("n", &done)]), ACCENT),
        (trf("{n} en pruebas", &[("n", &trying)]), paler()),
        (trf("{n} por hacer", &[("n", &missing)]), SUBTLE),
    ]
}

/// What is not sure yet, in the bars.
fn paler() -> Color32 {
    mix(PANEL, ACCENT, 0.45)
}

/// The things done, being tried and missing, as the parts of a bar.
pub(super) fn paint_parts(painter: &Painter, rect: Rect) {
    let counts = counts();
    let all: usize = counts.iter().sum();
    let round = CornerRadius::same((rect.height() / 2.0).min(4.0) as u8);
    let mut left = rect.left();
    for (count, color) in counts.into_iter().zip([ACCENT, paler(), RAISED]) {
        let wide = rect.width() * count as f32 / all as f32;
        let part = Rect::from_min_size(Pos2::new(left, rect.top()), vec2(wide, rect.height()));
        painter.rect_filled(part.shrink2(vec2(1.0, 0.0)), round, color);
        left += wide;
    }
}

/// Frames a second as a bar: whole up to the slowest start, paler up to the
/// fastest.
pub(super) fn paint_measure(painter: &Painter, rect: Rect, one: &Measure) {
    let (low, high) = one.fps;
    let sure = bar_color(one.ours);
    paint_bar(
        painter,
        rect,
        high / WHOLE,
        if high > low { paler() } else { sure },
    );
    if high > low {
        let round = CornerRadius::same((rect.height() / 2.0).min(4.0) as u8);
        let size = vec2(rect.width() * low / WHOLE, rect.height());
        painter.rect_filled(Rect::from_min_size(rect.min, size), round, sure);
    }
}

/// "32 FPS", "34–39 FPS".
pub(super) fn frames(one: &Measure) -> String {
    let (low, high) = one.fps;
    if high > low {
        format!("{low:.0}–{high:.0} FPS")
    } else {
        format!("{low:.0} FPS")
    }
}

/// How the engine ours starts from does on PortWatch: its score and place.
pub(super) fn standing(base: &Base, board: Option<&Board>) -> Option<String> {
    let (place, port) = board?.of(base.repo)?;
    let score = percent(port.score);
    Some(trf(
        "{score}, puesto {n}",
        &[("score", &score), ("n", &place)],
    ))
}

impl Launcher {
    /// Nuestro motor.
    pub(super) fn our_engine_page(&mut self, ui: &mut egui::Ui) {
        theme::header(
            ui,
            "Nuestro motor",
            "Cómo va Hyper30X: lo que ya funciona, lo que está en pruebas y lo que falta.",
        );
        let small = |text: &str, color| {
            RichText::new(tr(text))
                .font(theme::regular(12.5))
                .color(color)
        };
        theme::section(ui, concat!("Hyper30X ", env!("CARGO_PKG_VERSION")), |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(done_of_all())
                        .font(theme::semibold(34.0))
                        .color(TEXT),
                );
                ui.label(small("cosas hechas", MUTED));
            });
            ui.add_space(4.0);
            let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
            paint_parts(ui.painter(), bar);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (text, color) in legend() {
                    let (dot, _) = ui.allocate_exact_size(vec2(8.0, 16.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.0, color);
                    ui.label(small(&text, TEXT));
                    ui.add_space(10.0);
                }
            });
            ui.add_space(6.0);
            ui.label(small(NOTE, MUTED));
            ui.add_space(10.0);
        });
        theme::section(ui, "FPS medidos", |ui| {
            ui.add_space(6.0);
            for one in &MEASURED {
                let (rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
                let painter = ui.painter();
                let text = |x: f32, align, text: &str, font| {
                    painter.text(Pos2::new(x, rect.center().y), align, text, font, TEXT);
                };
                text(
                    rect.left(),
                    Align2::LEFT_CENTER,
                    tr(one.name),
                    theme::regular(14.5),
                );
                text(
                    rect.right(),
                    Align2::RIGHT_CENTER,
                    &frames(one),
                    theme::semibold(13.5),
                );
                let from = rect.left() + 210.0;
                let wide = (rect.right() - 92.0 - from).max(40.0);
                let bar =
                    Rect::from_min_size(Pos2::new(from, rect.center().y - 4.0), vec2(wide, 8.0));
                paint_measure(painter, bar, one);
            }
            ui.add_space(4.0);
            ui.label(small(WHERE, MUTED));
            ui.add_space(10.0);
        });
        theme::section(ui, "De qué motor nace cada uno", |ui| {
            for (i, base) in BASES.iter().enumerate() {
                theme::row(ui, i == 0, base.ours, Some(base.from), |ui| {
                    if let Some(standing) = standing(base, self.watch.board()) {
                        ui.label(
                            RichText::new(standing)
                                .font(theme::semibold(13.5))
                                .color(TEXT),
                        );
                        ui.label(small("En PortWatch", MUTED));
                    }
                });
            }
        });
        for group in &GROUPS {
            theme::section(ui, group.name, |ui| {
                for (i, item) in group.items.iter().enumerate() {
                    theme::row(ui, i == 0, item.name, Some(item.detail), |ui| {
                        let (word, color) = word(item.state);
                        ui.label(
                            RichText::new(tr(word))
                                .font(theme::semibold(13.5))
                                .color(color),
                        );
                    });
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_is_told_as_one() {
        let of = |low, high| {
            frames(&Measure {
                name: "",
                fps: (low, high),
                ours: true,
            })
        };
        assert_eq!(of(32.0, 32.0), "32 FPS");
        assert_eq!(of(34.0, 39.0), "34–39 FPS");
    }

    #[test]
    fn the_legend_adds_up_to_all() {
        let number = |text: &str| -> usize {
            let digits = text.split(' ').next().unwrap();
            digits.parse().unwrap()
        };
        let all = done_of_all();
        let sum: usize = legend().iter().map(|(text, _)| number(text)).sum();
        assert_eq!(all, format!("{} de {sum}", number(&legend()[0].0)));
    }

    #[test]
    fn without_the_site_there_is_no_standing() {
        assert_eq!(standing(&BASES[0], None), None);
        assert_eq!(standing(&BASES[0], Some(&Board::default())), None);
    }
}
