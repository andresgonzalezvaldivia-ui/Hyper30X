//! The overlay over the game: windows of the launcher's, always on top and
//! never taking the focus (Windows does not let a launcher take it from the
//! game), opaque and only as big as what they show:
//!
//! - the guide's panel on the left of the game's monitor;
//! - Big Picture over the whole monitor, from the guide's Inicio or pages;
//! - a notice's card at the top right.
//!
//! Their presses come from the controller's thread and the navigation keys
//! (`global_input`). Captures are taken here too, once the overlay is gone
//! from the screen.

use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use eframe::egui::{self, Pos2, Rect, Vec2, vec2};

use super::super::gamepad::Press;
use super::super::i18n::tr;
use super::{BACK_BOTTOM, Launcher, Screen, accent_of, notice_shown, notice_wait, notices, scale};
use crate::consola::notices::{Notice, NoticeKind};

/// How long after asking a capture is taken: the overlay is off the screen
/// by then.
const CAPTURE_AFTER: Duration = Duration::from_millis(200);

/// A capture being written: where it went, or why not.
pub(super) type Writing = Receiver<Result<std::path::PathBuf, String>>;

/// The monitor (left, top, right, bottom, in pixels) of `window`.
#[cfg(windows)]
fn monitor_of(window: isize) -> Option<[i32; 4]> {
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
    };
    // SAFETY: plain queries on a window and the monitor Windows gives.
    unsafe {
        let monitor = MonitorFromWindow(window as _, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        (GetMonitorInfoW(monitor, &mut info) != 0).then(|| {
            let r = info.rcMonitor;
            [r.left, r.top, r.right, r.bottom]
        })
    }
}

#[cfg(not(windows))]
fn monitor_of(_window: isize) -> Option<[i32; 4]> {
    None
}

/// A viewport of the overlay's: on top, no frame, no taskbar button, never
/// taking the focus, at `min` and `size` (points).
fn layer(min: Pos2, size: Vec2, passthrough: bool) -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_title("Hyper30X")
        .with_always_on_top()
        .with_decorations(false)
        .with_taskbar(false)
        .with_active(false)
        .with_mouse_passthrough(passthrough)
        .with_position(min)
        .with_inner_size(size)
}

impl Launcher {
    /// A capture of the game in a moment, once the overlay is gone.
    pub(super) fn capture_soon(&mut self) {
        if self.game.is_some() && self.big.writing.is_none() {
            self.big.capture_at = Some(Instant::now() + CAPTURE_AFTER);
        }
    }

    /// Takes the capture asked for when its moment comes, and tells what
    /// came of it.
    fn poll_capture(&mut self) {
        if let Some(at) = self.big.capture_at
            && Instant::now() >= at
        {
            self.big.capture_at = None;
            let window = self
                .game
                .as_ref()
                .and_then(|child| super::super::game_window(child.id()));
            if let Some(window) = window {
                let (send, receive) = std::sync::mpsc::channel();
                let folder = self.captures_dir();
                let game = self.game_name();
                let repaint = self.ctx.clone();
                std::thread::spawn(move || {
                    let saved = crate::screenshot::grab(window)
                        .and_then(|picture| crate::screenshot::save(&folder, &game, &picture))
                        .map_err(|e| format!("{e:#}"));
                    let _ = send.send(saved);
                    repaint.request_repaint();
                });
                self.big.writing = Some(receive);
            }
        }
        let Some(writing) = &self.big.writing else {
            return;
        };
        let Ok(saved) = writing.try_recv() else {
            return;
        };
        self.big.writing = None;
        match saved {
            Ok(_) => {
                self.big.captures.forget();
                if let Some(title_id) = self
                    .game
                    .as_ref()
                    .and(self.session.as_ref())
                    .map(|s| s.title_id)
                {
                    self.consola.record_capture(title_id);
                    let prepared = self
                        .consola
                        .is_prepared(title_id, &crate::system::build_id());
                    let name = self.game_name();
                    let now = crate::consola::now_secs();
                    for milestone in crate::consola::milestones::grant(
                        &mut self.consola,
                        title_id,
                        prepared,
                        now,
                    ) {
                        self.notices
                            .push(crate::consola::milestones::notice(milestone, &name));
                    }
                    self.save_console();
                }
                self.notices.push(Notice {
                    kind: NoticeKind::Capture,
                    title: tr("Captura guardada").to_owned(),
                    detail: tr("Está en Capturas.").to_owned(),
                });
            }
            Err(why) => self.tell(why, true),
        }
    }

    /// The overlay over the game, each frame of the launcher's.
    pub(super) fn overlay(&mut self, ctx: &egui::Context) {
        self.poll_capture();
        let window = self
            .game
            .as_ref()
            .and_then(|child| super::super::game_window(child.id()));
        if window.is_none() && self.big.guide.open && self.big.guide.over_game {
            // The game is gone: so is what was over it.
            self.close_guide();
        }
        let presses = std::mem::take(&mut self.big.injected);
        let Some(monitor) = window.and_then(monitor_of) else {
            return;
        };
        let ppp = ctx.pixels_per_point();
        let min = Pos2::new(monitor[0] as f32 / ppp, monitor[1] as f32 / ppp);
        let full_size = vec2(
            (monitor[2] - monitor[0]) as f32 / ppp,
            (monitor[3] - monitor[1]) as f32 / ppp,
        );
        let capturing = self.big.capture_at.is_some() || self.big.writing.is_some();
        if self.big.guide.open && self.big.guide.over_game && !capturing {
            let full = self.big.guide.full;
            let size = if full {
                full_size
            } else {
                vec2(full_size.x * 0.3, full_size.y)
            };
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("hyper30x-guia"),
                layer(min, size, false),
                |ctx, _| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::new().fill(BACK_BOTTOM))
                        .show(ctx, |ui| {
                            let rect = ui.ctx().content_rect();
                            ui.set_clip_rect(rect);
                            if full {
                                let leave = presses.contains(&Press::Guide)
                                    || (self.big.screen == Screen::Home
                                        && self.big.dialog.is_none()
                                        && presses.contains(&Press::Back));
                                if leave {
                                    self.close_guide();
                                } else {
                                    self.big_picture_body(ui, rect, presses.clone(), false);
                                }
                            } else {
                                if let Some(action) = self.guide_press(&presses) {
                                    self.guide_do(action);
                                }
                                if self.big.guide.open && !self.big.guide.full {
                                    self.paint_guide(ui, rect);
                                }
                            }
                        });
                },
            );
            // While its frame or a page of the whole of Big Picture moves,
            // frames as at the desk.
            let now = ctx.input(|i| i.time);
            let moving = self
                .big
                .guide
                .ring
                .at(now)
                .is_some_and(|(_, _, moving)| moving)
                || self.big.animating(now);
            ctx.request_repaint_after(Duration::from_millis(if moving { 16 } else { 100 }));
        }
        let covered = self.big.guide.open && self.big.guide.full;
        if !covered && !capturing {
            let s = scale(Rect::from_min_size(Pos2::ZERO, full_size));
            let accent = accent_of(&self.consola);
            let now = Instant::now();
            if let Some(notice) = self.notices.current(now).cloned() {
                self.sound_notice(now);
                let shown = notice_shown(&self.notices, now);
                let size = notices::card_size(s);
                let at = Pos2::new(min.x + full_size.x - size.x - 28.0 * s, min.y + 28.0 * s);
                ctx.show_viewport_immediate(
                    egui::ViewportId::from_hash_of("hyper30x-aviso"),
                    layer(at, size, true),
                    |ctx, _| {
                        egui::CentralPanel::default()
                            .frame(egui::Frame::new())
                            .show(ctx, |ui| {
                                let rect = ui.ctx().content_rect();
                                notices::paint_in(ui.painter(), rect, s, &notice, accent, shown);
                            });
                    },
                );
                ctx.request_repaint_after(notice_wait(&self.notices, now));
            }
        }
    }
}
