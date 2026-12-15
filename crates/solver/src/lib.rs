//! The Mineswept solver.
//!
//! [`analyse`] reads what a player can see of a board, a [`BoardView`], and
//! works out what that view implies about every covered tile: proven safe,
//! proven mine, or its chance of holding a mine, counted over every mine
//! layout consistent with the view. [`Analysis::recommend`] turns that into
//! the next move.
//!
//! [`hint`] picks one tile for a stuck player: a proven-safe tile, a wrong
//! flag, or the safest guess.
//!
//! [`find_no_guess`] uses the solver to find no-guess boards: seeds whose
//! board can be won from the first reveal without a single guess.
//!
//! On a boss board one mine is the boss, counting 2 in the numbers around
//! it. The analysis then counts layouts of the mines and the boss together:
//! mine knowledge as before, and [`Analysis::boss_chance`] for each covered
//! tile's chance of being the boss, with [`Analysis::boss`] when the view
//! proves it. Once the board is cleared and waits for the boss mark,
//! [`Analysis::recommend`] recommends the mark.
//!
//! Flags are not trusted: a flagged tile is analysed like any other covered
//! tile, because a player's flag may be wrong.
//!
//! The analysis uses only basic floating-point arithmetic in a fixed order,
//! so it gives the same bits on every platform, the web build included.
//! Proofs never depend on floating point.

#![forbid(unsafe_code)]

mod boss;
mod combine;
mod constraints;
mod generate;
mod hint;
mod recommend;
mod search;

#[cfg(test)]
mod boss_spike;
#[cfg(test)]
mod boss_tests;

#[cfg(test)]
mod brute;
#[cfg(test)]
mod tests;

use mineswept_core::{BoardStatus, BoardView, Pos};

use crate::constraints::{Problem, Snapshot};
use crate::search::Outcome;

pub use generate::{
    GenerateError, MAX_ATTEMPTS, NO_GUESS_SALT, NoGuess, SwapError, find_no_guess, is_no_guess,
    no_guess_board,
};
pub use hint::{Hint, HintKind, hint};
pub use recommend::Recommendation;

/// The number of search steps one analysis may take before it gives up on
/// exact answers for the groups of tiles it has not solved yet.
pub const SEARCH_BUDGET: u64 = 1_000_000;

/// What the solver knows about one covered tile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Knowledge {
    /// No consistent mine layout puts a mine here.
    Safe,
    /// Every consistent mine layout puts a mine here.
    Mine,
    /// The share of consistent mine layouts that put a mine here, strictly
    /// between proven safe and proven mine. When the analysis is not exact
    /// this is an estimate.
    Chance(f64),
}

/// The solver's reading of one view of a board.
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    width: u16,
    height: u16,
    status: BoardStatus,
    /// One entry per tile, row-major; `None` for uncovered tiles and for
    /// boards that are not in progress.
    tiles: Vec<Option<Knowledge>>,
    /// On a boss board, each covered tile's chance of being the boss,
    /// row-major; empty for an ordinary board.
    boss: Vec<Option<f64>>,
    /// The tile every consistent layout makes the boss, if one does.
    proven_boss: Option<usize>,
    exact: bool,
}

/// Analyses what a player can see of a board.
///
/// A board in progress gets a result for every covered tile. A board not
/// started, won or lost gets none; [`Analysis::recommend`] still handles
/// them.
///
/// ```
/// use mineswept_core::{Action, Board, BoardConfig, Pos};
/// use mineswept_solver::{Knowledge, analyse};
///
/// let mut board = Board::new(BoardConfig::new(9, 9, 10), 42).unwrap();
/// board.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
///
/// let analysis = analyse(board.view());
/// assert!(analysis.is_exact());
/// // Every covered tile has a result; uncovered tiles have none.
/// for (pos, tile) in board.view().tiles() {
///     let covered = tile == mineswept_core::TileView::Hidden;
///     assert_eq!(analysis.tile(pos).is_some(), covered);
/// }
/// // Proven-safe tiles really are safe.
/// for pos in analysis.safe_tiles() {
///     let mut copy = board.clone();
///     copy.apply(Action::Reveal(pos)).unwrap();
///     assert_ne!(copy.status(), mineswept_core::BoardStatus::Lost);
/// }
/// # let _ = Knowledge::Safe;
/// ```
#[must_use]
pub fn analyse(view: BoardView<'_>) -> Analysis {
    match Snapshot::from_view(view) {
        Some(snapshot) => Analysis {
            status: view.status(),
            ..analyse_snapshot(&snapshot, SEARCH_BUDGET)
        },
        None => Analysis {
            width: view.width(),
            height: view.height(),
            status: view.status(),
            tiles: vec![None; usize::from(view.width()) * usize::from(view.height())],
            boss: Vec::new(),
            proven_boss: None,
            exact: true,
        },
    }
}

/// Analyses a board in progress with the given search budget.
pub(crate) fn analyse_snapshot(snapshot: &Snapshot, budget: u64) -> Analysis {
    let problem = Problem::new(snapshot);
    if snapshot.boss {
        return analyse_boss(snapshot, &problem, budget);
    }
    let groups = search::groups(&problem);
    let outcomes = search::solve_all(&problem, &groups, budget);
    let all_solved = outcomes.iter().all(|o| matches!(o, Outcome::Solved(_)));
    let exact_result = if all_solved {
        combine::exact(&problem, &outcomes)
    } else {
        None
    };
    let exact = exact_result.is_some();
    let knowledge = exact_result.unwrap_or_else(|| combine::estimate(&problem, &outcomes));

    let mut tiles = vec![None; snapshot.cells.len()];
    for (var, &cell) in problem.covered.iter().enumerate() {
        tiles[cell] = Some(knowledge[var]);
    }
    Analysis {
        width: snapshot.width,
        height: snapshot.height,
        status: BoardStatus::InProgress,
        tiles,
        boss: Vec::new(),
        proven_boss: None,
        exact,
    }
}

/// Analyses a boss board in progress: exactly when the budget allows, and
/// otherwise an estimate that proves nothing.
fn analyse_boss(snapshot: &Snapshot, problem: &Problem, budget: u64) -> Analysis {
    let mut tiles = vec![None; snapshot.cells.len()];
    let mut boss = vec![None; snapshot.cells.len()];
    let mut remaining = budget;
    let (exact, proven_boss) = if let Some(known) = boss::analyse(problem, &mut remaining) {
        for (var, &cell) in problem.covered.iter().enumerate() {
            tiles[cell] = Some(known.mines[var]);
            boss[cell] = Some(known.boss[var]);
        }
        (true, known.proven.map(|var| problem.covered[var]))
    } else {
        // The ordinary estimate reads every mine as weighing 1, so its proofs
        // can't be trusted here: keep only its chances, and spread the boss
        // evenly.
        let groups = search::groups(problem);
        // Only what the boss analysis left of the budget, so an estimate
        // never costs more search than the budget allows.
        let outcomes = search::solve_all(problem, &groups, remaining);
        let knowledge = combine::estimate(problem, &outcomes);
        let share = 1.0 / float(problem.covered.len().max(1));
        for (var, &cell) in problem.covered.iter().enumerate() {
            let chance = match knowledge[var] {
                Knowledge::Safe => 0.0,
                Knowledge::Mine => 1.0,
                Knowledge::Chance(chance) => chance,
            };
            tiles[cell] = Some(Knowledge::Chance(chance.clamp(0.01, 0.99)));
            boss[cell] = Some(share);
        }
        (false, None)
    };
    Analysis {
        width: snapshot.width,
        height: snapshot.height,
        status: BoardStatus::InProgress,
        tiles,
        boss,
        proven_boss,
        exact,
    }
}

impl Analysis {
    /// What the solver knows about the tile at `pos`: `None` if it is
    /// uncovered, off the board, or the board is not in progress.
    #[must_use]
    pub fn tile(&self, pos: Pos) -> Option<Knowledge> {
        if pos.x >= self.width || pos.y >= self.height {
            return None;
        }
        self.tiles[self.index(pos)]
    }

    /// On a boss board, the tile's chance of being the boss mine: `Some(1.0)`
    /// only for the proven boss, and `Some(0.0)` for a tile no consistent
    /// layout makes the boss. `None` for uncovered tiles, off the board, and
    /// on an ordinary board.
    #[must_use]
    pub fn boss_chance(&self, pos: Pos) -> Option<f64> {
        if pos.x >= self.width || pos.y >= self.height {
            return None;
        }
        self.boss.get(self.index(pos)).copied().flatten()
    }

    /// On a boss board, the tile every consistent layout makes the boss mine,
    /// if there is one.
    #[must_use]
    pub fn boss(&self) -> Option<Pos> {
        self.proven_boss.map(|index| self.pos(index))
    }

    /// Every proven-safe tile, in row-major order.
    pub fn safe_tiles(&self) -> impl Iterator<Item = Pos> + '_ {
        self.positions_where(|knowledge| knowledge == Knowledge::Safe)
    }

    /// Every proven mine, in row-major order.
    pub fn mines(&self) -> impl Iterator<Item = Pos> + '_ {
        self.positions_where(|knowledge| knowledge == Knowledge::Mine)
    }

    /// Whether every result is exact. When the search budget ran out, the
    /// proofs reported are still correct, but some safe tiles or mines may
    /// be missed and the chances are estimates.
    #[must_use]
    pub const fn is_exact(&self) -> bool {
        self.exact
    }

    /// The board's status when it was analysed.
    #[must_use]
    pub const fn status(&self) -> BoardStatus {
        self.status
    }

    fn index(&self, pos: Pos) -> usize {
        usize::from(pos.y) * usize::from(self.width) + usize::from(pos.x)
    }

    fn pos(&self, index: usize) -> Pos {
        let width = usize::from(self.width);
        let x = u16::try_from(index % width).expect("x fits the board width");
        let y = u16::try_from(index / width).expect("y fits the board height");
        Pos::new(x, y)
    }

    fn positions_where(
        &self,
        keep: impl Fn(Knowledge) -> bool + 'static,
    ) -> impl Iterator<Item = Pos> + '_ {
        self.tiles
            .iter()
            .enumerate()
            .filter(move |(_, tile)| tile.is_some_and(&keep))
            .map(|(index, _)| self.pos(index))
    }
}

/// `n` as a float. Counts in the solver are tile counts, which fit in `u32`.
pub(crate) fn float(n: usize) -> f64 {
    f64::from(u32::try_from(n).expect("tile counts fit in u32"))
}
