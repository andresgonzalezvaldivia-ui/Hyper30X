//! Progreso: how far the PC ports of the game have come, for the sofa.
//! Hyper30X's way and the best port's at the left, the ranking at the
//! right, the last news below (the desktop window's page has the rest).

use eframe::egui::{self, Align2, Color32, CornerRadius, Painter, Pos2, Rect, vec2};

use super::super::gamepad::Press;
use super::super::i18n::{tr, trf};
use super::super::progress_page::{
    bar_color, paint_bar, paint_way, percent, ranking, read_when, three,
};
use super::super::theme::{self, ACCENT, MUTED, SUBTLE, TEXT};
use super::{Launcher, clock, hints, nav};
use crate::portwatch::HYPER;

/// The ports ranked.
const SHOWN: usize = 9;
const CARD: Color32 = Color32::from_rgb(0x1E, 0x20, 0x24);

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
                Press::Accept => self.watch.ask(),
                _ => {}
            }
        }
        let h = rect.height();
        let w = rect.width();
        let margin = 0.042 * w;
        let painter = ui.painter().clone();
        let say = |at: Pos2, align, text: &str, size: f32, color| {
            painter.text(at, align, text, theme::regular(size * h), color)
        };
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.045 * h),
            Align2::LEFT_TOP,
            tr("Progreso"),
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
        say(
            Pos2::new(rect.left() + margin, rect.top() + 0.095 * h),
            Align2::LEFT_TOP,
            &read_when(&self.watch),
            0.017,
            MUTED,
        );
        let (top, gap) = (rect.top() + 0.14 * h, 0.016 * h);
        let middle = rect.left() + 0.54 * w;
        let left = rect.left() + margin;
        let pad = 0.024 * h;
        let card = |from: Pos2, to: Pos2| {
            let r = Rect::from_min_max(from, to);
            painter.rect_filled(r, CornerRadius::same(6), CARD);
            r.shrink(pad)
        };
        // Hyper30X's way, and what it is made of.
        let ours = card(Pos2::new(left, top), Pos2::new(middle, top + 0.345 * h));
        let score = HYPER.score();
        way(&painter, ours, "Hyper30X", score, h);
        let parts = HYPER.parts();
        let wide = ours.width() / parts.len() as f32;
        for (i, (name, done, _)) in parts.iter().enumerate() {
            let at = Pos2::new(ours.left() + i as f32 * wide, ours.top() + 0.18 * h);
            say(at, Align2::LEFT_TOP, tr(name), 0.0165, MUTED);
            let bar =
                Rect::from_min_size(at + vec2(0.0, 0.027 * h), vec2(wide - 0.02 * h, 0.007 * h));
            paint_bar(&painter, bar, *done as f32, ACCENT);
            say(
                at + vec2(0.0, 0.039 * h),
                Align2::LEFT_TOP,
                &percent(100.0 * *done as f32),
                0.0165,
                TEXT,
            );
        }
        let note = tr("Cuenta nuestra con la regla de PortWatch, que no sigue a Hyper30X.");
        say(
            ours.left_bottom(),
            Align2::LEFT_BOTTOM,
            note,
            0.0155,
            SUBTLE,
        );
        let Some(board) = self.watch.board() else {
            hints(
                &painter,
                rect,
                s,
                self.big.pad.connected(),
                &[("A", "Enter", "Leer ahora"), ("B", "Esc", "Volver")],
            );
            return;
        };
        // The best port's.
        let top_best = ours.bottom() + pad + gap;
        let best = card(
            Pos2::new(left, top_best),
            Pos2::new(middle, top_best + 0.23 * h),
        );
        let name = board.ports.first().map_or("", |port| port.name.as_str());
        let title = trf("El que va más lejos: {name}", &[("name", &name)]);
        way(&painter, best, &title, board.best(), h);
        say(
            best.left_bottom(),
            Align2::LEFT_BOTTOM,
            &three(board),
            0.0165,
            MUTED,
        );
        // The ranking.
        let end = best.bottom() + pad;
        let list = card(
            Pos2::new(middle + gap, top),
            Pos2::new(rect.right() - margin, end),
        );
        let tall = list.height() / SHOWN as f32;
        for (i, line) in ranking(board, SHOWN).iter().enumerate() {
            let y = list.top() + (i as f32 + 0.5) * tall;
            let x = list.left();
            say(
                Pos2::new(x + 0.022 * h, y),
                Align2::RIGHT_CENTER,
                &line.place.to_string(),
                0.017,
                SUBTLE,
            );
            let font = if line.ours {
                theme::semibold(0.02 * h)
            } else {
                theme::regular(0.02 * h)
            };
            painter.text(
                Pos2::new(x + 0.036 * h, y - 0.001 * h),
                Align2::LEFT_BOTTOM,
                nav::ellipsize(&line.name, 26),
                font,
                TEXT,
            );
            say(
                Pos2::new(x + 0.036 * h, y + 0.001 * h),
                Align2::LEFT_TOP,
                &line.detail,
                0.015,
                MUTED,
            );
            painter.text(
                Pos2::new(list.right(), y),
                Align2::RIGHT_CENTER,
                percent(line.score),
                theme::semibold(0.019 * h),
                TEXT,
            );
            let bar = Rect::from_center_size(
                Pos2::new(list.right() - 0.08 * h - 0.06 * w, y),
                vec2(0.12 * w, 0.009 * h),
            );
            paint_bar(&painter, bar, line.score / 100.0, bar_color(line.ours));
        }
        // The news.
        let news = card(
            Pos2::new(left, end + gap),
            Pos2::new(rect.right() - margin, rect.bottom() - 0.085 * h),
        );
        let inside = painter.with_clip_rect(news);
        for (i, told) in board.news.iter().take(4).enumerate() {
            let y = news.top() + i as f32 * 0.031 * h;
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
        hints(
            &painter,
            rect,
            s,
            self.big.pad.connected(),
            &[("A", "Enter", "Leer ahora"), ("B", "Esc", "Volver")],
        );
    }
}

/// A name, its score in large and the way it has gone, at the top of `rect`.
fn way(painter: &Painter, rect: Rect, name: &str, score: f32, h: f32) {
    painter.text(
        rect.min,
        Align2::LEFT_TOP,
        name,
        theme::regular(0.02 * h),
        MUTED,
    );
    painter.text(
        rect.min + vec2(0.0, 0.024 * h),
        Align2::LEFT_TOP,
        percent(score),
        theme::semibold(0.052 * h),
        TEXT,
    );
    let bar = Rect::from_min_size(rect.min + vec2(0.0, 0.1 * h), vec2(rect.width(), 0.014 * h));
    paint_way(painter, bar, score, ACCENT, 0.0155 * h);
}
