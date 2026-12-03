//! The focus frame's motion, in numbers: where a surface's one frame is
//! while it travels from one thing to the next, how it fades in on a new
//! page, and how the focused thing grows and sinks when pressed.

use eframe::egui::{self, Color32, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};

use super::ease_out;

/// Seconds the frame takes to travel to what is focused next.
pub(super) const TRAVEL: f32 = 0.15;
/// Seconds the frame takes to appear on a new page.
pub(super) const FADE: f32 = 0.10;
/// How much bigger the focused thing gets.
pub(super) const GROW: f32 = 0.04;
/// Seconds the focused thing takes to grow.
pub(super) const GROW_TIME: f32 = 0.12;
/// Seconds a press takes to sink and come back.
pub(super) const SINK_TIME: f32 = 0.12;
/// Seconds a page or the guide takes to come in.
pub(super) const SLIDE: f32 = 0.18;
/// Seconds a notice takes to drop in, and to rise out.
pub(super) const NOTICE_SLIDE: f32 = 0.2;

/// Where a frame goes: the rectangle around what is focused and its corner
/// rounding. A circle of radius `r` is a square of side `2r` rounded by `r`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub rect: Rect,
    pub round: f32,
}

impl Spot {
    /// The same spot, moved `by`.
    pub(super) fn translate(self, by: Vec2) -> Spot {
        Spot {
            rect: self.rect.translate(by),
            round: self.round,
        }
    }
}

/// The one frame of a surface (a page, the guide, a question): it travels
/// from what was focused to what is, instead of jumping.
#[derive(Clone, Debug, Default)]
pub(super) struct Glide {
    aimed: Option<Aimed>,
}

#[derive(Clone, Copy, Debug)]
struct Aimed {
    from: Spot,
    to: Spot,
    /// When it set off from `from`.
    since: f64,
    /// When it first showed on this page.
    shown: f64,
}

impl Glide {
    /// Sends the frame to `to` at `now` (seconds, the UI's clock). Says
    /// whether that is somewhere new: never for the first aim after
    /// [`Glide::reset`], which shows the frame there without travel.
    pub(super) fn aim(&mut self, to: Spot, now: f64) -> bool {
        match self.aimed {
            None => {
                self.aimed = Some(Aimed {
                    from: to,
                    to,
                    since: now - f64::from(TRAVEL),
                    shown: now,
                });
                false
            }
            Some(a) if a.to == to => false,
            Some(a) => {
                let here = self.at(now).map_or(to, |(spot, _, _)| spot);
                self.aimed = Some(Aimed {
                    from: here,
                    to,
                    since: now,
                    shown: a.shown,
                });
                true
            }
        }
    }

    /// A new page: the next aim shows the frame without travel.
    pub(super) fn reset(&mut self) {
        self.aimed = None;
    }

    /// Where the frame is going, or is: None if it was never aimed.
    pub(super) fn target(&self) -> Option<Spot> {
        self.aimed.map(|a| a.to)
    }

    /// Where to draw the frame at `now`, how much of it shows (0 to 1), and
    /// whether it is still changing (travelling or fading in), so the page
    /// keeps asking for frames. None if it was never aimed.
    pub(super) fn at(&self, now: f64) -> Option<(Spot, f32, bool)> {
        let a = self.aimed?;
        let t = ((now - a.since) / f64::from(TRAVEL)).clamp(0.0, 1.0) as f32;
        let alpha = ((now - a.shown) / f64::from(FADE)).clamp(0.0, 1.0) as f32;
        let spot = if t >= 1.0 {
            a.to
        } else {
            between(a.from, a.to, t)
        };
        Some((spot, alpha, t < 1.0 || alpha < 1.0))
    }
}

/// The frame `t` of the way (0 to 1, in time) from `from` to `to`, eased so
/// it slows down as it arrives.
pub(super) fn between(from: Spot, to: Spot, t: f32) -> Spot {
    let e = ease_out(t);
    let lerp = |a: f32, b: f32| a + (b - a) * e;
    Spot {
        rect: Rect::from_min_max(
            pos2(
                lerp(from.rect.min.x, to.rect.min.x),
                lerp(from.rect.min.y, to.rect.min.y),
            ),
            pos2(
                lerp(from.rect.max.x, to.rect.max.x),
                lerp(from.rect.max.y, to.rect.max.y),
            ),
        ),
        round: lerp(from.round, to.round),
    }
}

/// `rect` grown about its centre, `t` of the way (0 to 1) to its focused
/// size.
pub(super) fn grown(rect: Rect, t: f32) -> Rect {
    if t <= 0.0 {
        return rect;
    }
    rect.scale_from_center(1.0 + GROW * t.min(1.0))
}

/// The scale of a pressed thing `since_press` seconds after the press: down
/// to 0.96 at 0.04 s, back to 1 at [`SINK_TIME`], in straight lines.
pub(super) fn sink(since_press: f32) -> f32 {
    const DOWN: f32 = 0.04;
    const LOW: f32 = 0.96;
    if !(0.0..SINK_TIME).contains(&since_press) {
        1.0
    } else if since_press < DOWN {
        1.0 - (1.0 - LOW) * since_press / DOWN
    } else {
        LOW + (1.0 - LOW) * (since_press - DOWN) / (SINK_TIME - DOWN)
    }
}

/// How a page shows `since` seconds after it opened: how far it is still
/// shifted (it comes in from the right, from the left when going back),
/// and how much of it shows.
pub(super) fn page_entry(since: f32, back: bool, s: f32) -> (Vec2, f32) {
    let t = since / SLIDE;
    if t >= 1.0 {
        return (Vec2::ZERO, 1.0);
    }
    let e = ease_out(t);
    let side = if back { -1.0 } else { 1.0 };
    (vec2(side * 40.0 * s * (1.0 - e), 0.0), e)
}

/// How much of the guide shows `since` seconds after it opened, from 0 to 1.
pub(super) fn slide_in(since: f32) -> f32 {
    ease_out(since / SLIDE)
}

/// How much of a notice shows at `age` seconds of its `life`: it drops in
/// during the first 0.2 s and rises out during the last.
pub(super) fn notice_shown(age: f32, life: f32) -> f32 {
    ease_out(age / NOTICE_SLIDE).min(ease_out((life - age) / NOTICE_SLIDE))
}

/// The frame: the line every page drew around what is focused, with two
/// wider, fainter lines outside it for a glow.
pub(super) fn paint_ring(
    painter: &egui::Painter,
    spot: Spot,
    alpha: f32,
    width: f32,
    accent: Color32,
) {
    if alpha <= 0.0 {
        return;
    }
    for (out, glow) in [(2.0, 0.10), (1.0, 0.25)] {
        let grow = width * out;
        painter.rect_stroke(
            spot.rect.expand(grow),
            spot.round + grow,
            Stroke::new(width, accent.gamma_multiply(alpha * glow)),
            StrokeKind::Outside,
        );
    }
    painter.rect_stroke(
        spot.rect,
        spot.round,
        Stroke::new(width, accent.gamma_multiply(alpha)),
        StrokeKind::Outside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Rect, Vec2, pos2, vec2};

    fn spot(x: f32, round: f32) -> Spot {
        Spot {
            rect: Rect::from_min_size(pos2(x, 0.0), vec2(100.0, 100.0)),
            round,
        }
    }

    #[test]
    fn the_frame_travels_from_one_spot_to_the_next() {
        let mut g = Glide::default();
        g.aim(spot(0.0, 4.0), 0.0);
        assert!(g.aim(spot(200.0, 4.0), 1.0));
        let (mid, _, moving) = g.at(1.0 + f64::from(TRAVEL) / 2.0).unwrap();
        assert!(moving && mid.rect.left() > 100.0 && mid.rect.left() < 200.0);
        let (end, alpha, moving) = g.at(1.0 + f64::from(TRAVEL) + 0.01).unwrap();
        assert_eq!((end, alpha, moving), (spot(200.0, 4.0), 1.0, false));
    }

    #[test]
    fn a_new_page_shows_the_frame_without_travel() {
        let mut g = Glide::default();
        g.aim(spot(0.0, 4.0), 0.0);
        g.reset();
        assert!(!g.aim(spot(500.0, 4.0), 2.0));
        let (at, alpha, _) = g.at(2.0).unwrap();
        assert_eq!(at, spot(500.0, 4.0));
        assert_eq!(alpha, 0.0);
        assert_eq!(g.at(2.0 + f64::from(FADE)).unwrap().1, 1.0);
    }

    #[test]
    fn a_new_aim_mid_travel_starts_from_where_the_frame_is() {
        let mut g = Glide::default();
        g.aim(spot(0.0, 4.0), 0.0);
        g.aim(spot(200.0, 4.0), 1.0);
        let half = 1.0 + f64::from(TRAVEL) / 2.0;
        let here = g.at(half).unwrap().0;
        g.aim(spot(400.0, 4.0), half);
        assert_eq!(g.at(half).unwrap().0, here);
    }

    #[test]
    fn aim_says_when_the_focus_moved() {
        let mut g = Glide::default();
        assert!(!g.aim(spot(0.0, 4.0), 0.0));
        assert!(!g.aim(spot(0.0, 4.0), 0.1));
        assert!(g.aim(spot(10.0, 4.0), 0.2));
    }

    #[test]
    fn a_circle_becomes_a_rectangle_on_the_way() {
        let m = between(spot(0.0, 50.0), spot(0.0, 4.0), 0.5);
        assert!(m.round < 50.0 && m.round > 4.0);
    }

    #[test]
    fn a_page_slides_in_from_the_side_it_comes_from() {
        let (shift, alpha) = page_entry(0.0, false, 1.0);
        assert_eq!((shift.x, alpha), (40.0, 0.0));
        assert!(page_entry(0.0, true, 1.0).0.x < 0.0);
        assert_eq!(page_entry(0.5, false, 2.0), (Vec2::ZERO, 1.0));
    }

    #[test]
    fn the_guide_slides_in_and_a_notice_drops_in_and_rises_out() {
        assert_eq!(slide_in(0.0), 0.0);
        assert_eq!(slide_in(1.0), 1.0);
        assert_eq!(notice_shown(0.0, 4.0), 0.0);
        assert_eq!(notice_shown(2.0, 4.0), 1.0);
        assert_eq!(notice_shown(4.0, 4.0), 0.0);
    }

    #[test]
    fn the_focus_grows_and_sinks() {
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 50.0));
        assert!((grown(r, 1.0).width() - 104.0).abs() < 1e-3);
        assert_eq!(grown(r, 0.0), r);
        assert!((sink(0.04) - 0.96).abs() < 1e-3);
        assert_eq!(sink(0.5), 1.0);
    }
}
