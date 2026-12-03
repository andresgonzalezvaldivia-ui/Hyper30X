//! Capturas: the captures taken while playing (F12, or the guide), the
//! newest first. On the left, which game's and in what order, and opening
//! their folder; on the right, their thumbnails. A shows one over the whole
//! screen; Y sends it to the recycle bin, after a yes.

use std::path::PathBuf;
use std::time::UNIX_EPOCH;

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Vec2, pos2, vec2};

use super::super::gamepad::Press;
use super::super::i18n::{tr, trf};
use super::super::theme::{self, MUTED, TEXT};
use super::icons::{self, Icon};
use super::motion::Spot;
use super::{Ask, Launcher, art, clock, dialog, hints, nav, page_time};
use crate::consola::when;
use crate::screenshot::{self, Capture};

/// Thumbnails in a row.
const COLUMNS: usize = 4;
/// The left side's lines: the game, the order, the folder.
const FILTER_LINES: usize = 3;

/// The page's own state, kept while Big Picture is open.
#[derive(Debug, Default)]
pub(super) struct CapturesState {
    /// The captures on disk, read when the page shows (again after a
    /// deletion).
    list: Option<Vec<Capture>>,
    /// Only this game's (its folder's name).
    game: Option<String>,
    oldest_first: bool,
    /// The focus is on the left side.
    in_filters: bool,
    filter_line: usize,
    at: usize,
    /// The capture shown over the whole screen.
    viewing: Option<usize>,
}

impl CapturesState {
    /// The captures are read again next time.
    pub(super) fn forget(&mut self) {
        self.list = None;
    }

    /// Only the captures in the game's folder `folder`, read anew.
    pub(super) fn show_game(&mut self, folder: String) {
        *self = CapturesState {
            game: Some(folder),
            oldest_first: self.oldest_first,
            ..CapturesState::default()
        };
    }
}

impl Launcher {
    /// Where the captures are kept.
    pub(super) fn captures_dir(&self) -> PathBuf {
        self.data_dir.join("capturas")
    }

    /// A yes to deleting `path`: to the recycle bin.
    pub(super) fn delete_capture(&mut self, path: PathBuf) {
        match screenshot::to_recycle_bin(&path) {
            Ok(()) => {
                self.big.art.forget(&path);
                self.big.captures.forget();
                self.big.captures.viewing = None;
            }
            Err(e) => self.tell(format!("{e:#}"), true),
        }
    }

    /// Capturas, the whole window.
    pub(super) fn captures_page(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
    ) {
        let dir = self.captures_dir();
        let all = self
            .big
            .captures
            .list
            .get_or_insert_with(|| screenshot::list(&dir))
            .clone();
        let mut games: Vec<String> = all.iter().map(|c| c.game.clone()).collect();
        games.sort();
        games.dedup();
        let state = &self.big.captures;
        let mut shown: Vec<Capture> = all
            .into_iter()
            .filter(|c| state.game.as_ref().is_none_or(|g| *g == c.game))
            .collect();
        if state.oldest_first {
            shown.reverse();
        }
        for &press in presses {
            let state = &mut self.big.captures;
            if let Some(at) = state.viewing {
                match press {
                    Press::Back | Press::Accept => state.viewing = None,
                    Press::Left => state.viewing = Some(at.saturating_sub(1)),
                    Press::Right => {
                        state.viewing = Some((at + 1).min(shown.len().saturating_sub(1)))
                    }
                    _ => {}
                }
                continue;
            }
            if press == Press::Back {
                self.big.go_back();
                return;
            }
            if state.in_filters || shown.is_empty() {
                state.in_filters = true;
                match press {
                    Press::Up => state.filter_line = state.filter_line.saturating_sub(1),
                    Press::Down => {
                        state.filter_line = (state.filter_line + 1).min(FILTER_LINES - 1)
                    }
                    Press::Right if !shown.is_empty() => state.in_filters = false,
                    Press::Accept => match state.filter_line {
                        0 => {
                            // All, then each game, then all again.
                            let next = match &state.game {
                                None => games.first().cloned(),
                                Some(g) => games
                                    .iter()
                                    .position(|x| x == g)
                                    .and_then(|i| games.get(i + 1).cloned()),
                            };
                            state.game = next;
                            state.at = 0;
                        }
                        1 => {
                            state.oldest_first = !state.oldest_first;
                            state.at = 0;
                        }
                        _ => {
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::process::Command::new("explorer.exe").arg(&dir).spawn();
                        }
                    },
                    _ => {}
                }
                continue;
            }
            match press {
                Press::Left if state.at.is_multiple_of(COLUMNS) => state.in_filters = true,
                Press::Accept => state.viewing = Some(state.at),
                Press::Y => {
                    if let Some(capture) = shown.get(state.at) {
                        self.big.dialog = Some((
                            dialog::Confirm::new(
                                tr("¿Borrar esta captura?"),
                                tr("Va a la papelera de reciclaje."),
                                tr("Borrar"),
                            ),
                            Ask::DeleteCapture(capture.path.clone()),
                        ));
                    }
                }
                press => state.at = nav::grid_move(state.at, press, shown.len(), COLUMNS),
            }
        }
        let h = rect.height();
        let w = rect.width();
        let margin = 0.042 * w;
        let ring = (0.0046 * h).max(2.0);
        let now = page_time(ui);
        let painter = ui.painter().clone();
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.045 * h),
            Align2::LEFT_TOP,
            tr("Capturas"),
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
        // Where the page's frame goes, once the page is drawn.
        let mut frame = None;
        // The left side.
        let state = &self.big.captures;
        let lines = [
            match &state.game {
                None => tr("Juego: todos").to_owned(),
                Some(g) => trf("Juego: {game}", &[("game", &nav::ellipsize(g, 18))]),
            },
            tr(if state.oldest_first {
                "Orden: antiguas"
            } else {
                "Orden: recientes"
            })
            .to_owned(),
            tr("Abrir carpeta").to_owned(),
        ];
        for (i, label) in lines.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(
                    rect.left() + margin,
                    rect.top() + 0.13 * h + i as f32 * 0.065 * h,
                ),
                vec2(0.2 * w, 0.054 * h),
            );
            painter.rect_filled(
                r,
                CornerRadius::same(4),
                Color32::from_rgb(0x1E, 0x20, 0x24),
            );
            if state.in_filters && state.filter_line == i {
                frame = Some(Spot {
                    rect: r,
                    round: 4.0,
                });
            }
            if i == 2 {
                icons::paint(
                    &painter,
                    Rect::from_min_size(
                        Pos2::new(r.left() + 0.012 * h, r.center().y - 0.012 * h),
                        Vec2::splat(0.024 * h),
                    ),
                    Icon::Folder,
                    TEXT,
                );
            }
            painter.text(
                Pos2::new(
                    r.left() + if i == 2 { 0.048 * h } else { 0.016 * h },
                    r.center().y,
                ),
                Align2::LEFT_CENTER,
                label,
                theme::regular(0.019 * h),
                TEXT,
            );
        }
        // The thumbnails.
        let area = Rect::from_min_max(
            Pos2::new(rect.left() + margin + 0.22 * w, rect.top() + 0.13 * h),
            Pos2::new(rect.right() - margin, rect.bottom() - 0.09 * h),
        );
        painter.text(
            area.left_top() - vec2(0.0, 0.045 * h),
            Align2::LEFT_TOP,
            trf("{n} capturas", &[("n", &shown.len())]),
            theme::regular(0.018 * h),
            MUTED,
        );
        if shown.is_empty() {
            painter.text(
                area.center_top() + vec2(0.0, 0.1 * h),
                Align2::CENTER_TOP,
                tr("Todavía no hay capturas: F12 o la guía las hacen mientras juegas."),
                theme::regular(0.021 * h),
                MUTED,
            );
        }
        let gap = 0.016 * h;
        let thumb_w = (area.width() - gap * (COLUMNS as f32 - 1.0)) / COLUMNS as f32;
        let thumb_h = thumb_w * 9.0 / 16.0;
        let line = thumb_h + 0.05 * h;
        let visible = ((area.height() / line).floor() as usize).max(1);
        let at = state.at.min(shown.len().saturating_sub(1));
        let first_row = (at / COLUMNS + 1).saturating_sub(visible);
        let in_filters = state.in_filters;
        let today = when::now();
        for (i, capture) in shown.iter().enumerate().skip(first_row * COLUMNS) {
            let row = i / COLUMNS - first_row;
            if row >= visible {
                break;
            }
            let r = Rect::from_min_size(
                Pos2::new(
                    area.left() + (i % COLUMNS) as f32 * (thumb_w + gap),
                    area.top() + row as f32 * line,
                ),
                vec2(thumb_w, thumb_h),
            );
            painter.rect_filled(
                r,
                CornerRadius::same(4),
                Color32::from_rgb(0x1E, 0x20, 0x24),
            );
            if let Some(texture) = self.big.art.get(&capture.path, art::THUMB) {
                painter.image(
                    texture.id(),
                    r,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            if !in_filters && i == at {
                frame = Some(Spot {
                    rect: r.expand(ring * 0.5),
                    round: 4.0,
                });
            }
            let local = when::local(
                capture
                    .taken
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs()),
            );
            painter.text(
                Pos2::new(r.left(), r.bottom() + 0.01 * h),
                Align2::LEFT_TOP,
                format!(
                    "{} · {} {:02}:{:02}",
                    nav::ellipsize(&capture.game, 16),
                    when::day_label(local, today),
                    local.hour,
                    local.minute
                ),
                theme::regular(0.016 * h),
                MUTED,
            );
        }
        // Not under a capture shown over the whole screen.
        if let Some(spot) = frame
            && self.big.captures.viewing.is_none()
        {
            self.big.aim(spot, now);
        }
        // One over the whole screen.
        if let Some(i) = self.big.captures.viewing
            && let Some(capture) = shown.get(i)
        {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(235));
            if let Some(texture) = self.big.art.get(&capture.path, (1920, 1080)) {
                let [tw, th] = texture.size();
                let fit = (rect.width() / tw as f32).min(rect.height() / th as f32);
                let shown_rect =
                    Rect::from_center_size(rect.center(), vec2(tw as f32 * fit, th as f32 * fit));
                painter.image(
                    texture.id(),
                    shown_rect,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            return;
        }
        hints(
            &painter,
            rect,
            s,
            self.big.pad.connected(),
            &[
                ("A", "Enter", "Ver"),
                ("Y", "Supr", "Borrar"),
                ("B", "Esc", "Volver"),
            ],
        );
    }
}
