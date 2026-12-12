//! Mods: the desktop window's Mods page for a controller, with the makers'
//! components on a tab of its own (LB and RB). A does what the row's first
//! button does there (download, stop, play, turn on or off), Y takes it out
//! and X brings its new version.

use eframe::egui::{self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Sense, Vec2, vec2};

use super::super::extras_page::{Ask, How, State, megabytes};
use super::super::gamepad::Press;
use super::super::i18n::{tr, trf};
use super::super::theme::{self, MUTED, OK, SUBTLE, TEXT, WARNING};
use super::motion::Spot;
use super::{Launcher, accent_of, clock, dialog, hints, page_time};
use crate::extras::{Extra, KITS, MODS};

/// The tabs, LB and RB move between them.
const TABS: [(&str, &[Extra]); 2] = [("Mods", MODS), ("Componentes", KITS)];
const CARD: Color32 = Color32::from_rgb(0x1E, 0x20, 0x24);
const CARD_FOCUS: Color32 = Color32::from_rgb(0x2C, 0x2F, 0x36);

/// The page's own state, kept while Big Picture is open.
#[derive(Debug, Default)]
pub(super) struct ModsState {
    tab: usize,
    at: usize,
    /// How far down the list is, in pixels.
    down: f32,
}

/// What a button does on a row, and its name.
type Button = Option<(&'static str, Ask)>;

/// What A does on the row of `extra`.
fn main_button(extra: &Extra, how: &How) -> Button {
    match (how.state, &how.installed) {
        (State::Waiting | State::Bringing(_) | State::Brought, _) => Some(("Cancelar", Ask::Stop)),
        (State::Putting, _) => None,
        (State::Idle, None) => Some(("Descargar", Ask::Bring)),
        (State::Idle, Some(_)) if !how.free => None,
        (State::Idle, Some(_)) if extra.engine.is_some() => Some(("Jugar", Ask::Play)),
        (State::Idle, Some(there)) if extra.has_switch() => Some(if there.on {
            ("Apagar", Ask::Turn(false))
        } else {
            ("Encender", Ask::Turn(true))
        }),
        (State::Idle, Some(_)) => None,
    }
}

/// What Y does.
fn out_button(how: &How) -> Button {
    let here = how.state == State::Idle && how.installed.is_some();
    (here && how.free).then_some(("Quitar", Ask::Remove))
}

/// What X does.
fn new_button(how: &How) -> Button {
    let old = how.installed.as_ref().is_some_and(|there| !there.current);
    (how.state == State::Idle && old).then_some(("Actualizar", Ask::Bring))
}

/// How the row of `extra` is, in a word or two, and its colour.
fn word(extra: &Extra, how: &How) -> (String, Color32) {
    let plain = |text: &str, color| (tr(text).to_owned(), color);
    match (how.state, &how.installed) {
        (State::Waiting, _) => plain("En cola", MUTED),
        (State::Bringing(done), _) => {
            let part = done as f32 / extra.size().max(1) as f32;
            (format!("{:.0} %", part.min(1.0) * 100.0), TEXT)
        }
        (State::Brought, _) => plain("Se instala al cerrar el juego", MUTED),
        (State::Putting, _) => plain("Instalando", MUTED),
        (State::Idle, None) => (megabytes(extra.size()), SUBTLE),
        (State::Idle, Some(_)) if how.playing => plain("En juego", OK),
        (State::Idle, Some(there)) if extra.has_switch() => {
            if there.on {
                plain("Encendido", OK)
            } else {
                plain("Apagado", MUTED)
            }
        }
        (State::Idle, Some(_)) => plain("Instalado", OK),
    }
}

/// How far down a list of `total` goes so that what is from `top` to
/// `bottom` in it shows whole in `view`, moving the least from `down`.
fn scrolled(down: f32, top: f32, bottom: f32, view: f32, total: f32) -> f32 {
    let down = if bottom - down > view {
        bottom - view
    } else {
        down
    };
    down.min(top).clamp(0.0, (total - view).max(0.0))
}

impl Launcher {
    /// Mods, the whole window.
    pub(super) fn big_mods_page(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        s: f32,
        presses: &[Press],
        quiet: bool,
    ) {
        let h = rect.height();
        let w = rect.width();
        let margin = 0.042 * w;
        let now = page_time(ui);
        let painter = ui.painter().clone();
        for &press in presses {
            let state = &mut self.big.mods;
            let tab = match press {
                Press::Lb => state.tab.saturating_sub(1),
                Press::Rb => (state.tab + 1).min(TABS.len() - 1),
                _ => state.tab,
            };
            if tab != state.tab {
                *state = ModsState {
                    tab,
                    ..ModsState::default()
                };
            }
        }
        let offers = self.offers(TABS[self.big.mods.tab].1);
        let mut asked = None;
        for &press in presses {
            let at = &mut self.big.mods.at;
            match press {
                Press::Back => {
                    self.big.go_back();
                    return;
                }
                Press::Up => *at = at.saturating_sub(1),
                Press::Down => *at += 1,
                _ => {}
            }
            *at = (*at).min(offers.len().saturating_sub(1));
            let Some((extra, how)) = offers.get(*at) else {
                continue;
            };
            let button = match press {
                Press::Accept => main_button(extra, how),
                Press::Y => out_button(how),
                Press::X => new_button(how),
                _ => None,
            };
            asked = button.map(|(_, ask)| (*extra, ask)).or(asked);
        }
        painter.text(
            Pos2::new(rect.left() + margin, rect.top() + 0.045 * h),
            Align2::LEFT_TOP,
            tr("Mods"),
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
        // The tabs, and whether the engine chosen loads them.
        let mut x = rect.left() + margin;
        for (i, (label, _)) in TABS.iter().enumerate() {
            let text =
                painter.layout_no_wrap(tr(label).to_owned(), theme::regular(0.018 * h), TEXT);
            let pill = Rect::from_min_size(
                Pos2::new(x, rect.top() + 0.105 * h),
                text.size() + vec2(0.036 * h, 0.014 * h),
            );
            let selected = self.big.mods.tab == i;
            if selected {
                painter.rect_filled(pill, CornerRadius::same(12), CARD_FOCUS);
            }
            painter.galley(
                pill.min + vec2(0.018 * h, 0.007 * h),
                text,
                if selected { TEXT } else { MUTED },
            );
            x = pill.right() + 0.01 * h;
        }
        if self.big.mods.tab == 0 {
            let (text, color) = if self.engine.mods {
                ("{name} carga los mods encendidos al jugar", MUTED)
            } else {
                ("{name} no carga mods", WARNING)
            };
            painter.text(
                Pos2::new(rect.right() - margin, rect.top() + 0.124 * h),
                Align2::RIGHT_CENTER,
                trf(text, &[("name", &self.engine.name)]),
                theme::regular(0.017 * h),
                color,
            );
        }
        // The rows, as tall as what they say.
        let view = Rect::from_min_max(
            Pos2::new(rect.left() + margin, rect.top() + 0.165 * h),
            Pos2::new(rect.right() - margin, rect.bottom() - 0.085 * h),
        );
        let (pad, gap) = (0.018 * h, 0.012 * h);
        let side = 0.15 * w;
        let texts: Vec<_> = offers
            .iter()
            .map(|(extra, how)| {
                let wide = view.width() - 3.0 * pad - side;
                let about = painter.layout(
                    tr(extra.about).to_owned(),
                    theme::regular(0.0165 * h),
                    MUTED,
                    wide,
                );
                let warning = how
                    .warning()
                    .map(|line| painter.layout(line, theme::regular(0.0165 * h), WARNING, wide));
                let tall = about.size().y
                    + warning
                        .as_ref()
                        .map_or(0.0, |line| line.size().y + 0.005 * h)
                    + 0.034 * h
                    + 2.0 * pad;
                (about, warning, tall)
            })
            .collect();
        let at = self.big.mods.at.min(offers.len().saturating_sub(1));
        let top: f32 = texts[..at].iter().map(|text| text.2 + gap).sum();
        let total = texts.iter().map(|text| text.2 + gap).sum::<f32>() - gap;
        let bottom = top + texts.get(at).map_or(0.0, |text| text.2);
        let down = scrolled(self.big.mods.down, top, bottom, view.height(), total);
        self.big.mods.down = down;
        let inside = painter.with_clip_rect(view.expand2(vec2(margin, 0.0)));
        let accent = accent_of(&self.consola);
        let mut y = view.top() - down;
        for (i, ((extra, how), (about, warning, tall))) in offers.iter().zip(texts).enumerate() {
            let r = Rect::from_min_size(Pos2::new(view.left(), y), vec2(view.width(), tall));
            y += tall + gap;
            if !r.intersects(view) {
                continue;
            }
            let focused = i == at;
            inside.rect_filled(
                r,
                CornerRadius::same(6),
                if focused { CARD_FOCUS } else { CARD },
            );
            if focused {
                self.big.aim(
                    Spot {
                        rect: r,
                        round: 6.0,
                    },
                    now,
                );
            }
            let name = inside.text(
                r.min + Vec2::splat(pad),
                Align2::LEFT_TOP,
                extra.name,
                theme::semibold(0.022 * h),
                TEXT,
            );
            inside.text(
                Pos2::new(name.right() + 0.014 * h, name.bottom() - 0.003 * h),
                Align2::LEFT_BOTTOM,
                format!("{} · {}", extra.author, extra.version),
                theme::regular(0.0155 * h),
                SUBTLE,
            );
            let mut line = r.min + vec2(pad, pad + 0.034 * h);
            let deep = about.size().y;
            inside.galley(line, about, MUTED);
            if let Some(warning) = warning {
                line.y += deep + 0.005 * h;
                inside.galley(line, warning, WARNING);
            }
            let (text, color) = word(extra, how);
            let edge = r.right() - pad;
            inside.text(
                Pos2::new(edge, r.center().y),
                Align2::RIGHT_CENTER,
                text,
                theme::semibold(0.019 * h),
                color,
            );
            if let State::Bringing(done) = how.state {
                let part = (done as f32 / extra.size().max(1) as f32).min(1.0);
                let track = Rect::from_min_size(
                    Pos2::new(edge - side, r.center().y + 0.02 * h),
                    vec2(side, 0.006 * h),
                );
                inside.rect_filled(
                    track,
                    CornerRadius::same(3),
                    Color32::from_rgb(0x3A, 0x3E, 0x47),
                );
                let filled = Rect::from_min_size(track.min, vec2(side * part, track.height()));
                inside.rect_filled(filled, CornerRadius::same(3), accent);
            }
            // A click goes to the row; another does what A does.
            let spot = ui.interact(r.intersect(view), Id::new(("big-mods", i)), Sense::click());
            if spot.clicked() && !quiet {
                if focused {
                    asked = main_button(extra, how).map(|(_, ask)| (*extra, ask));
                }
                self.big.mods.at = i;
            }
        }
        let mut keys = Vec::new();
        if let Some((extra, how)) = offers.get(at) {
            let buttons = [
                ("A", "Enter", main_button(extra, how)),
                ("X", "X", new_button(how)),
                ("Y", "Supr", out_button(how)),
            ];
            let some = |(pad, key, button): (_, _, Button)| Some((pad, key, button?.0));
            keys.extend(buttons.into_iter().filter_map(some));
        }
        keys.push(("LB RB", "RePág AvPág", "Pestaña"));
        keys.push(("B", "Esc", "Volver"));
        hints(&painter, rect, s, self.big.pad.connected(), &keys);
        match asked {
            Some((extra, Ask::Remove)) => {
                self.big.dialog = Some((
                    dialog::Confirm::new(
                        trf("¿Quitar {name}?", &[("name", &extra.name)]),
                        tr("Lo que hayas cambiado en sus ajustes se queda."),
                        tr("Quitar"),
                    ),
                    super::Ask::RemoveExtra(extra.id),
                ));
            }
            Some((extra, ask)) => self.asked(extra, ask),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extras::{Installed, by_id};

    fn how(state: State, on: Option<bool>) -> How {
        How {
            state,
            installed: on.map(|on| Installed {
                version: "1".into(),
                on,
                current: true,
            }),
            playing: false,
            free: true,
            at_odds: Vec::new(),
        }
    }

    #[test]
    fn a_does_what_the_row_needs() {
        let (kerosene, coop) = (by_id("kerosene").unwrap(), by_id("coop-amd").unwrap());
        let ask = |extra, how: &How| main_button(extra, how).map(|(_, ask)| ask);
        assert_eq!(ask(kerosene, &how(State::Idle, None)), Some(Ask::Bring));
        for coming in [State::Waiting, State::Bringing(7), State::Brought] {
            assert_eq!(ask(kerosene, &how(coming, None)), Some(Ask::Stop));
        }
        assert_eq!(ask(kerosene, &how(State::Putting, None)), None);
        let (off, on) = (how(State::Idle, Some(false)), how(State::Idle, Some(true)));
        assert_eq!(ask(kerosene, &off), Some(Ask::Turn(true)));
        assert_eq!(ask(kerosene, &on), Some(Ask::Turn(false)));
        assert_eq!(ask(coop, &on), Some(Ask::Play));
        // A kit has no switch: it is there, and that is all.
        assert_eq!(ask(by_id("fsr").unwrap(), &on), None);
    }

    #[test]
    fn nothing_changes_under_a_game_that_runs() {
        let mut here = how(State::Idle, Some(true));
        assert!(out_button(&here).is_some());
        here.free = false;
        assert!(main_button(by_id("kerosene").unwrap(), &here).is_none());
        assert!(main_button(by_id("coop-amd").unwrap(), &here).is_none());
        assert!(out_button(&here).is_none());
        // One that is not here can come all the same.
        let mut gone = how(State::Idle, None);
        gone.free = false;
        assert!(main_button(by_id("kerosene").unwrap(), &gone).is_some());
    }

    #[test]
    fn an_old_version_can_be_renewed() {
        let mut here = how(State::Idle, Some(true));
        assert!(new_button(&here).is_none());
        here.installed.as_mut().unwrap().current = false;
        assert_eq!(new_button(&here), Some(("Actualizar", Ask::Bring)));
        here.state = State::Bringing(1);
        assert!(new_button(&here).is_none());
    }

    #[test]
    fn the_list_moves_as_little_as_it_must() {
        // Five of 100 in a window of 250.
        assert_eq!(scrolled(0.0, 100.0, 200.0, 250.0, 500.0), 0.0);
        assert_eq!(scrolled(0.0, 200.0, 300.0, 250.0, 500.0), 50.0);
        assert_eq!(scrolled(250.0, 100.0, 200.0, 250.0, 500.0), 100.0);
        // Never past its end, nor up a list that fits.
        assert_eq!(scrolled(400.0, 400.0, 500.0, 250.0, 500.0), 250.0);
        assert_eq!(scrolled(90.0, 0.0, 100.0, 250.0, 200.0), 0.0);
    }
}
