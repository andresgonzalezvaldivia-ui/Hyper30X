//! Logros: a game's milestones of Hyper30X (the Xbox achievements come
//! from Xbox Live, which Hyper30X does not reach). Above, the game with its
//! progress and points (left and right on it change the game); below, its
//! six milestones, all of them, the earned ones or the pending ones (LB and
//! RB).

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Vec2, vec2};

use super::super::gamepad::Press;
use super::super::i18n::{tr, trf};
use super::super::theme::{self, MUTED, TEXT};
use super::icons::{self, Icon};
use super::motion::Spot;
use super::{Launcher, accent_of, clock, hints, nav, page_time};
use crate::consola::milestones::{self, Filter, Progress};
use crate::consola::when;

/// The filters, LB and RB move between them.
const FILTERS: [(Filter, &str); 3] = [
    (Filter::All, "Todos"),
    (Filter::Earned, "Conseguidos"),
    (Filter::Pending, "Por conseguir"),
];
/// Milestones in a row.
const COLUMNS: usize = 3;
/// An earned milestone's trophy.
const GOLD: Color32 = Color32::from_rgb(0xE0, 0xA4, 0x3A);

/// The page's own state, kept while Big Picture is open.
#[derive(Debug, Default)]
pub(super) struct AchievementsState {
    /// The game shown, once chosen here.
    game: Option<u32>,
    filter: usize,
    /// The focus is on the game above (else on the milestones).
    on_game: bool,
    at: usize,
}

impl AchievementsState {
    /// Shows the game `title_id`'s, from its first milestone.
    pub(super) fn show_game(&mut self, title_id: u32) {
        *self = AchievementsState {
            game: Some(title_id),
            ..AchievementsState::default()
        };
    }
}

impl Launcher {
    /// Logros, the whole window.
    pub(super) fn achievements_page(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
    ) {
        let recent: Vec<u32> = self.consola.recent().iter().map(|g| g.title_id).collect();
        let accent = accent_of(&self.consola);
        let h = rect.height();
        let w = rect.width();
        let margin = 0.042 * w;
        let now = page_time(ui);
        let painter = ui.painter().clone();
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.045 * h),
            Align2::LEFT_TOP,
            tr("Logros"),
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
        let chosen = self
            .big
            .achievements
            .game
            .or(self.current_title_id())
            .filter(|id| recent.contains(id))
            .or(recent.first().copied());
        let Some(game) = chosen else {
            if presses.contains(&Press::Back) {
                self.big.go_back();
            }
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                tr("Tu biblioteca está vacía: añade un juego."),
                theme::regular(0.022 * h),
                MUTED,
            );
            return;
        };
        let prepared = self.consola.is_prepared(game, &crate::system::build_id());
        let filter = FILTERS[self.big.achievements.filter.min(FILTERS.len() - 1)].0;
        let list = milestones::filtered(&self.consola, game, prepared, filter);
        for &press in presses {
            let state = &mut self.big.achievements;
            let move_game = |by: isize| {
                let at = recent.iter().position(|&id| id == game).unwrap_or(0) as isize;
                recent[(at + by).rem_euclid(recent.len() as isize) as usize]
            };
            match press {
                Press::Back => {
                    self.big.go_back();
                    return;
                }
                Press::Lb => state.filter = state.filter.saturating_sub(1),
                Press::Rb => state.filter = (state.filter + 1).min(FILTERS.len() - 1),
                Press::Up if !state.on_game && state.at < COLUMNS => state.on_game = true,
                Press::Down if state.on_game => state.on_game = false,
                Press::Left if state.on_game => state.game = Some(move_game(-1)),
                Press::Right | Press::Accept if state.on_game => state.game = Some(move_game(1)),
                press if !state.on_game => {
                    state.at = nav::grid_move(state.at, press, list.len(), COLUMNS)
                }
                _ => {}
            }
        }
        // The game.
        let banner = Rect::from_min_max(
            Pos2::new(rect.left() + margin, rect.top() + 0.12 * h),
            Pos2::new(rect.right() - margin, rect.top() + 0.27 * h),
        );
        painter.rect_filled(
            banner,
            CornerRadius::same(6),
            Color32::from_rgb(0x1E, 0x20, 0x24),
        );
        if self.big.achievements.on_game {
            self.big.aim(
                Spot {
                    rect: banner,
                    round: 6.0,
                },
                now,
            );
        }
        let logo = Rect::from_min_size(
            banner.min + vec2(0.015 * h, 0.015 * h),
            Vec2::splat(banner.height() - 0.03 * h),
        );
        self.paint_game_tile(&painter, logo, game);
        let name = self
            .consola
            .game(game)
            .map(|g| g.nombre.clone())
            .unwrap_or_default();
        let text_x = logo.right() + 0.024 * h;
        painter.text(
            Pos2::new(text_x, logo.top() + 0.006 * h),
            Align2::LEFT_TOP,
            &name,
            theme::semibold(0.028 * h),
            TEXT,
        );
        painter.text(
            Pos2::new(text_x, logo.top() + 0.045 * h),
            Align2::LEFT_TOP,
            tr("Hitos de Hyper30X: horas, sesiones y capturas"),
            theme::regular(0.017 * h),
            MUTED,
        );
        let all = milestones::filtered(&self.consola, game, prepared, Filter::All);
        let earned: Vec<_> = all
            .iter()
            .filter(|(_, p)| matches!(p, Progress::Earned(_)))
            .collect();
        let points: u32 = earned.iter().map(|(m, _)| m.points).sum();
        let bar = Rect::from_min_size(
            Pos2::new(text_x, logo.bottom() - 0.022 * h),
            vec2(0.36 * w, 0.008 * h),
        );
        painter.rect_filled(
            bar,
            CornerRadius::same(3),
            Color32::from_rgb(0x2C, 0x2F, 0x36),
        );
        painter.rect_filled(
            Rect::from_min_size(
                bar.min,
                vec2(bar.width() * points as f32 / 100.0, bar.height()),
            ),
            CornerRadius::same(3),
            accent,
        );
        painter.text(
            Pos2::new(bar.right() + 0.018 * h, bar.center().y),
            Align2::LEFT_CENTER,
            trf(
                "{n} de 6 · {p} / 100 puntos",
                &[("n", &earned.len()), ("p", &points)],
            ),
            theme::regular(0.017 * h),
            MUTED,
        );
        if recent.len() > 1 {
            painter.text(
                Pos2::new(banner.right() - 0.02 * h, banner.center().y),
                Align2::RIGHT_CENTER,
                "‹ ›",
                theme::semibold(0.03 * h),
                MUTED,
            );
        }
        // The filters.
        let mut x = rect.left() + margin;
        for (i, (_, label)) in FILTERS.iter().enumerate() {
            let text =
                painter.layout_no_wrap(tr(label).to_owned(), theme::regular(0.018 * h), TEXT);
            let pill = Rect::from_min_size(
                Pos2::new(x, rect.top() + 0.295 * h),
                text.size() + vec2(0.036 * h, 0.014 * h),
            );
            let selected = self.big.achievements.filter == i;
            if selected {
                painter.rect_filled(
                    pill,
                    CornerRadius::same(12),
                    Color32::from_rgb(0x2C, 0x2F, 0x36),
                );
            }
            painter.galley(
                pill.min + vec2(0.018 * h, 0.007 * h),
                text,
                if selected { TEXT } else { MUTED },
            );
            x = pill.right() + 0.01 * h;
        }
        // The milestones.
        let gap = 0.014 * h;
        let card_w = (rect.width() - 2.0 * margin - (COLUMNS as f32 - 1.0) * gap) / COLUMNS as f32;
        let card_h = 0.15 * h;
        let today = when::now();
        let at = self.big.achievements.at.min(list.len().saturating_sub(1));
        for (i, (milestone, progress)) in list.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(
                    rect.left() + margin + (i % COLUMNS) as f32 * (card_w + gap),
                    rect.top() + 0.35 * h + (i / COLUMNS) as f32 * (card_h + gap),
                ),
                vec2(card_w, card_h),
            );
            painter.rect_filled(
                r,
                CornerRadius::same(6),
                Color32::from_rgb(0x1E, 0x20, 0x24),
            );
            if !self.big.achievements.on_game && i == at {
                self.big.aim(
                    Spot {
                        rect: r,
                        round: 6.0,
                    },
                    now,
                );
            }
            let icon = Rect::from_min_size(
                r.min + vec2(0.016 * h, 0.016 * h),
                Vec2::splat(card_h - 0.032 * h),
            );
            painter.rect_filled(
                icon,
                CornerRadius::same(4),
                Color32::from_rgb(0x2C, 0x2F, 0x36),
            );
            let earned = matches!(progress, Progress::Earned(_));
            icons::paint(
                &painter,
                icon.shrink(icon.width() * 0.2),
                Icon::Trophy,
                if earned { GOLD } else { MUTED },
            );
            let tx = icon.right() + 0.016 * h;
            painter.text(
                Pos2::new(tx, icon.top() + 0.004 * h),
                Align2::LEFT_TOP,
                tr(milestone.name),
                theme::semibold(0.021 * h),
                TEXT,
            );
            painter.text(
                Pos2::new(tx, icon.top() + 0.038 * h),
                Align2::LEFT_TOP,
                tr(milestone.detail),
                theme::regular(0.017 * h),
                MUTED,
            );
            let points = trf("{n} puntos", &[("n", &milestone.points)]);
            let line = match *progress {
                Progress::Earned(at) => {
                    format!("{points} · {}", when::day_label(when::local(at), today))
                }
                Progress::Toward { done, goal } if goal >= 3600 => {
                    format!("{points} · {} / {} h", done / 3600, goal / 3600)
                }
                _ => points,
            };
            painter.text(
                Pos2::new(tx, icon.bottom()),
                Align2::LEFT_BOTTOM,
                line,
                theme::regular(0.016 * h),
                MUTED,
            );
            if let Progress::Toward { done, goal } = *progress
                && goal > 1
            {
                let bar = Rect::from_min_size(
                    Pos2::new(tx, icon.bottom() - 0.03 * h),
                    vec2(r.right() - tx - 0.02 * h, 0.006 * h),
                );
                painter.rect_filled(
                    bar,
                    CornerRadius::same(2),
                    Color32::from_rgb(0x2C, 0x2F, 0x36),
                );
                painter.rect_filled(
                    Rect::from_min_size(
                        bar.min,
                        vec2(bar.width() * done as f32 / goal as f32, bar.height()),
                    ),
                    CornerRadius::same(2),
                    accent,
                );
            }
        }
        hints(
            &painter,
            rect,
            s,
            self.big.pad.connected(),
            &[
                ("LB RB", "RePág AvPág", "Filtro"),
                ("←→", "Flechas", "Otro juego"),
                ("B", "Esc", "Volver"),
            ],
        );
    }
}
