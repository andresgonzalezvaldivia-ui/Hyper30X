//! The milestones of Hyper30X: six per game, 100 points in all, earned by
//! playing, preparing and capturing, counted by the launcher (the Xbox
//! achievements come from Xbox Live, which Hyper30X does not reach).

use super::notices::{Notice, NoticeKind};
use super::{Console, Earned, Game};
use crate::gui::i18n::{tr, trf};

/// What earns a milestone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// A session played.
    Played,
    /// The game prepared by this Hyper30X.
    Prepared,
    /// A capture taken.
    Captured,
    /// This many seconds played in all.
    Seconds(u64),
    /// One session this many seconds long.
    Session(u64),
}

/// A milestone: its key in `consola.toml`, its texts (in Spanish, shown
/// through `tr`), and its points.
#[derive(Debug, PartialEq, Eq)]
pub struct Milestone {
    pub id: &'static str,
    pub name: &'static str,
    pub detail: &'static str,
    pub points: u32,
    pub goal: Goal,
}

pub const MILESTONES: [Milestone; 6] = [
    Milestone {
        id: "primera_partida",
        name: "Primera partida",
        detail: "Juega por primera vez",
        points: 10,
        goal: Goal::Played,
    },
    Milestone {
        id: "preparado",
        name: "Juego preparado",
        detail: "Prepara sus shaders",
        points: 10,
        goal: Goal::Prepared,
    },
    Milestone {
        id: "primera_captura",
        name: "Primera captura",
        detail: "Haz una captura",
        points: 10,
        goal: Goal::Captured,
    },
    Milestone {
        id: "diez_horas",
        name: "Diez horas",
        detail: "Juega 10 horas",
        points: 20,
        goal: Goal::Seconds(36_000),
    },
    Milestone {
        id: "maraton",
        name: "Maratón",
        detail: "Una sesión de 3 horas",
        points: 20,
        goal: Goal::Session(10_800),
    },
    Milestone {
        id: "cincuenta_horas",
        name: "Cincuenta horas",
        detail: "Juega 50 horas",
        points: 30,
        goal: Goal::Seconds(180_000),
    },
];

/// How far a game is from a milestone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// Earned, at this time (seconds since 1970).
    Earned(u64),
    /// On the way: so much of the goal done.
    Toward {
        done: u64,
        goal: u64,
    },
    Pending,
}

/// How far the game `title_id` is from `milestone`.
pub fn progress(
    console: &Console,
    title_id: u32,
    milestone: &Milestone,
    prepared: bool,
) -> Progress {
    if let Some(earned) = earned(console, title_id, milestone) {
        return Progress::Earned(earned.fecha);
    }
    let Some(game) = console.game(title_id) else {
        return Progress::Pending;
    };
    match milestone.goal {
        Goal::Seconds(goal) => Progress::Toward {
            done: game.segundos.min(goal),
            goal,
        },
        Goal::Session(goal) => Progress::Toward {
            done: game.sesion_mas_larga.min(goal),
            goal,
        },
        Goal::Prepared if prepared => Progress::Toward { done: 1, goal: 1 },
        _ => Progress::Pending,
    }
}

fn earned<'a>(console: &'a Console, title_id: u32, milestone: &Milestone) -> Option<&'a Earned> {
    console
        .earned
        .iter()
        .find(|e| e.title_id == title_id && e.id == milestone.id)
}

/// Whether `game` has what `goal` asks.
fn reached(game: &Game, goal: Goal, prepared: bool) -> bool {
    match goal {
        Goal::Played => game.sesiones >= 1,
        Goal::Prepared => prepared,
        Goal::Captured => game.capturas >= 1,
        Goal::Seconds(goal) => game.segundos >= goal,
        Goal::Session(goal) => game.sesion_mas_larga >= goal,
    }
}

/// Records, at `now`, every milestone the game `title_id` has reached and
/// not earned yet; those.
pub fn grant(
    console: &mut Console,
    title_id: u32,
    prepared: bool,
    now: u64,
) -> Vec<&'static Milestone> {
    let Some(game) = console.game(title_id) else {
        return Vec::new();
    };
    let new: Vec<&'static Milestone> = MILESTONES
        .iter()
        .filter(|m| reached(game, m.goal, prepared) && earned(console, title_id, m).is_none())
        .collect();
    for milestone in &new {
        console.earned.push(Earned {
            title_id,
            id: milestone.id.to_owned(),
            fecha: now,
        });
    }
    new
}

/// The notice for `milestone`, earned in `game`.
pub fn notice(milestone: &Milestone, game: &str) -> Notice {
    Notice {
        kind: NoticeKind::Milestone,
        title: tr("Hito conseguido").to_owned(),
        detail: trf(
            "{name} en {game}",
            &[("name", &tr(milestone.name)), ("game", &game)],
        ),
    }
}

/// Which of a game's milestones a list shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Earned,
    Pending,
}

/// The game `title_id`'s milestones that `filter` keeps, with how far each
/// is.
pub fn filtered(
    console: &Console,
    title_id: u32,
    prepared: bool,
    filter: Filter,
) -> Vec<(&'static Milestone, Progress)> {
    MILESTONES
        .iter()
        .map(|m| (m, progress(console, title_id, m, prepared)))
        .filter(|(_, p)| match filter {
            Filter::All => true,
            Filter::Earned => matches!(p, Progress::Earned(_)),
            Filter::Pending => !matches!(p, Progress::Earned(_)),
        })
        .collect()
}

impl Console {
    /// The points of every milestone earned, in every game.
    pub fn total_points(&self) -> u32 {
        self.earned
            .iter()
            .filter_map(|e| MILESTONES.iter().find(|m| m.id == e.id))
            .map(|m| m.points)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn console_with_game() -> Console {
        let mut console = Console::default();
        console.add_game(Path::new("x.exe"), 1, "Juego", 0);
        console
    }

    #[test]
    fn filters_split_earned_and_pending() {
        let mut console = console_with_game();
        console.record_session(1, 10, 60);
        grant(&mut console, 1, true, 100);
        assert_eq!(filtered(&console, 1, true, Filter::All).len(), 6);
        assert_eq!(filtered(&console, 1, true, Filter::Earned).len(), 2);
        assert_eq!(filtered(&console, 1, true, Filter::Pending).len(), 4);
    }

    #[test]
    fn the_six_milestones_add_up_to_100_points() {
        assert_eq!(MILESTONES.len(), 6);
        assert_eq!(MILESTONES.iter().map(|m| m.points).sum::<u32>(), 100);
    }

    #[test]
    fn a_first_session_gives_the_first_play() {
        let mut console = console_with_game();
        console.record_session(1, 10, 60);
        let got: Vec<&str> = grant(&mut console, 1, false, 100)
            .iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(got, ["primera_partida"]);
        assert_eq!(console.total_points(), 10);
    }

    #[test]
    fn ten_hours_come_from_the_total_and_the_marathon_from_one_session() {
        let mut console = console_with_game();
        for i in 0..5 {
            console.record_session(1, i * 10_000, 7_200);
        }
        let got: Vec<&str> = grant(&mut console, 1, false, 100)
            .iter()
            .map(|m| m.id)
            .collect();
        assert!(got.contains(&"diez_horas"), "{got:?}");
        assert!(!got.contains(&"maraton"), "{got:?}");
    }

    #[test]
    fn a_milestone_is_given_once() {
        let mut console = console_with_game();
        console.record_session(1, 10, 60);
        assert_eq!(grant(&mut console, 1, true, 100).len(), 2);
        assert!(grant(&mut console, 1, true, 200).is_empty());
    }

    #[test]
    fn progress_shows_hours_toward_the_goal() {
        let mut console = console_with_game();
        console.record_session(1, 10, 43_200);
        let fifty = MILESTONES
            .iter()
            .find(|m| m.id == "cincuenta_horas")
            .unwrap();
        assert_eq!(
            progress(&console, 1, fifty, false),
            Progress::Toward {
                done: 43_200,
                goal: 180_000
            }
        );
        let first = MILESTONES
            .iter()
            .find(|m| m.id == "primera_partida")
            .unwrap();
        grant(&mut console, 1, false, 99);
        assert_eq!(progress(&console, 1, first, false), Progress::Earned(99));
    }
}
