//! The setup (`Hyper30X Setup.exe`, a copy of `Hyper30X.exe`, or
//! `Hyper30X --setup`), in the launcher's look: it gets the PC ready for the
//! title in five steps.
//!
//! 1. Bienvenida: what it can do, and what the PC has.
//! 2. Términos: to be read and accepted before anything else.
//! 3. Mejoras: what to do, what suits this PC already chosen. AMD Fluid
//!    Motion Frames on (`crate::amd`), a fixed paging file where there is
//!    room (`crate::pc`), the programs the launcher closes when the game
//!    starts (`crate::programs`), and a restart into the BIOS with the steps
//!    to take there for the memory to run at its speed (the setup changes
//!    nothing in the BIOS itself).
//! 4. Aplicar: the changes are asked for twice, here and then by Windows
//!    for those an administrator makes (`crate::setup_admin`).
//! 5. Listo: what was done; for the BIOS, its steps and the time left.
//!
//! What the PC had before is kept (`setup-antes.txt` beside the saves), and
//! the first page offers to put it back, asked for twice too.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Align2, Layout, Pos2, Rect, RichText, Sense, Stroke, vec2};

use super::theme::{
    self, ACCENT, BG, BORDER, ERROR, MUTED, OK, PANEL, RAIL, RAISED, SUBTLE, TEXT, WARNING,
};
use crate::amd::Afmf;
use crate::pc::{self, PagePlan};
use crate::setup_admin::{self, Asked, Outcome};
use crate::system::{self, Hardware, MemoryKind};

/// Seconds between the changes and the restart into the BIOS.
const RESTART_IN: u32 = 60;

/// Opens the setup and returns when its window is closed.
pub fn run() -> anyhow::Result<()> {
    let icon = egui::IconData {
        rgba: crate::logo::rgba(64),
        width: 64,
        height: 64,
    };
    let viewport = egui::ViewportBuilder::default()
        .with_title("Hyper30X Setup")
        .with_inner_size([1040.0, 720.0])
        .with_min_inner_size([900.0, 600.0])
        .with_icon(icon);
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Hyper30X Setup",
        options,
        Box::new(|cc| Ok(Box::new(Setup::new(&cc.egui_ctx)))),
    )
    .map_err(|e| anyhow::anyhow!("la ventana del setup no pudo abrirse: {e}"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Step {
    Welcome,
    Terms,
    Choices,
    Applying,
    Done,
}

const STEPS: [(Step, &str); 5] = [
    (Step::Welcome, "Bienvenida"),
    (Step::Terms, "Términos"),
    (Step::Choices, "Mejoras"),
    (Step::Applying, "Aplicar"),
    (Step::Done, "Listo"),
];

/// What the setup looked at on the PC.
struct Pc {
    gpu: Option<hyper30x_gpu::adapter::Gpu>,
    memory: Option<u64>,
    speed: Option<(u32, MemoryKind)>,
    hardware: Hardware,
    cpu: Option<pc::Cpu>,
    /// RAM and paging files together.
    commit: Option<u64>,
    paging: Result<Vec<String>, String>,
    plan: Option<PagePlan>,
    uefi: bool,
    running: Vec<crate::programs::Running>,
}

impl Pc {
    fn look() -> Self {
        let memory = system::memory();
        Pc {
            gpu: hyper30x_gpu::adapter::preferred_gpu(),
            memory,
            speed: system::memory_speed(),
            hardware: system::hardware().unwrap_or_default(),
            cpu: pc::Cpu::this(),
            commit: pc::commit_limit(),
            paging: pc::paging_files(),
            plan: memory.and_then(|m| pc::plan(m, &pc::fixed_drives())),
            uefi: pc::uefi(),
            running: crate::programs::running(),
        }
    }

    fn amd(&self) -> bool {
        self.gpu.as_ref().is_some_and(|g| g.vendor == 0x1002)
    }

    /// Whether the memory runs at its kind's base speed with a faster
    /// profile to turn on.
    fn memory_held_back(&self) -> bool {
        match self.speed {
            Some((speed, kind)) => {
                system::memory_at_base_speed(speed, kind)
                    && self
                        .hardware
                        .rated_speed()
                        .is_none_or(|rated| rated > speed)
            }
            None => false,
        }
    }

    /// The speed to set in the BIOS where the profile's own is not the best:
    /// on a Ryzen 3000 or 5000, DDR4 above 3600 runs at 3600 with the
    /// chiplets' link at 1800 MHz, the two at the same pace.
    fn memory_target(&self) -> Option<u32> {
        let ddr4 = matches!(self.speed, Some((_, MemoryKind::Ddr4)));
        let linked = self.cpu.is_some_and(|c| c.links_at_memory_clock());
        let rated = self.hardware.rated_speed()?;
        (ddr4 && linked && rated > 3600).then_some(3600)
    }

    /// Whether the paging files are already the planned ones.
    fn paging_planned(&self) -> bool {
        match (&self.paging, &self.plan) {
            (Ok(now), Some(plan)) => *now == [plan.entry()],
            _ => false,
        }
    }

    /// The board as the firmware names it, its maker shortened.
    fn board(&self) -> Option<String> {
        let board = self.hardware.board.clone()?;
        let maker = self.hardware.board_maker.as_deref().unwrap_or("");
        let maker = if maker.to_lowercase().contains("asus") {
            "ASUS"
        } else if maker.to_lowercase().contains("micro-star") {
            "MSI"
        } else {
            maker.split_whitespace().next().unwrap_or("")
        };
        Some(format!("{maker} {board}").trim().to_owned())
    }
}

/// What the PC had before the setup first changed it, to put it back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Before {
    afmf: Option<bool>,
    paging_files: Option<Vec<String>>,
    close: Option<Vec<String>>,
}

impl Before {
    fn read(path: &std::path::Path) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        let mut before = Before::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let list = |v: &str, by: char| -> Vec<String> {
                v.split(by)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect()
            };
            match key.trim() {
                "afmf" => before.afmf = Some(value.trim() == "on"),
                "paginacion" => {
                    before.paging_files = Some(list(value, '|'))
                        .filter(|e| !e.is_empty() && e.iter().all(|e| pc::valid_entry(e)))
                }
                "cerrar" => before.close = Some(list(value, ',')),
                _ => {}
            }
        }
        (before != Before::default()).then_some(before)
    }

    fn write(&self, path: &std::path::Path) -> std::io::Result<()> {
        let mut text = String::from("# Hyper30X Setup: lo que había antes de sus cambios\n");
        if let Some(on) = self.afmf {
            text += &format!("afmf={}\n", if on { "on" } else { "off" });
        }
        if let Some(entries) = &self.paging_files {
            text += &format!("paginacion={}\n", entries.join("|"));
        }
        if let Some(list) = &self.close {
            text += &format!("cerrar={}\n", list.join(","));
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, text)
    }
}

/// Changes to make, as asked on the improvements page or to undo.
#[derive(Clone, Debug, Default)]
struct Plan {
    afmf: Option<bool>,
    paging: Option<Vec<String>>,
    firmware: Option<u32>,
    close: Option<Vec<String>>,
    undo: bool,
}

impl Plan {
    fn admin(&self) -> bool {
        self.afmf.is_some() || self.paging.is_some() || self.firmware.is_some()
    }

    fn is_empty(&self) -> bool {
        !self.admin() && self.close.is_none()
    }
}

/// A line of the last page: what was done, and how it went.
struct Line {
    ok: bool,
    title: String,
    detail: String,
}

struct Setup {
    step: Step,
    pc: Pc,
    /// AMD Fluid Motion Frames, read apart (ADLX takes most of a second).
    afmf: Option<Afmf>,
    afmf_reading: Option<mpsc::Receiver<Afmf>>,
    accepted: bool,
    want_afmf: bool,
    want_paging: bool,
    want_bios: bool,
    /// The programs to close when the game starts: exe and whether chosen.
    close: Vec<(String, bool)>,
    /// What the settings say now.
    configured: Vec<String>,
    /// The question asked here (the first leave): the changes to make.
    asking: Option<Plan>,
    /// The administrator's process, while Windows asks and it runs.
    working: Option<(mpsc::Receiver<Outcome>, Plan)>,
    results: Vec<Line>,
    restart_at: Option<Instant>,
    /// Whether the last changes need a restart of Windows to count.
    needs_restart: bool,
    before: Option<Before>,
    settings_file: Option<PathBuf>,
    before_file: PathBuf,
    status: Option<(String, bool)>,
}

impl Setup {
    fn new(ctx: &egui::Context) -> Self {
        theme::apply(ctx);
        let config = hyper30x_core::Config::load().unwrap_or_default();
        let pc = Pc::look();
        let before_file = config.data_dir.join("setup-antes.txt");
        let configured = config.close_while_playing.clone();
        let mut setup = Setup {
            step: Step::Welcome,
            afmf: None,
            afmf_reading: None,
            accepted: false,
            want_afmf: false,
            want_paging: false,
            want_bios: false,
            close: Vec::new(),
            configured,
            asking: None,
            working: None,
            results: Vec::new(),
            restart_at: None,
            needs_restart: false,
            before: Before::read(&before_file),
            settings_file: config.settings_file().ok(),
            before_file,
            status: None,
            pc,
        };
        setup.read_afmf(ctx);
        setup.choose_defaults();
        setup
    }

    /// Reads AMD Fluid Motion Frames apart; the page shows it once known.
    fn read_afmf(&mut self, ctx: &egui::Context) {
        if !self.pc.amd() {
            self.afmf = Some(Afmf::Unknown);
            return;
        }
        let (send, receive) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = send.send(crate::amd::afmf());
            ctx.request_repaint();
        });
        self.afmf = None;
        self.afmf_reading = Some(receive);
    }

    fn poll_afmf(&mut self) {
        if let Some(receive) = &self.afmf_reading
            && let Ok(afmf) = receive.try_recv()
        {
            self.afmf = Some(afmf);
            self.afmf_reading = None;
            if self.step < Step::Choices {
                self.want_afmf = afmf == Afmf::Off;
            }
        }
    }

    /// What suits this PC: whatever is not done yet, and of the programs
    /// those chosen before and the launchers.
    fn choose_defaults(&mut self) {
        self.want_afmf = self.afmf == Some(Afmf::Off);
        self.want_paging = self.pc.plan.is_some() && !self.pc.paging_planned();
        self.want_bios = self.pc.uefi && self.pc.memory_held_back();
        self.close = self.default_close();
    }

    /// The programs to offer: those running, chosen if chosen before or the
    /// first time (none is needed to play); and those chosen before not
    /// running now.
    fn default_close(&self) -> Vec<(String, bool)> {
        let mut close: Vec<(String, bool)> = Vec::new();
        for running in &self.pc.running {
            let exe = running.known.exe.to_owned();
            let chosen = self.configured.is_empty()
                || self.configured.iter().any(|c| c.eq_ignore_ascii_case(&exe));
            if !close.iter().any(|(e, _)| e.eq_ignore_ascii_case(&exe)) {
                close.push((exe, chosen));
            }
        }
        for exe in &self.configured {
            if !close.iter().any(|(e, _)| e.eq_ignore_ascii_case(exe)) {
                close.push((exe.clone(), true));
            }
        }
        close
    }

    fn chosen_close(&self) -> Vec<String> {
        self.close
            .iter()
            .filter(|(_, on)| *on)
            .map(|(exe, _)| exe.clone())
            .collect()
    }

    /// The changes the improvements page asks for.
    fn plan(&self) -> Plan {
        let close = self.chosen_close();
        let same_close = close.len() == self.configured.len()
            && close
                .iter()
                .all(|c| self.configured.iter().any(|k| k.eq_ignore_ascii_case(c)));
        Plan {
            afmf: (self.want_afmf && self.afmf == Some(Afmf::Off)).then_some(true),
            paging: self
                .pc
                .plan
                .filter(|_| self.want_paging && !self.pc.paging_planned())
                .map(|plan| vec![plan.entry()]),
            firmware: (self.want_bios && self.pc.uefi).then_some(RESTART_IN),
            close: (!same_close).then_some(close),
            undo: false,
        }
    }

    /// The changes that put back what the PC had.
    fn undo_plan(&self) -> Plan {
        let Some(before) = &self.before else {
            return Plan::default();
        };
        let afmf_now = match self.afmf {
            Some(Afmf::On) => Some(true),
            Some(Afmf::Off) => Some(false),
            _ => None,
        };
        Plan {
            afmf: before.afmf.filter(|&b| Some(b) != afmf_now),
            paging: before
                .paging_files
                .clone()
                .filter(|b| self.pc.paging.as_ref().ok() != Some(b)),
            firmware: None,
            close: before.close.clone(),
            undo: true,
        }
    }

    /// The changes in words, for the question.
    fn describe(&self, plan: &Plan) -> Vec<String> {
        let mut lines = Vec::new();
        match plan.afmf {
            Some(true) => {
                lines.push("Encender AMD Fluid Motion Frames en el driver de AMD.".to_owned())
            }
            Some(false) => lines.push("Apagar AMD Fluid Motion Frames, como estaba.".to_owned()),
            None => {}
        }
        if let Some(entries) = &plan.paging {
            lines.push(if plan.undo {
                format!(
                    "Volver a la memoria virtual de antes ({}).",
                    paging_words(entries)
                )
            } else {
                format!(
                    "Memoria virtual: {} (vale al reiniciar Windows).",
                    paging_words(entries)
                )
            });
        }
        if let Some(list) = &plan.close {
            lines.push(if list.is_empty() {
                "No cerrar ningún programa al jugar.".to_owned()
            } else {
                format!("Al empezar a jugar, cerrar: {}.", program_names(list))
            });
        }
        if let Some(seconds) = plan.firmware {
            lines.push(format!(
                "Reiniciar el PC en la BIOS {seconds} segundos después. Guarda lo que tengas abierto."
            ));
        }
        lines
    }

    /// The first leave given: the changes start (those for an administrator
    /// in a process Windows asks the second leave for).
    fn begin(&mut self, plan: Plan, ctx: &egui::Context) {
        self.status = None;
        if !plan.admin() {
            self.finish(plan, None);
            return;
        }
        let asked = Asked {
            result: std::env::temp_dir().join(format!(
                "hyper30x-setup-{}-{}.txt",
                std::process::id(),
                if plan.undo { "deshacer" } else { "aplicar" }
            )),
            afmf: plan.afmf,
            paging_files: plan.paging.clone(),
            firmware_in: plan.firmware,
        };
        let window = foreground_window();
        let (send, receive) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = send.send(setup_admin::start(&asked, window));
            ctx.request_repaint();
        });
        self.working = Some((receive, plan));
        self.step = Step::Applying;
    }

    fn poll_working(&mut self) {
        let Some((receive, _)) = &self.working else {
            return;
        };
        let Ok(outcome) = receive.try_recv() else {
            return;
        };
        let (_, plan) = self.working.take().expect("checked above");
        self.finish(plan, Some(outcome));
    }

    /// After the administrator's part (none for `None`): the rest, and the
    /// last page.
    fn finish(&mut self, plan: Plan, outcome: Option<Outcome>) {
        let back = if plan.undo {
            Step::Welcome
        } else {
            Step::Choices
        };
        let done = match outcome {
            None => Vec::new(),
            Some(Outcome::Refused) => {
                self.step = back;
                self.status = Some((
                    "No diste permiso en Windows: no se cambió nada.".to_owned(),
                    true,
                ));
                return;
            }
            Some(Outcome::Failed(why)) => {
                self.step = back;
                self.status = Some((format!("No se cambió nada: {why}."), true));
                return;
            }
            // It ran and said nothing: it was stopped before doing anything
            // (an antivirus, say).
            Some(Outcome::Ran(done, code)) if done.is_empty() => {
                self.step = back;
                self.status = Some((
                    format!(
                        "El proceso de administrador terminó sin hacer nada (código {code:#X}). \
                         Si tu antivirus lo paró, mira su historial."
                    ),
                    true,
                ));
                return;
            }
            Some(Outcome::Ran(done, _)) => done,
        };
        let mut lines = Vec::new();
        let mut before = self.before.clone().unwrap_or_default();
        let afmf_was = self.afmf;
        let paging_was = self.pc.paging.clone().ok();
        let mut restart = None;
        let mut all_ok = true;
        for item in &done {
            all_ok &= item.ok;
            match item.what.as_str() {
                "afmf" => {
                    let mut ok = item.ok;
                    let mut detail = if ok {
                        format!("Ahora: {}.", item.detail)
                    } else {
                        format!("No se pudo: {}.", item.detail)
                    };
                    // ADLX as administrator failed: once more as the user.
                    if !ok && let Some(on) = plan.afmf {
                        match crate::amd::set_afmf(on) {
                            Ok(now) if (now == Afmf::On) == on => {
                                ok = true;
                                detail = format!("Ahora: {}.", now.label());
                            }
                            _ => {}
                        }
                    }
                    if ok && !plan.undo && before.afmf.is_none() {
                        before.afmf = afmf_was.map(|a| a == Afmf::On);
                    }
                    lines.push(Line {
                        ok,
                        title: "AMD Fluid Motion Frames".to_owned(),
                        detail,
                    });
                }
                "paging-files" => {
                    let detail = if item.ok {
                        self.needs_restart = true;
                        format!(
                            "{}. Vale desde que reinicies Windows.",
                            paging_words(
                                &item
                                    .detail
                                    .split('|')
                                    .map(str::to_owned)
                                    .collect::<Vec<_>>()
                            )
                        )
                    } else {
                        format!("No se pudo: {}.", item.detail)
                    };
                    if item.ok && !plan.undo && before.paging_files.is_none() {
                        before.paging_files = paging_was.clone();
                    }
                    lines.push(Line {
                        ok: item.ok,
                        title: "Memoria virtual".to_owned(),
                        detail,
                    });
                }
                "firmware" => {
                    if item.ok {
                        restart = item.detail.parse::<u64>().ok();
                    }
                    lines.push(Line {
                        ok: item.ok,
                        title: "Reinicio en la BIOS".to_owned(),
                        detail: if item.ok {
                            "Windows avisará antes. Sigue los pasos de abajo.".to_owned()
                        } else {
                            format!("No se pudo: {}.", item.detail)
                        },
                    });
                }
                _ => {}
            }
        }
        if let Some(list) = &plan.close {
            let saved = match &self.settings_file {
                Some(file) => hyper30x_core::save_close_while_playing(file, list)
                    .map_err(|e| format!("{e:#}")),
                None => Err("no sé dónde están los ajustes".to_owned()),
            };
            all_ok &= saved.is_ok();
            if saved.is_ok() && !plan.undo && before.close.is_none() {
                before.close = Some(self.configured.clone());
            }
            if saved.is_ok() {
                self.configured = list.clone();
            }
            lines.push(Line {
                ok: saved.is_ok(),
                title: "Programas al jugar".to_owned(),
                detail: match saved {
                    Ok(()) if list.is_empty() => "El lanzador no cerrará ninguno.".to_owned(),
                    Ok(()) => format!(
                        "El lanzador cerrará al empezar la partida: {}.",
                        program_names(list)
                    ),
                    Err(e) => format!("No pude guardarlo: {e}."),
                },
            });
        }
        // What to put back later: kept after changes, gone once undone.
        if plan.undo {
            if all_ok {
                let _ = std::fs::remove_file(&self.before_file);
                self.before = None;
            }
        } else if before != Before::default() && Some(&before) != self.before.as_ref() {
            match before.write(&self.before_file) {
                Ok(()) => self.before = Some(before),
                Err(e) => lines.push(Line {
                    ok: false,
                    title: "Copia de lo de antes".to_owned(),
                    detail: format!("No pude guardarla ({e}): no podrás deshacerlo desde aquí."),
                }),
            }
        }
        self.restart_at = restart.map(|s| Instant::now() + Duration::from_secs(s));
        self.results = lines;
        self.pc.paging = pc::paging_files();
        self.pc.commit = pc::commit_limit();
        self.step = Step::Done;
    }
}

impl eframe::App for Setup {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_afmf();
        self.poll_working();
        egui::SidePanel::left("pasos")
            .exact_width(212.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(RAIL)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin {
                        left: 14,
                        right: 14,
                        top: 18,
                        bottom: 14,
                    }),
            )
            .show(ctx, |ui| self.rail(ui));
        egui::TopBottomPanel::bottom("botones")
            .exact_height(76.0)
            .frame(
                egui::Frame::new()
                    .fill(RAIL)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin::symmetric(28, 0)),
            )
            .show(ctx, |ui| self.bar(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin {
                left: 36,
                right: 24,
                top: 26,
                bottom: 8,
            }))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let width = ui.available_width().min(800.0);
                        ui.set_max_width(width);
                        match self.step {
                            Step::Welcome => self.welcome(ui),
                            Step::Terms => self.terms(ui),
                            Step::Choices => self.choices(ui),
                            Step::Applying => self.applying(ui),
                            Step::Done => self.done(ui),
                        }
                        ui.add_space(24.0);
                    });
            });
        self.question(ctx);
        if self.restart_at.is_some() || self.working.is_some() || self.afmf_reading.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }
}

/// The pages.
impl Setup {
    fn rail(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            theme::logo(ui, 30.0);
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Hyper30X Setup")
                        .font(theme::semibold(16.0))
                        .color(TEXT),
                );
                ui.label(
                    RichText::new(format!("Versión {}", env!("CARGO_PKG_VERSION")))
                        .font(theme::regular(12.0))
                        .color(SUBTLE),
                );
            });
        });
        ui.add_space(24.0);
        for (i, (step, name)) in STEPS.iter().enumerate() {
            step_item(ui, i + 1, name, (*step).cmp(&self.step));
            ui.add_space(2.0);
        }
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            if pc::trial() {
                theme::status(ui, WARNING, "Prueba: no cambia el PC");
            }
            if self.before.is_some() {
                theme::status(ui, ACCENT, "Se puede deshacer");
            }
        });
    }

    fn welcome(&mut self, ui: &mut egui::Ui) {
        theme::header(
            ui,
            "Preparar el PC para Hyper30X",
            "Unos minutos. Nada cambia sin tu permiso: lo apruebas aquí y después Windows te lo \
             pide otra vez.",
        );
        theme::section(ui, "Qué puede hacer", |ui| {
            let mut first = true;
            let mut item = |ui: &mut egui::Ui, title: &str, detail: &str| {
                if first {
                    first = false;
                    ui.add_space(9.0);
                    dot_row(ui, ACCENT, title, detail);
                    ui.add_space(9.0);
                } else {
                    theme::tip(ui, title, detail);
                }
            };
            item(
                ui,
                "Encender AMD Fluid Motion Frames",
                "El driver de AMD genera un frame entre cada dos: los FPS que ves se duplican.",
            );
            item(
                ui,
                "Darte más memoria",
                "Un archivo de paginación fijo y grande: el juego no se queda sin memoria a mitad \
                 de partida, que es cuando se cierra.",
            );
            item(
                ui,
                "Cerrar lo que no hace falta al jugar",
                "Los lanzadores de juegos (Steam, Epic…) y el fondo animado: más memoria y \
                 procesador para el juego. No se desinstala nada.",
            );
            item(
                ui,
                "Llevarte a la BIOS",
                "Para que la memoria vaya a su velocidad (D.O.C.P., XMP o EXPO): reinicia el PC \
                 directo en la BIOS y te dice qué tocar. El setup no cambia nada ahí.",
            );
        });
        theme::section(ui, "Tu PC", |ui| self.pc_rows(ui));
        if self.before.is_some() {
            let plan = self.undo_plan();
            let detail = if plan.is_empty() {
                "Ya está como antes.".to_owned()
            } else {
                self.describe(&plan).join(" ")
            };
            let mut ask = false;
            theme::section(ui, "Cambios anteriores", |ui| {
                theme::row(
                    ui,
                    true,
                    "Deshacer lo que hizo el setup",
                    Some(&detail),
                    |ui| {
                        if ui
                            .add_enabled(!plan.is_empty(), theme::secondary("Deshacer…"))
                            .clicked()
                        {
                            ask = true;
                        }
                    },
                );
            });
            if ask {
                self.asking = Some(plan);
            }
        }
    }

    /// The PC as the setup sees it.
    fn pc_rows(&self, ui: &mut egui::Ui) {
        let gpu = match &self.pc.gpu {
            Some(g) => format!("{} · {:.0} GB", g.name, g.memory_mb as f32 / 1024.0),
            None => "Ninguna con Direct3D 12".to_owned(),
        };
        let afmf = match (self.pc.amd(), self.afmf) {
            (false, _) => "AMD Fluid Motion Frames es solo para gráficas AMD.".to_owned(),
            (true, None) => "AMD Fluid Motion Frames: mirando…".to_owned(),
            (true, Some(a)) => format!("AMD Fluid Motion Frames: {}.", a.label()),
        };
        theme::check(ui, true, self.pc.amd(), &format!("Gráfica: {gpu}"), &afmf);
        if let Some(bytes) = self.pc.memory {
            let (title, detail) = match self.pc.speed {
                Some((speed, kind)) => {
                    let name = kind_name(kind);
                    let rated = self.pc.hardware.rated_speed();
                    let detail = match rated {
                        Some(r) if self.pc.memory_held_back() => format!(
                            "Tu memoria es {name}-{r} ({}) y va a {speed} MHz: a poco más de la \
                             mitad de su velocidad. El emulador va limitado por la memoria.",
                            self.pc.hardware.modules.first().map_or("", String::as_str)
                        ),
                        _ if self.pc.memory_held_back() => format!(
                            "{speed} MHz es la velocidad base de la {name}: si la tuya es más \
                             rápida, su perfil está apagado en la BIOS."
                        ),
                        _ => String::new(),
                    };
                    (
                        format!("Memoria: {} GB {name} a {speed} MHz", system::gb(bytes)),
                        detail,
                    )
                }
                None => (format!("Memoria: {} GB", system::gb(bytes)), String::new()),
            };
            theme::check(ui, false, !self.pc.memory_held_back(), &title, &detail);
        }
        let (paging_title, paging_detail, paging_good) = match &self.pc.paging {
            Ok(entries) if pc::automatic(entries) => (
                format!("Memoria virtual: automática{}", self.commit_words()),
                "Windows la agranda cuando ya está casi llena, y lo que el juego pide mientras \
                 tanto falla: ahí se cierra."
                    .to_owned(),
                false,
            ),
            Ok(entries) => (
                format!(
                    "Memoria virtual: {}{}",
                    paging_words(entries),
                    self.commit_words()
                ),
                String::new(),
                true,
            ),
            Err(e) => (
                "Memoria virtual: no pude leerla".to_owned(),
                e.clone(),
                false,
            ),
        };
        theme::check(ui, false, paging_good, &paging_title, &paging_detail);
        if let Some(board) = self.pc.board() {
            theme::check(
                ui,
                false,
                self.pc.uefi,
                &format!("Placa: {board}"),
                if self.pc.uefi {
                    "Arranca con UEFI: el setup puede reiniciar directo en la BIOS."
                } else {
                    "No arranca con UEFI: para la BIOS, pulsa Supr o F2 al encender."
                },
            );
        }
        ui.add_space(4.0);
    }

    /// `, 54.9 GB en total`.
    fn commit_words(&self) -> String {
        self.pc.commit.map_or(String::new(), |c| {
            format!(" ({} GB con la RAM)", system::gb(c))
        })
    }

    fn terms(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "Términos", "Léelos antes de seguir.");
        ui.add_space(14.0);
        egui::Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(6)
            .inner_margin(egui::Margin::symmetric(20, 16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for (i, paragraph) in TERMS.iter().enumerate() {
                    if i > 0 {
                        ui.add_space(8.0);
                    }
                    ui.label(
                        RichText::new(*paragraph)
                            .font(theme::regular(13.5))
                            .color(if i == 0 { TEXT } else { MUTED }),
                    );
                }
            });
        theme::section(ui, "Aceptar", |ui| {
            theme::row(
                ui,
                true,
                "He leído y acepto los términos",
                Some("Sin aceptarlos el setup no sigue."),
                |ui| {
                    theme::switch(ui, &mut self.accepted);
                },
            );
        });
    }

    fn choices(&mut self, ui: &mut egui::Ui) {
        theme::header(
            ui,
            "Mejoras",
            "Elige qué hacer. Lo que ya está marcado es lo recomendado para este PC.",
        );
        theme::section(ui, "AMD", |ui| self.afmf_row(ui));
        theme::section(ui, "Memoria", |ui| self.paging_row(ui));
        theme::section(ui, "Programas que se cierran al jugar", |ui| {
            self.close_rows(ui)
        });
        theme::section(ui, "BIOS", |ui| self.bios_row(ui));
        if self.want_bios && self.pc.uefi && self.pc.memory_held_back() {
            theme::section(ui, "Lo que harás en la BIOS", |ui| {
                bios_steps_rows(ui, &self.bios_steps())
            });
        }
        self.status_line(ui);
    }

    fn afmf_row(&mut self, ui: &mut egui::Ui) {
        let detail = "El driver genera un frame entre cada dos: de 15 a 30 FPS en pantalla. Los \
                      del juego no cambian: algo más de retraso y algún borrón al moverse rápido. \
                      Solo con el juego a pantalla completa (F11).";
        match self.afmf {
            None => theme::row(ui, true, "AMD Fluid Motion Frames", Some(detail), |ui| {
                ui.add(egui::Spinner::new().size(18.0).color(ACCENT));
            }),
            Some(Afmf::On) => theme::row(ui, true, "AMD Fluid Motion Frames", Some(detail), |ui| {
                done_label(ui, "Ya está encendido");
            }),
            Some(Afmf::Off) => theme::row(
                ui,
                true,
                "Encender AMD Fluid Motion Frames",
                Some(detail),
                |ui| {
                    theme::switch(ui, &mut self.want_afmf);
                },
            ),
            Some(other) => theme::row(ui, true, "AMD Fluid Motion Frames", Some(detail), |ui| {
                ui.label(
                    RichText::new(cap(other.label()))
                        .font(theme::regular(13.0))
                        .color(MUTED),
                );
            }),
        }
    }

    fn paging_row(&mut self, ui: &mut egui::Ui) {
        let Some(plan) = self.pc.plan else {
            theme::row(
                ui,
                true,
                "Memoria virtual",
                Some("Ningún disco tiene sitio para un archivo de paginación grande."),
                |_| {},
            );
            return;
        };
        let now = match &self.pc.paging {
            Ok(entries) if pc::automatic(entries) => format!("automática{}", self.commit_words()),
            Ok(entries) => format!("{}{}", paging_words(entries), self.commit_words()),
            Err(_) => "?".to_owned(),
        };
        let after = self.pc.memory.map_or(String::new(), |m| {
            format!(
                " Con la RAM, {} GB desde el arranque.",
                system::gb(m + (u64::from(plan.initial) << 20))
            )
        });
        let on_system_drive = system::system_drive()
            .display()
            .to_string()
            .to_ascii_uppercase()
            .starts_with(plan.drive);
        let disk = if !on_system_drive {
            format!(
                " Va en {}: porque es el disco con más sitio; no hace el juego más lento, solo \
                 evita que se cierre.",
                plan.drive
            )
        } else {
            String::new()
        };
        let detail = format!("Ahora: {now}.{after}{disk} Vale desde que reinicies Windows.");
        let title = format!(
            "Archivo de paginación fijo: {} GB en {}: (hasta {} GB)",
            plan.initial / 1024,
            plan.drive,
            plan.maximum / 1024
        );
        if self.pc.paging_planned() {
            theme::row(ui, true, &title, Some(&detail), |ui| {
                done_label(ui, "Ya está así")
            });
        } else {
            theme::row(ui, true, &title, Some(&detail), |ui| {
                theme::switch(ui, &mut self.want_paging);
            });
        }
    }

    fn close_rows(&mut self, ui: &mut egui::Ui) {
        if self.close.is_empty() {
            theme::row(
                ui,
                true,
                "Ninguno abierto ahora",
                Some(
                    "Los lanzadores (Steam, Epic Games, EA…) y Wallpaper Engine aparecen aquí \
                     cuando están abiertos.",
                ),
                |_| {},
            );
            return;
        }
        for i in 0..self.close.len() {
            let exe = self.close[i].0.clone();
            let known = crate::programs::find(&exe);
            let running = self
                .pc
                .running
                .iter()
                .find(|r| r.known.exe.eq_ignore_ascii_case(&exe));
            let name = known.map_or(exe.clone(), |k| k.name.to_owned());
            let memory = running.map_or("No está abierto ahora".to_owned(), |r| {
                format!("{} en uso", memory_words(r.memory))
            });
            let how = match known.map(|k| k.how) {
                Some(crate::programs::How::Wallpaper) => {
                    "Se detiene al jugar y vuelve al terminar."
                }
                _ => "Se cierra al empezar la partida, como con su X.",
            };
            let detail = format!("{memory}. {how}");
            theme::row(ui, i == 0, &name, Some(&detail), |ui| {
                theme::switch(ui, &mut self.close[i].1);
            });
        }
        ui.add_space(2.0);
        if ui.add(theme::secondary("Volver a mirar")).clicked() {
            // Those listed keep what was chosen; new ones come as usual.
            let previous = std::mem::take(&mut self.close);
            self.pc.running = crate::programs::running();
            self.close = self.default_close();
            for (exe, on) in &mut self.close {
                if let Some((_, was)) = previous.iter().find(|(e, _)| e.eq_ignore_ascii_case(exe)) {
                    *on = *was;
                }
            }
        }
        ui.add_space(12.0);
    }

    fn bios_row(&mut self, ui: &mut egui::Ui) {
        let title = "Reiniciar en la BIOS para subir la memoria";
        if !self.pc.memory_held_back() {
            let detail = match self.pc.speed {
                Some((speed, kind)) => format!(
                    "Tu memoria ({}) ya va a {speed} MHz: su perfil rápido está puesto, o no tiene \
                     otro.",
                    kind_name(kind)
                ),
                None => "No pude leer a qué velocidad va la memoria.".to_owned(),
            };
            theme::row(ui, true, title, Some(&detail), |ui| {
                done_label(ui, "No hace falta")
            });
            return;
        }
        let speed = self.pc.speed.map_or(0, |(s, _)| s);
        let rated = self.pc.hardware.rated_speed();
        let mut detail = match rated {
            Some(r) => format!(
                "Tu memoria es de {r} y va a {speed} MHz. Al terminar, el PC se reinicia en la \
                 BIOS ({RESTART_IN} s después, con aviso de Windows): sigue los pasos de abajo."
            ),
            None => format!(
                "Tu memoria va a {speed} MHz, la velocidad base. Al terminar, el PC se reinicia \
                 en la BIOS ({RESTART_IN} s después, con aviso de Windows): sigue los pasos de \
                 abajo."
            ),
        };
        if let (Some(target), Some(r)) = (self.pc.memory_target(), rated) {
            detail += &format!(
                " En un Ryzen como el tuyo va mejor a {target} que a {r}: memoria y procesador al \
                 mismo ritmo ({} MHz).",
                target / 2
            );
        }
        if self.pc.uefi {
            theme::row(ui, true, title, Some(&detail), |ui| {
                theme::switch(ui, &mut self.want_bios);
            });
        } else {
            theme::row(
                ui,
                true,
                title,
                Some("Tu PC no arranca con UEFI: entra en la BIOS pulsando Supr o F2 al encender."),
                |_| {},
            );
        }
    }

    /// What to do in the BIOS for this board, step by step.
    fn bios_steps(&self) -> Vec<String> {
        bios_steps(
            self.pc.hardware.board_maker.as_deref().unwrap_or(""),
            self.pc.hardware.board.as_deref().unwrap_or(""),
            self.pc.cpu.is_none_or(|c| c.amd),
            self.pc.hardware.rated_speed(),
            self.pc.memory_target(),
        )
    }

    fn applying(&mut self, ui: &mut egui::Ui) {
        theme::header(
            ui,
            "Aplicando",
            "Windows te pide permiso para los cambios de administrador: es el segundo permiso.",
        );
        theme::section(ui, "Ahora", |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(20.0).color(ACCENT));
                ui.label(
                    RichText::new(
                        "Esperando a Windows… Si no ves la ventana de permiso, busca su botón \
                         parpadeando en la barra de tareas.",
                    )
                    .font(theme::regular(14.0))
                    .color(TEXT),
                );
            });
            ui.add_space(12.0);
        });
    }

    fn done(&mut self, ui: &mut egui::Ui) {
        let failed = self.results.iter().any(|l| !l.ok);
        theme::header(
            ui,
            if failed { "Hecho, con avisos" } else { "Listo" },
            if self.restart_at.is_some() {
                "Guarda lo que tengas abierto: el PC se reinicia en la BIOS."
            } else if self.needs_restart {
                "Reinicia Windows para que la memoria virtual nueva valga."
            } else {
                "Ya puedes jugar."
            },
        );
        theme::section(ui, "Resultado", |ui| {
            if self.results.is_empty() {
                theme::check(ui, true, true, "No había nada que cambiar", "");
            }
            for (i, line) in self.results.iter().enumerate() {
                theme::check(ui, i == 0, line.ok, &line.title, &line.detail);
            }
            ui.add_space(4.0);
        });
        if let Some(at) = self.restart_at {
            let left = at.saturating_duration_since(Instant::now()).as_secs();
            let steps = self.bios_steps();
            let mut cancel = false;
            theme::section(ui, "Reinicio", |ui| {
                theme::row(
                    ui,
                    true,
                    &if left > 0 {
                        format!("El PC se reinicia en la BIOS en {left} s")
                    } else {
                        "Reiniciando…".to_owned()
                    },
                    Some("Haz una foto de estos pasos con el móvil si quieres tenerlos a mano."),
                    |ui| {
                        if ui.add(theme::secondary("Cancelar el reinicio")).clicked() {
                            cancel = true;
                        }
                    },
                );
            });
            theme::section(ui, "En la BIOS", |ui| bios_steps_rows(ui, &steps));
            if cancel {
                match pc::cancel_restart() {
                    Ok(()) => {
                        self.restart_at = None;
                        self.status = Some((
                            "Reinicio cancelado. La memoria virtual vale al próximo reinicio."
                                .to_owned(),
                            false,
                        ));
                    }
                    Err(e) => {
                        self.status = Some((format!("No pude cancelarlo: {e}"), true));
                    }
                }
            }
        } else if self.needs_restart {
            let mut now = false;
            theme::section(ui, "Reinicio", |ui| {
                theme::row(
                    ui,
                    true,
                    "Reiniciar Windows ahora",
                    Some("Guarda antes lo que tengas abierto."),
                    |ui| {
                        if ui.add(theme::secondary("Reiniciar ahora")).clicked() {
                            now = true;
                        }
                    },
                );
            });
            if now && let Err(e) = pc::restart_now() {
                self.status = Some((format!("No pude reiniciar: {e}"), true));
            }
        }
        self.status_line(ui);
    }

    fn status_line(&self, ui: &mut egui::Ui) {
        if let Some((text, failed)) = &self.status {
            ui.add_space(14.0);
            ui.label(RichText::new(text).color(if *failed { ERROR } else { OK }));
        }
    }

    /// The buttons below.
    fn bar(&mut self, ui: &mut egui::Ui) {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let big = vec2(150.0, 42.0);
            match self.step {
                Step::Welcome => {
                    if ui.add(theme::primary("Empezar", big)).clicked() {
                        self.status = None;
                        self.step = Step::Terms;
                    }
                }
                Step::Terms => {
                    if ui
                        .add_enabled(self.accepted, theme::primary("Siguiente", big))
                        .clicked()
                    {
                        self.step = Step::Choices;
                    }
                    if ui.add(theme::secondary("Atrás")).clicked() {
                        self.step = Step::Welcome;
                    }
                }
                Step::Choices => {
                    if ui.add(theme::primary("Aplicar…", big)).clicked() {
                        let plan = self.plan();
                        if plan.is_empty() {
                            self.status = Some((
                                "No hay nada que cambiar: ya está todo así.".to_owned(),
                                false,
                            ));
                        } else {
                            self.asking = Some(plan);
                        }
                    }
                    if ui.add(theme::secondary("Atrás")).clicked() {
                        self.step = Step::Terms;
                    }
                }
                Step::Applying => {
                    ui.add_enabled(false, theme::primary("Aplicando…", big));
                }
                Step::Done => {
                    if ui.add(theme::primary("Cerrar", big)).clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if self.restart_at.is_none()
                        && ui.add(theme::secondary("Abrir Hyper30X")).clicked()
                    {
                        if open_launcher() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        } else {
                            self.status =
                                Some(("No encontré Hyper30X.exe junto al setup.".to_owned(), true));
                        }
                    }
                }
            }
            ui.add_space(16.0);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let (text, color) = match self.step {
                    Step::Welcome => ("Paso 1 de 5", MUTED),
                    Step::Terms if !self.accepted => ("Acepta los términos para seguir", MUTED),
                    Step::Terms => ("Paso 2 de 5", MUTED),
                    Step::Choices => ("Paso 3 de 5: nada cambia hasta que lo apruebes", MUTED),
                    Step::Applying => ("Paso 4 de 5", MUTED),
                    Step::Done => ("Paso 5 de 5", OK),
                };
                ui.label(RichText::new(text).font(theme::regular(13.0)).color(color));
            });
        });
    }

    /// The first leave: the changes listed, and whether to make them.
    fn question(&mut self, ctx: &egui::Context) {
        let Some(plan) = self.asking.clone() else {
            return;
        };
        let lines = self.describe(&plan);
        let (mut yes, mut no) = (false, false);
        let modal = egui::Modal::new(egui::Id::new("primer-permiso"))
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .corner_radius(8)
                    .inner_margin(egui::Margin::same(24)),
            )
            .show(ctx, |ui| {
                ui.set_width(540.0);
                ui.label(
                    RichText::new(if plan.undo {
                        "¿Deshacer los cambios?"
                    } else {
                        "¿Aplicar estos cambios?"
                    })
                    .font(theme::semibold(20.0))
                    .color(TEXT),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Primer permiso de dos.")
                        .font(theme::regular(13.0))
                        .color(MUTED),
                );
                ui.add_space(12.0);
                for line in &lines {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(10.0, 18.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 3.0, ACCENT);
                        ui.add(
                            egui::Label::new(
                                RichText::new(line).font(theme::regular(14.0)).color(TEXT),
                            )
                            .wrap(),
                        );
                    });
                    ui.add_space(3.0);
                }
                ui.add_space(10.0);
                ui.label(
                    RichText::new(if plan.admin() {
                        "Después Windows te pedirá permiso de administrador: el segundo permiso. \
                         Si dices que no, no cambia nada."
                    } else {
                        "No hace falta permiso de administrador: es un ajuste del lanzador."
                    })
                    .font(theme::regular(13.0))
                    .color(MUTED),
                );
                ui.add_space(18.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let label = if plan.undo {
                        "Sí, deshacer"
                    } else {
                        "Sí, aplicar"
                    };
                    if ui.add(theme::primary(label, vec2(130.0, 36.0))).clicked() {
                        yes = true;
                    }
                    if ui.add(theme::secondary("Cancelar")).clicked() {
                        no = true;
                    }
                });
            });
        if yes {
            self.asking = None;
            self.begin(plan, ctx);
        } else if no || modal.should_close() {
            self.asking = None;
        }
    }
}

/// The terms, a paragraph each.
const TERMS: [&str; 6] = [
    "Hyper30X es software libre con licencia GPL-3.0 (el archivo LICENSE), basado en Belobug y \
     VIctory-Belobug-AMD. Se ofrece tal cual, sin garantía de ningún tipo: lo usas por tu cuenta.",
    "Este setup solo hace lo que elijas en la página siguiente, y solo después de dos permisos: \
     el tuyo aquí y el de Windows (administrador). Puede: 1) encender AMD Fluid Motion Frames en \
     el driver de AMD, para todos los juegos; 2) poner un archivo de paginación fijo en el disco \
     con más sitio, que ocupa ese espacio y vale al reiniciar Windows; 3) guardar qué programas \
     cierra el lanzador al empezar una partida; 4) reiniciar el PC directo en la BIOS (UEFI).",
    "Solo se cierran lanzadores de juegos (Steam, Epic Games, EA…) y se detiene Wallpaper \
     Engine, y solo los que elijas: como con su X o con su propia orden de salir (Steam); el \
     que no se deja cerrar sigue abierto. Nunca se fuerza ni se desinstala nada.",
    "El setup no cambia nada dentro de la BIOS: los cambios ahí los haces tú, con los pasos que \
     te muestra. Activar el perfil de la memoria (D.O.C.P., XMP o EXPO) usa la velocidad para la \
     que el fabricante la hizo; si el PC no arranca, la placa vuelve sola a los valores de antes \
     tras unos intentos.",
    "Guarda lo que había antes de cada cambio (setup-antes.txt, junto a tus partidas) y puede \
     deshacer los tres primeros desde su primera página. No toca tus partidas guardadas ni envía \
     nada a internet.",
    "Al aceptar dices que lo has leído y que estás de acuerdo.",
];

/// A step in the rail: its number in a circle (a check once done), the
/// current one marked as the launcher marks its page.
fn step_item(ui: &mut egui::Ui, n: usize, name: &str, place: std::cmp::Ordering) {
    use std::cmp::Ordering::{Equal, Less};
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
    let painter = ui.painter();
    if place == Equal {
        painter.rect_filled(rect, egui::CornerRadius::same(5), RAISED);
        let bar = Rect::from_min_size(
            Pos2::new(rect.left(), rect.center().y - 9.0),
            vec2(3.0, 18.0),
        );
        painter.rect_filled(bar, egui::CornerRadius::same(2), ACCENT);
    }
    let center = Pos2::new(rect.left() + 24.0, rect.center().y);
    match place {
        Less => {
            painter.circle_filled(center, 9.0, OK);
            // A check mark.
            let stroke = Stroke::new(2.0_f32, BG);
            painter.line_segment([center + vec2(-4.0, 0.0), center + vec2(-1.0, 3.0)], stroke);
            painter.line_segment([center + vec2(-1.0, 3.0), center + vec2(4.5, -3.5)], stroke);
        }
        _ => {
            let current = place == Equal;
            painter.circle(
                center,
                9.0,
                if current { ACCENT } else { RAIL },
                Stroke::new(1.0_f32, if current { ACCENT } else { BORDER }),
            );
            painter.text(
                center,
                Align2::CENTER_CENTER,
                n.to_string(),
                theme::semibold(11.5),
                if current {
                    egui::Color32::WHITE
                } else {
                    SUBTLE
                },
            );
        }
    }
    painter.text(
        Pos2::new(rect.left() + 42.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        if place == Equal {
            theme::semibold(14.5)
        } else {
            theme::regular(14.5)
        },
        if place == Equal { TEXT } else { MUTED },
    );
}

/// A row like the tips' without the line above it (the first of a section).
fn dot_row(ui: &mut egui::Ui, color: egui::Color32, title: &str, detail: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(10.0, 20.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 4.0, color);
        ui.vertical(|ui| {
            ui.label(RichText::new(title).font(theme::regular(14.5)).color(TEXT));
            ui.label(
                RichText::new(detail)
                    .font(theme::regular(12.5))
                    .color(MUTED),
            );
        });
    });
}

/// "Ya está": a done thing in place of its switch.
fn done_label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).font(theme::semibold(13.5)).color(OK));
}

/// The BIOS steps, numbered.
fn bios_steps_rows(ui: &mut egui::Ui, steps: &[String]) {
    for (i, step) in steps.iter().enumerate() {
        ui.add_space(if i == 0 { 10.0 } else { 4.0 });
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 10.0, RAISED);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                (i + 1).to_string(),
                theme::semibold(12.0),
                TEXT,
            );
            ui.add(
                egui::Label::new(RichText::new(step).font(theme::regular(14.0)).color(TEXT)).wrap(),
            );
        });
    }
    ui.add_space(12.0);
}

/// What to do in the BIOS of a board from `maker` for the memory to run at
/// its speed: its profile (D.O.C.P. on ASUS boards for AMD), and `target`
/// with the link at half of it where that runs better.
fn bios_steps(
    maker: &str,
    board: &str,
    amd: bool,
    rated: Option<u32>,
    target: Option<u32>,
) -> Vec<String> {
    let maker = maker.to_lowercase();
    let profile_name = rated.map_or(String::new(), |r| format!(" (el de {r})"));
    let mut steps = Vec::new();
    if maker.contains("asus") {
        let tab = if board.to_uppercase().starts_with("ROG") {
            "Extreme Tweaker"
        } else {
            "Ai Tweaker"
        };
        let profile = if amd { "D.O.C.P." } else { "XMP I" };
        steps.push(
            "Al reiniciar se abre la BIOS. Si ves la pantalla EZ Mode, pulsa F7 para pasar a \
             Advanced Mode."
                .to_owned(),
        );
        steps.push(format!("Entra en la pestaña {tab}."));
        steps.push(format!(
            "En «Ai Overclock Tuner» elige «{profile}». Debajo aparece el perfil de tu \
             memoria{profile_name}: déjalo."
        ));
        if let Some(t) = target {
            steps.push(format!(
                "En «Memory Frequency» elige «DDR4-{t}MHz», y en «FCLK Frequency», «{}MHz».",
                t / 2
            ));
        }
    } else if maker.contains("micro-star") || maker.contains("msi") {
        steps.push(
            "Al reiniciar se abre la BIOS. Si ves la pantalla EZ Mode, pulsa F7 (Advanced)."
                .to_owned(),
        );
        steps.push(format!(
            "Entra en OC y pon «A-XMP» (o «Extreme Memory Profile») en «Profile 1»{profile_name}."
        ));
        if let Some(t) = target {
            steps.push(format!(
                "En «DRAM Frequency» elige «DDR4-{t}», y en «FCLK Frequency», «{}MHz».",
                t / 2
            ));
        }
    } else if maker.contains("gigabyte") {
        steps.push("Al reiniciar se abre la BIOS. Pulsa F2 para pasar a Advanced Mode.".to_owned());
        steps.push(format!(
            "Entra en Tweaker y pon «Extreme Memory Profile (X.M.P.)» en «Profile1»{profile_name}."
        ));
        if let Some(t) = target {
            steps.push(format!(
                "En «System Memory Multiplier» elige {}.00 (DDR4-{t}), y en «FCLK Frequency», \
                 «{}MHz».",
                t / 100,
                t / 2
            ));
        }
    } else if maker.contains("asrock") {
        steps.push(
            "Al reiniciar se abre la BIOS. Si ves el modo fácil, pulsa F6 para el avanzado."
                .to_owned(),
        );
        steps.push(format!(
            "Entra en OC Tweaker → DRAM Configuration y carga el perfil XMP{profile_name} (en \
             «DRAM Profile Setting» o «Load XMP Setting»)."
        ));
        if let Some(t) = target {
            steps.push(format!(
                "En «DRAM Frequency» elige «DDR4-{t}», y en «FCLK Frequency», «{}MHz».",
                t / 2
            ));
        }
    } else {
        steps.push("Al reiniciar se abre la BIOS.".to_owned());
        steps.push(format!(
            "Busca, en la pestaña de overclock o de memoria, el perfil de la memoria (XMP, DOCP o \
             EXPO){profile_name} y actívalo."
        ));
        if let Some(t) = target {
            steps.push(format!(
                "Pon la memoria a DDR4-{t} y el FCLK a {}MHz.",
                t / 2
            ));
        }
    }
    steps.push("No cambies nada más. Pulsa F10 y confirma con «OK»: guarda y reinicia.".to_owned());
    steps.push(
        "Si el PC no arranca o se reinicia varias veces, espera: la placa vuelve sola a los \
         valores de antes. Luego abre otra vez el setup: te dirá a qué velocidad va la memoria."
            .to_owned(),
    );
    steps
}

/// `DDR4`.
fn kind_name(kind: MemoryKind) -> &'static str {
    match kind {
        MemoryKind::Ddr4 => "DDR4",
        MemoryKind::Ddr5 => "DDR5",
        MemoryKind::Other => "RAM",
    }
}

/// The paging files in words: `48 GB en D: (hasta 64 GB)`.
fn paging_words(entries: &[String]) -> String {
    if pc::automatic(entries) {
        return "automática".to_owned();
    }
    entries
        .iter()
        .map(|e| {
            let mut words = e.split(' ');
            let drive = words
                .next()
                .and_then(|p| p.chars().next())
                .unwrap_or('?')
                .to_ascii_uppercase();
            match (
                words.next().and_then(|w| w.parse::<u32>().ok()),
                words.next().and_then(|w| w.parse::<u32>().ok()),
            ) {
                (Some(0), Some(0)) | (None, None) => {
                    format!("en {drive}:, del tamaño que elija Windows")
                }
                (Some(a), Some(b)) if a == b => format!("{} GB fijos en {drive}:", a / 1024),
                (Some(a), Some(b)) => {
                    format!("{} GB en {drive}: (hasta {} GB)", a / 1024, b / 1024)
                }
                _ => e.clone(),
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The programs' names, from their exe names.
fn program_names(list: &[String]) -> String {
    let mut names: Vec<&str> = list
        .iter()
        .map(|exe| crate::programs::find(exe).map_or(exe.as_str(), |k| k.name))
        .collect();
    names.dedup();
    names.join(", ")
}

/// `1.7 GB`, `450 MB`.
fn memory_words(bytes: u64) -> String {
    if bytes >= 1 << 30 {
        format!("{} GB", system::gb(bytes))
    } else {
        format!("{} MB", bytes >> 20)
    }
}

/// `text` with its first letter upper-cased.
fn cap(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}

/// The window in front (the setup's, as the user just clicked in it).
#[cfg(windows)]
fn foreground_window() -> isize {
    // SAFETY: a plain query.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() as isize }
}

#[cfg(not(windows))]
fn foreground_window() -> isize {
    0
}

/// Starts the launcher beside the setup: whether it started.
fn open_launcher() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let launcher = exe.with_file_name("Hyper30X.exe");
    let launcher = if launcher.is_file() { launcher } else { exe };
    std::process::Command::new(launcher).spawn().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bios_steps_name_the_board_s_own_menus() {
        let asus = bios_steps(
            "ASUSTeK COMPUTER INC.",
            "ROG CROSSHAIR VIII FORMULA",
            true,
            Some(4000),
            Some(3600),
        );
        let text = asus.join("\n");
        assert!(text.contains("Extreme Tweaker"), "{text}");
        assert!(text.contains("D.O.C.P."), "{text}");
        assert!(
            text.contains("DDR4-3600MHz") && text.contains("1800MHz"),
            "{text}"
        );
        assert!(text.contains("F10"), "{text}");
        let prime = bios_steps(
            "ASUSTeK COMPUTER INC.",
            "PRIME B550-PLUS",
            true,
            Some(3200),
            None,
        )
        .join("\n");
        assert!(
            prime.contains("Ai Tweaker") && !prime.contains("FCLK"),
            "{prime}"
        );
        for maker in [
            "Micro-Star International Co., Ltd.",
            "Gigabyte Technology Co., Ltd.",
            "ASRock",
            "Otro",
        ] {
            let steps = bios_steps(maker, "X", true, None, None);
            assert!(steps.len() >= 3, "{maker}");
            assert!(steps.iter().any(|s| s.contains("F10")), "{maker}");
        }
    }

    #[test]
    fn what_was_there_before_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("setup-antes.txt");
        let before = Before {
            afmf: Some(false),
            paging_files: Some(vec![pc::AUTOMATIC.to_owned()]),
            close: Some(vec![]),
        };
        before.write(&path).unwrap();
        assert_eq!(Before::read(&path), Some(before));
        let some = Before {
            afmf: None,
            paging_files: Some(vec![pc::entry('C', 0, 0), pc::entry('D', 1024, 2048)]),
            close: Some(vec!["steam.exe".to_owned(), "wallpaper64.exe".to_owned()]),
        };
        some.write(&path).unwrap();
        assert_eq!(Before::read(&path), Some(some));
        // Nothing, or nothing to put back.
        assert_eq!(Before::read(&dir.path().join("none.txt")), None);
        std::fs::write(&path, "# nada\n").unwrap();
        assert_eq!(Before::read(&path), None);
    }

    #[test]
    fn the_paging_files_read_in_words() {
        assert_eq!(paging_words(&[pc::AUTOMATIC.to_owned()]), "automática");
        assert_eq!(
            paging_words(&[pc::entry('D', 49152, 65536)]),
            "48 GB en D: (hasta 64 GB)"
        );
        assert_eq!(
            paging_words(&[pc::entry('D', 8192, 8192)]),
            "8 GB fijos en D:"
        );
        assert_eq!(
            paging_words(&[pc::entry('c', 0, 0)]),
            "en C:, del tamaño que elija Windows"
        );
        assert_eq!(
            program_names(&["steam.exe".into(), "x.exe".into()]),
            "Steam, x.exe"
        );
        assert_eq!(memory_words(3 << 29), "1.5 GB");
        assert_eq!(memory_words(450 << 20), "450 MB");
        assert_eq!(cap("apagado"), "Apagado");
    }
}
