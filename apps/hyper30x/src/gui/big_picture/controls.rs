//! Controles y teclas: the keyboard's keys for the game's controls, as the
//! desktop window's Teclas page sets them. Here they are only shown:
//! changing them takes the keyboard and the mouse, so A opens that page.

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, vec2};

use super::super::gamepad::Press;
use super::super::i18n::tr;
use super::super::theme::{self, BORDER, MUTED, TEXT};
use super::motion::Spot;
use super::{Launcher, accent_of, clock, hints, nav, page_time};

impl Launcher {
    /// Controles y teclas, the whole window.
    pub(super) fn controls_page(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
    ) {
        for &press in presses {
            match press {
                Press::Back => {
                    self.big.go_back();
                    return;
                }
                Press::Accept => {
                    self.page = super::super::Page::Keys;
                    self.set_mode(super::super::Mode::Desktop, &ui.ctx().clone());
                    return;
                }
                _ => {}
            }
        }
        let accent = accent_of(&self.consola);
        let h = rect.height();
        let w = rect.width();
        let margin = 0.042 * w;
        let painter = ui.painter().clone();
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.045 * h),
            Align2::LEFT_TOP,
            tr("Controles y teclas"),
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
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.1 * h),
            Align2::LEFT_TOP,
            tr("Con el mando, el juego usa sus propios botones. Estas son las teclas del teclado y el ratón."),
            theme::regular(0.018 * h),
            MUTED,
        );
        let keys: Vec<(&'static str, u8)> =
            self.bindings.iter().map(|(a, vk)| (a.label, vk)).collect();
        let per_column = keys.len().div_ceil(2).max(1);
        let column_w = (w - 2.0 * margin - 0.03 * w) / 2.0;
        let row_h = (0.62 * h / per_column as f32).min(0.045 * h);
        for (i, (label, vk)) in keys.iter().enumerate() {
            let column = i / per_column;
            let r = Rect::from_min_size(
                Pos2::new(
                    rect.left() + margin + column as f32 * (column_w + 0.03 * w),
                    rect.top() + 0.15 * h + (i % per_column) as f32 * row_h,
                ),
                vec2(column_w, row_h - 0.004 * h),
            );
            if i % 2 == 0 {
                painter.rect_filled(
                    r,
                    CornerRadius::same(3),
                    Color32::from_rgb(0x1A, 0x1C, 0x21),
                );
            }
            painter.text(
                Pos2::new(r.left() + 0.012 * h, r.center().y),
                Align2::LEFT_CENTER,
                nav::ellipsize(tr(label), 48),
                theme::regular((row_h * 0.45).min(0.018 * h)),
                TEXT,
            );
            painter.text(
                Pos2::new(r.right() - 0.012 * h, r.center().y),
                Align2::RIGHT_CENTER,
                hyper30x_core::keys::key_label(*vk),
                theme::semibold((row_h * 0.45).min(0.018 * h)),
                accent,
            );
        }
        let button = Rect::from_min_size(
            Pos2::new(rect.left() + margin, rect.bottom() - 0.16 * h),
            vec2(0.26 * w, 0.056 * h),
        );
        painter.rect(
            button,
            CornerRadius::same(4),
            Color32::from_rgb(0x1E, 0x20, 0x24),
            Stroke::new(1.0_f32, BORDER),
            StrokeKind::Outside,
        );
        // The page's one thing: it always has the focus.
        let spot = Spot {
            rect: button,
            round: 4.0,
        };
        self.big.aim(spot, page_time(ui));
        painter.text(
            button.center(),
            Align2::CENTER_CENTER,
            tr("Editar en el escritorio"),
            theme::regular(0.02 * h),
            TEXT,
        );
        hints(
            &painter,
            rect,
            s,
            self.big.pad.connected(),
            &[
                ("A", "Enter", "Editar en el escritorio"),
                ("B", "Esc", "Volver"),
            ],
        );
    }
}
