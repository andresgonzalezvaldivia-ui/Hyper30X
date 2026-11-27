//! The launcher's look, shared by its two faces: a neutral graphite base with
//! one blue accent, the Windows font (Segoe UI) when it is there, and the
//! widgets the pages are made of (sections and their rows, switches,
//! segmented choices, buttons, status lines and the logo).

use std::sync::Arc;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Layout, Pos2, Rect, RichText,
    Sense, Stroke, StrokeKind, Vec2, vec2,
};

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
    widgets.open = widgets.hovered.clone();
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

/// A page's name and, under it, one line on it.
pub fn header(ui: &mut egui::Ui, title: &str, detail: &str) {
    ui.label(RichText::new(title).font(semibold(24.0)).color(TEXT));
    if !detail.is_empty() {
        ui.add_space(2.0);
        ui.label(RichText::new(detail).font(regular(13.5)).color(MUTED));
    }
    ui.add_space(4.0);
}

/// A section: its name in small capitals above a panel of rows.
pub fn section(ui: &mut egui::Ui, name: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(18.0);
    ui.label(
        RichText::new(name.to_uppercase())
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
fn divider(ui: &mut egui::Ui) {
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
            ui.label(RichText::new(title).font(regular(14.5)).color(TEXT));
            if let Some(detail) = detail {
                ui.label(RichText::new(detail).font(regular(12.5)).color(MUTED));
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
            ui.label(RichText::new(title).font(regular(14.5)).color(TEXT));
            if !detail.is_empty() {
                ui.label(RichText::new(detail).font(regular(12.5)).color(MUTED));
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
            ui.label(RichText::new(title).font(regular(14.5)).color(TEXT));
            ui.label(RichText::new(detail).font(regular(12.5)).color(MUTED));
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
            let text = RichText::new(label)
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
        RichText::new(text)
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
    egui::Button::new(RichText::new(text).font(regular(14.0)).color(TEXT))
        .fill(RAISED)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(5)
        .min_size(vec2(0.0, 30.0))
}

/// A line with a coloured dot before it.
pub fn status(ui: &mut egui::Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(8.0, 16.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, color);
        ui.label(RichText::new(text).font(regular(13.0)).color(MUTED));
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
        text,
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
