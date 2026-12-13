//! How far the PC ports of the game have come, as PortWatch VI
//! (<https://portwatch-vi.xyz>) follows them: its public tracker, read every
//! 30 minutes, its last copy kept for when there is no connection. Each
//! port's score is worked out by the rule the site publishes, and Hyper30X's
//! own, which the site does not follow, by the same rule from what has been
//! measured of it.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use serde_json::Value;

use crate::fetch::{self, Failed};

pub const SITE: &str = "https://portwatch-vi.xyz/";
const TRACKER: &str = "https://portwatch-vi.xyz/data/tracker.json";
/// The most a tracker is let to be (it is a quarter of this one's megabyte).
const LIMIT: usize = 8 << 20;
/// How often it is read.
pub const EVERY: Duration = Duration::from_secs(30 * 60);
/// How long after a failure it is tried again.
const AGAIN: Duration = Duration::from_secs(5 * 60);

/// How far a port gets, and the score that is worth alone.
pub const STEPS: [(&str, f32); 7] = [
    ("Preparativos", 0.0),
    ("Arranca", 10.0),
    ("Primera imagen", 20.0),
    ("Menú", 30.0),
    ("En el mundo", 40.0),
    ("Jugable", 50.0),
    ("Completo", 100.0),
];
const PLAYABLE: usize = 5;
const COMPLETE: usize = 6;

/// How well a port that can be played plays, each from 0 to 1: what the
/// second half of its score is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Play {
    pub story: f64,
    pub picture: f64,
    pub fps: f64,
    pub stability: f64,
}

impl Play {
    /// What each adds, of a whole of 1, in the order they are told.
    pub fn parts(&self) -> [(&'static str, f64, f64); 4] {
        let whole = |v: f64| v.clamp(0.0, 1.0);
        [
            ("Historia", whole(self.story), 0.35),
            ("Imagen", whole(self.picture), 0.25),
            ("Rendimiento", whole(self.fps / 30.0), 0.2),
            ("Estabilidad", whole(self.stability), 0.2),
        ]
    }

    /// The score of a port that plays like this.
    pub fn score(&self) -> f32 {
        let quality: f64 = self.parts().iter().map(|(_, v, weight)| v * weight).sum();
        tenth(50.0 + 50.0 * quality)
    }
}

/// Hyper30X, by the same rule: the prologue played through and the first
/// missions begun, the picture of its base but for small faults, the frames
/// a second Hyper AMD holds in the streets (32 at Series S, on a Ryzen 9
/// 5950X with an RX 6950 XT: docs/rendimiento.md), and a crash now and then.
pub const HYPER: Play = Play {
    story: 0.1,
    picture: 0.75,
    fps: 30.0,
    stability: 0.55,
};

/// A port of the tracker.
#[derive(Clone, Debug, PartialEq)]
pub struct Port {
    pub name: String,
    /// The cards it is made for, as the site names them.
    pub cards: Vec<String>,
    pub score: f32,
    /// How far it gets, in [`STEPS`].
    pub reached: usize,
    pub fps: f32,
    stars: u64,
}

/// A day of the race: the best score, and the mean of the best three.
#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    pub date: String,
    pub best: f32,
    pub three: f32,
}

/// Something that happened, as the site tells it (in English).
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub date: String,
    pub text: String,
}

/// What the tracker says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    /// When the site was last brought up to date (its own clock, UTC).
    pub updated: String,
    /// The ports that count, the best first.
    pub ports: Vec<Port>,
    pub three: f32,
    pub days: Vec<Day>,
    pub news: Vec<Told>,
    pub changes: Vec<Told>,
}

impl Board {
    /// How near the best of them is, from 0 to 100.
    pub fn best(&self) -> f32 {
        self.ports.first().map_or(0.0, |port| port.score)
    }

    /// The place a score would have among them, from 1.
    pub fn place(&self, score: f32) -> usize {
        1 + self.ports.iter().filter(|port| port.score > score).count()
    }

    /// How much the best has gone up since `days` of the race ago.
    pub fn gained(&self, days: usize) -> Option<f32> {
        let before = self.days.iter().rev().nth(days)?;
        Some(tenth(f64::from(self.best() - before.best)))
    }
}

fn tenth(score: f64) -> f32 {
    ((score * 10.0).round() / 10.0) as f32
}

/// A part from 0 to 1, whatever is there.
fn part(value: &Value) -> f64 {
    match value {
        Value::Bool(yes) => f64::from(u8::from(*yes)),
        value => value.as_f64().unwrap_or(0.0).clamp(0.0, 1.0),
    }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().trim().to_owned()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// A port's score by the site's rule, and how far it gets.
fn score(port: &Value) -> (f32, usize) {
    let (ground, game) = (&port["groundwork"], &port["gta"]);
    let done: f64 = [
        ("loader", 0.2),
        ("shaders", 0.28),
        ("graphics", 0.32),
        ("proven", 0.2),
    ]
    .iter()
    .map(|(key, weight)| weight * part(&ground[*key]))
    .sum();
    let (mut score, mut reached) = (f64::from(STEPS[1].1) * done, 0);
    for (i, key) in ["loads", "boots", "menu", "world", "playable"]
        .iter()
        .enumerate()
    {
        let (got, at) = (part(&game[*key]), f64::from(STEPS[i + 1].1));
        if got < 1.0 {
            score += got * (at - score);
            break;
        }
        (score, reached) = (at, i + 1);
    }
    if reached == PLAYABLE {
        let stability = match &game["stability"] {
            Value::String(word) => match word.as_str() {
                "often" => 0.25,
                "sometimes" => 0.55,
                "rarely" => 0.8,
                "stable" => 1.0,
                _ => 0.0,
            },
            value => part(value),
        };
        let play = Play {
            story: part(&game["story"]),
            picture: part(&game["render"]),
            fps: game["fps"].as_f64().unwrap_or(0.0),
            stability,
        };
        score = f64::from(play.score());
        if score >= 100.0 {
            reached = COMPLETE;
        }
    }
    if let Some(by_hand) = port["manualScore"].as_f64() {
        score = by_hand.clamp(0.0, 100.0);
    }
    (tenth(score), reached)
}

/// What `json`, the tracker, says; `None` when it is not one.
pub fn read(json: &str) -> Option<Board> {
    let all: Value = serde_json::from_str(json).ok()?;
    // Those taken off the internet do not count, but for the ones whose
    // score the site keeps.
    let counts = |port: &&Value| {
        let gone = &port["nuked"];
        gone.is_null() || gone == &Value::Bool(false) || gone["keepScore"] == Value::Bool(true)
    };
    let mut ports: Vec<Port> = all["efforts"]
        .as_array()?
        .iter()
        .filter(counts)
        .map(|port| {
            let (score, reached) = score(port);
            Port {
                name: text(&port["name"]),
                cards: list(&port["gpu"]).iter().map(text).collect(),
                score,
                reached,
                fps: port["gta"]["fps"].as_f64().unwrap_or(0.0) as f32,
                stars: port["stats"]["stars"].as_u64().unwrap_or(0),
            }
        })
        .filter(|port| !port.name.is_empty())
        .collect();
    if ports.is_empty() {
        return None;
    }
    ports.sort_by(|a, b| b.score.total_cmp(&a.score).then(b.stars.cmp(&a.stars)));
    let best = &ports[..ports.len().min(3)];
    let total: f64 = best.iter().map(|port| f64::from(port.score)).sum();
    let three = tenth(total / best.len() as f64);
    let told = |of: &Value, key: &str| {
        list(of)
            .iter()
            .map(|one| Told {
                date: text(&one["date"]),
                text: text(&one[key]),
            })
            .filter(|one| !one.text.is_empty())
            .collect()
    };
    Some(Board {
        updated: text(&all["updated"]),
        three,
        ports,
        days: list(&all["history"])
            .iter()
            .map(|day| Day {
                date: text(&day["date"]),
                best: day["leader"].as_f64().unwrap_or(0.0) as f32,
                three: day["top3"].as_f64().unwrap_or(0.0) as f32,
            })
            .collect(),
        news: told(&all["news"], "title"),
        changes: told(&all["changes"], "text"),
    })
}

type Take = dyn Fn() -> Result<String, Failed> + Send + Sync;

/// The tracker, kept up to date.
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
    /// The site's tracker, its copy kept in `data_dir`.
    pub fn new(data_dir: &Path) -> Self {
        Self::with(data_dir.join("progreso.json"), || {
            fetch::text(TRACKER, LIMIT)
        })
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

    const TRACKED: &str = r#"{
        "updated": "2026-12-12T18:17:26.077Z",
        "efforts": [
            {"name": "Uno", "gpu": ["AMD"], "stats": {"stars": 5},
             "gta": {"loads": 1, "boots": 1, "menu": 1, "world": 1, "playable": 1,
                     "story": 0.8, "render": 0.8, "fps": 22, "stability": 1}},
            {"name": "Dos", "gpu": null, "groundwork": {"loader": 1, "shaders": 0.5},
             "gta": {"loads": true, "boots": 0.5, "menu": false}},
            {"name": "Quitado", "nuked": {"date": "2026-12-01"},
             "gta": {"loads": 1, "boots": 1, "menu": 1, "world": 1, "playable": 1, "story": 1,
                     "render": 1, "fps": 60, "stability": "stable"}},
            {"name": "Guardado", "nuked": {"keepScore": true}, "manualScore": 61.04,
             "gta": {"loads": 0}},
            {"name": "Nada", "groundwork": {"loader": 1, "shaders": 0.5, "graphics": 0.25}}
        ],
        "history": [
            {"date": "2026-12-11", "leader": 90.1, "top3": 50},
            {"date": "2026-12-12", "leader": 91.3, "top3": 55.5}
        ],
        "news": [{"date": "2026-12-12", "title": "Algo pasó"}, {"date": "2026-12-11"}],
        "changes": [{"date": "2026-12-12", "text": "Uno sube"}]
    }"#;

    #[test]
    fn each_port_has_the_score_of_the_sites_rule() {
        let board = read(TRACKED).unwrap();
        let of = |name: &str| {
            let port = board.ports.iter().find(|p| p.name == name).unwrap();
            (port.score, port.reached)
        };
        // 50 + 50 * (0.8*0.35 + 0.8*0.25 + 22/30*0.2 + 0.2)
        assert_eq!(of("Uno"), (91.3, PLAYABLE));
        // Half way from the program running to its first picture.
        assert_eq!(of("Dos"), (15.0, 1));
        assert_eq!(of("Guardado"), (61.0, 0));
        // 10 * (0.2 + 0.14 + 0.08)
        assert_eq!(of("Nada"), (4.2, 0));
    }

    #[test]
    fn the_best_go_first_and_the_ones_taken_down_do_not_count() {
        let board = read(TRACKED).unwrap();
        let names: Vec<_> = board.ports.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Uno", "Guardado", "Dos", "Nada"]);
        assert_eq!(board.best(), 91.3);
        assert_eq!(board.three, 55.8);
        assert_eq!(board.ports[0].cards, ["AMD"]);
        assert!(board.ports[1].cards.is_empty());
        assert_eq!(board.gained(1), Some(1.2));
        assert_eq!(board.gained(9), None);
        assert_eq!(board.news.len(), 1);
        assert_eq!(board.changes[0].text, "Uno sube");
    }

    #[test]
    fn hyper_is_scored_as_the_rest() {
        let board = read(TRACKED).unwrap();
        // 50 + 50 * (0.1*0.35 + 0.75*0.25 + 30/30*0.2 + 0.55*0.2)
        assert_eq!(HYPER.score(), 76.6);
        assert_eq!(board.place(HYPER.score()), 2);
        assert_eq!(board.place(99.0), 1);
    }

    #[test]
    fn what_is_not_a_tracker_is_none() {
        for json in [
            "",
            "<html>",
            "[]",
            "{}",
            r#"{"efforts": []}"#,
            r#"{"efforts": 3}"#,
        ] {
            assert_eq!(read(json), None, "{json}");
        }
        // Fields that are not as expected count as nothing.
        let odd = r#"{"efforts": [{"name": "X", "gta": {"loads": "si", "fps": "muchos"}}]}"#;
        assert_eq!(read(odd).unwrap().ports[0].score, 0.0);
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
            Ok(TRACKED.to_owned())
        };
        let start = SystemTime::now();
        let mut watch = Watch::with(file.clone(), take.clone());
        assert!(watch.board().is_none());
        watch.poll(start);
        came(&mut watch, start);
        assert_eq!(watch.board().unwrap().best(), 91.3);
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
        std::fs::write(&file, TRACKED).unwrap();
        let mut watch = Watch::with(file, || Err(Failed::Net(12_007)));
        let later = SystemTime::now() + EVERY * 2;
        watch.poll(later);
        came(&mut watch, later);
        assert!(matches!(watch.failed(), Some(Failed::Net(12_007))));
        assert_eq!(watch.board().unwrap().best(), 91.3);
        assert_eq!(watch.due(later), AGAIN);
        // Asked for by hand, it does not wait.
        watch.ask();
        assert!(watch.coming());
    }

    #[test]
    fn a_page_that_is_not_the_tracker_does_not_take_its_place() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("p.json");
        std::fs::write(&file, TRACKED).unwrap();
        let mut watch = Watch::with(file.clone(), || Ok("<html>Inicia sesión</html>".to_owned()));
        let now = SystemTime::now();
        watch.ask();
        came(&mut watch, now);
        assert!(matches!(watch.failed(), Some(Failed::Changed)));
        assert_eq!(watch.board().unwrap().best(), 91.3);
        assert_eq!(std::fs::read_to_string(file).unwrap(), TRACKED);
    }

    #[test]
    #[ignore = "reads the site"]
    fn the_site_is_read() {
        let board = read(&fetch::text(TRACKER, LIMIT).unwrap()).unwrap();
        println!("{} {:.1} {:.1}", board.updated, board.best(), board.three);
        let today = board.days.last().unwrap();
        assert_eq!((board.best(), board.three), (today.best, today.three));
    }
}
