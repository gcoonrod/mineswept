//! Hints: one tile, chosen from the solver's analysis, that a stuck player
//! can act on.

use mineswept_core::{BoardStatus, BoardView, Pos, TileView};

use crate::{Knowledge, analyse};

/// What kind of hint a [`Hint`] is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HintKind {
    /// A hidden tile proven safe: reveal it.
    Safe,
    /// A flagged tile proven safe: the flag is wrong.
    WrongFlag,
    /// Nothing is proven: the hidden tile least likely to hold a mine.
    Guess {
        /// Its chance of holding a mine, from 0 to 1.
        chance: f64,
    },
}

/// One tile to act on, and why.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hint {
    /// The tile.
    pub pos: Pos,
    /// What the hint says about it.
    pub kind: HintKind,
}

/// The hint for a view of a board, the first of these that exists:
/// 1. a hidden tile proven safe;
/// 2. a flagged tile proven safe (a wrong flag);
/// 3. the hidden tile least likely to hold a mine, as a guess.
///
/// Ties go to the first tile in row-major order, and a guess never points
/// at a flagged tile. A board not started gets its central tile, which is
/// safe because the first reveal always is; a finished board gets `None`.
///
/// ```
/// use mineswept_core::{Action, Board, BoardConfig, Pos};
/// use mineswept_solver::{HintKind, hint};
///
/// let mut board = Board::new(BoardConfig::new(9, 9, 10), 42).unwrap();
/// let first = hint(board.view()).unwrap();
/// assert_eq!((first.pos, first.kind), (Pos::new(4, 4), HintKind::Safe));
///
/// board.apply(Action::Reveal(first.pos)).unwrap();
/// let next = hint(board.view()).unwrap();
/// if next.kind == HintKind::Safe {
///     board.apply(Action::Reveal(next.pos)).unwrap();
/// }
/// ```
#[must_use]
pub fn hint(view: BoardView<'_>) -> Option<Hint> {
    match view.status() {
        // The boss mark is the player's to find.
        BoardStatus::Won | BoardStatus::Lost | BoardStatus::AwaitingMark => return None,
        BoardStatus::NotStarted => {
            return Some(Hint {
                pos: Pos::new(view.width() / 2, view.height() / 2),
                kind: HintKind::Safe,
            });
        }
        BoardStatus::InProgress => {}
    }
    let analysis = analyse(view);
    let tiles = || {
        view.tiles()
            .map(|(pos, tile)| (pos, tile, analysis.tile(pos)))
    };

    let proven = |cover: TileView| {
        tiles()
            .find(|&(_, tile, knowledge)| tile == cover && knowledge == Some(Knowledge::Safe))
            .map(|(pos, _, _)| pos)
    };
    if let Some(pos) = proven(TileView::Hidden) {
        return Some(Hint {
            pos,
            kind: HintKind::Safe,
        });
    }
    if let Some(pos) = proven(TileView::Flagged) {
        return Some(Hint {
            pos,
            kind: HintKind::WrongFlag,
        });
    }

    let mut best: Option<(Pos, f64)> = None;
    for (pos, tile, knowledge) in tiles() {
        if let (TileView::Hidden, Some(Knowledge::Chance(chance))) = (tile, knowledge)
            && best.is_none_or(|(_, lowest)| chance < lowest)
        {
            best = Some((pos, chance));
        }
    }
    if let Some((pos, chance)) = best {
        return Some(Hint {
            pos,
            kind: HintKind::Guess { chance },
        });
    }
    // Only for an inconsistent view: fall back on the recommended move.
    analysis.recommend().map(|next| Hint {
        pos: next.pos,
        kind: HintKind::Guess { chance: 1.0 },
    })
}

#[cfg(test)]
mod tests {
    use mineswept_core::{Action, Board, BoardConfig, GameRng};

    use super::*;

    const SMALL: BoardConfig = BoardConfig::new(9, 9, 10);

    /// Plays proven moves from the centre until `wanted` holds, and returns
    /// the board then; `None` if the board needs a guess or ends first.
    fn board_where(seed: u64, wanted: impl Fn(&Board) -> bool) -> Option<Board> {
        let mut board = Board::new(SMALL, seed).unwrap();
        board.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
        while board.status() == BoardStatus::InProgress {
            if wanted(&board) {
                return Some(board);
            }
            let next = analyse(board.view()).recommend().unwrap();
            if next.guess {
                return None;
            }
            board.apply(Action::Reveal(next.pos)).unwrap();
        }
        None
    }

    fn safe_hidden(board: &Board) -> Vec<Pos> {
        let analysis = analyse(board.view());
        analysis
            .safe_tiles()
            .filter(|&pos| board.view().tile(pos) == Some(TileView::Hidden))
            .collect()
    }

    #[test]
    fn safe_before_wrong_flag() {
        let mut board = (0..)
            .take(500)
            .find_map(|seed| board_where(seed, |b| safe_hidden(b).len() >= 2))
            .unwrap();
        let safe = safe_hidden(&board);
        let flagged = safe[1];
        board.apply(Action::ToggleFlag(flagged)).unwrap();
        assert_eq!(
            hint(board.view()),
            Some(Hint {
                pos: safe[0],
                kind: HintKind::Safe
            })
        );
    }

    #[test]
    fn wrong_flag_when_nothing_else_is_proven() {
        let mut board = (0..)
            .take(500)
            .find_map(|seed| board_where(seed, |b| safe_hidden(b).len() >= 2))
            .unwrap();
        let safe = safe_hidden(&board);
        for &pos in &safe {
            board.apply(Action::ToggleFlag(pos)).unwrap();
        }
        // The solver ignores flags, so the proofs are unchanged: the first
        // proven-safe tile is now a wrong flag, and no hidden tile is safe.
        assert_eq!(
            hint(board.view()),
            Some(Hint {
                pos: safe[0],
                kind: HintKind::WrongFlag
            })
        );
    }

    /// A board in progress where nothing is proven.
    fn stuck_board() -> Board {
        (0..)
            .take(500)
            .find_map(|seed| board_where(seed, |b| analyse(b.view()).safe_tiles().next().is_none()))
            .unwrap()
    }

    #[test]
    fn forced_guess_is_the_lowest_chance() {
        let board = stuck_board();
        let analysis = analyse(board.view());
        let Some(Hint {
            pos,
            kind: HintKind::Guess { chance },
        }) = hint(board.view())
        else {
            panic!("expected a guess");
        };
        assert_eq!(analysis.tile(pos), Some(Knowledge::Chance(chance)));
        for (other, tile) in board.view().tiles() {
            if let (TileView::Hidden, Some(Knowledge::Chance(c))) = (tile, analysis.tile(other)) {
                assert!(c >= chance, "{other} has {c} < {chance}");
            }
        }
    }

    #[test]
    fn guesses_avoid_flags() {
        let mut board = stuck_board();
        let Some(first) = hint(board.view()) else {
            panic!("expected a hint");
        };
        board.apply(Action::ToggleFlag(first.pos)).unwrap();
        let second = hint(board.view()).unwrap();
        assert_ne!(second.pos, first.pos);
        assert!(matches!(second.kind, HintKind::Guess { .. }));
        assert_eq!(board.view().tile(second.pos), Some(TileView::Hidden));
    }

    #[test]
    fn before_and_after_play() {
        let board = Board::new(BoardConfig::new(16, 16, 40), 1).unwrap();
        assert_eq!(
            hint(board.view()),
            Some(Hint {
                pos: Pos::new(8, 8),
                kind: HintKind::Safe
            })
        );
        let (mut won, mut lost) = (false, false);
        for seed in 0..200 {
            let mut board = Board::new(SMALL, seed).unwrap();
            while let Some(next) = analyse(board.view()).recommend() {
                board.apply(Action::Reveal(next.pos)).unwrap();
            }
            assert_eq!(hint(board.view()), None);
            won |= board.status() == BoardStatus::Won;
            lost |= board.status() == BoardStatus::Lost;
        }
        assert!(won && lost);
    }

    /// Follows the hint every move, and misflags a random hidden tile every
    /// fifth move. Safe hints never hit a mine; wrong-flag hints are always
    /// on tiles without one.
    #[test]
    fn hints_are_sound() {
        let mut wrong_flags = 0;
        for seed in 0..1000 {
            let mut board = Board::new(SMALL, seed).unwrap();
            let mut rng = GameRng::new(seed ^ 0xF1A6);
            let mut moves = 0;
            while board.status() == BoardStatus::NotStarted
                || board.status() == BoardStatus::InProgress
            {
                moves += 1;
                assert!(moves < 1000, "seed {seed}: no progress");
                if moves % 5 == 0 {
                    let hidden: Vec<Pos> = board
                        .view()
                        .tiles()
                        .filter(|&(_, tile)| tile == TileView::Hidden)
                        .map(|(pos, _)| pos)
                        .collect();
                    if hidden.is_empty() {
                        continue;
                    }
                    let len = u64::try_from(hidden.len()).unwrap();
                    let pick = hidden[usize::try_from(rng.below(len)).unwrap()];
                    board.apply(Action::ToggleFlag(pick)).unwrap();
                    continue;
                }
                let next = hint(board.view()).unwrap();
                match next.kind {
                    HintKind::Safe => {
                        board.apply(Action::Reveal(next.pos)).unwrap();
                        assert_ne!(board.status(), BoardStatus::Lost, "seed {seed}");
                    }
                    HintKind::WrongFlag => {
                        let mut probe = board.clone();
                        probe.apply(Action::ToggleFlag(next.pos)).unwrap();
                        probe.apply(Action::Reveal(next.pos)).unwrap();
                        assert_ne!(probe.status(), BoardStatus::Lost, "seed {seed}");
                        board.apply(Action::ToggleFlag(next.pos)).unwrap();
                        wrong_flags += 1;
                    }
                    HintKind::Guess { .. } => {
                        board.apply(Action::Reveal(next.pos)).unwrap();
                    }
                }
            }
        }
        assert!(wrong_flags > 100, "only {wrong_flags} wrong-flag hints");
    }
}
