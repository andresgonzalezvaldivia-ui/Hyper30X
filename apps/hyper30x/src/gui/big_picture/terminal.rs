//! Preparar's terminal, over the page: the last lines of `preparacion.log`,
//! which the hidden preparation writes, read four times a second, the newest
//! at the bottom with a cursor that blinks; under them a bar of how far it
//! is (running while the shaders are translated, their number unknown;
//! filling with the pipelines), the step and the time it has taken. B hides
//! it and the preparation goes on: Preparar (the game's page, the home's
//! card, Mis juegos' options) shows it again. Once it ends it stays, ready
//! or with the error, until A or B closes it.

use std::collections::VecDeque;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, vec2,
};

use super::super::gamepad::Press;
use super::super::i18n::{tr, trf};
use super::super::theme::{self, BORDER, ERROR, MUTED, OK, TEXT};
use super::{CAP, Launcher, accent_of, hints, nav, page_time, radius};
use crate::progress::{self, Step};

/// How many of the log's last lines it keeps.
const KEPT: usize = 200;
/// How often it reads the log.
const READ_EVERY: Duration = Duration::from_millis(250);
/// The panel's background, almost black.
const SCREEN: Color32 = Color32::from_rgb(0x0B, 0x0C, 0x0E);

/// What the log said so far: its lines but the progress ones (the last
/// [`KEPT`]), the step the last progress line said, and the start of a
/// line still without its end.
#[derive(Debug, Default)]
pub(super) struct Feed {
    lines: VecDeque<String>,
    partial: String,
    step: Option<Step>,
}

impl Feed {
    /// More of the log: each whole line is kept or, if it says how far the
    /// preparation is, read for that; the start of a line waits for its end.
    pub(super) fn push(&mut self, text: &str) {
        self.partial.push_str(text);
        while let Some(end) = self.partial.find('\n') {
            let rest = self.partial.split_off(end + 1);
            let line = std::mem::replace(&mut self.partial, rest);
            let line = line.trim_end_matches(['\n', '\r']);
            if let Some(step) = progress::parse(line) {
                self.step = Some(step);
                continue;
            }
            if self.lines.len() == KEPT {
                self.lines.pop_front();
            }
            self.lines.push_back(line.to_owned());
        }
    }
}

/// The terminal of one preparation.
#[derive(Debug)]
pub(super) struct Terminal {
    /// Whether it shows over the page (B hides it while it prepares).
    pub open: bool,
    /// The game prepared; 0 for the page's (`HYPER30X_BIG_PAGE=preparar`).
    title_id: u32,
    /// The log it reads; none for a preparation of another window's, or of
    /// the classic one's in its own console.
    log: Option<PathBuf>,
    /// How much of the log it has read, in bytes.
    read_to: u64,
    feed: Feed,
    started: Instant,
    last_read: Option<Instant>,
    /// How it ended (`Err` with the exit code), once it has.
    ended: Option<Result<(), String>>,
    /// How long it took, once it ended.
    took: Option<Duration>,
}

impl Terminal {
    /// The terminal of the preparation of `title_id` started at `now`,
    /// showing, reading `log` from its start.
    pub(super) fn start(title_id: u32, log: Option<PathBuf>, now: Instant) -> Terminal {
        Terminal {
            open: true,
            title_id,
            log,
            read_to: 0,
            feed: Feed::default(),
            started: now,
            last_read: None,
            ended: None,
            took: None,
        }
    }

    /// Reads what the log has new, at most every [`READ_EVERY`]. A log
    /// shorter than what was read of it was written anew: it is read again
    /// from its start.
    pub(super) fn poll(&mut self, now: Instant) {
        if self
            .last_read
            .is_some_and(|at| now.saturating_duration_since(at) < READ_EVERY)
        {
            return;
        }
        self.last_read = Some(now);
        let Some(log) = &self.log else { return };
        let Ok(mut file) = std::fs::File::open(log) else {
            return;
        };
        let Ok(len) = file.metadata().map(|m| m.len()) else {
            return;
        };
        if len < self.read_to {
            self.read_to = 0;
            self.feed = Feed::default();
        }
        if len == self.read_to || file.seek(SeekFrom::Start(self.read_to)).is_err() {
            return;
        }
        let mut bytes = Vec::new();
        if file
            .take(len - self.read_to)
            .read_to_end(&mut bytes)
            .is_err()
        {
            return;
        }
        // A letter cut in two at the end waits for the rest of it.
        let whole = match std::str::from_utf8(&bytes) {
            Err(e) if e.error_len().is_none() => e.valid_up_to(),
            _ => bytes.len(),
        };
        self.read_to += whole as u64;
        self.feed.push(&String::from_utf8_lossy(&bytes[..whole]));
    }

    /// The preparation ended (`Err` with its exit code): the time stops, and
    /// the log is read once more at once.
    pub(super) fn finish(&mut self, ended: Result<(), String>) {
        if self.ended.is_none() {
            self.took = Some(self.started.elapsed());
            self.ended = Some(ended);
            self.last_read = None;
        }
    }

    /// How far it is, in hundredths: of the pipelines (100 once it says it
    /// is done); none while the shaders are translated, and before.
    pub(super) fn percent(&self) -> Option<u8> {
        match self.feed.step? {
            Step::Pipelines { done, of } if of > 0 => Some((done.min(of) * 100 / of) as u8),
            Step::Done => Some(100),
            _ => None,
        }
    }

    /// Whether it reads a log: not for a preparation of another window's.
    pub(super) fn reads_log(&self) -> bool {
        self.log.is_some()
    }
}

/// `seconds` as a clock: 4:05, or 1:02:03.
fn clock_of(took: Duration) -> String {
    let s = took.as_secs();
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

impl Launcher {
    /// The game being prepared, as far as Big Picture knows: its terminal's,
    /// else the one chosen.
    pub(super) fn preparing_title(&self) -> Option<u32> {
        if !self.preparing_any() {
            return None;
        }
        self.big
            .terminal
            .as_ref()
            .filter(|t| t.ended.is_none() && t.title_id != 0)
            .map(|t| t.title_id)
            .or_else(|| self.current_title_id())
    }

    /// How far the preparation of `title_id` is, when its terminal knows.
    pub(super) fn preparing_percent(&self, title_id: u32) -> Option<u8> {
        self.big
            .terminal
            .as_ref()
            .filter(|t| t.title_id == title_id && t.ended.is_none())
            .and_then(Terminal::percent)
    }

    /// Opens the terminal of the preparation of `title_id` just started
    /// here, on its log.
    pub(super) fn start_terminal(&mut self, title_id: u32) {
        let log = self.preparation_log();
        self.big.terminal = Some(Terminal::start(title_id, Some(log), Instant::now()));
    }

    /// Shows again the terminal of the preparation of `title_id` running:
    /// its own or, for one started elsewhere, one that says so.
    pub(super) fn show_terminal(&mut self, title_id: u32) {
        match &mut self.big.terminal {
            Some(t) if t.title_id == title_id && t.ended.is_none() => t.open = true,
            _ => self.big.terminal = Some(Terminal::start(title_id, None, Instant::now())),
        }
    }

    /// The terminal over the page in `rect`, taking `presses`: B hides it
    /// while it prepares; once it ended, A or B closes it.
    pub(super) fn terminal_panel(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
    ) {
        let Some(t) = &self.big.terminal else { return };
        let ended = t.ended.is_some();
        if ended
            && presses
                .iter()
                .any(|p| matches!(p, Press::Accept | Press::Back))
        {
            self.big.terminal = None;
            return;
        }
        if !ended && presses.contains(&Press::Back) {
            if let Some(t) = &mut self.big.terminal {
                t.open = false;
            }
            return;
        }
        let painter = ui.painter().clone();
        let now = page_time(ui);
        let accent = accent_of(&self.consola);
        painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(170));
        let panel = Rect::from_center_size(
            rect.center(),
            vec2(rect.width() * 0.7, rect.height() * 0.62),
        );
        painter.rect(
            panel,
            CornerRadius::same(radius(10.0, s)),
            SCREEN,
            Stroke::new(1.0_f32, BORDER),
            StrokeKind::Inside,
        );
        let inset = 32.0 * s;
        let left = panel.left() + inset;
        let right = panel.right() - inset;
        // 0 is the page's game (the example of HYPER30X_BIG_PAGE=preparar).
        let title_id = match t.title_id {
            0 => self.big.game_page.title_id,
            id => id,
        };
        let name = self
            .consola
            .game(title_id)
            .map_or_else(|| self.game_name(), |g| g.nombre.clone());
        painter.text(
            Pos2::new(left, panel.top() + 28.0 * s),
            Align2::LEFT_TOP,
            trf("Preparando {game}", &[("game", &nav::ellipsize(&name, 48))]),
            theme::semibold(24.0 * s),
            TEXT,
        );
        let bar_top = panel.bottom() - 114.0 * s;
        let lines = Rect::from_min_max(
            Pos2::new(left, panel.top() + 76.0 * s),
            Pos2::new(right, bar_top - 24.0 * s),
        );
        let failed = matches!(t.ended, Some(Err(_)));
        let done = matches!(t.ended, Some(Ok(()))) || t.feed.step == Some(Step::Done);
        if t.reads_log() {
            // The newest at the bottom: the line being written (or the
            // step's) with the cursor, then the ones before.
            let cursor = if !ended && (now * 2.0).floor() as i64 % 2 == 0 {
                "_"
            } else {
                " "
            };
            let step = match t.feed.step {
                Some(Step::Shaders { done }) => Some(format!("shaders: {done}")),
                Some(Step::Pipelines { done, of }) => Some(trf(
                    "pipelines: {done} de {of}",
                    &[("done", &done), ("of", &of)],
                )),
                _ => None,
            };
            let mut rows: Vec<(String, Color32)> = Vec::new();
            match step {
                Some(step) if t.feed.partial.is_empty() => {
                    rows.push((format!("{step}{cursor}"), accent));
                }
                step => {
                    rows.push((format!("{}{cursor}", t.feed.partial), TEXT));
                    rows.extend(step.map(|step| (step, accent)));
                }
            }
            for (i, line) in t.feed.lines.iter().rev().enumerate() {
                let color = if failed && i == 0 { ERROR } else { TEXT };
                rows.push((line.clone(), color));
            }
            let font = FontId::monospace(15.0 * s);
            let clipped = painter.with_clip_rect(lines);
            let mut y = lines.bottom();
            for (text, color) in rows {
                if y < lines.top() {
                    break;
                }
                let galley = clipped.layout_no_wrap(text, font.clone(), color);
                y -= galley.size().y;
                clipped.galley(Pos2::new(lines.left(), y), galley, color);
                y -= 2.0 * s;
            }
        } else {
            painter.text(
                lines.center(),
                Align2::CENTER_CENTER,
                tr("Otra ventana de Hyper30X lo está preparando."),
                theme::regular(18.0 * s),
                MUTED,
            );
        }
        // The bar: full once it ended, filling with the pipelines, else
        // running as launching's does.
        let track = Rect::from_min_max(
            Pos2::new(left, bar_top),
            Pos2::new(right, bar_top + 6.0 * s),
        );
        let corner = CornerRadius::same(radius(3.0, s));
        painter.rect_filled(track, corner, CAP);
        if failed || done {
            painter.rect_filled(track, corner, if failed { ERROR } else { OK });
        } else if let Some(Step::Pipelines { done, of }) = t.feed.step
            && of > 0
        {
            let part = (done as f32 / of as f32).clamp(0.0, 1.0);
            let bar = Rect::from_min_size(track.min, vec2(track.width() * part, track.height()));
            painter.rect_filled(bar, corner, accent);
        } else {
            let phase = (now as f32 * 0.5).fract();
            let piece = track.width() * 0.2;
            let x0 = track.left() - piece + (track.width() + piece) * phase;
            let bar = Rect::from_min_max(
                Pos2::new(x0.max(track.left()), track.top()),
                Pos2::new((x0 + piece).min(track.right()), track.bottom()),
            );
            if bar.width() > 0.0 {
                painter.rect_filled(bar, corner, accent);
            }
        }
        // Under it, the step (or how it ended) and the time it has taken.
        let text_y = panel.bottom() - 84.0 * s;
        let (status, color) = match &t.ended {
            Some(Err(code)) => (
                trf(
                    "La preparación terminó con un error ({status}).",
                    &[("status", code)],
                ),
                ERROR,
            ),
            _ if done => (tr("Listo").to_owned(), OK),
            _ if !t.reads_log() => (String::new(), MUTED),
            _ => match t.feed.step {
                Some(Step::Pipelines { done, of }) => (
                    trf(
                        "Paso 2 de 2 · {done} de {of}",
                        &[("done", &done), ("of", &of)],
                    ),
                    MUTED,
                ),
                _ => (tr("Paso 1 de 2").to_owned(), MUTED),
            },
        };
        painter.text(
            Pos2::new(left, text_y),
            Align2::LEFT_CENTER,
            status,
            theme::regular(16.0 * s),
            color,
        );
        if t.reads_log() {
            painter.text(
                Pos2::new(right, text_y),
                Align2::RIGHT_CENTER,
                clock_of(t.took.unwrap_or_else(|| t.started.elapsed())),
                theme::regular(16.0 * s),
                MUTED,
            );
        }
        // What the buttons do, at the panel's foot.
        let items: &[(&str, &str, &str)] = if ended {
            &[("A", "Enter", "Cerrar"), ("B", "Esc", "Cerrar")]
        } else {
            &[("B", "Esc", "Esconder (sigue preparando)")]
        };
        let foot = Rect::from_min_max(
            Pos2::new(left - 56.0 * s, panel.top()),
            Pos2::new(panel.right(), panel.bottom() + 18.0 * s),
        );
        hints(&painter, foot, s, self.big.pad.connected(), items);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_feed_keeps_lines_and_reads_progress() {
        let mut f = Feed::default();
        f.push("a\nprogreso: pipelines 340 de 900\nb\n");
        assert_eq!(f.lines, ["a", "b"]);
        assert_eq!(f.step, Some(Step::Pipelines { done: 340, of: 900 }));
    }

    #[test]
    fn a_line_cut_in_two_reads_whole() {
        let mut f = Feed::default();
        f.push("Hyper30X: pa");
        assert!(f.lines.is_empty());
        f.push("so 1 de 2\n");
        assert_eq!(f.lines, ["Hyper30X: paso 1 de 2"]);
    }

    #[test]
    fn only_the_last_200_lines_are_kept() {
        let mut f = Feed::default();
        for i in 0..250 {
            f.push(&format!("{i}\n"));
        }
        assert_eq!((f.lines.len(), f.lines[0].as_str()), (200, "50"));
    }

    #[test]
    fn a_log_written_anew_is_read_from_the_start() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("preparacion.log");
        std::fs::write(&log, "una linea larga de la vez anterior\n").unwrap();
        let t0 = Instant::now();
        let mut t = Terminal::start(1, Some(log.clone()), t0);
        t.poll(t0 + Duration::from_millis(300));
        std::fs::write(&log, "nueva\n").unwrap();
        t.poll(t0 + Duration::from_millis(600));
        assert_eq!(t.feed.lines.back().map(String::as_str), Some("nueva"));
    }

    #[test]
    fn the_percent_is_of_the_pipelines() {
        let mut t = Terminal::start(1, None, Instant::now());
        t.feed.push("progreso: shaders 5000\n");
        assert_eq!(t.percent(), None);
        t.feed.push("progreso: pipelines 340 de 900\n");
        assert_eq!(t.percent(), Some(37));
    }
}
