//! Progreso, for the sofa, on two tabs (LB and RB): how far the PC ports of
//! the game have come, by the players of PortWatch VI, and Nuestro motor,
//! how Hyper30X goes (the desktop window's two pages have the rest).

use eframe::egui::{self, Align2, Color32, CornerRadius, Painter, Pos2, Rect, vec2};

use super::super::gamepad::Press;
use super::super::i18n::{tr, trf};
use super::super::our_engine_page::{
    NOTE, WHERE, done_of_all, frames, legend, paint_measure, paint_parts, standing, word,
};
use super::super::progress_page::{
    MEANING, bar_color, leader, paint_bar, paint_way, percent, plays, read_when,
};
use super::super::theme::{self, ACCENT, MUTED, SUBTLE, TEXT};
use super::{Launcher, clock, hints, nav, tabs};
use crate::our_engine::{BASES, GROUPS, MEASURED};

/// The ports ranked.
const SHOWN: usize = 10;
const CARD: Color32 = Color32::from_rgb(0x1E, 0x20, 0x24);

/// Where things are drawn: the window, its height in pixels, its margin, and
/// the middle between the two columns.
struct Space<'a> {
    painter: &'a Painter,
    rect: Rect,
    h: f32,
    left: f32,
    middle: f32,
    right: f32,
    top: f32,
}

impl Space<'_> {
    /// A card from one corner to another; what is inside its edge.
    fn card(&self, from: Pos2, to: Pos2) -> Rect {
        let r = Rect::from_min_max(from, to);
        self.painter.rect_filled(r, CornerRadius::same(6), CARD);
        r.shrink(self.pad())
    }

    fn pad(&self) -> f32 {
        0.024 * self.h
    }

    fn gap(&self) -> f32 {
        0.016 * self.h
    }

    /// The lowest a card goes: over the buttons.
    fn end(&self) -> f32 {
        self.rect.bottom() - 0.085 * self.h
    }

    fn say(&self, at: Pos2, align: Align2, text: &str, size: f32, color: Color32) -> Rect {
        let font = theme::regular(size * self.h);
        self.painter.text(at, align, text, font, color)
    }

    fn strong(&self, at: Pos2, align: Align2, text: &str, size: f32) -> Rect {
        let font = theme::semibold(size * self.h);
        self.painter.text(at, align, text, font, TEXT)
    }

    /// A text in as many lines as it needs to be `wide`; how far down it
    /// ends.
    fn lines(&self, at: Pos2, text: &str, size: f32, wide: f32) -> f32 {
        let font = theme::regular(size * self.h);
        let text = self.painter.layout(text.to_owned(), font, MUTED, wide);
        let end = at.y + text.size().y;
        self.painter.galley(at, text, MUTED);
        end
    }
}

impl Launcher {
    /// Progreso, the whole window.
    pub(super) fn big_progress_page(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
    ) {
        for press in presses {
            match press {
                Press::Back => {
                    self.big.go_back();
                    return;
                }
                Press::Lb => self.big.our_engine = false,
                Press::Rb => self.big.our_engine = true,
                Press::Accept => self.watch.ask(),
                _ => {}
            }
        }
        let (h, w) = (rect.height(), rect.width());
        let margin = 0.042 * w;
        let painter = ui.painter().clone();
        let space = Space {
            painter: &painter,
            rect,
            h,
            left: rect.left() + margin,
            middle: rect.left() + 0.54 * w,
            right: rect.right() - margin,
            top: rect.top() + 0.165 * h,
        };
        let top = |x: f32, y: f32| Pos2::new(x, rect.top() + y * h);
        let ours = self.big.our_engine;
        space.strong(
            top(space.left, 0.045),
            Align2::LEFT_TOP,
            tr("Progreso"),
            0.032,
        );
        space.strong(top(space.right, 0.05), Align2::RIGHT_TOP, &clock(), 0.024);
        let names = ["PortWatch VI", "Nuestro motor"];
        tabs(
            &painter,
            top(space.left, 0.105),
            h,
            &names,
            usize::from(ours),
        );
        let mut keys = vec![("LB RB", "RePág AvPág", "Pestaña"), ("B", "Esc", "Volver")];
        if ours {
            self.our_engine_tab(&space);
        } else {
            space.say(
                top(space.right, 0.124),
                Align2::RIGHT_CENTER,
                &read_when(&self.watch),
                0.017,
                MUTED,
            );
            self.race_tab(&space);
            keys.insert(0, ("A", "Enter", "Leer ahora"));
        }
        hints(&painter, rect, s, self.big.pad.connected(), &keys);
    }

    /// The race of the ports: the first one's way, the ranking and the news.
    fn race_tab(&self, space: &Space) {
        let Some(board) = self.watch.board() else {
            return;
        };
        let Some(first) = board.ports.first() else {
            return;
        };
        let h = space.h;
        let end = space.top + 0.4 * h;
        let best = space.card(
            Pos2::new(space.left, space.top),
            Pos2::new(space.middle, end),
        );
        let title = trf("El que va más lejos: {name}", &[("name", &first.name)]);
        way(space, best, &title, first.score);
        let mut y = best.top() + 0.185 * h;
        space.strong(
            Pos2::new(best.left(), y),
            Align2::LEFT_TOP,
            &plays(first, true),
            0.0185,
        );
        y += 0.042 * h;
        for text in [leader(first).as_str(), tr(MEANING)] {
            y = space.lines(Pos2::new(best.left(), y), text, 0.018, best.width()) + 0.014 * h;
        }
        // The ranking.
        let list = space.card(
            Pos2::new(space.middle + space.gap(), space.top),
            Pos2::new(space.right, space.end()),
        );
        let tall = list.height() / SHOWN as f32;
        for (i, port) in board.ports.iter().take(SHOWN).enumerate() {
            let y = list.top() + (i as f32 + 0.5) * tall;
            let x = list.left();
            space.say(
                Pos2::new(x + 0.022 * h, y),
                Align2::RIGHT_CENTER,
                &(i + 1).to_string(),
                0.017,
                SUBTLE,
            );
            let name = nav::ellipsize(&port.name, 24);
            space.strong(
                Pos2::new(x + 0.036 * h, y - 0.001 * h),
                Align2::LEFT_BOTTOM,
                &name,
                0.019,
            );
            space.say(
                Pos2::new(x + 0.036 * h, y + 0.001 * h),
                Align2::LEFT_TOP,
                &plays(port, false),
                0.015,
                MUTED,
            );
            space.strong(
                Pos2::new(list.right(), y),
                Align2::RIGHT_CENTER,
                &percent(port.score),
                0.019,
            );
            let bar = Rect::from_center_size(
                Pos2::new(list.right() - 0.08 * h - 0.06 * space.rect.width(), y),
                vec2(0.12 * space.rect.width(), 0.009 * h),
            );
            paint_bar(space.painter, bar, port.score / 100.0, bar_color(i == 0));
        }
        // The news.
        let news = space.card(
            Pos2::new(space.left, end + space.gap()),
            Pos2::new(space.middle, space.end()),
        );
        let inside = space.painter.with_clip_rect(news);
        let tall = 0.034 * h;
        let shown = (news.height() / tall).round() as usize;
        for (i, told) in board.news.iter().take(shown).enumerate() {
            let y = news.top() + i as f32 * tall;
            let date = inside.text(
                Pos2::new(news.left(), y),
                Align2::LEFT_TOP,
                &told.date,
                theme::regular(0.0165 * h),
                SUBTLE,
            );
            inside.text(
                Pos2::new(date.right() + 0.016 * h, y),
                Align2::LEFT_TOP,
                &told.text,
                theme::regular(0.0175 * h),
                TEXT,
            );
        }
    }

    /// Nuestro motor: how much is done, the frames a second measured and
    /// where each engine of ours comes from; each thing at the right.
    fn our_engine_tab(&self, space: &Space) {
        let h = space.h;
        let done = space.card(
            Pos2::new(space.left, space.top),
            Pos2::new(space.middle, space.top + 0.28 * h),
        );
        let title = concat!("Hyper30X ", env!("CARGO_PKG_VERSION"));
        space.say(done.min, Align2::LEFT_TOP, title, 0.02, MUTED);
        let count = space.strong(
            done.min + vec2(0.0, 0.024 * h),
            Align2::LEFT_TOP,
            &done_of_all(),
            0.052,
        );
        space.say(
            Pos2::new(count.right() + 0.014 * h, count.bottom() - 0.011 * h),
            Align2::LEFT_BOTTOM,
            tr("cosas hechas"),
            0.02,
            MUTED,
        );
        let bar = Rect::from_min_size(done.min + vec2(0.0, 0.1 * h), vec2(done.width(), 0.014 * h));
        paint_parts(space.painter, bar);
        let mut x = done.left();
        let y = bar.bottom() + 0.024 * h;
        for (text, color) in legend() {
            let dot = Pos2::new(x + 0.006 * h, y);
            space.painter.circle_filled(dot, 0.006 * h, color);
            let at = Pos2::new(x + 0.02 * h, y);
            x = space
                .say(at, Align2::LEFT_CENTER, &text, 0.0175, TEXT)
                .right()
                + 0.028 * h;
        }
        let at = Pos2::new(done.left(), y + 0.026 * h);
        space.lines(at, tr(NOTE), 0.0165, done.width());
        // The frames a second.
        let top = done.bottom() + space.pad() + space.gap();
        let speed = space.card(
            Pos2::new(space.left, top),
            Pos2::new(space.middle, top + 0.265 * h),
        );
        space.say(speed.min, Align2::LEFT_TOP, tr("FPS medidos"), 0.02, MUTED);
        let mut y = speed.top() + 0.055 * h;
        for one in &MEASURED {
            space.say(
                Pos2::new(speed.left(), y),
                Align2::LEFT_CENTER,
                tr(one.name),
                0.0185,
                TEXT,
            );
            space.strong(
                Pos2::new(speed.right(), y),
                Align2::RIGHT_CENTER,
                &frames(one),
                0.0185,
            );
            let from = Pos2::new(speed.left() + 0.29 * h, y - 0.005 * h);
            let wide = speed.right() - 0.12 * h - from.x;
            let bar = Rect::from_min_size(from, vec2(wide, 0.01 * h));
            paint_measure(space.painter, bar, one);
            y += 0.037 * h;
        }
        space.lines(Pos2::new(speed.left(), y), tr(WHERE), 0.0165, speed.width());
        // Where ours come from.
        let top = speed.bottom() + space.pad() + space.gap();
        let from = space.card(
            Pos2::new(space.left, top),
            Pos2::new(space.middle, space.end()),
        );
        let tall = from.height() / BASES.len() as f32;
        for (i, base) in BASES.iter().enumerate() {
            let y = from.top() + (i as f32 + 0.5) * tall;
            let name = space.strong(
                Pos2::new(from.left(), y),
                Align2::LEFT_CENTER,
                base.ours,
                0.0185,
            );
            let mut text = trf("nace de {name}", &[("name", &tr(base.from))]);
            if let Some(standing) = standing(base, self.watch.board()) {
                text = format!("{text} · {}: {standing}", tr("En PortWatch"));
            }
            space.say(
                Pos2::new(name.right() + 0.014 * h, y),
                Align2::LEFT_CENTER,
                &text,
                0.0175,
                MUTED,
            );
        }
        // Each thing.
        let list = space.card(
            Pos2::new(space.middle + space.gap(), space.top),
            Pos2::new(space.right, space.end()),
        );
        let rows: usize = GROUPS.iter().map(|group| 1 + group.items.len()).sum();
        let tall = list.height() / rows as f32;
        let mut y = list.top() + 0.5 * tall;
        for group in &GROUPS {
            let name = tr(group.name).to_uppercase();
            space.say(
                Pos2::new(list.left(), y),
                Align2::LEFT_CENTER,
                &name,
                0.0155,
                SUBTLE,
            );
            y += tall;
            for item in group.items {
                let (word, color) = word(item.state);
                let dot = Pos2::new(list.left() + 0.006 * h, y);
                space.painter.circle_filled(dot, 0.006 * h, color);
                space.say(
                    Pos2::new(list.left() + 0.022 * h, y),
                    Align2::LEFT_CENTER,
                    tr(item.name),
                    0.0185,
                    TEXT,
                );
                space.say(
                    Pos2::new(list.right(), y),
                    Align2::RIGHT_CENTER,
                    tr(word),
                    0.017,
                    MUTED,
                );
                y += tall;
            }
        }
    }
}

/// A name, its score in large and the way it has gone, at the top of `rect`.
fn way(space: &Space, rect: Rect, name: &str, score: f32) {
    let h = space.h;
    space.say(rect.min, Align2::LEFT_TOP, name, 0.02, MUTED);
    space.strong(
        rect.min + vec2(0.0, 0.024 * h),
        Align2::LEFT_TOP,
        &percent(score),
        0.052,
    );
    let bar = Rect::from_min_size(rect.min + vec2(0.0, 0.1 * h), vec2(rect.width(), 0.014 * h));
    paint_way(space.painter, bar, score, ACCENT, 0.0155 * h);
}
