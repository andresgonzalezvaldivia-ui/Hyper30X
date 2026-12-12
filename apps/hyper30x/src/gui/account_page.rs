//! Who plays: the page that asks to sign in with Discord or Google
//! (`crate::account`) before anything else of Hyper30X, in the desktop
//! window and in Big Picture, and the line that signs out. A copy built
//! without applications to sign in through has no such page.

use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Align, Align2, CornerRadius, Layout, Pos2, Rect, RichText, Stroke, StrokeKind, Vec2, vec2,
};

use super::extras_page;
use super::gamepad::Press;
use super::i18n::{tr, trf};
use super::theme::{self, BG, BORDER, ERROR, MUTED, TEXT};
use super::{Launcher, Mode};
use crate::account::{Account, Door, Entry, Maker, Refused};
use crate::fetch::Failed;

const TITLE: &str = "Entra para usar Hyper30X";
const DETAIL: &str = "Se abre la página de Discord o de Google en tu navegador. Hyper30X no ve tu \
                      contraseña ni tu correo: solo guarda tu nombre y el número de tu cuenta, en \
                      este PC.";
const WAITING: &str = "Sigue en tu navegador. Cuando aceptes, vuelve aquí.";

/// What there is to choose on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    Enter(Maker),
    /// Not to wait for the browser any more.
    Cancel,
    /// Out of Big Picture.
    Desktop,
}

impl Choice {
    fn label(self) -> String {
        match self {
            Choice::Enter(maker) => trf("Entrar con {maker}", &[("maker", &maker.name())]),
            Choice::Cancel => tr("Cancelar").to_owned(),
            Choice::Desktop => tr("Ventana de escritorio").to_owned(),
        }
    }
}

/// Who is let in.
pub(super) struct Gate {
    data_dir: PathBuf,
    doors: Vec<Door>,
    account: Option<Account>,
    entry: Option<Entry>,
    /// Why the last one was not let in.
    why: Option<String>,
    /// The choice with Big Picture's focus.
    at: usize,
}

impl Gate {
    pub fn new(data_dir: &Path) -> Self {
        Self::with(crate::account::doors(), data_dir)
    }

    fn with(doors: Vec<Door>, data_dir: &Path) -> Self {
        Self {
            data_dir: data_dir.to_owned(),
            doors,
            account: Account::load(data_dir),
            entry: None,
            why: None,
            at: 0,
        }
    }

    /// Nobody plays yet: the page shows, and nothing else does.
    pub fn closed(&self) -> bool {
        !self.doors.is_empty() && self.account.is_none()
    }

    /// The account that plays, where one is asked for.
    pub fn who(&self) -> Option<&Account> {
        self.account.as_ref().filter(|_| !self.doors.is_empty())
    }

    /// What there is to choose, in Big Picture's order.
    fn choices(&self) -> Vec<Choice> {
        if self.entry.is_some() {
            return vec![Choice::Cancel];
        }
        let doors = self.doors.iter().map(|door| Choice::Enter(door.maker));
        doors.chain([Choice::Desktop]).collect()
    }

    /// What was chosen with the controller, if anything was.
    fn press(&mut self, presses: &[Press]) -> Option<Choice> {
        let choices = self.choices();
        for press in presses {
            match press {
                Press::Up => self.at = self.at.saturating_sub(1),
                Press::Down => self.at += 1,
                Press::Accept => return choices.get(self.at).copied(),
                Press::Back if self.entry.is_some() => return Some(Choice::Cancel),
                _ => {}
            }
            self.at = self.at.min(choices.len() - 1);
        }
        None
    }

    /// Asks `maker` who plays.
    fn ask(&mut self, maker: Maker) {
        if self.entry.is_some() {
            return;
        }
        let door = self.doors.iter().find(|door| door.maker == maker);
        self.entry = door.cloned().map(Entry::start);
        self.why = None;
        self.at = 0;
    }

    fn cancel(&self) {
        if let Some(entry) = &self.entry {
            entry.cancel();
        }
    }

    /// Follows the signing in that goes on; true once it ended.
    fn poll(&mut self) -> bool {
        let Some(how) = Entry::poll(&mut self.entry) else {
            return false;
        };
        self.ended(how);
        true
    }

    /// A signing in ended.
    fn ended(&mut self, how: Result<Account, Refused>) {
        self.at = 0;
        self.why = match how {
            Ok(account) => {
                // Not kept, they play all the same, and are asked again.
                if let Err(e) = account.save(&self.data_dir) {
                    tracing::warn!("the account could not be kept: {e}");
                }
                self.account = Some(account);
                None
            }
            Err(refused) => why_not(&refused),
        };
    }

    /// Signs out.
    fn leave(&mut self) -> std::io::Result<()> {
        Account::forget(&self.data_dir)?;
        self.account = None;
        Ok(())
    }
}

/// Why nobody came in, in words; nothing for who went back on it.
fn why_not(refused: &Refused) -> Option<String> {
    let why = match refused {
        Refused::Cancelled => return None,
        Refused::Declined => "No diste permiso en su página. Prueba otra vez.",
        Refused::Late => "Pasaron cinco minutos sin respuesta. Prueba otra vez.",
        Refused::Busy => {
            "Otro programa usa el puerto 47830, por donde vuelve la respuesta. ¿Hay otro Hyper30X \
             abierto?"
        }
        Refused::NoBrowser => "No pude abrir tu navegador.",
        Refused::Odd => "Su respuesta no es la que esperaba. Prueba otra vez.",
        // They answer so when the application is not set as it should be.
        Refused::Fetch(Failed::Page(400 | 401)) => {
            "No aceptó a esta copia de Hyper30X: quien la compiló tiene que revisar su aplicación \
             (cuentas.toml)."
        }
        Refused::Fetch(failed) => {
            let why = extras_page::why_not(failed);
            return Some(trf("No pude entrar: {why}.", &[("why", &why)]));
        }
    };
    Some(tr(why).to_owned())
}

impl Launcher {
    /// Follows the signing in; the window comes back to the front when it
    /// ends, from behind the browser.
    pub(super) fn poll_gate(&mut self, ctx: &egui::Context) {
        if self.gate.poll() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    fn gate_do(&mut self, choice: Choice, ctx: &egui::Context) {
        match choice {
            Choice::Enter(maker) => self.gate.ask(maker),
            Choice::Cancel => self.gate.cancel(),
            Choice::Desktop => self.set_mode(Mode::Desktop, ctx),
        }
    }

    /// Signs out, unless the game runs: closing it needs the launcher.
    pub(super) fn sign_out(&mut self) {
        if self.game.is_some() || self.preparing_any() {
            self.tell("Cierra el juego antes de salir de tu cuenta.", true);
        } else if let Err(e) = self.gate.leave() {
            self.tell(trf("No pude salir de tu cuenta: {e}", &[("e", &e)]), true);
        }
    }

    /// Config's line: who plays, and out.
    pub(super) fn account_section(&mut self, ui: &mut egui::Ui) {
        let Some(account) = self.gate.who() else {
            return;
        };
        let detail = trf(
            "Has entrado con {maker}.",
            &[("maker", &account.maker.name())],
        );
        let name = account.name.clone();
        let mut out = false;
        theme::section(ui, "Cuenta", |ui| {
            theme::row(ui, true, &name, Some(&detail), |ui| {
                out = ui.add(theme::secondary("Salir de la cuenta")).clicked();
            });
        });
        if out {
            self.sign_out();
        }
    }

    /// The page in the desktop window: all of it.
    pub(super) fn gate_desktop(&mut self, ctx: &egui::Context) {
        let mut chosen = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG))
            .show(ctx, |ui| {
                let all = ui.max_rect();
                let place = Rect::from_center_size(all.center(), vec2(440.0, 420.0));
                let layout = Layout::top_down(Align::Center);
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(place).layout(layout),
                    |ui| chosen = self.gate_column(ui),
                );
            });
        if let Some(choice) = chosen {
            self.gate_do(choice, ctx);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }

    fn gate_column(&self, ui: &mut egui::Ui) -> Option<Choice> {
        let mut chosen = None;
        theme::logo(ui, 72.0);
        ui.add_space(18.0);
        ui.label(
            RichText::new(tr(TITLE))
                .font(theme::semibold(24.0))
                .color(TEXT),
        );
        ui.add_space(8.0);
        let waiting = self.gate.entry.is_some();
        let detail = tr(if waiting { WAITING } else { DETAIL });
        ui.label(
            RichText::new(detail)
                .font(theme::regular(14.0))
                .color(MUTED),
        );
        ui.add_space(22.0);
        if waiting {
            ui.add(egui::Spinner::new().size(26.0).color(theme::ACCENT));
            ui.add_space(14.0);
        }
        let wide = vec2(300.0, 44.0);
        for choice in self.gate.choices() {
            let button = match choice {
                Choice::Enter(_) => theme::primary(&choice.label(), wide),
                Choice::Cancel => theme::secondary(&choice.label()).min_size(wide),
                Choice::Desktop => continue,
            };
            if ui.add(button).clicked() {
                chosen = Some(choice);
            }
            ui.add_space(10.0);
        }
        if let Some(why) = &self.gate.why {
            ui.add_space(8.0);
            ui.label(RichText::new(why).font(theme::regular(14.0)).color(ERROR));
        }
        chosen
    }

    /// The page in Big Picture, the whole window.
    pub(super) fn gate_big(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        presses: &[Press],
        accent: egui::Color32,
    ) {
        let mut chosen = self.gate.press(presses);
        let h = rect.height();
        let painter = ui.painter().clone();
        let middle = rect.center().x;
        theme::paint_logo(
            &painter,
            Rect::from_center_size(
                Pos2::new(middle, rect.top() + 0.2 * h),
                Vec2::splat(0.13 * h),
            ),
            1.0,
        );
        painter.text(
            Pos2::new(middle, rect.top() + 0.32 * h),
            Align2::CENTER_CENTER,
            tr(TITLE),
            theme::semibold(0.04 * h),
            TEXT,
        );
        let waiting = self.gate.entry.is_some();
        let words = |text: &str, color, top: f32| {
            let mut job = egui::text::LayoutJob::simple(
                text.to_owned(),
                theme::regular(0.021 * h),
                color,
                0.9 * h,
            );
            job.halign = Align::Center;
            let galley = painter.layout_job(job);
            painter.galley(Pos2::new(middle, rect.top() + top * h), galley, color);
        };
        words(tr(if waiting { WAITING } else { DETAIL }), MUTED, 0.365);
        let size = vec2(0.48 * h, 0.068 * h);
        for (i, choice) in self.gate.choices().into_iter().enumerate() {
            let center = Pos2::new(middle, rect.top() + (0.53 + 0.085 * i as f32) * h);
            let r = Rect::from_center_size(center, size);
            let response = ui.interact(r, egui::Id::new(("entrar", i)), egui::Sense::click());
            if response.hovered() && ui.ctx().input(|i| i.pointer.delta() != Vec2::ZERO) {
                self.gate.at = i;
            }
            if response.clicked() {
                chosen = Some(choice);
            }
            let here = self.gate.at == i;
            let fill = egui::Color32::from_rgb(0x2A, 0x2D, 0x35);
            painter.rect(
                r,
                CornerRadius::same(6),
                if here {
                    theme::mix(fill, accent, 0.35)
                } else {
                    fill
                },
                if here {
                    Stroke::new(0.0035 * h, accent)
                } else {
                    Stroke::new(1.0_f32, BORDER)
                },
                StrokeKind::Outside,
            );
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                choice.label(),
                theme::semibold(0.023 * h),
                TEXT,
            );
        }
        if let Some(why) = &self.gate.why {
            words(why, ERROR, 0.8);
        }
        if let Some(choice) = chosen {
            let ctx = ui.ctx().clone();
            self.gate_do(choice, &ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fetch::Failed;

    fn both() -> Vec<Door> {
        vec![
            Door::new(Maker::Discord, "1", None),
            Door::new(Maker::Google, "2", None),
        ]
    }

    fn ana() -> Account {
        Account {
            maker: Maker::Discord,
            id: "99".into(),
            name: "Ana".into(),
        }
    }

    #[test]
    fn it_is_closed_only_where_there_is_a_door_and_nobody_came_in() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!Gate::with(vec![], dir.path()).closed());
        assert!(Gate::with(both(), dir.path()).closed());
        ana().save(dir.path()).unwrap();
        assert!(!Gate::with(both(), dir.path()).closed());
    }

    #[test]
    fn who_signs_in_is_let_in_and_remembered_until_they_leave() {
        let dir = tempfile::tempdir().unwrap();
        let mut gate = Gate::with(both(), dir.path());
        gate.ended(Err(Refused::Late));
        gate.ended(Ok(ana()));
        assert!(!gate.closed());
        assert_eq!(gate.why, None);
        assert!(!Gate::with(both(), dir.path()).closed());
        gate.leave().unwrap();
        assert!(gate.closed());
        assert!(Gate::with(both(), dir.path()).closed());
    }

    #[test]
    fn who_does_not_is_told_why() {
        let dir = tempfile::tempdir().unwrap();
        let mut gate = Gate::with(both(), dir.path());
        for refused in [
            Refused::Declined,
            Refused::Late,
            Refused::Busy,
            Refused::NoBrowser,
            Refused::Odd,
            Refused::Fetch(Failed::Page(400)),
        ] {
            gate.why = None;
            gate.ended(Err(refused));
            assert!(gate.closed());
            assert!(gate.why.as_ref().is_some_and(|why| !why.is_empty()));
        }
        // Who went back on it knows why.
        gate.ended(Err(Refused::Cancelled));
        assert_eq!(gate.why, None);
    }

    #[test]
    fn the_controller_goes_through_the_choices() {
        let dir = tempfile::tempdir().unwrap();
        let mut gate = Gate::with(both(), dir.path());
        assert_eq!(
            gate.choices(),
            [
                Choice::Enter(Maker::Discord),
                Choice::Enter(Maker::Google),
                Choice::Desktop
            ]
        );
        assert_eq!(gate.press(&[Press::Up]), None);
        assert_eq!(
            gate.press(&[Press::Accept]),
            Some(Choice::Enter(Maker::Discord))
        );
        assert_eq!(
            gate.press(&[Press::Down, Press::Accept]),
            Some(Choice::Enter(Maker::Google))
        );
        let down = [Press::Down, Press::Down, Press::Down, Press::Accept];
        assert_eq!(gate.press(&down), Some(Choice::Desktop));
        // B takes nobody out of the page.
        assert_eq!(gate.press(&[Press::Back]), None);
    }
}
