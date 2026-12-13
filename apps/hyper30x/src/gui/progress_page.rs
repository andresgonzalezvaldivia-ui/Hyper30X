//! The Progreso page: how far the PC ports of the game have come, as the
//! players of PortWatch VI score them (`crate::portwatch`). Hyper30X's own is
//! the next page's (`our_engine_page`). What it shows and how it is drawn is
//! shared with Big Picture's.

use std::time::SystemTime;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Painter, Pos2, Rect, RichText, Sense, vec2,
};

use super::i18n::{self, tr, trf};
use super::theme::{self, ACCENT, BORDER, MUTED, RAISED, SUBTLE, TEXT, mix};
use super::{Launcher, extras_page, open_link};
use crate::consola::when;
use crate::portwatch::{self, Port, STEPS, Watch};

/// The ports the page ranks: as many as the site's first page.
const SHOWN: usize = 10;
/// What the score means, under the first one's.
pub(super) const MEANING: &str = "Al 30 % ya se puede jugar. De ahí al 100 cuenta lo bien que va: \
                                  los FPS, lo que se parece a la consola y la memoria que pide.";

/// A score, as the language writes it: "91,3 %", "91.3%".
pub(super) fn percent(score: f32) -> String {
    match i18n::current() {
        i18n::Lang::Es => format!("{score:.1} %").replace('.', ","),
        i18n::Lang::En => format!("{score:.1}%"),
    }
}

/// A count with its thousands apart: "4.889", "4,889".
pub(super) fn thousands(count: u64) -> String {
    let point = match i18n::current() {
        i18n::Lang::Es => '.',
        i18n::Lang::En => ',',
    };
    let digits = count.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(point);
        }
        out.push(digit);
    }
    out
}

/// How a port plays, in a few words: its frames a second, its picture, and
/// (when `whole`) the memory it needs; or how far it gets.
pub(super) fn plays(port: &Port, whole: bool) -> String {
    let (name, at) = STEPS[port.reached];
    if at < 30.0 {
        return tr(name).to_owned();
    }
    let mut parts = vec![format!("{:.0} FPS", port.fps)];
    let picture = format!("{:.0}", port.picture * 100.0);
    parts.push(trf("imagen {n} %", &[("n", &picture)]));
    if whole {
        for (gigabytes, of) in [
            (port.video, "{n} GB de vídeo"),
            (port.memory, "{n} GB de RAM"),
        ] {
            if gigabytes > 0.0 {
                parts.push(trf(of, &[("n", &format!("{gigabytes:.0}"))]));
            }
        }
    }
    parts.join(" · ")
}

/// How it was tried: with ray tracing or not, on what cards, by how many.
fn tried(port: &Port) -> String {
    let rays = if port.rays {
        "con trazado de rayos"
    } else {
        "sin trazado de rayos"
    };
    let mut parts = vec![tr(rays).to_owned()];
    if !port.cards.is_empty() {
        parts.push(port.cards.join(", "));
    }
    let players = thousands(port.testers);
    parts.push(trf("{n} jugadores", &[("n", &players)]));
    parts.join(" · ")
}

/// Who makes a port, by where its source is.
fn maker(port: &Port) -> &str {
    port.repo.split('/').next().unwrap_or_default()
}

/// The first of the race, in words.
pub(super) fn leader(port: &Port) -> String {
    let players = thousands(port.testers);
    trf(
        "{name} va el primero. Lo han probado {n} jugadores.",
        &[("name", &port.name), ("n", &players)],
    )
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
    /// Progreso: the first of the race, what its score means, the race and
    /// the news.
    pub(super) fn progress_page(&mut self, ui: &mut egui::Ui) {
        theme::header(
            ui,
            "Progreso",
            "Cómo van los motores de GTA VI en PC, según los jugadores que los prueban en \
             PortWatch VI. Se lee cada 30 minutos.",
        );
        if let Some(board) = self.watch.board() {
            if let Some(first) = board.ports.first() {
                theme::section(ui, "El que va más lejos", |ui| {
                    hero(ui, first.score);
                    for text in [leader(first).as_str(), tr(MEANING)] {
                        ui.label(RichText::new(text).font(theme::regular(12.5)).color(MUTED));
                    }
                    ui.add_space(10.0);
                });
            }
            theme::section(ui, "Clasificación", |ui| {
                for (i, port) in board.ports.iter().take(SHOWN).enumerate() {
                    ranked(ui, i + 1, port);
                }
            });
            ui.add_space(6.0);
            let (players, enough) = (thousands(board.testers), portwatch::ENOUGH);
            let note = trf(
                "{n} jugadores han probado algún motor. Un motor sale aquí cuando lo han \
                 probado {enough}.",
                &[("n", &players), ("enough", &enough)],
            );
            ui.label(RichText::new(note).font(theme::regular(12.5)).color(SUBTLE));
            if !board.news.is_empty() {
                theme::section(ui, "Novedades (en inglés)", |ui| {
                    for (i, told) in board.news.iter().take(6).enumerate() {
                        theme::row(ui, i == 0, &told.text, Some(&told.date), |_| {});
                    }
                });
            }
        }
        theme::section(ui, "PortWatch VI", |ui| {
            let mut again = false;
            let detail = read_when(&self.watch);
            let free = !self.watch.coming();
            theme::row(ui, true, "Hecho por 4lwayz", Some(&detail), |ui| {
                if ui.add(theme::secondary("Abrir la página")).clicked() {
                    open_link(portwatch::SITE);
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

/// A port of the race: its place, its name and its score, its bar, and how
/// it plays.
fn ranked(ui: &mut egui::Ui, place: usize, port: &Port) {
    if place > 1 {
        theme::divider(ui);
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let (at, _) = ui.allocate_exact_size(vec2(16.0, 20.0), Sense::hover());
        ui.painter().text(
            at.right_center(),
            Align2::RIGHT_CENTER,
            place,
            theme::regular(13.0),
            SUBTLE,
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(&port.name)
                .font(theme::semibold(14.5))
                .color(TEXT),
        );
        ui.label(
            RichText::new(maker(port))
                .font(theme::regular(12.5))
                .color(SUBTLE),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(percent(port.score))
                    .font(theme::semibold(14.5))
                    .color(TEXT),
            );
        });
    });
    ui.add_space(4.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    let bar = Rect::from_min_max(rect.min + vec2(30.0, 0.0), rect.max);
    paint_bar(ui.painter(), bar, port.score / 100.0, bar_color(place == 1));
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.add_space(30.0);
        let how = format!("{} · {}", plays(port, true), tried(port));
        ui.label(RichText::new(how).font(theme::regular(12.5)).color(MUTED));
    });
    ui.add_space(8.0);
}

/// The colour of a bar: the one the page is about, or one to compare it with.
pub(super) fn bar_color(main: bool) -> Color32 {
    if main {
        ACCENT
    } else {
        mix(BORDER, MUTED, 0.55)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port() -> Port {
        Port {
            name: "vodka".to_owned(),
            repo: "skuza-oss/vodka".to_owned(),
            score: 93.8,
            reached: 5,
            rays: false,
            testers: 1274,
            fps: 33.2,
            picture: 0.78,
            video: 8.0,
            memory: 11.0,
            cards: vec!["NVIDIA"],
        }
    }

    #[test]
    fn a_port_is_told_in_a_line() {
        let port = port();
        assert_eq!(
            plays(&port, true),
            "33 FPS · imagen 78 % · 8 GB de vídeo · 11 GB de RAM"
        );
        assert_eq!(plays(&port, false), "33 FPS · imagen 78 %");
        assert_eq!(
            tried(&port),
            "sin trazado de rayos · NVIDIA · 1.274 jugadores"
        );
        assert_eq!(maker(&port), "skuza-oss");
        assert_eq!(
            leader(&port),
            "vodka va el primero. Lo han probado 1.274 jugadores."
        );
    }

    #[test]
    fn what_is_not_known_is_not_told() {
        let port = Port {
            repo: String::new(),
            rays: true,
            video: 0.0,
            cards: Vec::new(),
            ..port()
        };
        assert_eq!(plays(&port, true), "33 FPS · imagen 78 % · 11 GB de RAM");
        assert_eq!(tried(&port), "con trazado de rayos · 1.274 jugadores");
        assert_eq!(maker(&port), "");
        // Before it can be played there is only how far it gets.
        let port = Port { reached: 2, ..port };
        assert_eq!(plays(&port, true), "Primera imagen");
    }

    #[test]
    fn counts_are_easy_to_read() {
        for (count, told) in [
            (0, "0"),
            (274, "274"),
            (4889, "4.889"),
            (1_234_567, "1.234.567"),
        ] {
            assert_eq!(thousands(count), told);
        }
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
}
