//! A notice at the top right: a dark rounded card, its icon in a circle of
//! the player's colour (red for what went wrong), its title and its detail
//! (up to three lines).

use eframe::egui::{Align2, Color32, CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind, vec2};

use super::super::theme::{self, BORDER, ERROR, MUTED, TEXT};
use super::icons::{self, Icon};
use crate::consola::notices::{Notice, NoticeKind};

/// How wide a notice is at 1080p, and its height with one line of detail.
const WIDTH: f32 = 480.0;
const HEIGHT: f32 = 76.0;

/// A notice's card over the game (its own window): room for two lines of
/// detail.
pub fn card_size(s: f32) -> eframe::egui::Vec2 {
    vec2(WIDTH * s, (HEIGHT + 22.0) * s)
}

/// A notice filling `card` (its window, over the game): square corners,
/// since the window around them could not be see-through. Its content
/// slides down into the card and back up out of it, `shown` of the way in
/// (0 to 1).
pub fn paint_in(p: &Painter, card: Rect, s: f32, notice: &Notice, accent: Color32, shown: f32) {
    p.rect(
        card,
        CornerRadius::ZERO,
        Color32::from_rgb(0x1E, 0x20, 0x24),
        Stroke::new(1.0_f32, BORDER),
        StrokeKind::Inside,
    );
    let p = &p.with_clip_rect(card.shrink(1.0));
    let card = card.translate(vec2(0.0, -(1.0 - shown) * card.height()));
    let icon_room = HEIGHT * s;
    let (icon, fill) = icon_of(notice.kind, accent);
    icons::in_circle(
        p,
        Pos2::new(card.left() + icon_room / 2.0, card.top() + icon_room / 2.0),
        icon_room * 0.34,
        icon,
        fill,
        Color32::WHITE,
    );
    let left = card.left() + icon_room + 2.0 * s;
    let title_y = card.top() + icon_room / 2.0 - 2.0 * s;
    p.text(
        Pos2::new(left, title_y),
        Align2::LEFT_BOTTOM,
        &notice.title,
        theme::semibold(18.0 * s),
        TEXT,
    );
    let detail = p.layout(
        notice.detail.clone(),
        theme::regular(15.0 * s),
        MUTED,
        card.right() - left - 16.0 * s,
    );
    p.with_clip_rect(card.shrink(4.0 * s)).galley(
        Pos2::new(left, title_y + 4.0 * s),
        detail,
        MUTED,
    );
}

/// A notice's icon and the colour of its circle.
fn icon_of(kind: NoticeKind, accent: Color32) -> (Icon, Color32) {
    match kind {
        NoticeKind::Milestone => (Icon::Trophy, accent),
        NoticeKind::Capture => (Icon::Camera, accent),
        NoticeKind::PadOn | NoticeKind::PadOff => (Icon::Pad, accent),
        NoticeKind::BatteryLow => (Icon::Battery(1), ERROR),
        NoticeKind::Prepared => (Icon::Check, accent),
        NoticeKind::Info => (Icon::Bell, accent),
        NoticeKind::Error => (Icon::Close, ERROR),
    }
}

/// A notice at the top right of `screen`, dropped `shown` of the way in
/// from above the top (0 to 1).
pub fn paint(p: &Painter, screen: Rect, s: f32, notice: &Notice, accent: Color32, shown: f32) {
    let icon_room = HEIGHT * s;
    let text_width = WIDTH * s - icon_room - 24.0 * s;
    let detail = p.layout(
        notice.detail.clone(),
        theme::regular(15.0 * s),
        MUTED,
        text_width,
    );
    // At most three lines of detail make the card taller.
    let line = 15.0 * s * 1.3;
    let extra = (detail.size().y.min(line * 3.0) - line).max(0.0);
    let card = Rect::from_min_size(
        Pos2::new(
            screen.right() - WIDTH * s - 28.0 * s,
            screen.top() + 28.0 * s,
        ),
        vec2(WIDTH * s, HEIGHT * s + extra),
    );
    let card = card.translate(vec2(
        0.0,
        -(1.0 - shown) * (card.bottom() - screen.top() + 8.0 * s),
    ));
    p.rect(
        card,
        CornerRadius::same((HEIGHT * s / 2.0).round().clamp(0.0, 255.0) as u8),
        Color32::from_rgb(0x1E, 0x20, 0x24),
        Stroke::new(1.0_f32, BORDER),
        StrokeKind::Inside,
    );
    let (icon, fill) = match notice.kind {
        NoticeKind::Milestone => (Icon::Trophy, accent),
        NoticeKind::Capture => (Icon::Camera, accent),
        NoticeKind::PadOn | NoticeKind::PadOff => (Icon::Pad, accent),
        NoticeKind::BatteryLow => (Icon::Battery(1), ERROR),
        NoticeKind::Prepared => (Icon::Check, accent),
        NoticeKind::Info => (Icon::Bell, accent),
        NoticeKind::Error => (Icon::Close, ERROR),
    };
    icons::in_circle(
        p,
        Pos2::new(card.left() + icon_room / 2.0, card.top() + icon_room / 2.0),
        icon_room * 0.34,
        icon,
        fill,
        Color32::WHITE,
    );
    let left = card.left() + icon_room + 2.0 * s;
    let title_y = card.top() + icon_room / 2.0 - 2.0 * s;
    p.text(
        Pos2::new(left, title_y),
        Align2::LEFT_BOTTOM,
        &notice.title,
        theme::semibold(18.0 * s),
        TEXT,
    );
    let clip = Rect::from_min_max(
        Pos2::new(left, title_y + 4.0 * s),
        Pos2::new(card.right() - 16.0 * s, card.bottom() - 8.0 * s),
    );
    p.with_clip_rect(clip)
        .galley(Pos2::new(left, title_y + 4.0 * s), detail, MUTED);
}
