//! Where the focus goes as the controller (or the arrows) moves it: the
//! home's three rows, and the grids of the other pages.

use super::super::gamepad::Press;

/// The home's rows: the top bar, the games, the cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Top,
    Row,
    Cards,
}

/// What has the focus on the home: the row, and the place in each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HomeFocus {
    pub zone: Zone,
    pub top: usize,
    pub row: usize,
    pub card: usize,
}

/// How many things each home row has: the top bar (the profile and five
/// round buttons), the games (10 at most), the cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HomeCounts {
    pub top: usize,
    pub row: usize,
    pub cards: usize,
}

impl HomeFocus {
    /// On the first game, or on the cards without any.
    pub fn start(counts: HomeCounts) -> Self {
        HomeFocus {
            zone: if counts.row > 0 {
                Zone::Row
            } else {
                Zone::Cards
            },
            top: 0,
            row: 0,
            card: 0,
        }
    }
}

/// Where `press` takes the focus on the home.
pub fn home_move(focus: HomeFocus, press: Press, counts: HomeCounts) -> HomeFocus {
    let last = |n: usize| n.saturating_sub(1);
    let mut f = focus;
    match press {
        Press::Up => {
            f.zone = match f.zone {
                Zone::Cards if counts.row > 0 => Zone::Row,
                _ => Zone::Top,
            }
        }
        Press::Down => {
            f.zone = match f.zone {
                Zone::Top if counts.row > 0 => Zone::Row,
                _ => Zone::Cards,
            }
        }
        Press::Left => match f.zone {
            Zone::Top => f.top = f.top.saturating_sub(1),
            Zone::Row => f.row = f.row.saturating_sub(1),
            Zone::Cards => f.card = f.card.saturating_sub(1),
        },
        Press::Right => match f.zone {
            Zone::Top => f.top = (f.top + 1).min(last(counts.top)),
            Zone::Row => f.row = (f.row + 1).min(last(counts.row)),
            Zone::Cards => f.card = (f.card + 1).min(last(counts.cards)),
        },
        _ => {}
    }
    f.top = f.top.min(last(counts.top));
    f.row = f.row.min(last(counts.row));
    f.card = f.card.min(last(counts.cards));
    f
}

/// Where `press` takes the focus in a grid of `len` things, `columns` a
/// row; it stops at the edges, and down onto a shorter last row lands on
/// its last thing.
pub fn grid_move(index: usize, press: Press, len: usize, columns: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let columns = columns.max(1);
    let last = len - 1;
    let at = index.min(last);
    match press {
        Press::Left if !at.is_multiple_of(columns) => at - 1,
        Press::Right if at % columns < columns - 1 => (at + 1).min(last),
        Press::Up if at >= columns => at - columns,
        Press::Down if at + columns <= last => at + columns,
        Press::Down if at / columns < last / columns => last,
        _ => at,
    }
}

/// `text` cut to `max_chars` characters with "…" when longer (never in
/// the middle of a character).
pub fn ellipsize(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let kept: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    const COUNTS: HomeCounts = HomeCounts {
        top: 6,
        row: 3,
        cards: 4,
    };

    #[test]
    fn home_starts_on_the_first_game() {
        let start = HomeFocus::start(COUNTS);
        assert_eq!((start.zone, start.row), (Zone::Row, 0));
        let empty = HomeCounts { row: 0, ..COUNTS };
        assert_eq!(HomeFocus::start(empty).zone, Zone::Cards);
    }

    #[test]
    fn down_goes_from_the_top_bar_to_the_games_then_the_cards() {
        let top = HomeFocus {
            zone: Zone::Top,
            ..HomeFocus::start(COUNTS)
        };
        let row = home_move(top, Press::Down, COUNTS);
        assert_eq!(row.zone, Zone::Row);
        let cards = home_move(row, Press::Down, COUNTS);
        assert_eq!(cards.zone, Zone::Cards);
        assert_eq!(home_move(cards, Press::Down, COUNTS).zone, Zone::Cards);
        assert_eq!(home_move(cards, Press::Up, COUNTS).zone, Zone::Row);
        assert_eq!(home_move(row, Press::Up, COUNTS).zone, Zone::Top);
    }

    #[test]
    fn left_and_right_stay_inside_the_zone() {
        let mut focus = HomeFocus::start(COUNTS);
        focus = home_move(focus, Press::Left, COUNTS);
        assert_eq!(focus.row, 0);
        for _ in 0..5 {
            focus = home_move(focus, Press::Right, COUNTS);
        }
        assert_eq!((focus.zone, focus.row), (Zone::Row, 2));
        let mut top = HomeFocus {
            zone: Zone::Top,
            ..focus
        };
        for _ in 0..10 {
            top = home_move(top, Press::Right, COUNTS);
        }
        assert_eq!(top.top, 5);
    }

    #[test]
    fn an_empty_library_skips_the_games_row() {
        let empty = HomeCounts { row: 0, ..COUNTS };
        let top = HomeFocus {
            zone: Zone::Top,
            ..HomeFocus::start(empty)
        };
        assert_eq!(home_move(top, Press::Down, empty).zone, Zone::Cards);
        let cards = HomeFocus::start(empty);
        assert_eq!(home_move(cards, Press::Up, empty).zone, Zone::Top);
    }

    #[test]
    fn grid_moves_by_rows_and_stops_at_the_edges() {
        assert_eq!(grid_move(2, Press::Down, 7, 5), 6);
        assert_eq!(grid_move(6, Press::Up, 7, 5), 1);
        assert_eq!(grid_move(4, Press::Right, 7, 5), 4);
        assert_eq!(grid_move(0, Press::Left, 7, 5), 0);
        assert_eq!(grid_move(0, Press::Down, 0, 5), 0);
    }

    #[test]
    fn long_names_are_cut_with_an_ellipsis() {
        assert_eq!(ellipsize("Grand Theft Auto VI", 10), "Grand The…");
        assert_eq!(ellipsize("Ñandú", 10), "Ñandú");
        assert_eq!(ellipsize("ÑÑÑÑÑÑ", 4), "ÑÑÑ…");
    }
}
