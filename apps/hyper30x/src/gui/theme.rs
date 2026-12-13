//! The launcher's look, shared by its two faces: a neutral graphite base with
//! one blue accent, the Windows font (Segoe UI) when it is there, and the
//! widgets the pages are made of (sections and their rows, switches,
//! segmented choices, buttons, status lines and the logo).

use std::sync::Arc;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Layout, Pos2, Rect, RichText,
    Sense, Stroke, StrokeKind, Vec2, vec2,
};

use hyper30x_core::keys::Pad;

use super::i18n::tr;
use crate::logo;

pub const BG: Color32 = Color32::from_rgb(0x12, 0x13, 0x16);
pub const RAIL: Color32 = Color32::from_rgb(0x17, 0x18, 0x1C);
pub const PANEL: Color32 = Color32::from_rgb(0x1B, 0x1D, 0x21);
pub const RAISED: Color32 = Color32::from_rgb(0x25, 0x27, 0x2D);
pub const HOVER: Color32 = Color32::from_rgb(0x2D, 0x30, 0x37);
pub const BORDER: Color32 = Color32::from_rgb(0x2C, 0x2F, 0x36);
pub const TEXT: Color32 = Color32::from_rgb(0xE8, 0xEA, 0xEE);
pub const MUTED: Color32 = Color32::from_rgb(0x9B, 0xA0, 0xAB);
pub const SUBTLE: Color32 = Color32::from_rgb(0x6C, 0x71, 0x7C);
pub const ACCENT: Color32 = Color32::from_rgb(0x3D, 0x84, 0xF5);
pub const OK: Color32 = Color32::from_rgb(0x4C, 0xB7, 0x82);
pub const WARNING: Color32 = Color32::from_rgb(0xE0, 0xA4, 0x3A);
pub const ERROR: Color32 = Color32::from_rgb(0xE5, 0x5F, 0x6B);
/// The Gold Edition's name.
pub const GOLD: Color32 = Color32::from_rgb(0xE2, 0xB5, 0x3E);

const SEMIBOLD: &str = "semibold";
const BOLD: &str = "bold";

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

/// Segoe UI from the Windows folder (regular, semibold and bold) ahead of
/// egui's own fonts, which stay behind it for what it lacks; without the
/// files the two weights are egui's regular font.
fn fonts(ctx: &egui::Context) {
    let folder = std::env::var_os("WINDIR")
        .map_or_else(
            || std::path::PathBuf::from(r"C:\Windows"),
            std::path::PathBuf::from,
        )
        .join("Fonts");
    let read = |file: &str| std::fs::read(folder.join(file)).ok();
    let mut fonts = egui::FontDefinitions::default();
    let mut proportional = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Some(bytes) = read("segoeui.ttf") {
        fonts.font_data.insert(
            "segoe".to_owned(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );
        proportional.insert(0, "segoe".to_owned());
    }
    for (name, file) in [(SEMIBOLD, "seguisb.ttf"), (BOLD, "segoeuib.ttf")] {
        let mut family = proportional.clone();
        if let Some(bytes) = read(file) {
            fonts
                .font_data
                .insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
            family.insert(0, name.to_owned());
        }
        fonts.families.insert(FontFamily::Name(name.into()), family);
    }
    fonts
        .families
        .insert(FontFamily::Proportional, proportional);
    ctx.set_fonts(fonts);
}

/// The fonts, colours and spacing of both faces.
pub fn apply(ctx: &egui::Context) {
    fonts(ctx);
    ctx.set_theme(egui::Theme::Dark);
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_corner_radius = CornerRadius::same(6);
    v.menu_corner_radius = CornerRadius::same(6);
    v.extreme_bg_color = Color32::from_rgb(0x0F, 0x10, 0x13);
    v.faint_bg_color = PANEL;
    v.code_bg_color = RAISED;
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = Color32::from_rgb(0x24, 0x47, 0x80);
    v.selection.stroke = Stroke::new(1.0_f32, TEXT);
    let pressed = Color32::from_rgb(0x33, 0x37, 0x40);
    let widgets = &mut v.widgets;
    widgets.noninteractive.bg_fill = PANEL;
    widgets.noninteractive.weak_bg_fill = PANEL;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.inactive.bg_fill = RAISED;
    widgets.inactive.weak_bg_fill = RAISED;
    widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.hovered.bg_fill = HOVER;
    widgets.hovered.weak_bg_fill = HOVER;
    widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x41, 0x45, 0x4F));
    widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.active.bg_fill = pressed;
    widgets.active.weak_bg_fill = pressed;
    widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.open = widgets.hovered;
    for widget in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(4);
        widget.expansion = 0.0;
    }
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = vec2(8.0, 6.0);
        style.spacing.button_padding = vec2(12.0, 5.0);
        style.spacing.interact_size = vec2(40.0, 26.0);
        style.spacing.slider_width = 220.0;
        style.text_styles = [
            (egui::TextStyle::Heading, semibold(22.0)),
            (egui::TextStyle::Body, regular(14.5)),
            (egui::TextStyle::Button, regular(14.5)),
            (egui::TextStyle::Small, regular(12.0)),
            (egui::TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
    });
}

/// A page's name and, under it, one line on it. (Here and below, a text
/// given in Spanish is shown in the language chosen: [`tr`].)
pub fn header(ui: &mut egui::Ui, title: &str, detail: &str) {
    ui.label(RichText::new(tr(title)).font(semibold(24.0)).color(TEXT));
    if !detail.is_empty() {
        ui.add_space(2.0);
        ui.label(RichText::new(tr(detail)).font(regular(13.5)).color(MUTED));
    }
    ui.add_space(4.0);
}

/// A section: its name in small capitals above a panel of rows.
pub fn section(ui: &mut egui::Ui, name: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(18.0);
    ui.label(
        RichText::new(tr(name).to_uppercase())
            .font(semibold(11.5))
            .color(SUBTLE)
            .extra_letter_spacing(0.8),
    );
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(16, 2))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
}

/// A line between two rows.
pub fn divider(ui: &mut egui::Ui) {
    let left = ui.max_rect().left();
    let right = ui.max_rect().right();
    let y = ui.cursor().min.y;
    ui.painter().line_segment(
        [Pos2::new(left, y), Pos2::new(right, y)],
        Stroke::new(1.0_f32, BORDER),
    );
    ui.add_space(1.0);
}

/// A row of a section: what it is, and a line on it, at the left; its
/// control at the right. `first` leaves out the line above it.
pub fn row(
    ui: &mut egui::Ui,
    first: bool,
    title: &str,
    detail: Option<&str>,
    control: impl FnOnce(&mut egui::Ui),
) {
    if !first {
        divider(ui);
    }
    ui.add_space(9.0);
    ui.horizontal(|ui| {
        let room = 320.0_f32.min(ui.available_width() * 0.5);
        ui.vertical(|ui| {
            ui.set_max_width((ui.available_width() - room).max(160.0));
            ui.label(RichText::new(tr(title)).font(regular(14.5)).color(TEXT));
            if let Some(detail) = detail {
                ui.label(RichText::new(tr(detail)).font(regular(12.5)).color(MUTED));
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), control);
    });
    ui.add_space(9.0);
}

/// A row that tells whether something is right: a dot, green or amber, its
/// text and a line on it.
pub fn check(ui: &mut egui::Ui, first: bool, good: bool, title: &str, detail: &str) {
    if !first {
        divider(ui);
    }
    ui.add_space(9.0);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(10.0, 20.0), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 4.0, if good { OK } else { WARNING });
        ui.vertical(|ui| {
            ui.label(RichText::new(tr(title)).font(regular(14.5)).color(TEXT));
            if !detail.is_empty() {
                ui.label(RichText::new(tr(detail)).font(regular(12.5)).color(MUTED));
            }
        });
    });
    ui.add_space(9.0);
}

/// A row with a tip, its dot in the accent: something to know, not wrong.
pub fn tip(ui: &mut egui::Ui, title: &str, detail: &str) {
    divider(ui);
    ui.add_space(9.0);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(10.0, 20.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 4.0, ACCENT);
        ui.vertical(|ui| {
            ui.label(RichText::new(tr(title)).font(regular(14.5)).color(TEXT));
            ui.label(RichText::new(tr(detail)).font(regular(12.5)).color(MUTED));
        });
    });
    ui.add_space(9.0);
}

/// An on/off switch.
pub fn switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(38.0, 20.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(response.id, *on, 0.12);
    let fill = if *on {
        ACCENT
    } else if response.hovered() {
        HOVER
    } else {
        RAISED
    };
    let stroke = if *on {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, Color32::from_rgb(0x45, 0x49, 0x53))
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(10),
        fill,
        stroke,
        StrokeKind::Inside,
    );
    let x = egui::lerp((rect.left() + 10.0)..=(rect.right() - 10.0), t);
    painter.circle_filled(
        Pos2::new(x, rect.center().y),
        6.5,
        if *on { Color32::WHITE } else { MUTED },
    );
    response
}

/// One of a few choices, side by side, the chosen one filled; whether it
/// changed. In a right-to-left row the choices still read left to right.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    value: &mut T,
    options: &[(T, &str)],
) -> bool {
    let mut changed = false;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let n = options.len();
        let backwards = ui.layout().main_dir() == egui::Direction::RightToLeft;
        for k in 0..n {
            let i = if backwards { n - 1 - k } else { k };
            let (option, label) = options[i];
            let chosen = *value == option;
            let left = if i == 0 { 4 } else { 0 };
            let right = if i == n - 1 { 4 } else { 0 };
            let text = RichText::new(tr(label))
                .font(if chosen {
                    semibold(13.5)
                } else {
                    regular(13.5)
                })
                .color(if chosen { Color32::WHITE } else { MUTED });
            let button = egui::Button::new(text)
                .fill(if chosen { ACCENT } else { RAISED })
                .stroke(Stroke::new(1.0_f32, if chosen { ACCENT } else { BORDER }))
                .corner_radius(CornerRadius {
                    nw: left,
                    sw: left,
                    ne: right,
                    se: right,
                })
                .min_size(vec2(84.0, 28.0));
            if ui.add(button).clicked() && !chosen {
                *value = option;
                changed = true;
            }
        }
    });
    changed
}

/// The button of the page's main action.
pub fn primary(text: &str, size: Vec2) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(tr(text))
            .font(semibold(15.0))
            .color(Color32::WHITE),
    )
    .fill(ACCENT)
    .stroke(Stroke::NONE)
    .corner_radius(5)
    .min_size(size)
}

/// Any other button.
pub fn secondary(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(tr(text)).font(regular(14.0)).color(TEXT))
        .fill(RAISED)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(5)
        .min_size(vec2(0.0, 30.0))
}

/// The colour of what opens Discord.
pub const CHAT: Color32 = Color32::from_rgb(0x58, 0x65, 0xF2);

/// A speech bubble with two dots in `rect` (a square), in `color`; the dots
/// in `behind`.
pub fn paint_bubble(painter: &egui::Painter, rect: Rect, color: Color32, behind: Color32) {
    let side = rect.width();
    let at = |x: f32, y: f32| rect.min + vec2(x * side, y * side);
    let body = Rect::from_min_max(at(0.06, 0.14), at(0.94, 0.74));
    painter.rect_filled(body, CornerRadius::same((0.2 * side) as u8), color);
    painter.add(egui::Shape::convex_polygon(
        vec![at(0.24, 0.7), at(0.56, 0.7), at(0.24, 0.96)],
        color,
        Stroke::NONE,
    ));
    for x in [0.34, 0.66] {
        painter.circle_filled(at(x, 0.44), 0.085 * side, behind);
    }
}

/// The button that opens Hyper30X's Discord, as wide as its place.
pub fn discord(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    let fill = if response.hovered() {
        mix(CHAT, Color32::WHITE, 0.12)
    } else {
        CHAT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(5), fill);
    let icon = Rect::from_center_size(
        Pos2::new(rect.left() + 21.0, rect.center().y),
        Vec2::splat(18.0),
    );
    paint_bubble(painter, icon, Color32::WHITE, fill);
    painter.text(
        Pos2::new(icon.right() + 9.0, rect.center().y),
        Align2::LEFT_CENTER,
        "Discord",
        semibold(14.5),
        Color32::WHITE,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tr("Abre el Discord de Hyper30X en tu navegador"))
}

/// How much of something is done (0 to 1), as a bar.
pub fn progress(ui: &mut egui::Ui, done: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(110.0, 6.0), Sense::hover());
    let mut filled = rect;
    filled.set_width(rect.width() * done.clamp(0.0, 1.0));
    let round = CornerRadius::same(3);
    ui.painter().rect_filled(rect, round, RAISED);
    ui.painter().rect_filled(filled, round, ACCENT);
}

/// A line with a coloured dot before it.
pub fn status(ui: &mut egui::Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(8.0, 16.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, color);
        ui.label(RichText::new(tr(text)).font(regular(13.0)).color(MUTED));
    });
}

/// An entry of the navigation at the left: a bar of the accent marks the
/// page shown.
pub fn nav_item(ui: &mut egui::Ui, selected: bool, text: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let painter = ui.painter();
    if selected || response.hovered() {
        let fill = if selected {
            RAISED
        } else {
            Color32::from_rgb(0x1E, 0x20, 0x24)
        };
        painter.rect_filled(rect, CornerRadius::same(5), fill);
    }
    if selected {
        let bar = Rect::from_min_size(
            Pos2::new(rect.left(), rect.center().y - 9.0),
            vec2(3.0, 18.0),
        );
        painter.rect_filled(bar, CornerRadius::same(2), ACCENT);
    }
    painter.text(
        Pos2::new(rect.left() + 16.0, rect.center().y),
        Align2::LEFT_CENTER,
        tr(text),
        if selected {
            semibold(14.5)
        } else {
            regular(14.5)
        },
        if selected { TEXT } else { MUTED },
    );
    response
}

/// The logo in `rect` (a square), `opacity` from 0 to 1.
pub fn paint_logo(painter: &egui::Painter, rect: Rect, opacity: f32) {
    let scale = rect.width() / 256.0;
    let at = |(x, y): (f32, f32)| Pos2::new(rect.left() + x * scale, rect.top() + y * scale);
    let rgb = |[r, g, b]: [u8; 3]| Color32::from_rgb(r, g, b).gamma_multiply(opacity);
    // The ring: a fan with the gradient on its corners.
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(at((128.0, 128.0)), rgb(logo::ring(128.0, 128.0)));
    for &(x, y) in logo::OUTER {
        mesh.colored_vertex(at((x, y)), rgb(logo::ring(x, y)));
    }
    let n = logo::OUTER.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(egui::Shape::mesh(mesh));
    painter.add(egui::Shape::convex_polygon(
        logo::INNER.iter().map(|&p| at(p)).collect(),
        rgb(logo::DARK),
        Stroke::NONE,
    ));
    for polygon in logo::GLYPH {
        let mut mesh = egui::Mesh::default();
        for &(x, y) in *polygon {
            mesh.colored_vertex(at((x, y)), rgb(logo::light(y)));
        }
        for i in 1..polygon.len() as u32 - 1 {
            mesh.add_triangle(0, i, i + 1);
        }
        painter.add(egui::Shape::mesh(mesh));
    }
}

/// The logo in a `size` square at the cursor.
pub fn logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_logo(ui.painter(), rect, 1.0);
}

/// The colour of a face button, as on an Xbox pad.
pub fn face_color(pad: Pad) -> Option<Color32> {
    match pad {
        Pad::A => Some(Color32::from_rgb(0x5C, 0xC1, 0x3B)),
        Pad::B => Some(Color32::from_rgb(0xE8, 0x4B, 0x4B)),
        Pad::X => Some(Color32::from_rgb(0x3D, 0x8B, 0xF5)),
        Pad::Y => Some(Color32::from_rgb(0xF2, 0xC2, 0x2E)),
        _ => None,
    }
}

/// The dark of the pad's buttons and the lines around them.
const BUTTON: Color32 = Color32::from_rgb(0x1C, 0x1E, 0x23);
const BUTTON_EDGE: Color32 = Color32::from_rgb(0x4A, 0x4E, 0x58);
/// A control lit (looked at, or its key being set): white, not the accent,
/// which is the X button's blue.
const LIT: Color32 = Color32::WHITE;
const LIT_FILL: Color32 = Color32::from_rgb(0x34, 0x38, 0x41);

fn fill_of(lit: bool) -> Color32 {
    if lit { LIT_FILL } else { BUTTON }
}

/// An arrow from `from` toward `to`, its head at `to`.
fn arrow(painter: &egui::Painter, from: Pos2, to: Pos2, color: Color32, width: f32) {
    painter.line_segment([from, to], Stroke::new(width, color));
    let back = (from - to).normalized() * width * 2.4;
    let side = vec2(-back.y, back.x) * 0.75;
    painter.add(egui::Shape::convex_polygon(
        vec![
            to + (to - from).normalized() * width * 0.6,
            to + back + side,
            to + back - side,
        ],
        color,
        Stroke::NONE,
    ));
}

/// The cross, `size` across, the arm of `arm` filled (white when `lit`).
fn paint_cross(painter: &egui::Painter, center: Pos2, size: f32, arm: Option<Pad>, lit: bool) {
    let w = size * 0.36;
    let fill = |pad: Pad| {
        if arm == Some(pad) {
            if lit { LIT } else { TEXT }
        } else {
            BUTTON
        }
    };
    let edge = Stroke::new(1.2_f32, if lit { LIT } else { BUTTON_EDGE });
    let half = size / 2.0;
    for (pad, min, max) in [
        (Pad::Up, vec2(-w / 2.0, -half), vec2(w / 2.0, -w / 2.0)),
        (Pad::Down, vec2(-w / 2.0, w / 2.0), vec2(w / 2.0, half)),
        (Pad::Left, vec2(-half, -w / 2.0), vec2(-w / 2.0, w / 2.0)),
        (Pad::Right, vec2(w / 2.0, -w / 2.0), vec2(half, w / 2.0)),
    ] {
        let rect = Rect::from_min_max(center + min, center + max);
        painter.rect(
            rect,
            CornerRadius::same(2),
            fill(pad),
            edge,
            StrokeKind::Inside,
        );
    }
    painter.rect_filled(
        Rect::from_center_size(center, vec2(w, w)),
        CornerRadius::ZERO,
        BUTTON,
    );
}

/// A stick from above, `size` across, with the arrow of a direction or the
/// mark of a press.
pub fn paint_stick(painter: &egui::Painter, center: Pos2, size: f32, pad: Option<Pad>, lit: bool) {
    let r = size / 2.0;
    let edge = if lit { LIT } else { BUTTON_EDGE };
    painter.circle(center, r, fill_of(lit), Stroke::new(1.5_f32, edge));
    painter.circle_filled(center, r * 0.58, Color32::from_rgb(0x2E, 0x31, 0x38));
    let mark = if lit { LIT } else { TEXT };
    let toward = match pad {
        Some(Pad::StickUp) => Some(vec2(0.0, -1.0)),
        Some(Pad::StickDown) => Some(vec2(0.0, 1.0)),
        Some(Pad::StickLeft) => Some(vec2(-1.0, 0.0)),
        Some(Pad::StickRight) => Some(vec2(1.0, 0.0)),
        _ => None,
    };
    match (toward, pad) {
        (Some(dir), _) => arrow(
            painter,
            center - dir * r * 0.35,
            center + dir * r * 0.85,
            mark,
            (size / 12.0).max(1.5),
        ),
        (None, Some(press)) if press != Pad::BothStickClicks => {
            painter.text(
                center,
                Align2::CENTER_CENTER,
                press.short(),
                semibold(size * 0.34),
                mark,
            );
        }
        _ => {}
    }
}

/// A trigger or bumper as a tab with its name, `size` high around `center`.
fn paint_shoulder(
    painter: &egui::Painter,
    rect: Rect,
    round: CornerRadius,
    name: &str,
    text_at: Pos2,
    text: f32,
    lit: bool,
) {
    painter.rect(
        rect,
        round,
        fill_of(lit),
        Stroke::new(1.5_f32, if lit { LIT } else { BUTTON_EDGE }),
        StrokeKind::Inside,
    );
    painter.text(
        text_at,
        Align2::CENTER_CENTER,
        name,
        semibold(text),
        if lit { LIT } else { TEXT },
    );
}

/// A control of the pad as its sign, `size` high around `center`: the face
/// buttons in their colours, the triggers and bumpers, the cross and the
/// stick with their direction, Vista and Menú; `lit` in white.
pub fn pad_glyph(painter: &egui::Painter, center: Pos2, size: f32, pad: Pad, lit: bool) {
    let r = size / 2.0;
    let edge = if lit { LIT } else { BUTTON_EDGE };
    match pad {
        Pad::A | Pad::B | Pad::X | Pad::Y => {
            let color = face_color(pad).unwrap_or(TEXT);
            painter.circle(
                center,
                r,
                fill_of(lit),
                Stroke::new(
                    if lit { 2.5_f32 } else { 2.0_f32 },
                    if lit { LIT } else { color },
                ),
            );
            painter.text(
                center,
                Align2::CENTER_CENTER,
                pad.short(),
                bold(size * 0.56),
                color,
            );
        }
        Pad::LeftTrigger | Pad::RightTrigger | Pad::LeftBumper | Pad::RightBumper => {
            let trigger = matches!(pad, Pad::LeftTrigger | Pad::RightTrigger);
            let rect = Rect::from_center_size(
                center,
                vec2(size * 1.3, size * if trigger { 0.86 } else { 0.66 }),
            );
            let round = if trigger {
                CornerRadius {
                    nw: 9,
                    ne: 9,
                    sw: 3,
                    se: 3,
                }
            } else {
                CornerRadius::same(4)
            };
            paint_shoulder(painter, rect, round, pad.short(), center, size * 0.4, lit);
        }
        Pad::Up | Pad::Down | Pad::Left | Pad::Right => {
            paint_cross(painter, center, size, Some(pad), lit)
        }
        Pad::StickUp
        | Pad::StickDown
        | Pad::StickLeft
        | Pad::StickRight
        | Pad::LeftStickClick
        | Pad::RightStickClick => paint_stick(painter, center, size, Some(pad), lit),
        Pad::BothStickClicks => {
            for side in [-1.0, 1.0] {
                paint_stick(
                    painter,
                    center + vec2(side * r * 0.62, 0.0),
                    size * 0.68,
                    Some(pad),
                    lit,
                );
            }
            painter.text(
                center + vec2(0.0, r * 0.05),
                Align2::CENTER_CENTER,
                "+",
                bold(size * 0.4),
                if lit { LIT } else { TEXT },
            );
        }
        Pad::View | Pad::Menu => {
            painter.circle(center, r * 0.8, fill_of(lit), Stroke::new(1.5_f32, edge));
            let mark = Stroke::new((size / 16.0).max(1.0), if lit { LIT } else { TEXT });
            let u = size * 0.12;
            if pad == Pad::View {
                // Two windows, one over the other.
                for shift in [-0.5, 0.5] {
                    painter.rect_stroke(
                        Rect::from_center_size(
                            center + vec2(u * shift, u * shift),
                            vec2(u * 2.0, u * 1.6),
                        ),
                        CornerRadius::same(1),
                        mark,
                        StrokeKind::Middle,
                    );
                }
            } else {
                // Three lines.
                for dy in [-u, 0.0, u] {
                    painter.line_segment(
                        [center + vec2(-u * 1.1, dy), center + vec2(u * 1.1, dy)],
                        mark,
                    );
                }
            }
        }
        Pad::Own => {
            let rect = Rect::from_center_size(center, vec2(size * 1.2, size * 0.8));
            painter.rect(
                rect,
                CornerRadius::same(4),
                fill_of(lit),
                Stroke::new(1.5_f32, edge),
                StrokeKind::Inside,
            );
            painter.text(
                center,
                Align2::CENTER_CENTER,
                "PC",
                semibold(size * 0.38),
                if lit { LIT } else { MUTED },
            );
        }
    }
}

/// An Xbox pad from the front, laid out in `rect`, its controls where they
/// are; `lit`, if any, in white (a direction of the stick on the left
/// stick, a press on its stick).
pub fn paint_controller(painter: &egui::Painter, rect: Rect, lit: Option<Pad>) {
    // Laid out on 300 by 190 units.
    let s = (rect.width() / 300.0).min(rect.height() / 190.0);
    let origin = rect.center() - vec2(150.0, 95.0) * s;
    let at = |x: f32, y: f32| origin + vec2(x, y) * s;
    let is = |pad: Pad| lit == Some(pad);
    let corner = |r: f32| (r * s).clamp(0.0, 255.0) as u8;
    // Shoulders, behind the body: each trigger above its bumper, the bumper a
    // long bar along the body's top edge; their lower parts hide behind it.
    for (pad, x0, x1) in [
        (Pad::LeftTrigger, 64.0, 110.0),
        (Pad::RightTrigger, 190.0, 236.0),
    ] {
        let round = CornerRadius {
            nw: corner(12.0),
            ne: corner(12.0),
            sw: 0,
            se: 0,
        };
        let name_at = at((x0 + x1) / 2.0, 17.0);
        paint_shoulder(
            painter,
            Rect::from_min_max(at(x0, 6.0), at(x1, 36.0)),
            round,
            pad.short(),
            name_at,
            10.0 * s,
            is(pad),
        );
    }
    for (pad, x0, x1) in [
        (Pad::LeftBumper, 48.0, 122.0),
        (Pad::RightBumper, 178.0, 252.0),
    ] {
        let name_at = at((x0 + x1) / 2.0, 35.5);
        paint_shoulder(
            painter,
            Rect::from_min_max(at(x0, 28.0), at(x1, 50.0)),
            CornerRadius::same(corner(9.0)),
            pad.short(),
            name_at,
            9.0 * s,
            is(pad),
        );
    }
    // The body: the middle and two grips, an outline pass and a fill pass
    // so that it reads as one shape.
    let body = Color32::from_rgb(0x2A, 0x2D, 0x33);
    let outline = Color32::from_rgb(0x44, 0x48, 0x52);
    let middle = Rect::from_min_max(at(44.0, 42.0), at(256.0, 134.0));
    let grips = [(at(76.0, 128.0), 50.0 * s), (at(224.0, 128.0), 50.0 * s)];
    for (grow, color) in [(1.5, outline), (0.0, body)] {
        for (center, radius) in grips {
            painter.circle_filled(center, radius + grow, color);
        }
        painter.rect_filled(middle.expand(grow), CornerRadius::same(corner(44.0)), color);
    }
    // The left stick (and what is lit of it), the cross, the right stick.
    let left_stick = match lit {
        Some(
            p @ (Pad::StickUp
            | Pad::StickDown
            | Pad::StickLeft
            | Pad::StickRight
            | Pad::LeftStickClick),
        ) => Some(p),
        _ => None,
    };
    let both = is(Pad::BothStickClicks);
    paint_stick(
        painter,
        at(86.0, 72.0),
        34.0 * s,
        left_stick.or(both.then_some(Pad::LeftStickClick)),
        left_stick.is_some() || both,
    );
    let arm = lit.filter(|p| matches!(p, Pad::Up | Pad::Down | Pad::Left | Pad::Right));
    paint_cross(painter, at(118.0, 112.0), 30.0 * s, arm, arm.is_some());
    let right = is(Pad::RightStickClick) || both;
    paint_stick(
        painter,
        at(184.0, 112.0),
        34.0 * s,
        right.then_some(Pad::RightStickClick),
        right,
    );
    // The face buttons.
    for (pad, x, y) in [
        (Pad::Y, 222.0, 52.0),
        (Pad::X, 203.0, 71.0),
        (Pad::B, 241.0, 71.0),
        (Pad::A, 222.0, 90.0),
    ] {
        pad_glyph(painter, at(x, y), 18.0 * s, pad, is(pad));
    }
    // Vista, Menú, the Xbox button (a sphere with its cross, no letter) and
    // Compartir: no key works those two.
    pad_glyph(painter, at(130.0, 72.0), 15.0 * s, Pad::View, is(Pad::View));
    pad_glyph(painter, at(170.0, 72.0), 15.0 * s, Pad::Menu, is(Pad::Menu));
    let xbox = at(150.0, 50.0);
    painter.circle(
        xbox,
        10.0 * s,
        Color32::from_rgb(0x3A, 0x3E, 0x47),
        Stroke::new(1.5_f32, BUTTON_EDGE),
    );
    let cross = Stroke::new((1.6 * s).max(1.0), MUTED);
    let d = 4.6 * s;
    painter.line_segment([xbox + vec2(-d, -d), xbox + vec2(d, d)], cross);
    painter.line_segment([xbox + vec2(-d, d), xbox + vec2(d, -d)], cross);
    painter.rect(
        Rect::from_center_size(at(150.0, 90.0), vec2(12.0 * s, 7.0 * s)),
        CornerRadius::same(2),
        BUTTON,
        Stroke::new(1.0_f32, BUTTON_EDGE),
        StrokeKind::Inside,
    );
}

/// `a` turned toward `b` by `t` (0 to 1).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_premultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}
