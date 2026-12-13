//! How far the PC ports of the game have come, as PortWatch VI
//! (<https://portwatch-vi.xyz>) shows them: the scores of PortWatch Lab, which
//! come from the players who try each port on their own PC, read every 30
//! minutes, the last copy kept for when there is no connection. A port's
//! score is the site's; which ones count, and in what order, follows the rule
//! of its race. Hyper30X is not among them: its own progress is
//! [`crate::our_engine`]'s.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use serde_json::Value;

use crate::fetch::{self, Failed};

pub const SITE: &str = "https://portwatch-vi.xyz/";
/// The Lab's scores, written again about every 15 minutes.
const LAB: &str = "https://portwatch-vi.xyz/data/community.json";
/// The site's own file: the news, and the ports taken off the internet.
const TRACKER: &str = "https://portwatch-vi.xyz/data/tracker.json";
/// The most a file is let to be (they are a third of a megabyte and one).
const LIMIT: usize = 8 << 20;
/// How often it is read.
pub const EVERY: Duration = Duration::from_secs(30 * 60);
/// How long after a failure it is tried again.
const AGAIN: Duration = Duration::from_secs(5 * 60);
/// The players a port needs in one of its modes to count in the race.
pub const ENOUGH: u64 = 25;

/// How far a port gets, and the score that is worth alone. From being
/// playable on, the score is how well it plays: its frames a second (28
/// points), how near its picture is to the console's (28) and the memory it
/// asks for (14).
pub const STEPS: [(&str, f32); 7] = [
    ("Preparativos", 0.0),
    ("Arranca", 6.0),
    ("Primera imagen", 12.0),
    ("Menú", 18.0),
    ("En el mundo", 24.0),
    ("Jugable", 30.0),
    ("Completo", 100.0),
];

/// A port of the race, in the mode (with or without ray tracing) it does
/// best in.
#[derive(Clone, Debug, PartialEq)]
pub struct Port {
    pub name: String,
    /// `owner/name` where its source is, when it is public.
    pub repo: String,
    pub score: f32,
    /// How far it gets, in [`STEPS`].
    pub reached: usize,
    /// With ray tracing on.
    pub rays: bool,
    /// The players who tried it in that mode.
    pub testers: u64,
    pub fps: f32,
    /// How near its picture is to the console's, from 0 to 1.
    pub picture: f32,
    /// The card's memory and the PC's it needs, in GB; 0 when not known.
    pub video: f32,
    pub memory: f32,
    /// The makes of card it runs well on, by those players.
    pub cards: Vec<&'static str>,
}

/// Something that happened, as the site tells it (in English).
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub date: String,
    pub text: String,
}

/// What the site says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    /// The ports that count, the best first; never none.
    pub ports: Vec<Port>,
    /// The players who have tried any.
    pub testers: u64,
    pub news: Vec<Told>,
}

impl Board {
    /// The port whose source is at `repo`, and its place, from 1.
    pub fn of(&self, repo: &str) -> Option<(usize, &Port)> {
        let mut places = (1..).zip(&self.ports);
        places.find(|(_, port)| port.repo.eq_ignore_ascii_case(repo))
    }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().trim().to_owned()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn number(value: &Value) -> f32 {
    value.as_f64().unwrap_or(0.0) as f32
}

/// A port in one of its modes, `on` or `off` (ray tracing): the port's own
/// entry is the one of the mode it does best in, the other's is in `modes`.
fn mode<'a>(port: &'a Value, name: &str) -> Option<&'a Value> {
    let other = &port["modes"][name];
    if port["rt"] == name {
        return Some(port).filter(|one| one["lab"].is_object());
    }
    Some(other).filter(|one| one["lab"].is_object())
}

/// The players who tried that mode.
fn testers(port: &Value, name: &str) -> u64 {
    let of_mode = port["modes"][name]["testers"].as_u64();
    let whole = || {
        (port["rt"] == name)
            .then(|| port["testers"].as_u64())
            .flatten()
    };
    of_mode.or_else(whole).unwrap_or(0)
}

/// Whether a mode counts in the race: enough players, and, once playable,
/// each part of its score measured.
fn counts(port: &Value, name: &str, one: &Value) -> bool {
    let measured = |part: &str, fields: &[&str]| {
        fields.iter().any(|field| one["gta"][*field].is_number()) || one["need"][part] == 0
    };
    testers(port, name) >= ENOUGH
        && (one["lab"]["playable"] != true
            || measured("perf", &["fps"])
                && measured("render", &["render"])
                && measured("memory", &["vramGb", "ramGb"]))
}

/// The makes of card `port` runs well on: five reports or more, and half the
/// frames or more of the make it runs best on, without ray tracing first.
fn cards(port: &Value) -> Vec<&'static str> {
    let frames = |name: &str, make: &str| {
        let of = &mode(port, name)?["byVendor"][make];
        of["fps"]
            .as_f64()
            .filter(|_| of["reports"].as_u64() >= Some(5))
    };
    const MAKES: [&str; 3] = ["AMD", "NVIDIA", "Intel"];
    MAKES
        .into_iter()
        .filter(|make| {
            let Some((name, fps)) = ["off", "on"]
                .into_iter()
                .find_map(|name| Some((name, frames(name, make)?)))
            else {
                return false;
            };
            let best = MAKES.iter().filter_map(|other| frames(name, other));
            fps >= 0.5 * best.fold(0.0, f64::max)
        })
        .collect()
}

/// `port` in the mode that counts and does best, if any does.
fn raced(port: &Value) -> Option<Port> {
    let name = text(&port["name"]);
    let modes = ["on", "off"].into_iter().filter_map(|rays| {
        let one = mode(port, rays).filter(|one| counts(port, rays, one))?;
        let (lab, game) = (&one["lab"], &one["gta"]);
        let reached = [
            "groundwork",
            "loads",
            "boots",
            "menu",
            "world",
            "playable",
            "complete",
        ]
        .iter()
        .position(|step| lab["reached"] == *step)?;
        Some(Port {
            name: name.clone(),
            repo: text(&port["repo"]),
            score: lab["score"].as_f64()?.clamp(0.0, 100.0) as f32,
            reached,
            rays: rays == "on",
            testers: testers(port, rays),
            fps: number(&game["fps"]),
            picture: number(&game["render"]).clamp(0.0, 1.0),
            video: number(&game["vramGb"]),
            memory: number(&game["ramGb"]),
            cards: cards(port),
        })
    });
    modes
        .filter(|port| !port.name.is_empty())
        .reduce(|a, b| if first(&b, &a).is_lt() { b } else { a })
}

/// The order of the race: the best score, then the most players.
fn first(a: &Port, b: &Port) -> std::cmp::Ordering {
    let score = b.score.total_cmp(&a.score);
    score.then(b.testers.cmp(&a.testers))
}

/// What `json`, the two files in one ([`join`]), says; `None` when it is not
/// that, or no port counts.
pub fn read(json: &str) -> Option<Board> {
    let all: Value = serde_json::from_str(json).ok()?;
    let (lab, site) = (&all["lab"], &all["site"]);
    let gone = list(&site["nukedBuilds"]);
    let mut ports: Vec<Port> = lab["builds"]
        .as_object()?
        .iter()
        .filter(|(id, port)| {
            let open = port["status"].as_str().unwrap_or("testing") == "testing";
            open && !gone.iter().any(|one| one["lab"] == id.as_str())
        })
        .filter_map(|(_, port)| raced(port))
        .collect();
    if ports.is_empty() {
        return None;
    }
    ports.sort_by(first);
    Some(Board {
        ports,
        testers: lab["totals"]["testers"].as_u64().unwrap_or(0),
        news: list(&site["news"])
            .iter()
            .map(|one| Told {
                date: text(&one["date"]),
                text: text(&one["title"]),
            })
            .filter(|one| !one.text.is_empty())
            .collect(),
    })
}

/// The Lab's file and the site's in one, to be kept as one copy; without the
/// site's, or with another page in its place, there are only no news.
fn join(lab: &str, site: Option<&str>) -> String {
    let site = site.filter(|site| serde_json::from_str::<Value>(site).is_ok());
    format!(r#"{{"lab":{lab},"site":{}}}"#, site.unwrap_or("null"))
}

type Take = dyn Fn() -> Result<String, Failed> + Send + Sync;

/// The site's two files, in one. Without the second it still has the race.
fn take() -> Result<String, Failed> {
    let lab = fetch::text(LAB, LIMIT)?;
    Ok(join(&lab, fetch::text(TRACKER, LIMIT).ok().as_deref()))
}

/// The site, kept up to date.
pub struct Watch {
    take: Arc<Take>,
    /// The last copy, on the disk.
    file: PathBuf,
    board: Option<Board>,
    /// When the copy on show was taken.
    taken: Option<SystemTime>,
    coming: Option<JoinHandle<Result<String, Failed>>>,
    /// When it last failed, and why.
    failed: Option<(SystemTime, Failed)>,
}

impl Watch {
    /// The site's race, its copy kept in `data_dir`.
    pub fn new(data_dir: &Path) -> Self {
        Self::with(data_dir.join("progreso.json"), take)
    }

    fn with(
        file: PathBuf,
        take: impl Fn() -> Result<String, Failed> + Send + Sync + 'static,
    ) -> Self {
        let board = std::fs::read_to_string(&file)
            .ok()
            .and_then(|json| read(&json));
        let taken = board
            .as_ref()
            .and_then(|_| std::fs::metadata(&file).ok()?.modified().ok());
        Self {
            take: Arc::new(take),
            file,
            board,
            taken,
            coming: None,
            failed: None,
        }
    }

    pub fn board(&self) -> Option<&Board> {
        self.board.as_ref()
    }

    /// When what is on show was taken.
    pub fn taken(&self) -> Option<SystemTime> {
        self.taken
    }

    /// Why it could not be brought up to date, if the last try failed.
    pub fn failed(&self) -> Option<&Failed> {
        self.failed.as_ref().map(|(_, why)| why)
    }

    pub fn coming(&self) -> bool {
        self.coming.is_some()
    }

    /// Reads it now, whenever it was last.
    pub fn ask(&mut self) {
        if self.coming.is_none() {
            let take = self.take.clone();
            self.coming = Some(std::thread::spawn(move || take()));
        }
    }

    /// How long from `now` until it is to be read again.
    pub fn due(&self, now: SystemTime) -> Duration {
        let left = |since: SystemTime, every: Duration| {
            // A clock put back does not leave it waiting for ever.
            now.duration_since(since)
                .map_or(Duration::ZERO, |gone| every.saturating_sub(gone))
        };
        let next = self.taken.map_or(Duration::ZERO, |at| left(at, EVERY));
        let again = self
            .failed
            .as_ref()
            .map_or(Duration::ZERO, |(at, _)| left(*at, AGAIN));
        next.max(again)
    }

    /// Takes what came, and reads it again when it is time.
    pub fn poll(&mut self, now: SystemTime) {
        if self.coming.as_ref().is_some_and(JoinHandle::is_finished)
            && let Some(thread) = self.coming.take()
        {
            let came = thread
                .join()
                .unwrap_or_else(|_| Err(std::io::Error::other("el hilo se cortó").into()));
            match came.and_then(|json| read(&json).map(|b| (json, b)).ok_or(Failed::Changed)) {
                Ok((json, board)) => {
                    // Without the copy it is only read sooner next time.
                    let _ = std::fs::write(&self.file, json);
                    self.board = Some(board);
                    self.taken = Some(now);
                    self.failed = None;
                }
                Err(why) => self.failed = Some((now, why)),
            }
        }
        if self.coming.is_none() && self.due(now).is_zero() {
            self.ask();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Ports as the Lab writes them: one that does best without rays, one
    /// with too few players, one half measured, one closed, one taken down,
    /// and one that does not get to be playable.
    const LAB_FILE: &str = r#"{
        "totals": {"testers": 4889},
        "builds": {
            "uno": {"name": "Uno", "repo": "alguien/uno", "status": "testing", "rt": "off",
                "testers": 60, "gta": {"fps": 33.2, "render": 0.78, "vramGb": 8, "ramGb": 11},
                "lab": {"score": 93.8, "reached": "playable", "playable": true},
                "byVendor": {"NVIDIA": {"reports": 264, "fps": 33.8}, "AMD": {"reports": 3, "fps": 28}},
                "modes": {
                    "off": {"testers": 34},
                    "on": {"testers": 26, "gta": {"fps": 27, "render": 0.9, "vramGb": 11, "ramGb": 12},
                        "lab": {"score": 91.5, "reached": "playable", "playable": true}}}},
            "dos": {"name": "Dos", "repo": "alguien/dos", "rt": "on", "testers": 45,
                "gta": {"fps": 27.4, "render": 0.8, "vramGb": 11, "ramGb": 12},
                "lab": {"score": 95, "reached": "playable", "playable": true},
                "byVendor": {"AMD": {"reports": 20, "fps": 30}, "NVIDIA": {"reports": 9, "fps": 12}},
                "modes": {
                    "on": {"testers": 24},
                    "off": {"testers": 30, "gta": {"fps": 28, "render": 0.7, "ramGb": 12},
                        "byVendor": {"AMD": {"reports": 12, "fps": 28}, "Intel": {"reports": 6, "fps": 15}},
                        "lab": {"score": 88.1, "reached": "playable", "playable": true}}}},
            "tres": {"name": "Tres", "rt": "off", "testers": 80, "need": {"perf": 2, "render": 0},
                "gta": {"vramGb": 8},
                "lab": {"score": 97, "reached": "playable", "playable": true}},
            "cuatro": {"name": "Cuatro", "status": "retired", "rt": "off", "testers": 900,
                "gta": {"fps": 60, "render": 1, "vramGb": 8},
                "lab": {"score": 99, "reached": "playable", "playable": true}},
            "cinco": {"name": "Cinco", "rt": "off", "testers": 900,
                "gta": {"fps": 60, "render": 1, "vramGb": 8},
                "lab": {"score": 99, "reached": "playable", "playable": true}},
            "seis": {"name": "Seis", "repo": null, "rt": "on", "testers": 40, "gta": {},
                "lab": {"score": 12, "reached": "boots", "playable": false}}
        }}"#;
    const SITE_FILE: &str = r#"{
        "nukedBuilds": [{"lab": "cinco"}, {"effort": "otro"}],
        "news": [{"date": "2026-12-12", "title": "Algo pasó"}, {"date": "2026-12-11"}]}"#;

    fn both() -> String {
        join(LAB_FILE, Some(SITE_FILE))
    }

    #[test]
    fn the_race_is_the_sites() {
        let board = read(&both()).unwrap();
        let race: Vec<_> = board
            .ports
            .iter()
            .map(|p| (p.name.as_str(), p.score, p.rays, p.testers))
            .collect();
        assert_eq!(
            race,
            [
                ("Uno", 93.8, false, 34),
                // Not its 95: 24 players are one short.
                ("Dos", 88.1, false, 30),
                ("Seis", 12.0, true, 40),
            ]
        );
        assert_eq!((board.testers, board.news.len()), (4889, 1));
    }

    #[test]
    fn a_port_tells_how_it_plays() {
        let board = read(&both()).unwrap();
        let uno = &board.ports[0];
        assert_eq!((uno.fps, uno.picture), (33.2, 0.78));
        assert_eq!((uno.video, uno.memory), (8.0, 11.0));
        assert_eq!(STEPS[uno.reached].0, "Jugable");
        // Three reports say nothing of a make of card.
        assert_eq!(uno.cards, ["NVIDIA"]);
        // Each make in its mode without rays first; under half the frames of
        // the best is not running well.
        assert_eq!(board.ports[1].cards, ["AMD", "Intel"]);
        assert_eq!(board.ports[1].video, 0.0);
        assert_eq!(STEPS[board.ports[2].reached], ("Primera imagen", 12.0));
    }

    #[test]
    fn a_port_is_found_by_its_source() {
        let board = read(&both()).unwrap();
        let (place, port) = board.of("Alguien/Dos").unwrap();
        assert_eq!((place, port.name.as_str()), (2, "Dos"));
        assert_eq!(board.of("nadie/nada"), None);
    }

    #[test]
    fn what_is_not_the_labs_file_is_none() {
        let odd = r#"{"builds": {"x": {"name": "X", "testers": "muchos"}}}"#;
        for lab in ["", "<html>", "[]", "{}", r#"{"builds": {}}"#, odd] {
            assert_eq!(read(&join(lab, None)), None, "{lab}");
        }
        // A copy of before, of the site's file alone.
        assert_eq!(read(r#"{"efforts": [{"name": "Viejo"}]}"#), None);
        // Without the site's there are no news, and nothing is taken out.
        for site in [None, Some("<html>")] {
            let board = read(&join(LAB_FILE, site)).unwrap();
            assert_eq!(board.ports[0].name, "Cinco");
            assert!(board.news.is_empty());
        }
    }

    /// Polls until what is coming has come.
    fn came(watch: &mut Watch, now: SystemTime) {
        let thread = watch.coming.as_ref().expect("nothing asked");
        while !thread.is_finished() {
            std::thread::yield_now();
        }
        watch.poll(now);
    }

    #[test]
    fn it_is_read_every_half_hour() {
        let dir = tempfile::tempdir().unwrap();
        let reads = Arc::new(AtomicUsize::new(0));
        let (counted, file) = (reads.clone(), dir.path().join("p.json"));
        let take = move || {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(both())
        };
        let start = SystemTime::now();
        let mut watch = Watch::with(file.clone(), take.clone());
        assert!(watch.board().is_none());
        watch.poll(start);
        came(&mut watch, start);
        assert_eq!(watch.board().unwrap().ports[0].score, 93.8);
        assert_eq!(watch.due(start), EVERY);
        watch.poll(start + EVERY - Duration::from_secs(1));
        assert!(!watch.coming());
        watch.poll(start + EVERY);
        came(&mut watch, start + EVERY);
        assert_eq!(reads.load(Ordering::SeqCst), 2);
        // Opened again soon after: its copy is there, and is not old.
        let mut again = Watch::with(file, take);
        assert_eq!(again.board(), watch.board());
        again.poll(SystemTime::now());
        assert!(!again.coming());
    }

    #[test]
    fn without_a_connection_the_last_copy_stays_and_it_is_tried_again() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("p.json");
        std::fs::write(&file, both()).unwrap();
        let mut watch = Watch::with(file, || Err(Failed::Net(12_007)));
        let later = SystemTime::now() + EVERY * 2;
        watch.poll(later);
        came(&mut watch, later);
        assert!(matches!(watch.failed(), Some(Failed::Net(12_007))));
        assert_eq!(watch.board().unwrap().ports[0].score, 93.8);
        assert_eq!(watch.due(later), AGAIN);
        // Asked for by hand, it does not wait.
        watch.ask();
        assert!(watch.coming());
    }

    #[test]
    fn another_page_does_not_take_its_place() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("p.json");
        std::fs::write(&file, both()).unwrap();
        let mut watch = Watch::with(file.clone(), || Ok("<html>Inicia sesión</html>".to_owned()));
        let now = SystemTime::now();
        watch.ask();
        came(&mut watch, now);
        assert!(matches!(watch.failed(), Some(Failed::Changed)));
        assert_eq!(watch.board().unwrap().ports[0].score, 93.8);
        assert_eq!(std::fs::read_to_string(file).unwrap(), both());
    }

    #[test]
    #[ignore = "reads the site"]
    fn the_site_is_read() {
        let board = read(&take().unwrap()).unwrap();
        for (place, port) in (1..).zip(&board.ports) {
            println!("{place} {port:?}");
        }
        println!("{} players, {} news", board.testers, board.news.len());
        assert!(board.ports[0].score > 90.0 && !board.news.is_empty());
    }
}
