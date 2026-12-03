//! Perfil: the player's picture and name (the games are told the name
//! through the Hyper engine), the milestones' points, the figures, and what
//! was played and earned lately.

use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2, vec2,
};

use super::super::gamepad::Press;
use super::super::i18n::{tr, trf};
use super::super::sounds::Sound;
use super::super::theme::{self, BORDER, MUTED, TEXT};
use super::icons::{self, Icon};
use super::keyboard::{Keyboard, Outcome};
use super::motion::Spot;
use super::{Launcher, Screen, accent_of, clock, hints, nav, page_time};
use crate::consola::{milestones, when};

/// The page's lists, LB and RB move between them.
const TABS: [&str; 3] = ["Actividad", "Hitos", "Juegos"];
/// The buttons under the name.
const BUTTONS: [&str; 3] = ["Cambiar nombre", "Cambiar imagen", "Personalizar"];
/// The lines a list shows.
const LINES: usize = 6;

/// The page's own state, kept while Big Picture is open.
#[derive(Debug, Default)]
pub(super) struct PlayerState {
    tab: usize,
    button: usize,
    /// Writing the name.
    naming: Option<Keyboard>,
}

/// `source` made the profile's picture: at most 256 pixels, cut square,
/// saved as `<data_dir>\consola\avatar.png`.
pub(super) fn save_avatar(source: &Path, data_dir: &Path) -> anyhow::Result<PathBuf> {
    let target = data_dir.join("consola").join("avatar.png");
    hyper30x_core::ensure_outside_repo(&target)?;
    if let Some(folder) = target.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let picture = image::ImageReader::open(source)?
        .with_guessed_format()?
        .decode()?
        .thumbnail(256, 256);
    let side = picture.width().min(picture.height());
    picture
        .crop_imm(
            (picture.width() - side) / 2,
            (picture.height() - side) / 2,
            side,
            side,
        )
        .save(&target)?;
    Ok(target)
}

/// A line of the lists: what, when, and its icon or game.
struct Line {
    title: String,
    detail: String,
    when: u64,
    game: Option<u32>,
}

impl Launcher {
    /// Cambiar imagen: a picture of the PC's, made the profile's.
    pub(super) fn choose_avatar(&mut self) {
        match crate::pick_image() {
            Ok(Some(source)) => match save_avatar(&source, &self.data_dir) {
                Ok(saved) => {
                    self.big.art.forget(&saved);
                    self.consola.player.imagen = Some(saved);
                    self.save_console();
                }
                Err(e) => self.tell(
                    trf("No pude usar esa imagen: {e}", &[("e", &format!("{e:#}"))]),
                    true,
                ),
            },
            Ok(None) => {}
            Err(e) => self.tell(
                trf(
                    "No pude abrir el selector: {e}",
                    &[("e", &format!("{e:#}"))],
                ),
                true,
            ),
        }
    }

    /// What the lists of tab `tab` show, the newest (or most played) first.
    fn player_lines(&self, tab: usize) -> Vec<Line> {
        let name = |id: u32| {
            self.consola
                .game(id)
                .map_or_else(|| format!("{id:08X}"), |g| g.nombre.clone())
        };
        let today = when::now();
        let day = |secs: u64| when::day_label(when::local(secs), today);
        let mut lines: Vec<Line> = match tab {
            0 | 1 => {
                let earned = self.consola.earned.iter().filter_map(|e| {
                    let m = milestones::MILESTONES.iter().find(|m| m.id == e.id)?;
                    Some(Line {
                        title: trf("Hito conseguido: {name}", &[("name", &tr(m.name))]),
                        detail: format!("{} · {}", day(e.fecha), name(e.title_id)),
                        when: e.fecha,
                        game: None,
                    })
                });
                let mut lines: Vec<Line> = earned.collect();
                if tab == 0 {
                    lines.extend(self.consola.history.iter().map(|s| Line {
                        title: trf("Jugaste {game}", &[("game", &name(s.title_id))]),
                        detail: format!("{} · {}", day(s.inicio), when::duration_label(s.segundos)),
                        when: s.inicio,
                        game: Some(s.title_id),
                    }));
                }
                lines
            }
            _ => self
                .consola
                .games
                .iter()
                .map(|g| Line {
                    title: g.nombre.clone(),
                    detail: format!(
                        "{} · {}",
                        when::duration_label(g.segundos),
                        trf("{n} sesiones", &[("n", &g.sesiones)])
                    ),
                    when: g.segundos,
                    game: Some(g.title_id),
                })
                .collect(),
        };
        lines.sort_by_key(|l| std::cmp::Reverse(l.when));
        lines
    }

    /// Perfil, the whole window; `typed` is what the PC's keyboard wrote.
    pub(super) fn player_page(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
        typed: &[String],
        quiet: bool,
    ) {
        let accent = accent_of(&self.consola);
        if let Some(keyboard) = &mut self.big.player.naming {
            let outcome = keyboard.update(presses, typed);
            self.big.moved |= keyboard.moved;
            self.big.typing = true;
            match outcome {
                Some(Outcome::Done(text)) => match hyper30x_core::gamertag::valid(&text) {
                    Some(name) => {
                        self.consola.player.nombre = name;
                        self.big.player.naming = None;
                        self.save_console();
                    }
                    None => self.tell("Usa de 1 a 15 letras, números o espacios.", true),
                },
                Some(Outcome::Cancelled) => self.big.player.naming = None,
                None => {}
            }
        } else {
            for &press in presses {
                let state = &mut self.big.player;
                match press {
                    Press::Up => state.button = state.button.saturating_sub(1),
                    Press::Down => state.button = (state.button + 1).min(BUTTONS.len() - 1),
                    Press::Lb => state.tab = state.tab.saturating_sub(1),
                    Press::Rb => state.tab = (state.tab + 1).min(TABS.len() - 1),
                    Press::Back => {
                        self.big.go_back();
                        return;
                    }
                    Press::Accept => match state.button {
                        0 => {
                            state.naming = Some(Keyboard::new(
                                &self.consola.player.nombre,
                                hyper30x_core::gamertag::MAX_CHARS,
                            ))
                        }
                        1 => self.choose_avatar(),
                        _ => self.big.open(Screen::Settings),
                    },
                    _ => {}
                }
            }
        }
        let h = rect.height();
        let w = rect.width();
        let margin = 0.042 * w;
        let now = page_time(ui);
        let painter = ui.painter().clone();
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.045 * h),
            Align2::LEFT_TOP,
            tr("Perfil"),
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
        // The player.
        let avatar = Rect::from_min_size(
            Pos2::new(rect.left() + margin + 0.02 * h, rect.top() + 0.14 * h),
            Vec2::splat(0.16 * h),
        );
        self.paint_avatar(&painter, avatar, accent);
        painter.text(
            Pos2::new(rect.left() + margin, avatar.bottom() + 0.025 * h),
            Align2::LEFT_TOP,
            &self.consola.player.nombre,
            theme::semibold(0.034 * h),
            TEXT,
        );
        let trophy = Rect::from_min_size(
            Pos2::new(rect.left() + margin, avatar.bottom() + 0.08 * h),
            Vec2::splat(0.02 * h),
        );
        icons::paint(&painter, trophy, Icon::Trophy, MUTED);
        painter.text(
            Pos2::new(trophy.right() + 0.008 * h, trophy.center().y),
            Align2::LEFT_CENTER,
            trf(
                "{n} puntos de hitos",
                &[("n", &self.consola.total_points())],
            ),
            theme::regular(0.018 * h),
            MUTED,
        );
        for (i, label) in BUTTONS.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(
                    rect.left() + margin,
                    avatar.bottom() + 0.13 * h + i as f32 * 0.068 * h,
                ),
                vec2(0.2 * w, 0.056 * h),
            );
            let focused = self.big.player.naming.is_none() && self.big.player.button == i;
            painter.rect(
                r,
                CornerRadius::same(4),
                Color32::from_rgb(0x1E, 0x20, 0x24),
                Stroke::new(1.0_f32, BORDER),
                StrokeKind::Outside,
            );
            if focused {
                self.big.aim(
                    Spot {
                        rect: r,
                        round: 4.0,
                    },
                    now,
                );
            }
            painter.text(
                Pos2::new(r.left() + 0.02 * h, r.center().y),
                Align2::LEFT_CENTER,
                tr(label),
                theme::regular(0.02 * h),
                TEXT,
            );
        }
        // The lists, with the figures above.
        let left = rect.left() + margin + 0.23 * w;
        let right = rect.right() - margin;
        let mut x = left;
        for (i, label) in TABS.iter().enumerate() {
            let text =
                painter.layout_no_wrap(tr(label).to_owned(), theme::regular(0.019 * h), TEXT);
            let pill = Rect::from_min_size(
                Pos2::new(x, rect.top() + 0.13 * h),
                text.size() + vec2(0.036 * h, 0.016 * h),
            );
            if self.big.player.tab == i {
                painter.rect_filled(
                    pill,
                    CornerRadius::same(12),
                    Color32::from_rgb(0x2C, 0x2F, 0x36),
                );
            }
            let color = if self.big.player.tab == i {
                TEXT
            } else {
                MUTED
            };
            painter.galley(pill.min + vec2(0.018 * h, 0.008 * h), text, color);
            x = pill.right() + 0.01 * h;
        }
        let hours: u64 = self.consola.games.iter().map(|g| g.segundos).sum();
        let captures: u32 = self.consola.games.iter().map(|g| g.capturas).sum();
        let figures = [
            (
                if hours == 0 {
                    "0 h".to_owned()
                } else {
                    when::duration_label(hours)
                },
                "jugadas",
            ),
            (self.consola.games.len().to_string(), "juegos"),
            (captures.to_string(), "capturas"),
            (self.consola.earned.len().to_string(), "hitos"),
        ];
        let gap = 0.012 * h;
        let card_w = (right - left - 3.0 * gap) / 4.0;
        for (i, (figure, label)) in figures.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(left + i as f32 * (card_w + gap), rect.top() + 0.19 * h),
                vec2(card_w, 0.09 * h),
            );
            painter.rect_filled(
                r,
                CornerRadius::same(6),
                Color32::from_rgb(0x1E, 0x20, 0x24),
            );
            painter.text(
                r.left_top() + vec2(0.016 * h, 0.012 * h),
                Align2::LEFT_TOP,
                figure,
                theme::semibold(0.03 * h),
                TEXT,
            );
            painter.text(
                r.left_bottom() + vec2(0.016 * h, -0.012 * h),
                Align2::LEFT_BOTTOM,
                tr(label),
                theme::regular(0.016 * h),
                MUTED,
            );
        }
        let lines = self.player_lines(self.big.player.tab);
        if lines.is_empty() {
            painter.text(
                Pos2::new((left + right) / 2.0, rect.top() + 0.4 * h),
                Align2::CENTER_TOP,
                tr("Todavía no hay nada aquí: juega un rato."),
                theme::regular(0.02 * h),
                MUTED,
            );
        }
        for (i, line) in lines.iter().take(LINES).enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(left, rect.top() + 0.31 * h + i as f32 * 0.08 * h),
                vec2(right - left, 0.07 * h),
            );
            painter.rect_filled(
                r,
                CornerRadius::same(4),
                Color32::from_rgb(0x1E, 0x20, 0x24),
            );
            let icon = Rect::from_min_size(
                r.min + vec2(0.01 * h, 0.01 * h),
                Vec2::splat(r.height() - 0.02 * h),
            );
            match line.game {
                Some(id) => self.paint_game_tile(&painter, icon, id),
                None => {
                    painter.rect_filled(
                        icon,
                        CornerRadius::same(4),
                        Color32::from_rgb(0x2C, 0x2F, 0x36),
                    );
                    icons::paint(
                        &painter,
                        icon.shrink(icon.width() * 0.18),
                        Icon::Trophy,
                        Color32::from_rgb(0xE0, 0xA4, 0x3A),
                    );
                }
            }
            painter.text(
                Pos2::new(icon.right() + 0.014 * h, r.center().y),
                Align2::LEFT_BOTTOM,
                nav::ellipsize(&line.title, 60),
                theme::regular(0.019 * h),
                TEXT,
            );
            painter.text(
                Pos2::new(icon.right() + 0.014 * h, r.center().y + 0.002 * h),
                Align2::LEFT_TOP,
                &line.detail,
                theme::regular(0.016 * h),
                MUTED,
            );
        }
        // Writing the name, over the page.
        if let Some(keyboard) = &mut self.big.player.naming {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(170));
            let panel = Rect::from_center_size(rect.center(), vec2(0.62 * w, 0.62 * h));
            painter.rect(
                panel,
                CornerRadius::same(8),
                Color32::from_rgb(0x1E, 0x20, 0x24),
                Stroke::new(1.0_f32, BORDER),
                StrokeKind::Inside,
            );
            painter.text(
                panel.left_top() + vec2(0.03 * h, 0.03 * h),
                Align2::LEFT_TOP,
                tr("Tu nombre"),
                theme::semibold(0.028 * h),
                TEXT,
            );
            painter.text(
                panel.left_top() + vec2(0.03 * h, 0.075 * h),
                Align2::LEFT_TOP,
                format!("{}|", keyboard.text),
                theme::regular(0.026 * h),
                TEXT,
            );
            let keys = Rect::from_min_max(
                panel.left_top() + vec2(0.03 * h, 0.13 * h),
                panel.right_bottom() - vec2(0.03 * h, 0.03 * h),
            );
            let done = keyboard.show(ui, keys, accent, quiet);
            if keyboard.clicked {
                self.big.frame_sound.get_or_insert(Sound::Choose);
            }
            if let Some(Outcome::Done(text)) = done {
                match hyper30x_core::gamertag::valid(&text) {
                    Some(name) => {
                        self.consola.player.nombre = name;
                        self.big.player.naming = None;
                        self.save_console();
                    }
                    None => self.tell("Usa de 1 a 15 letras, números o espacios.", true),
                }
            }
        }
        let keys_hint: &[(&str, &str, &str)] = if self.big.player.naming.is_some() {
            &[
                ("A", "a-z", "Escribir letra"),
                ("☰", "Enter", "Aceptar"),
                ("B", "Esc", "Borrar"),
            ]
        } else {
            &[
                ("A", "Enter", "Elegir"),
                ("LB RB", "RePág AvPág", "Listas"),
                ("B", "Esc", "Volver"),
            ]
        };
        hints(&painter, rect, s, self.big.pad.connected(), keys_hint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_picture_becomes_a_square_avatar() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("foto.png");
        image::RgbaImage::from_pixel(640, 320, image::Rgba([200, 30, 40, 255]))
            .save(&source)
            .unwrap();
        let saved = save_avatar(&source, &dir.path().join("datos")).unwrap();
        assert_eq!(
            saved,
            dir.path().join("datos").join("consola").join("avatar.png")
        );
        let avatar = image::open(&saved).unwrap();
        assert_eq!((avatar.width(), avatar.height()), (128, 128));
    }
}
