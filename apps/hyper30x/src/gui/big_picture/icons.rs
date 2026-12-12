//! Big Picture's icons, drawn with lines and circles of our own (none of
//! any console's): each in a square, with strokes as thick as its size asks.

use eframe::egui::{
    Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Books,
    Trophy,
    Camera,
    Search,
    Gear,
    Pad,
    /// The charge, 0 to 4 bars.
    Battery(u8),
    Plug,
    Plus,
    Brush,
    Home,
    User,
    Back,
    Close,
    Chart,
    Folder,
    Clock,
    Bell,
    Check,
    Speaker,
    /// A piece of a puzzle.
    Piece,
}

/// Draws `icon` in `rect` (its largest square, centred), in `color`.
pub fn paint(p: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let side = rect.width().min(rect.height());
    let r = Rect::from_center_size(rect.center(), Vec2::splat(side));
    let stroke = Stroke::new((side * 0.085).max(1.2), color);
    // A point of the square, 0 to 1 across and down.
    let at = |x: f32, y: f32| Pos2::new(r.left() + x * side, r.top() + y * side);
    let line = |points: &[(f32, f32)]| {
        p.add(Shape::line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            stroke,
        ));
    };
    let frame = |x0: f32, y0: f32, x1: f32, y1: f32, round: f32| {
        p.rect_stroke(
            Rect::from_min_max(at(x0, y0), at(x1, y1)),
            CornerRadius::same((round * side).round().clamp(0.0, 255.0) as u8),
            stroke,
            StrokeKind::Middle,
        );
    };
    match icon {
        Icon::Books => {
            frame(0.14, 0.2, 0.34, 0.86, 0.03);
            frame(0.4, 0.12, 0.6, 0.86, 0.03);
            line(&[
                (0.68, 0.24),
                (0.86, 0.2),
                (0.92, 0.84),
                (0.74, 0.88),
                (0.68, 0.24),
            ]);
        }
        Icon::Trophy => {
            line(&[
                (0.28, 0.16),
                (0.72, 0.16),
                (0.7, 0.44),
                (0.6, 0.56),
                (0.4, 0.56),
                (0.3, 0.44),
                (0.28, 0.16),
            ]);
            line(&[(0.28, 0.22), (0.14, 0.24), (0.16, 0.38), (0.3, 0.44)]);
            line(&[(0.72, 0.22), (0.86, 0.24), (0.84, 0.38), (0.7, 0.44)]);
            line(&[(0.5, 0.56), (0.5, 0.72)]);
            line(&[
                (0.32, 0.84),
                (0.68, 0.84),
                (0.64, 0.72),
                (0.36, 0.72),
                (0.32, 0.84),
            ]);
        }
        Icon::Camera => {
            frame(0.12, 0.3, 0.88, 0.8, 0.08);
            line(&[(0.34, 0.3), (0.4, 0.2), (0.6, 0.2), (0.66, 0.3)]);
            p.circle_stroke(at(0.5, 0.55), side * 0.15, stroke);
        }
        Icon::Search => {
            p.circle_stroke(at(0.42, 0.42), side * 0.25, stroke);
            line(&[(0.6, 0.6), (0.86, 0.86)]);
        }
        Icon::Gear => {
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let (s, c) = a.sin_cos();
                line(&[
                    (0.5 + c * 0.3, 0.5 + s * 0.3),
                    (0.5 + c * 0.42, 0.5 + s * 0.42),
                ]);
            }
            p.circle_stroke(at(0.5, 0.5), side * 0.28, stroke);
            p.circle_stroke(at(0.5, 0.5), side * 0.1, stroke);
        }
        Icon::Pad => {
            line(&[
                (0.2, 0.32),
                (0.8, 0.32),
                (0.92, 0.72),
                (0.78, 0.78),
                (0.66, 0.62),
                (0.34, 0.62),
                (0.22, 0.78),
                (0.08, 0.72),
                (0.2, 0.32),
            ]);
            line(&[(0.24, 0.47), (0.38, 0.47)]);
            line(&[(0.31, 0.4), (0.31, 0.54)]);
            p.circle_filled(at(0.66, 0.43), side * 0.045, color);
            p.circle_filled(at(0.74, 0.51), side * 0.045, color);
        }
        Icon::Battery(level) => {
            frame(0.1, 0.32, 0.82, 0.68, 0.05);
            line(&[(0.88, 0.43), (0.88, 0.57)]);
            for bar in 0..level.min(4) {
                let x0 = 0.16 + f32::from(bar) * 0.155;
                p.rect_filled(
                    Rect::from_min_max(at(x0, 0.38), at(x0 + 0.12, 0.62)),
                    CornerRadius::ZERO,
                    color,
                );
            }
        }
        Icon::Plug => {
            line(&[(0.38, 0.12), (0.38, 0.32)]);
            line(&[(0.62, 0.12), (0.62, 0.32)]);
            line(&[
                (0.26, 0.32),
                (0.74, 0.32),
                (0.74, 0.5),
                (0.6, 0.66),
                (0.4, 0.66),
                (0.26, 0.5),
                (0.26, 0.32),
            ]);
            line(&[(0.5, 0.66), (0.5, 0.88)]);
        }
        Icon::Plus => {
            line(&[(0.5, 0.18), (0.5, 0.82)]);
            line(&[(0.18, 0.5), (0.82, 0.5)]);
        }
        Icon::Brush => {
            line(&[(0.84, 0.16), (0.46, 0.56)]);
            line(&[
                (0.46, 0.56),
                (0.36, 0.5),
                (0.22, 0.6),
                (0.16, 0.84),
                (0.4, 0.78),
                (0.5, 0.64),
                (0.46, 0.56),
            ]);
        }
        Icon::Home => {
            line(&[(0.12, 0.48), (0.5, 0.14), (0.88, 0.48)]);
            line(&[(0.22, 0.4), (0.22, 0.86), (0.78, 0.86), (0.78, 0.4)]);
            line(&[(0.42, 0.86), (0.42, 0.62), (0.58, 0.62), (0.58, 0.86)]);
        }
        Icon::User => {
            p.circle_stroke(at(0.5, 0.34), side * 0.17, stroke);
            line(&[
                (0.18, 0.88),
                (0.24, 0.68),
                (0.38, 0.6),
                (0.62, 0.6),
                (0.76, 0.68),
                (0.82, 0.88),
            ]);
        }
        Icon::Back => {
            line(&[(0.36, 0.22), (0.16, 0.42), (0.36, 0.62)]);
            line(&[
                (0.16, 0.42),
                (0.66, 0.42),
                (0.82, 0.56),
                (0.82, 0.7),
                (0.66, 0.84),
                (0.42, 0.84),
            ]);
        }
        Icon::Close => {
            line(&[(0.22, 0.22), (0.78, 0.78)]);
            line(&[(0.78, 0.22), (0.22, 0.78)]);
        }
        Icon::Chart => {
            line(&[(0.14, 0.86), (0.86, 0.86)]);
            frame(0.2, 0.56, 0.34, 0.86, 0.0);
            frame(0.43, 0.3, 0.57, 0.86, 0.0);
            frame(0.66, 0.44, 0.8, 0.86, 0.0);
        }
        Icon::Folder => {
            line(&[
                (0.1, 0.24),
                (0.4, 0.24),
                (0.48, 0.34),
                (0.9, 0.34),
                (0.9, 0.82),
                (0.1, 0.82),
                (0.1, 0.24),
            ]);
            line(&[(0.1, 0.44), (0.9, 0.44)]);
        }
        Icon::Piece => {
            line(&[
                (0.14, 0.34),
                (0.36, 0.34),
                (0.33, 0.22),
                (0.42, 0.13),
                (0.52, 0.13),
                (0.61, 0.22),
                (0.58, 0.34),
                (0.78, 0.34),
                (0.78, 0.52),
                (0.88, 0.5),
                (0.93, 0.6),
                (0.88, 0.7),
                (0.78, 0.68),
                (0.78, 0.88),
                (0.14, 0.88),
                (0.14, 0.34),
            ]);
        }
        Icon::Clock => {
            p.circle_stroke(at(0.5, 0.5), side * 0.36, stroke);
            line(&[(0.5, 0.26), (0.5, 0.5), (0.66, 0.6)]);
        }
        Icon::Bell => {
            line(&[
                (0.2, 0.72),
                (0.28, 0.6),
                (0.28, 0.42),
                (0.36, 0.26),
                (0.5, 0.2),
                (0.64, 0.26),
                (0.72, 0.42),
                (0.72, 0.6),
                (0.8, 0.72),
                (0.2, 0.72),
            ]);
            line(&[(0.42, 0.82), (0.58, 0.82)]);
        }
        Icon::Check => {
            line(&[(0.18, 0.52), (0.4, 0.74), (0.82, 0.28)]);
        }
        Icon::Speaker => {
            line(&[
                (0.12, 0.38),
                (0.28, 0.38),
                (0.48, 0.2),
                (0.48, 0.8),
                (0.28, 0.62),
                (0.12, 0.62),
                (0.12, 0.38),
            ]);
            // Two waves, round from the cone.
            for radius in [0.16_f32, 0.3] {
                let wave: Vec<(f32, f32)> = (0..=8)
                    .map(|i| {
                        let angle = (-50.0 + 12.5 * i as f32).to_radians();
                        (0.52 + radius * angle.cos(), 0.5 + radius * angle.sin())
                    })
                    .collect();
                line(&wave);
            }
        }
    }
}

/// An icon in a filled circle, as the round buttons and the notices draw
/// it.
pub fn in_circle(
    p: &Painter,
    center: Pos2,
    radius: f32,
    icon: Icon,
    fill: Color32,
    color: Color32,
) {
    p.circle_filled(center, radius, fill);
    paint(
        p,
        Rect::from_center_size(center, vec2(radius, radius) * 1.15),
        icon,
        color,
    );
}
