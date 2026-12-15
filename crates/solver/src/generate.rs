//! No-guess boards: seeds whose board can be won from the first reveal
//! using only tiles the solver proves safe.
//!
//! The generator never places mines itself. It tries seeds in a fixed order
//! and lets the real board place them, so a no-guess board is an ordinary
//! seed: it plays and replays like any other.

use std::error::Error;
use std::fmt;

use mineswept_core::{
    Action, Board, BoardConfig, BoardStatus, ConfigError, GameRng, Pos, TileView,
};

use crate::analyse;

/// How many seeds the generator tries before giving up.
pub const MAX_ATTEMPTS: u32 = 1_000;

/// Mixed into the base seed to seed the candidate sequence, so candidates are
/// independent of other seeds derived from the same base.
pub const NO_GUESS_SALT: u64 = 0x0BE5_7F1E_1D5E_ED00;

/// A no-guess seed, and how many seeds were tried to find it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NoGuess {
    /// The seed of the no-guess board.
    pub seed: u64,
    /// Seeds tried, including this one; 1 when the base seed fits.
    pub attempts: u32,
}

/// Why no no-guess board was produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerateError {
    /// The board size is not playable.
    InvalidBoard(ConfigError),
    /// The first tile is not on the board.
    OffBoard(Pos),
    /// No seed within the attempt limit gave a no-guess board.
    NotFound {
        /// Seeds tried.
        attempts: u32,
    },
}

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBoard(error) => write!(f, "invalid board: {error}"),
            Self::OffBoard(pos) => write!(f, "first tile {pos} is off the board"),
            Self::NotFound { attempts } => {
                write!(f, "no no-guess board found in {attempts} attempts")
            }
        }
    }
}

impl Error for GenerateError {}

/// Why a board was not swapped for its no-guess version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwapError {
    /// The board has already started; its mines are placed.
    Started,
    /// The generator produced no board.
    Generate(GenerateError),
}

impl fmt::Display for SwapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Started => f.write_str("the board has already started"),
            Self::Generate(error) => error.fmt(f),
        }
    }
}

impl Error for SwapError {}

/// Whether the board with `seed` can be won from a first reveal at `first`
/// by repeatedly uncovering every tile the solver proves safe.
///
/// ```
/// use mineswept_core::{BoardConfig, Pos};
/// use mineswept_solver::is_no_guess;
///
/// // On a 3×3 board with 8 mines the first reveal wins at once.
/// assert_eq!(is_no_guess(BoardConfig::new(3, 3, 8), 1, Pos::new(0, 0)), Ok(true));
/// ```
///
/// # Errors
///
/// Returns an error for an unplayable board size or an off-board `first`.
///
/// # Panics
///
/// Only if the solver proves a mine-holding tile safe, which would be a bug.
pub fn is_no_guess(config: BoardConfig, seed: u64, first: Pos) -> Result<bool, GenerateError> {
    let mut board = Board::new(config, seed).map_err(GenerateError::InvalidBoard)?;
    if first.x >= config.width || first.y >= config.height {
        return Err(GenerateError::OffBoard(first));
    }
    board
        .apply(Action::Reveal(first))
        .expect("the first reveal of a fresh board is accepted");
    loop {
        match board.status() {
            BoardStatus::Won => return Ok(true),
            BoardStatus::Lost => unreachable!("only proven-safe tiles are uncovered"),
            BoardStatus::AwaitingMark => unreachable!("an ordinary board never waits for a mark"),
            BoardStatus::NotStarted | BoardStatus::InProgress => {}
        }
        let safe: Vec<Pos> = analyse(board.view()).safe_tiles().collect();
        if safe.is_empty() {
            return Ok(false);
        }
        for pos in safe {
            // A flood fill may have uncovered it already.
            if board.view().tile(pos) == Some(TileView::Hidden) {
                board
                    .apply(Action::Reveal(pos))
                    .expect("a hidden tile can be revealed");
            }
        }
    }
}

/// The seeds tried for `base_seed`, in order: the base seed itself, then a
/// sequence drawn from it.
fn candidates(base_seed: u64) -> impl Iterator<Item = u64> {
    let mut rng = GameRng::new(base_seed ^ NO_GUESS_SALT);
    std::iter::once(base_seed).chain(std::iter::repeat_with(move || rng.next_u64()))
}

/// Finds a no-guess board for a first reveal at `first`, trying seeds in a
/// fixed order starting with `base_seed`.
///
/// ```
/// use mineswept_core::{BoardConfig, Pos};
/// use mineswept_solver::{find_no_guess, is_no_guess};
///
/// let config = BoardConfig::new(16, 16, 40);
/// let found = find_no_guess(config, 7, Pos::new(8, 8)).unwrap();
/// assert!(is_no_guess(config, found.seed, Pos::new(8, 8)).unwrap());
/// ```
///
/// # Errors
///
/// Returns [`GenerateError::NotFound`] after [`MAX_ATTEMPTS`] seeds, and an
/// error for an unplayable board size or an off-board `first`.
pub fn find_no_guess(
    config: BoardConfig,
    base_seed: u64,
    first: Pos,
) -> Result<NoGuess, GenerateError> {
    for (seed, attempts) in candidates(base_seed).zip(1..=MAX_ATTEMPTS) {
        if is_no_guess(config, seed, first)? {
            return Ok(NoGuess { seed, attempts });
        }
    }
    Err(GenerateError::NotFound {
        attempts: MAX_ATTEMPTS,
    })
}

/// The no-guess version of a board that has not started, for a first reveal
/// at `first`: same size, the no-guess seed found from the board's seed, and
/// the same tiles flagged. `first` itself is not revealed.
///
/// ```
/// use mineswept_core::{Action, Board, BoardConfig, Pos, TileView};
/// use mineswept_solver::no_guess_board;
///
/// let mut board = Board::new(BoardConfig::new(9, 9, 10), 3).unwrap();
/// board.apply(Action::ToggleFlag(Pos::new(0, 0))).unwrap();
/// let (mut swapped, found) = no_guess_board(&board, Pos::new(4, 4)).unwrap();
/// assert_eq!(swapped.seed(), found.seed);
/// assert_eq!(swapped.view().tile(Pos::new(0, 0)), Some(TileView::Flagged));
/// swapped.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
/// ```
///
/// # Errors
///
/// Returns [`SwapError::Started`] for a board already started, and the
/// generator's error when it finds no board.
///
/// # Panics
///
/// Never in practice: the new board has the same, already valid, size.
pub fn no_guess_board(board: &Board, first: Pos) -> Result<(Board, NoGuess), SwapError> {
    if board.status() != BoardStatus::NotStarted {
        return Err(SwapError::Started);
    }
    let config = board.config();
    let found = find_no_guess(config, board.seed(), first).map_err(SwapError::Generate)?;
    let mut swapped = Board::new(config, found.seed).expect("the size was just checked");
    for (pos, tile) in board.view().tiles() {
        if tile == TileView::Flagged {
            swapped
                .apply(Action::ToggleFlag(pos))
                .expect("a hidden tile can be flagged");
        }
    }
    Ok((swapped, found))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays proven-safe tiles only, independently of `is_no_guess`, and
    /// reports whether the board was won.
    fn won_by_proofs(config: BoardConfig, seed: u64, first: Pos) -> bool {
        let mut board = Board::new(config, seed).unwrap();
        board.apply(Action::Reveal(first)).unwrap();
        while board.status() == BoardStatus::InProgress {
            let Some(next) = analyse(board.view()).recommend() else {
                break;
            };
            if next.guess {
                return false;
            }
            board.apply(Action::Reveal(next.pos)).unwrap();
        }
        board.status() == BoardStatus::Won
    }

    #[test]
    fn found_boards_need_no_guess() {
        for (config, bases) in [
            (BoardConfig::new(9, 9, 10), 0..300),
            (BoardConfig::new(16, 16, 40), 0..100),
        ] {
            let first = Pos::new(config.width / 2, config.height / 2);
            for base in bases {
                let found = find_no_guess(config, base, first).unwrap();
                assert!(
                    won_by_proofs(config, found.seed, first),
                    "{config:?} base {base}: seed {} needs a guess",
                    found.seed
                );
            }
        }
    }

    #[test]
    fn base_seed_kept_when_it_fits() {
        let config = BoardConfig::new(9, 9, 10);
        let first = Pos::new(4, 4);
        let base = (0..10_000)
            .find(|&seed| is_no_guess(config, seed, first).unwrap())
            .unwrap();
        assert_eq!(
            find_no_guess(config, base, first),
            Ok(NoGuess {
                seed: base,
                attempts: 1
            })
        );
        // And a base that doesn't fit is replaced.
        let base = (0..10_000)
            .find(|&seed| !is_no_guess(config, seed, first).unwrap())
            .unwrap();
        let found = find_no_guess(config, base, first).unwrap();
        assert_ne!(found.seed, base);
        assert!(found.attempts > 1);
    }

    #[test]
    fn crowded_board_never_fits() {
        // 14 mines on 4×4: after a corner reveal one safe tile is left, and
        // the corner's number can't say which.
        let config = BoardConfig::new(4, 4, 14);
        assert_eq!(
            find_no_guess(config, 0, Pos::new(0, 0)),
            Err(GenerateError::NotFound {
                attempts: MAX_ATTEMPTS
            })
        );
    }

    #[test]
    fn same_request_same_answer() {
        let config = BoardConfig::new(16, 16, 40);
        for base in 0..20 {
            let first = find_no_guess(config, base, Pos::new(3, 5));
            assert_eq!(first, find_no_guess(config, base, Pos::new(3, 5)));
        }
        let pinned: Vec<u64> = candidates(0).take(3).collect();
        assert_eq!(pinned, PINNED);
    }

    const PINNED: [u64; 3] = [0, 13_048_849_460_195_296_546, 6_891_163_554_812_683_929];

    #[test]
    fn swap_keeps_flags_and_refuses_started_boards() {
        let config = BoardConfig::new(9, 9, 10);
        let mut board = Board::new(config, 11).unwrap();
        board.apply(Action::ToggleFlag(Pos::new(0, 0))).unwrap();
        board.apply(Action::ToggleFlag(Pos::new(8, 8))).unwrap();
        let (swapped, found) = no_guess_board(&board, Pos::new(4, 4)).unwrap();
        assert_eq!(swapped.seed(), found.seed);
        assert_eq!(swapped.config(), config);
        let flagged: Vec<Pos> = swapped
            .view()
            .tiles()
            .filter(|&(_, tile)| tile == TileView::Flagged)
            .map(|(pos, _)| pos)
            .collect();
        assert_eq!(flagged, [Pos::new(0, 0), Pos::new(8, 8)]);
        assert_eq!(swapped.status(), BoardStatus::NotStarted);

        board.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
        let before = board.clone();
        assert_eq!(
            no_guess_board(&board, Pos::new(1, 1)).map(|(_, f)| f),
            Err(SwapError::Started)
        );
        assert_eq!(board, before);
    }

    #[test]
    fn bad_requests() {
        assert!(matches!(
            find_no_guess(BoardConfig::new(3, 3, 9), 0, Pos::new(0, 0)),
            Err(GenerateError::InvalidBoard(_))
        ));
        assert_eq!(
            find_no_guess(BoardConfig::new(9, 9, 10), 0, Pos::new(9, 0)),
            Err(GenerateError::OffBoard(Pos::new(9, 0)))
        );
    }
}
