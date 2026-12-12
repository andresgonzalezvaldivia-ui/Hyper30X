//! The Progreso page: how far the PC ports of the game have come, and
//! Hyper30X among them (`crate::portwatch`). What it shows and how it is
//! drawn is shared with Big Picture's.

use std::process::Command;
use std::time::SystemTime;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Painter, Pos2, Rect, RichText, Sense, vec2,
};

use super::i18n::{self, tr, trf};
use super::theme::{self, ACCENT, BORDER, MUTED, RAISED, SUBTLE, TEXT, mix};
use super::{Launcher, extras_page};
use crate::consola::when;
use crate::portwatch::{self, Board, HYPER, STEPS, Watch};

/// The ports the page ranks.
const SHOWN: usize = 10;

/// A score, as the language writes it: "91,3 %", "91.3%".
pub(super) fn percent(score: f32) -> String {
    match i18n::current() {
        i18n::Lang::Es => format!("{score:.1} %").replace('.', ","),
        i18n::Lang::En => format!("{score:.1}%"),
    }
}

/// A line of the ranking.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line {
    pub place: usize,
    pub name: String,
    /// Its cards, and its frames a second when the site gives them.
    pub detail: String,
    pub score: f32,
    /// It is Hyper30X.
    pub ours: bool,
}

/// The first `shown` lines of the ranking with Hyper30X in its place, or
/// after them when it is further down.
pub(super) fn ranking(board: &Board, shown: usize) -> Vec<Line> {
    let detail = |cards: &str, fps: f32| {
        let fps = (fps > 0.0).then(|| format!("{fps:.0} FPS"));
        let cards = (!cards.is_empty()).then(|| cards.to_owned());
        [cards, fps]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let ours = Line {
        place: board.place(HYPER.score()),
        name: "Hyper30X".to_owned(),
        detail: detail("AMD, NVIDIA", HYPER.fps as f32),
        score: HYPER.score(),
        ours: true,
    };
    let mut lines: Vec<Line> = board
        .ports
        .iter()
        .enumerate()
        .map(|(i, port)| Line {
            place: i + 1 + usize::from(i + 1 >= ours.place),
            name: port.name.clone(),
            detail: detail(&port.cards.join(", "), port.fps),
            score: port.score,
            ours: false,
        })
        .collect();
    lines.insert(ours.place - 1, ours.clone());
    let last = lines.iter().position(|line| line.ours).unwrap_or(0);
    if last >= shown {
        lines.truncate(shown - 1);
        lines.push(ours);
    } else {
        lines.truncate(shown);
    }
    lines
}

/// When what is on show was read, or why there is nothing.
pub(super) fn read_when(watch: &Watch) -> String {
    let since = |at: SystemTime| {
        let secs = at
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let at = when::local(secs);
        let time = format!("{:02}:{:02}", at.hour, at.minute);
        let day = when::day_label(at, when::now()).to_lowercase();
        trf(
            "Leído de PortWatch {day} a las {time}.",
            &[("day", &day), ("time", &time)],
        )
    };
    let read = watch.taken().map(since);
    match (watch.failed(), watch.coming()) {
        (_, true) => tr("Leyendo PortWatch…").to_owned(),
        (Some(failed), _) => {
            let why = trf(
                "No pude leer PortWatch: {why}. Pruebo otra vez en unos minutos.",
                &[("why", &extras_page::why_not(failed))],
            );
            read.map_or(why.clone(), |read| format!("{read} {why}"))
        }
        _ => read.unwrap_or_default(),
    }
}

/// The mean of the best three, in words.
pub(super) fn three(board: &Board) -> String {
    trf(
        "Los tres primeros, de media: {three}.",
        &[("three", &percent(board.three))],
    )
}

/// A part done, as a bar: `done` from 0 to 1.
pub(super) fn paint_bar(painter: &Painter, rect: Rect, done: f32, color: Color32) {
    let round = CornerRadius::same((rect.height() / 2.0).min(4.0) as u8);
    painter.rect_filled(rect, round, RAISED);
    let filled = Rect::from_min_size(
        rect.min,
        vec2(rect.width() * done.clamp(0.0, 1.0), rect.height()),
    );
    painter.rect_filled(filled, round, color);
}

/// The way to the whole game, as far as `score`, with its steps marked and
/// named under it, the ones left behind brighter; `size` is their letters'.
pub(super) fn paint_way(painter: &Painter, bar: Rect, score: f32, color: Color32, size: f32) {
    paint_bar(painter, bar, score / 100.0, color);
    let x = |step: usize| bar.left() + bar.width() * STEPS[step].1 / 100.0;
    let last = STEPS.len() - 1;
    for step in 1..last {
        let mark = Rect::from_center_size(
            Pos2::new(x(step), bar.center().y),
            vec2((size * 0.16).max(2.0), bar.height()),
        );
        painter.rect_filled(mark, CornerRadius::ZERO, theme::PANEL);
    }
    let names: Vec<_> = STEPS
        .iter()
        .map(|(name, at)| {
            let color = if score >= *at { TEXT } else { SUBTLE };
            painter.layout_no_wrap(tr(name).to_owned(), theme::regular(size), color)
        })
        .collect();
    let reached = STEPS.iter().rposition(|(_, at)| score >= *at).unwrap_or(0);
    let spans: Vec<_> = (0..=last)
        .map(|step| {
            let wide = names[step].size().x;
            let left = if step == last {
                x(step) - wide
            } else {
                x(step) - wide / 2.0
            };
            (left, left + wide)
        })
        .collect();
    for step in named(&spans, reached, size * 0.8) {
        let at = Pos2::new(spans[step].0, bar.bottom() + size * 0.5);
        painter.galley(at, names[step].clone(), TEXT);
    }
}

/// The steps whose names, each from `spans.0` to `spans.1`, have room with
/// `gap` between them: the last first, then the one reached, and the rest
/// where they fit.
fn named(spans: &[(f32, f32)], reached: usize, gap: f32) -> Vec<usize> {
    let mut shown: Vec<usize> = Vec::new();
    let order = [spans.len() - 1, reached].into_iter().chain(1..spans.len());
    for step in order.filter(|step| *step > 0) {
        let (from, to) = spans[step];
        let free = shown
            .iter()
            .all(|other| from >= spans[*other].1 + gap || to + gap <= spans[*other].0);
        if free {
            shown.push(step);
        }
    }
    shown.sort_unstable();
    shown
}

impl Launcher {
    /// Progreso: Hyper30X's way, the best port, the ranking and the news.
    pub(super) fn progress_page(&mut self, ui: &mut egui::Ui) {
        theme::header(
            ui,
            "Progreso",
            "Lo cerca que están los ports de que GTA VI se pueda jugar entero en PC. Se lee de \
             PortWatch VI cada 30 minutos.",
        );
        theme::section(ui, "Hyper30X", |ui| {
            hero(ui, HYPER.score());
            let parts = HYPER.parts();
            ui.columns(parts.len(), |columns| {
                for (column, (name, done, _)) in columns.iter_mut().zip(parts) {
                    column.label(
                        RichText::new(tr(name))
                            .font(theme::regular(12.5))
                            .color(MUTED),
                    );
                    let (bar, _) = column
                        .allocate_exact_size(vec2(column.available_width(), 6.0), Sense::hover());
                    paint_bar(column.painter(), bar, done as f32, ACCENT);
                    column.label(
                        RichText::new(percent(100.0 * done as f32))
                            .font(theme::regular(12.5))
                            .color(TEXT),
                    );
                }
            });
            ui.add_space(8.0);
            let place = self.watch.board().map(|board| board.place(HYPER.score()));
            let mut note = tr(
                "PortWatch no sigue a Hyper30X: esta cuenta la hacemos nosotros, con su misma \
                 regla y con lo medido en un Ryzen 9 5950X con una RX 6950 XT.",
            )
            .to_owned();
            if let Some(place) = place {
                note.push(' ');
                note.push_str(&trf("Iría en el puesto {n}.", &[("n", &place)]));
            }
            ui.label(RichText::new(note).font(theme::regular(12.5)).color(MUTED));
            ui.add_space(10.0);
        });
        if let Some(board) = self.watch.board() {
            theme::section(ui, "El que va más lejos", |ui| {
                hero(ui, board.best());
                let name = board.ports.first().map_or("", |port| port.name.as_str());
                let mut line = format!("{name}. {}", three(board));
                if let Some(gained) = board.gained(7).filter(|gained| *gained > 0.0) {
                    line.push(' ');
                    let gained = format!("+{}", percent(gained));
                    line.push_str(&trf("En una semana: {gained}.", &[("gained", &gained)]));
                }
                ui.label(RichText::new(line).font(theme::regular(12.5)).color(MUTED));
                ui.add_space(10.0);
            });
            theme::section(ui, "Clasificación", |ui| {
                for (i, line) in ranking(board, SHOWN).iter().enumerate() {
                    ranked(ui, i == 0, line);
                }
            });
            theme::section(ui, "Novedades (en inglés)", |ui| {
                for (i, told) in board.news.iter().take(6).enumerate() {
                    theme::row(ui, i == 0, &told.text, Some(&told.date), |_| {});
                }
            });
        }
        theme::section(ui, "PortWatch VI", |ui| {
            let mut again = false;
            let detail = read_when(&self.watch);
            let free = !self.watch.coming();
            theme::row(ui, true, "Hecho por 4lwayz", Some(&detail), |ui| {
                if ui.add(theme::secondary("Abrir la página")).clicked() {
                    let _ = Command::new("explorer").arg(portwatch::SITE).spawn();
                }
                again = ui
                    .add_enabled(free, theme::secondary("Leer ahora"))
                    .clicked();
            });
            if again {
                self.watch.ask();
            }
        });
    }
}

/// A score in large, and the way it has gone.
fn hero(ui: &mut egui::Ui, score: f32) {
    ui.add_space(8.0);
    ui.label(
        RichText::new(percent(score))
            .font(theme::semibold(34.0))
            .color(TEXT),
    );
    ui.add_space(4.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let bar = Rect::from_min_size(rect.min, vec2(rect.width(), 10.0));
    paint_way(ui.painter(), bar, score, ACCENT, 11.5);
    ui.add_space(8.0);
}

/// A line of the ranking: Hyper30X's bar in the accent, the rest grey.
fn ranked(ui: &mut egui::Ui, first: bool, line: &Line) {
    if !first {
        theme::divider(ui);
    }
    ui.add_space(7.0);
    ui.horizontal(|ui| {
        let (place, _) = ui.allocate_exact_size(vec2(22.0, 20.0), Sense::hover());
        ui.painter().text(
            place.right_center(),
            Align2::RIGHT_CENTER,
            line.place,
            theme::regular(13.0),
            SUBTLE,
        );
        ui.add_space(6.0);
        let font = if line.ours {
            theme::semibold(14.5)
        } else {
            theme::regular(14.5)
        };
        ui.label(RichText::new(&line.name).font(font).color(TEXT));
        ui.label(
            RichText::new(&line.detail)
                .font(theme::regular(12.5))
                .color(MUTED),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (score, _) = ui.allocate_exact_size(vec2(58.0, 20.0), Sense::hover());
            ui.painter().text(
                score.right_center(),
                Align2::RIGHT_CENTER,
                percent(line.score),
                theme::semibold(13.5),
                TEXT,
            );
            let (bar, _) = ui.allocate_exact_size(vec2(220.0, 8.0), Sense::hover());
            paint_bar(ui.painter(), bar, line.score / 100.0, bar_color(line.ours));
        });
    });
    ui.add_space(7.0);
}

/// The colour of a bar of the ranking.
pub(super) fn bar_color(ours: bool) -> Color32 {
    if ours {
        ACCENT
    } else {
        mix(BORDER, MUTED, 0.55)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(scores: &[f32]) -> Board {
        let efforts: Vec<String> = scores
            .iter()
            .enumerate()
            .map(|(i, score)| {
                format!(
                    r#"{{"name": "P{i}", "manualScore": {score}, "gpu": ["AMD"], "gta": {{"fps": {i}}}}}"#
                )
            })
            .collect();
        portwatch::read(&format!(r#"{{"efforts": [{}]}}"#, efforts.join(","))).unwrap()
    }

    fn names(lines: &[Line]) -> Vec<(usize, &str)> {
        lines
            .iter()
            .map(|line| (line.place, line.name.as_str()))
            .collect()
    }

    #[test]
    fn hyper_is_in_its_place_among_the_ports() {
        let lines = ranking(&board(&[90.0, 80.0, 60.0, 50.0]), 4);
        assert_eq!(
            names(&lines),
            [(1, "P0"), (2, "P1"), (3, "Hyper30X"), (4, "P2")]
        );
        assert!(lines[2].ours && !lines[1].ours);
        assert_eq!(lines[0].detail, "AMD");
        assert_eq!(lines[1].detail, "AMD · 1 FPS");
    }

    #[test]
    fn the_names_of_the_steps_do_not_run_into_each_other() {
        // Wide enough for all.
        let wide = [(0.0, 5.0), (80.0, 120.0), (180.0, 220.0), (960.0, 1000.0)];
        assert_eq!(named(&wide, 2, 10.0), [1, 2, 3]);
        // Not here: the one reached and the last are the ones told.
        let tight = [(0.0, 5.0), (20.0, 60.0), (50.0, 90.0), (360.0, 400.0)];
        assert_eq!(named(&tight, 2, 10.0), [2, 3]);
        assert_eq!(named(&tight, 0, 10.0), [1, 3]);
        assert_eq!(named(&tight, 3, 10.0), [1, 3]);
    }

    #[test]
    fn further_down_it_goes_after_the_ones_shown() {
        let lines = ranking(&board(&[90.0, 89.0, 88.0, 87.0, 86.0]), 4);
        assert_eq!(
            names(&lines),
            [(1, "P0"), (2, "P1"), (3, "P2"), (6, "Hyper30X")]
        );
        // The first of all, or the only one.
        let lines = ranking(&board(&[1.0]), 4);
        assert_eq!(names(&lines), [(1, "Hyper30X"), (2, "P0")]);
    }
}
