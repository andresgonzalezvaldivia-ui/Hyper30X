//! The Mods page, and the Componentes section of the Motor page: what
//! `crate::extras` names, with the button that takes it off its author's
//! page and puts it in, its switch and its way out.

use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use eframe::egui::{self, RichText};

use super::theme::{self, MUTED, OK};
use super::{Launcher, i18n};
use crate::engines::{self, ENGINES};
use crate::extras::{self, Error, Extra, Installed, KITS, MODS};
use crate::fetch::{Failed, Progress};
use crate::zip::Broken;

type Bring = dyn Fn(&'static Extra, &Progress) -> Result<Vec<PathBuf>, Failed> + Send + Sync;
type Put = dyn Fn(&'static Extra, &[PathBuf]) -> Result<(), Error> + Send + Sync;

/// What was asked for, brought and put in apart from the window, one at a
/// time, the rest in the order asked.
pub struct Downloads {
    bring: Arc<Bring>,
    put: Arc<Put>,
    waiting: VecDeque<&'static Extra>,
    now: Option<(&'static Extra, Step)>,
}

enum Step {
    Bringing(Arc<Progress>, JoinHandle<Result<Vec<PathBuf>, Failed>>),
    /// Here, until the game that runs ends: it may have its files open.
    Brought(Vec<PathBuf>),
    Putting(JoinHandle<Result<(), Error>>),
}

/// How one is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Waiting,
    /// The bytes here so far.
    Bringing(u64),
    Brought,
    Putting,
}

impl Downloads {
    pub fn new(
        bring: impl Fn(&'static Extra, &Progress) -> Result<Vec<PathBuf>, Failed>
        + Send
        + Sync
        + 'static,
        put: impl Fn(&'static Extra, &[PathBuf]) -> Result<(), Error> + Send + Sync + 'static,
    ) -> Self {
        Self {
            bring: Arc::new(bring),
            put: Arc::new(put),
            waiting: VecDeque::new(),
            now: None,
        }
    }

    pub fn ask(&mut self, extra: &'static Extra) {
        if self.state(extra) == State::Idle {
            self.waiting.push_back(extra);
        }
    }

    pub fn stop(&mut self, extra: &'static Extra) {
        self.waiting.retain(|other| other.id != extra.id);
        match &self.now {
            Some((now, Step::Bringing(progress, _))) if now.id == extra.id => progress.stop(),
            Some((now, Step::Brought(_))) if now.id == extra.id => self.now = None,
            _ => {}
        }
    }

    pub fn state(&self, extra: &Extra) -> State {
        match &self.now {
            Some((now, step)) if now.id == extra.id => match step {
                Step::Bringing(progress, _) => State::Bringing(progress.done()),
                Step::Brought(_) => State::Brought,
                Step::Putting(_) => State::Putting,
            },
            _ if self.waiting.iter().any(|other| other.id == extra.id) => State::Waiting,
            _ => State::Idle,
        }
    }

    /// Whether files are being put in right now.
    pub fn putting(&self) -> bool {
        matches!(self.now, Some((_, Step::Putting(_))))
    }

    /// Whether there is anything to look at again soon.
    pub fn busy(&self) -> bool {
        self.now.is_some() || !self.waiting.is_empty()
    }

    /// Goes on with what there is; the one that ended, and how. Nothing is
    /// put in while `playing`.
    pub fn poll(&mut self, playing: bool) -> Option<(&'static Extra, Result<(), Error>)> {
        let (extra, step) = match self.now.take() {
            Some(now) => now,
            None => {
                let extra = self.waiting.pop_front()?;
                let (progress, bring) = (Arc::new(Progress::default()), self.bring.clone());
                let theirs = progress.clone();
                let thread = std::thread::spawn(move || bring(extra, &theirs));
                (extra, Step::Bringing(progress, thread))
            }
        };
        let lost = || std::io::Error::other("el hilo se cortó");
        let step = match step {
            Step::Bringing(_, thread) if thread.is_finished() => {
                match thread.join().unwrap_or_else(|_| Err(lost().into())) {
                    Ok(files) => Step::Brought(files),
                    Err(error) => return Some((extra, Err(error.into()))),
                }
            }
            Step::Brought(files) if !playing => {
                let put = self.put.clone();
                Step::Putting(std::thread::spawn(move || put(extra, &files)))
            }
            Step::Putting(thread) if thread.is_finished() => {
                return Some((extra, thread.join().unwrap_or_else(|_| Err(lost().into()))));
            }
            step => step,
        };
        self.now = Some((extra, step));
        None
    }
}

/// Why a page could not be read, in words.
pub(super) fn why_not(failed: &Failed) -> String {
    match failed {
        Failed::Net(code) => i18n::trf(
            "no pude conectar con su página; mira tu conexión (error {code})",
            &[("code", code)],
        ),
        Failed::Page(code) => i18n::trf("su página respondió {code}", &[("code", code)]),
        Failed::Changed => i18n::tr("lo que llegó no es lo que esperaba").to_owned(),
        Failed::Stopped => i18n::tr("descarga cancelada").to_owned(),
        Failed::Disk(e) => e.to_string(),
    }
}

/// Why one could not be brought or put in, in words.
fn why(error: &Error) -> String {
    match error {
        Error::Fetch(Failed::Changed) | Error::Zip(Broken::NotAZip) => {
            i18n::tr("lo que llegó no es el archivo que conozco, y no lo instalo").to_owned()
        }
        Error::Fetch(failed) => why_not(failed),
        Error::Zip(Broken::Disk(e)) | Error::Disk(e) => e.to_string(),
        Error::Zip(Broken::Name(name) | Broken::Unread(name) | Broken::Damaged(name)) => i18n::trf(
            "el archivo está dañado ({name}), y no lo instalo",
            &[("name", name)],
        ),
    }
}

/// `bytes` in whole megabytes, as a download is told.
pub(super) fn megabytes(bytes: u64) -> String {
    format!("{} MB", ((bytes + 500_000) / 1_000_000).max(1))
}

/// What a row tells of its extra.
pub(super) struct How {
    pub state: State,
    pub installed: Option<Installed>,
    /// The game runs on the engine it is.
    pub playing: bool,
    /// Nothing holds its files: no game runs, nothing is being put in.
    pub free: bool,
    /// The ones on with it that it may crash with.
    pub at_odds: Vec<&'static str>,
}

impl How {
    /// The warning of the ones on with it that it may crash with.
    pub fn warning(&self) -> Option<String> {
        let line =
            "Encendido a la vez que {list}: juntos pueden cerrar el juego. Si pasa, apaga uno.";
        (!self.at_odds.is_empty()).then(|| i18n::trf(line, &[("list", &self.at_odds.join(", "))]))
    }
}

/// What a click in a row asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ask {
    Bring,
    Stop,
    Turn(bool),
    Remove,
    /// To play on the engine it is.
    Play,
    Page,
}

/// The row of `extra`: what it is, and the buttons for how it is.
fn row(ui: &mut egui::Ui, first: bool, extra: &Extra, how: &How) -> Option<Ask> {
    let mut detail = format!("{} · {}", extra.author, extra.version);
    // A maker's files go with the maker's own licence.
    if extra.license != extra.author {
        detail.push_str(&format!(" · {}", i18n::tr(extra.license)));
    }
    detail.push_str(&format!("\n{}", i18n::tr(extra.about)));
    let old = how
        .installed
        .as_ref()
        .filter(|there| there.version != extra.version);
    if let Some(there) = old {
        let line = i18n::trf("Tienes la versión {v}.", &[("v", &there.version)]);
        detail.push_str(&format!("\n{line}"));
    }
    if let Some(line) = how.warning() {
        detail.push_str(&format!("\n{line}"));
    }
    let asked = Cell::new(None);
    let button = |ui: &mut egui::Ui, on: bool, text: &str, ask: Ask| {
        if ui.add_enabled(on, theme::secondary(text)).clicked() {
            asked.set(Some(ask));
        }
    };
    let label = |ui: &mut egui::Ui, text: &str, color| {
        ui.label(
            RichText::new(i18n::tr(text))
                .font(theme::semibold(13.5))
                .color(color),
        );
    };
    let sized = |text: &str| i18n::trf(text, &[("size", &megabytes(extra.size()))]);
    theme::row(ui, first, extra.name, Some(&detail), |ui| {
        match (how.state, &how.installed) {
            (State::Waiting, _) => {
                button(ui, true, "Cancelar", Ask::Stop);
                label(ui, "En cola", MUTED);
            }
            (State::Bringing(done), _) => {
                button(ui, true, "Cancelar", Ask::Stop);
                let part = done as f32 / extra.size().max(1) as f32;
                let percent = format!("{:.0} %", part.min(1.0) * 100.0);
                ui.label(
                    RichText::new(percent)
                        .font(theme::regular(13.0))
                        .color(MUTED),
                );
                theme::progress(ui, part);
            }
            (State::Brought, _) => {
                button(ui, true, "Cancelar", Ask::Stop);
                label(ui, "Se instala al cerrar el juego", MUTED);
            }
            (State::Putting, _) => label(ui, "Instalando", MUTED),
            (State::Idle, None) => {
                button(ui, true, &sized("Descargar ({size})"), Ask::Bring);
                button(ui, true, "Su página", Ask::Page);
            }
            (State::Idle, Some(there)) => {
                if how.playing {
                    label(ui, "En juego", OK);
                } else if extra.engine.is_some() {
                    button(ui, how.free, "Jugar", Ask::Play);
                } else if extra.has_switch() {
                    let mut on = there.on;
                    ui.add_enabled_ui(how.free, |ui| theme::switch(ui, &mut on));
                    if on != there.on {
                        asked.set(Some(Ask::Turn(on)));
                    }
                } else {
                    label(ui, "Instalado", OK);
                }
                button(ui, how.free, "Quitar", Ask::Remove);
                if there.current {
                    button(ui, true, "Su página", Ask::Page);
                } else {
                    button(ui, true, &sized("Actualizar ({size})"), Ask::Bring);
                }
            }
        }
    });
    asked.into_inner()
}

/// How each one that is here is, by its id.
type Seen = HashMap<&'static str, Installed>;

/// The names of the ones on that `extra`, on too, may crash with.
fn at_odds(extra: &Extra, seen: &Seen) -> Vec<&'static str> {
    let on = |id: &str| seen.get(id).is_some_and(|there| there.on);
    let others = extra.clashes.iter().filter(|id| on(extra.id) && on(id));
    others
        .filter_map(|id| Some(extras::by_id(id)?.name))
        .collect()
}

/// What the launcher keeps of the mods and the components.
pub struct Extras {
    downloads: Downloads,
    seen: Seen,
    looked: Option<Instant>,
}

impl Extras {
    /// The downloads go through a folder of their own in `data_dir`, gone
    /// once they are in.
    pub fn new(data_dir: &Path) -> Self {
        let (brought, kits) = (data_dir.join("descargas"), engines::kits(data_dir));
        let bring = {
            let brought = brought.clone();
            move |extra: &'static Extra, progress: &Progress| {
                let folder = brought.join(extra.id);
                let files = extras::download(extra, &folder, progress);
                if matches!(files, Err(Failed::Stopped)) {
                    let _ = std::fs::remove_dir_all(folder);
                }
                files
            }
        };
        let put = move |extra: &'static Extra, files: &[PathBuf]| {
            let spanish = i18n::current() == i18n::Lang::Es;
            let base = base(extra, &kits)
                .ok_or(std::io::ErrorKind::NotFound)
                .map_err(std::io::Error::from)?;
            extras::install(extra, files, &base, spanish)?;
            let _ = std::fs::remove_dir_all(brought.join(extra.id));
            Ok(())
        };
        Self {
            downloads: Downloads::new(bring, put),
            seen: Seen::new(),
            looked: None,
        }
    }

    /// Whether files are being put in right now.
    pub fn putting(&self) -> bool {
        self.downloads.putting()
    }

    /// Whether there is anything to look at again soon.
    pub fn busy(&self) -> bool {
        self.downloads.busy()
    }

    /// The mods that load with the game, as a list.
    pub fn mods_on(&mut self, data_dir: &Path) -> String {
        self.look(data_dir);
        let on = MODS.iter().filter(|extra| extra.has_switch());
        let on = on.filter(|extra| self.seen.get(extra.id).is_some_and(|there| there.on));
        on.map(|extra| format!("{} {}", extra.name, extra.version))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Looks at what is here.
    fn look(&mut self, data_dir: &Path) {
        let kits = engines::kits(data_dir);
        let there = |extra: &'static Extra| {
            Some((extra.id, extras::installed(extra, &base(extra, &kits)?)?))
        };
        self.seen = MODS.iter().chain(KITS).filter_map(there).collect();
        self.looked = Some(Instant::now());
    }
}

/// The folder `extra` goes in: the engines' for a mod, `kits` for a kit.
fn base(extra: &Extra, kits: &Path) -> Option<PathBuf> {
    if KITS.iter().any(|kit| kit.id == extra.id) {
        Some(kits.to_owned())
    } else {
        engines::root()
    }
}

impl Launcher {
    /// Goes on with the downloads, and tells of the one that ended.
    pub(super) fn poll_extras(&mut self) {
        let playing = self.game.is_some();
        let Some((extra, result)) = self.extras.downloads.poll(playing) else {
            return;
        };
        match result {
            Ok(()) => {
                let text = self.changed(extra, "{name} ya está instalado.");
                self.tell(text, false);
            }
            Err(Error::Fetch(Failed::Stopped)) => {
                self.tell(
                    i18n::trf("Descarga de {name} cancelada.", &[("name", &extra.name)]),
                    false,
                );
            }
            Err(error) => self.tell(
                i18n::trf(
                    "No pude instalar {name}: {why}.",
                    &[("name", &extra.name), ("why", &why(&error))],
                ),
                true,
            ),
        }
    }

    /// Looks again at what is here, after a change to `extra`: `template`.
    fn changed(&mut self, extra: &Extra, template: &str) -> String {
        self.extras.look(&self.data_dir);
        i18n::trf(template, &[("name", &extra.name)])
    }

    /// Does what was asked of `extra`.
    pub(super) fn asked(&mut self, extra: &'static Extra, ask: Ask) {
        let done = match ask {
            Ask::Bring => {
                self.extras.downloads.ask(extra);
                return;
            }
            Ask::Stop => {
                self.extras.downloads.stop(extra);
                return;
            }
            Ask::Page => {
                let _ = Command::new("explorer").arg(extra.page).spawn();
                return;
            }
            Ask::Play => {
                if let Some(engine) = extra.engine.and_then(engines::by_id) {
                    self.play_on(engine);
                }
                return;
            }
            Ask::Turn(on) => base(extra, &engines::kits(&self.data_dir))
                .map_or(Ok(()), |base| extras::turn(extra, on, &base))
                .map(|()| {
                    if on {
                        "{name} encendido."
                    } else {
                        "{name} apagado."
                    }
                }),
            Ask::Remove => base(extra, &engines::kits(&self.data_dir))
                .map_or(Ok(()), |base| extras::remove(extra, &base))
                .map(|()| "{name} quitado."),
        };
        match done {
            Ok(template) => {
                let text = self.changed(extra, template);
                self.tell(text, false);
            }
            Err(e) => self.tell(
                i18n::trf(
                    "No pude cambiar {name}: {e}",
                    &[("name", &extra.name), ("e", &e)],
                ),
                true,
            ),
        }
    }

    /// Plays on `engine` this time, as the face showing plays.
    fn play_on(&mut self, engine: &'static engines::Engine) {
        if self.exe.is_none() {
            self.tell("Elige primero el juego.", true);
        } else if self.mode == super::Mode::BigPicture {
            self.play_big_on(engine);
        } else {
            self.start_game_on(engine, false);
        }
    }

    /// The ones of `list` for the PC's card, and how each is.
    pub(super) fn offers(&mut self, list: &'static [Extra]) -> Vec<(&'static Extra, How)> {
        if self
            .extras
            .looked
            .is_none_or(|at| at.elapsed() > Duration::from_secs(2))
        {
            self.extras.look(&self.data_dir);
        }
        let free = self.game.is_none() && !self.extras.putting();
        let vendor = self.gpu.as_ref().map(|g| g.vendor);
        let runs = self.game.is_some().then_some(self.game_engine.id);
        extras::offered(list, vendor)
            .map(|extra| {
                let how = How {
                    state: self.extras.downloads.state(extra),
                    installed: self.extras.seen.get(extra.id).cloned(),
                    playing: runs.is_some() && extra.engine == runs,
                    free,
                    at_odds: at_odds(extra, &self.extras.seen),
                };
                (extra, how)
            })
            .collect()
    }

    /// The rows of `list` for the PC's card.
    fn extras_rows(&mut self, ui: &mut egui::Ui, list: &'static [Extra]) {
        let mut asked = None;
        for (i, (extra, how)) in self.offers(list).into_iter().enumerate() {
            if let Some(ask) = row(ui, i == 0, extra, &how) {
                asked = Some((extra, ask));
            }
        }
        if let Some((extra, ask)) = asked {
            self.asked(extra, ask);
        }
    }

    /// The Mods page: the engine's word on them, the mods, and the folder
    /// for the player's own.
    pub(super) fn mods_page(&mut self, ui: &mut egui::Ui) {
        theme::header(
            ui,
            "Mods",
            "Los hacen otros autores. Al pulsar Descargar se bajan de la página de su autor y se \
             instalan solos en su sitio.",
        );
        theme::section(ui, "Con el motor elegido", |ui| {
            let name = self.engine.name;
            let loads = self.engine.mods;
            let title = if loads {
                i18n::trf(
                    "{name} carga los mods encendidos al jugar",
                    &[("name", &name)],
                )
            } else {
                i18n::trf("{name} no carga mods", &[("name", &name)])
            };
            let others: Vec<_> = ENGINES
                .iter()
                .filter(|e| e.mods && engines::installed(e))
                .filter(|e| engines::suits(e, self.gpu.as_ref().map(|g| g.vendor)))
                .map(|e| e.name)
                .collect();
            let detail = if loads {
                String::new()
            } else if others.is_empty() {
                i18n::tr("Esta copia de Hyper30X no trae ninguno que los cargue.").to_owned()
            } else {
                let list = others.join(", ");
                i18n::trf("Elige en Motor uno que sí: {list}.", &[("list", &list)])
            };
            theme::check(ui, true, loads, &title, &detail);
            if self.game.is_some() {
                theme::tip(
                    ui,
                    "El juego está en marcha",
                    "Puedes descargar mods; para encenderlos o quitarlos, ciérralo antes.",
                );
            }
        });
        theme::section(ui, "Mods", |ui| self.extras_rows(ui, MODS));
        theme::section(ui, "Los tuyos", |ui| {
            theme::row(
                ui,
                true,
                "Carpeta de mods",
                Some(
                    "Los motores que cargan mods abren también los .asi y .dll que pongas aquí. \
                     Hyper30X no los toca.",
                ),
                |ui| {
                    if ui.add(theme::secondary("Abrir carpeta")).clicked()
                        && let Some(folder) = engines::root().map(|root| root.join("mods"))
                    {
                        let _ = std::fs::create_dir_all(&folder);
                        let _ = Command::new("explorer").arg(folder).spawn();
                    }
                },
            );
        });
    }

    /// The Componentes section of the Motor page: the makers' files.
    pub(super) fn kits_section(&mut self, ui: &mut egui::Ui) {
        theme::section(ui, "Componentes", |ui| {
            ui.add_space(9.0);
            ui.label(
                RichText::new(i18n::tr(
                    "Los hacen AMD, NVIDIA, Intel y Microsoft, que no dejan repartirlos con otro \
                     programa: se bajan de su página oficial, cada uno con su licencia. Los usan \
                     larp, MiniXS y vodka.",
                ))
                .font(theme::regular(13.5))
                .color(MUTED),
            );
            ui.add_space(9.0);
            theme::divider(ui);
            self.extras_rows(ui, KITS);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, Rect, vec2};
    use std::sync::Mutex;
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::time::{Duration, Instant};

    fn mod_(id: &str) -> &'static Extra {
        crate::extras::by_id(id).unwrap()
    }

    /// Downloads that end when the test says so, and not before.
    struct Bench {
        downloads: Downloads,
        /// Lets the next download end, well or not.
        end: Sender<Result<(), Failed>>,
        /// What was put in.
        put: Receiver<&'static str>,
    }

    fn bench() -> Bench {
        let (end, ends) = channel::<Result<(), Failed>>();
        let (done, put) = channel();
        let (ends, done) = (Mutex::new(ends), Mutex::new(done));
        let downloads = Downloads::new(
            move |extra, progress| {
                let ends = ends.lock().unwrap();
                loop {
                    match ends.recv_timeout(Duration::from_millis(1)) {
                        Ok(end) => return end.map(|()| vec![PathBuf::from(extra.id)]),
                        Err(_) if progress.is_stopped() => return Err(Failed::Stopped),
                        Err(_) => {}
                    }
                }
            },
            move |extra, files| {
                assert_eq!(files, [PathBuf::from(extra.id)]);
                done.lock().unwrap().send(extra.id).unwrap();
                Ok(())
            },
        );
        Bench {
            downloads,
            end,
            put,
        }
    }

    /// Looks until something ended.
    fn next(downloads: &mut Downloads, playing: bool) -> (&'static str, Result<(), Error>) {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            if let Some((extra, result)) = downloads.poll(playing) {
                return (extra.id, result);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("nothing ended");
    }

    /// Looks until `extra` is at `state`.
    fn until(downloads: &mut Downloads, playing: bool, extra: &'static Extra, state: State) {
        let start = Instant::now();
        while downloads.state(extra) != state {
            assert!(start.elapsed() < Duration::from_secs(5), "never {state:?}");
            assert!(downloads.poll(playing).is_none());
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn one_comes_at_a_time_in_the_order_asked() {
        let mut b = bench();
        let (kerosene, menyoo) = (mod_("kerosene"), mod_("menyoo"));
        for extra in [kerosene, menyoo, kerosene] {
            b.downloads.ask(extra);
        }
        assert!(b.downloads.poll(false).is_none());
        assert_eq!(b.downloads.state(kerosene), State::Bringing(0));
        assert_eq!(b.downloads.state(menyoo), State::Waiting);
        b.end.send(Ok(())).unwrap();
        assert!(matches!(
            next(&mut b.downloads, false),
            ("kerosene", Ok(()))
        ));
        assert_eq!(b.downloads.state(kerosene), State::Idle);
        b.end.send(Ok(())).unwrap();
        assert!(matches!(next(&mut b.downloads, false), ("menyoo", Ok(()))));
        assert_eq!(b.put.try_iter().collect::<Vec<_>>(), ["kerosene", "menyoo"]);
        assert!(
            b.downloads.poll(false).is_none(),
            "asked twice, brought once"
        );
        assert_eq!(b.downloads.state(kerosene), State::Idle);
    }

    #[test]
    fn one_can_be_stopped_waiting_or_coming() {
        let mut b = bench();
        let (kerosene, menyoo, vise) = (mod_("kerosene"), mod_("menyoo"), mod_("vise"));
        for extra in [kerosene, menyoo, vise] {
            b.downloads.ask(extra);
        }
        b.downloads.poll(false);
        b.downloads.stop(menyoo);
        assert_eq!(b.downloads.state(menyoo), State::Idle);
        b.downloads.stop(kerosene);
        let (id, result) = next(&mut b.downloads, false);
        assert_eq!(id, "kerosene");
        assert!(matches!(result, Err(Error::Fetch(Failed::Stopped))));
        b.end.send(Ok(())).unwrap();
        assert!(matches!(next(&mut b.downloads, false), ("vise", Ok(()))));
        assert_eq!(b.put.try_iter().collect::<Vec<_>>(), ["vise"]);
    }

    #[test]
    fn what_fails_does_not_hold_the_rest() {
        let mut b = bench();
        b.downloads.ask(mod_("kerosene"));
        b.downloads.ask(mod_("menyoo"));
        b.downloads.poll(false);
        b.end.send(Err(Failed::Page(404))).unwrap();
        let (id, result) = next(&mut b.downloads, false);
        assert_eq!(id, "kerosene");
        assert!(matches!(result, Err(Error::Fetch(Failed::Page(404)))));
        b.end.send(Ok(())).unwrap();
        assert!(matches!(next(&mut b.downloads, false), ("menyoo", Ok(()))));
    }

    #[test]
    fn nothing_is_put_in_under_a_game_that_runs() {
        let mut b = bench();
        let kerosene = mod_("kerosene");
        b.downloads.ask(kerosene);
        b.downloads.poll(true);
        b.end.send(Ok(())).unwrap();
        until(&mut b.downloads, true, kerosene, State::Brought);
        for _ in 0..20 {
            assert!(b.downloads.poll(true).is_none());
        }
        assert!(b.put.try_recv().is_err());
        assert!(matches!(
            next(&mut b.downloads, false),
            ("kerosene", Ok(()))
        ));
        assert_eq!(b.put.try_recv(), Ok("kerosene"));
    }

    /// A screen with no window: what it draws, and a hand on its buttons.
    struct Screen {
        ctx: egui::Context,
        size: egui::Vec2,
    }

    impl Screen {
        fn new(size: egui::Vec2) -> Self {
            i18n::set(i18n::Lang::Es);
            let ctx = egui::Context::default();
            theme::apply(&ctx);
            Self { ctx, size }
        }

        /// The texts of a frame of `draw` that hears `events`, and where.
        fn frame(
            &self,
            events: Vec<egui::Event>,
            draw: &mut dyn FnMut(&egui::Context),
        ) -> Vec<(String, Pos2)> {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                events,
                ..Default::default()
            };
            texts(&self.ctx.run(input, |ctx| draw(ctx)).shapes)
        }

        /// Clicks the first `label` there is.
        fn click(&self, label: &str, draw: &mut dyn FnMut(&egui::Context)) {
            self.frame(vec![], draw);
            let texts = self.frame(vec![], draw);
            let at = texts.iter().find(|(text, _)| text == label);
            let at = at.unwrap_or_else(|| panic!("no {label:?} in {texts:?}")).1;
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            self.frame(vec![egui::Event::PointerMoved(at), button(true)], draw);
            self.frame(vec![button(false)], draw);
        }
    }

    /// What a click on `label` in the row of `extra` asks for.
    fn click(extra: &'static Extra, how: &How, label: &str) -> Option<Ask> {
        let mut asked = None;
        Screen::new(vec2(900.0, 400.0)).click(label, &mut |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                asked = asked.or(row(ui, true, extra, how));
            });
        });
        asked
    }

    /// The texts of the row of `extra`.
    fn said(extra: &'static Extra, how: &How) -> Vec<String> {
        let texts = Screen::new(vec2(900.0, 400.0)).frame(vec![], &mut |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                row(ui, true, extra, how);
            });
        });
        texts.into_iter().map(|(text, _)| text).collect()
    }

    /// The texts drawn, and the middle of each.
    fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, Pos2)> {
        fn each(shape: &egui::Shape, out: &mut Vec<(String, Pos2)>) {
            match shape {
                egui::Shape::Text(text) => {
                    let rect = text.visual_bounding_rect();
                    out.push((text.galley.text().to_owned(), rect.center()));
                }
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| each(shape, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        shapes
            .iter()
            .for_each(|clipped| each(&clipped.shape, &mut out));
        out
    }

    fn how(state: State, installed: Option<Installed>) -> How {
        How {
            state,
            installed,
            playing: false,
            free: true,
            at_odds: Vec::new(),
        }
    }

    fn there(on: bool, current: bool) -> Option<Installed> {
        Some(Installed {
            version: "0.1".into(),
            on,
            current,
        })
    }

    #[test]
    fn one_that_is_not_here_is_offered_with_its_size() {
        let asked = click(
            mod_("kerosene"),
            &how(State::Idle, None),
            "Descargar (6 MB)",
        );
        assert_eq!(asked, Some(Ask::Bring));
    }

    #[test]
    fn one_that_comes_can_be_stopped() {
        let kerosene = mod_("kerosene");
        assert_eq!(
            click(kerosene, &how(State::Bringing(1 << 20), None), "Cancelar"),
            Some(Ask::Stop)
        );
        assert_eq!(
            click(kerosene, &how(State::Waiting, None), "Cancelar"),
            Some(Ask::Stop)
        );
    }

    #[test]
    fn one_that_is_here_can_go_and_be_renewed() {
        let kerosene = mod_("kerosene");
        assert_eq!(
            click(kerosene, &how(State::Idle, there(true, true)), "Quitar"),
            Some(Ask::Remove)
        );
        let old = how(State::Idle, there(true, false));
        assert_eq!(click(kerosene, &old, "Actualizar (6 MB)"), Some(Ask::Bring));
    }

    #[test]
    fn one_that_is_an_engine_has_a_button_to_play() {
        let coop = mod_("coop-amd");
        let mut here = how(State::Idle, there(true, true));
        assert_eq!(click(coop, &here, "Jugar"), Some(Ask::Play));
        // Not over a game that runs; and with it, it says so.
        here.free = false;
        assert_eq!(click(coop, &here, "Jugar"), None);
        here.playing = true;
        assert_eq!(click(coop, &here, "En juego"), None);
    }

    #[test]
    fn one_that_may_crash_with_another_says_so() {
        let seen: Seen = [("kerosene", true), ("menyoo", false), ("vise", true)]
            .map(|(id, on)| (id, there(on, true).unwrap()))
            .into();
        assert_eq!(at_odds(mod_("vise"), &seen), ["Kerosene"]);
        assert_eq!(at_odds(mod_("kerosene"), &seen), ["VISE"]);
        // Off, it crashes with none.
        assert!(at_odds(mod_("menyoo"), &seen).is_empty());
        let mut with = how(State::Idle, there(true, true));
        with.at_odds = at_odds(mod_("vise"), &seen);
        let line = "Encendido a la vez que Kerosene: juntos pueden cerrar el juego. Si pasa, \
                    apaga uno.";
        let said = said(mod_("vise"), &with);
        assert!(said.iter().any(|text| text.contains(line)), "{said:?}");
    }

    #[test]
    fn nothing_is_changed_under_a_game_that_runs() {
        let mut playing = how(State::Idle, there(true, true));
        playing.free = false;
        assert_eq!(click(mod_("kerosene"), &playing, "Quitar"), None);
    }

    /// The page itself, as a player uses it.
    #[test]
    #[ignore = "downloads Kerosene (6 MB) off its author's page"]
    fn the_page_downloads_a_mod_and_takes_it_out() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("hyper30x.toml");
        let here = dir.path().display();
        let text = format!(
            "[paths]\ncache_dir = '{here}'\ndata_dir = '{here}'\n\n\
             [lanzador]\nidioma = \"es\"\nmotor = \"larp-amd\"\n"
        );
        std::fs::write(&config, text).unwrap();
        // SAFETY: an ignored test, run by itself.
        unsafe { std::env::set_var("HYPER30X_CONFIG", &config) };
        let screen = Screen::new(vec2(1100.0, 1400.0));
        let mut launcher = Launcher::new(&screen.ctx, false);
        launcher.page = super::super::Page::Mods;
        let mut draw = |ctx: &egui::Context| {
            launcher.poll_extras();
            launcher.desktop(ctx);
        };
        let said = |draw: &mut dyn FnMut(&egui::Context), want: &str| {
            let start = Instant::now();
            loop {
                let texts = screen.frame(vec![], draw);
                if texts.iter().any(|(text, _)| text == want) {
                    return;
                }
                assert!(
                    start.elapsed() < Duration::from_secs(60),
                    "no {want:?} in {texts:?}"
                );
                std::thread::sleep(Duration::from_millis(50));
            }
        };
        let mods = engines::root().unwrap().join("mods");
        screen.click("Descargar (6 MB)", &mut draw);
        said(&mut draw, "Cancelar");
        said(&mut draw, "Kerosene ya está instalado.");
        assert!(mods.join("Kerosene.asi").is_file());
        assert!(!dir.path().join("descargas/kerosene").exists());
        screen.click("Quitar", &mut draw);
        said(&mut draw, "Kerosene quitado.");
        said(&mut draw, "Descargar (6 MB)");
        assert!(!mods.exists());
    }

    #[test]
    fn a_failure_is_told_in_words() {
        let told = |error: Error| why(&error);
        assert_eq!(
            told(Error::Fetch(Failed::Page(404))),
            "su página respondió 404"
        );
        for error in [
            Error::Fetch(Failed::Net(12_007)),
            Error::Fetch(Failed::Changed),
            Error::Zip(Broken::NotAZip),
            Error::Zip(Broken::Damaged("x.dll".into())),
            Error::Disk(std::io::Error::other("lleno")),
        ] {
            assert!(!told(error).is_empty());
        }
    }

    #[test]
    fn sizes_are_told_in_whole_megabytes() {
        assert_eq!(megabytes(276_016_170), "276 MB");
        assert_eq!(megabytes(5_883_760), "6 MB");
        assert_eq!(megabytes(39_184), "1 MB");
    }
}
