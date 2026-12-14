//! Puzzle encounters: a small board, almost solved, with one question:
//! which covered tile is safe?
//!
//! A puzzle's board has every safe tile revealed but [`PUZZLE_HIDDEN`], and
//! every mine covered. Its numbers and its mine count prove at least one
//! hidden tile safe. The player answers by revealing one covered tile
//! ([`RunAction::Board`](crate::RunAction::Board)): a safe tile solves the
//! puzzle and pays its reward, and a mine fails it, costing nothing.
//!
//! Puzzles are generated from the run's seed and the room. Candidates are
//! tried in a fixed order, and the first whose exact analysis proves a
//! hidden tile safe is kept. "Proven safe" under exact analysis is a fact
//! about the clues, so a change to the solver's code never moves a seed's
//! puzzles.

use mineswept_core::{
    Action, Board, BoardConfig, GameEvent, GameRng, MineHits, Pos, Rejection, TileView,
};
use mineswept_solver::{Knowledge, analyse};

use crate::encounters::Gain;
use crate::map::MapPos;
use crate::relics::{self, Draw, Relic};
use crate::setup::RelicPool;

/// A puzzle's board: its size and mines. A tuning value.
pub const PUZZLE_CONFIG: BoardConfig = BoardConfig::new(6, 6, 8);

/// How many safe tiles a puzzle leaves covered. A tuning value.
pub const PUZZLE_HIDDEN: usize = 3;

/// How many candidate boards are tried before the last is used as it is.
pub const PUZZLE_ATTEMPTS: u32 = 200;

/// The gold a solved puzzle pays, when that is its reward. A tuning value.
pub const PUZZLE_GOLD: u32 = 40;

/// The hint charges a solved puzzle gives, when that is its reward. A
/// tuning value.
pub const PUZZLE_HINTS: u8 = 2;

/// A puzzle's answer: the tile revealed, and whether it was safe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PuzzleAnswer {
    /// The tile revealed.
    pub pos: Pos,
    /// Whether it was safe, solving the puzzle.
    pub solved: bool,
}

/// What the player may see of a puzzle beyond its board, which
/// [`RunView::board`](crate::RunView::board) gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PuzzleView {
    /// What solving it gains: gold, hint charges, or the relic named in
    /// `relic`.
    pub reward: Gain,
    /// The relic a relic reward names.
    pub relic: Option<Relic>,
    /// The answer, once given.
    pub answer: Option<PuzzleAnswer>,
}

/// An open puzzle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Puzzle {
    board: Board,
    reward: Gain,
    relic: Option<Relic>,
    answer: Option<PuzzleAnswer>,
    /// Candidates tried, including the one kept.
    attempts: u32,
}

impl Puzzle {
    /// The puzzle of `room` in a run seeded with `run_seed`, with relic
    /// `pool` and `owned` relics.
    pub(crate) fn generate(run_seed: u64, room: MapPos, pool: RelicPool, owned: &[Relic]) -> Self {
        let mut rng = relics::draw_rng(run_seed, room, Draw::Puzzle);
        // The reward is drawn first, so tuning the generator never changes it.
        let drawn = match rng.below(3) {
            0 => Gain::Gold(PUZZLE_GOLD),
            1 => Gain::HintCharges(PUZZLE_HINTS),
            _ => Gain::Relic,
        };
        let relic = if drawn == Gain::Relic {
            relics::event_relic(run_seed, room, pool, owned)
        } else {
            None
        };
        let reward = if drawn == Gain::Relic && relic.is_none() {
            Gain::Gold(PUZZLE_GOLD)
        } else {
            drawn
        };
        let mut attempts = 0;
        let board = loop {
            attempts += 1;
            let seed = rng.next_u64();
            let (board, hidden) = candidate(seed, &mut rng);
            if attempts >= PUZZLE_ATTEMPTS || proven(&board, &hidden) {
                break board;
            }
        };
        Self {
            board,
            reward,
            relic,
            answer: None,
            attempts,
        }
    }

    /// Its board.
    pub(crate) const fn board(&self) -> &Board {
        &self.board
    }

    /// What the player may see of it.
    pub(crate) const fn view(&self) -> PuzzleView {
        PuzzleView {
            reward: self.reward,
            relic: self.relic,
            answer: self.answer,
        }
    }

    /// Whether it has been answered.
    pub(crate) const fn answered(&self) -> bool {
        self.answer.is_some()
    }

    /// Candidates tried, including the one kept.
    #[cfg(test)]
    pub(crate) const fn attempts(&self) -> u32 {
        self.attempts
    }

    /// Plays `action` on its board: a flag toggle, or the answer. The caller
    /// refuses chords and anything after the answer.
    pub(crate) fn play(&mut self, action: Action) -> Result<Vec<GameEvent>, Rejection> {
        let events = self.board.apply(action)?;
        if let Action::Reveal(pos) = action {
            let solved = !events
                .iter()
                .any(|event| matches!(event, GameEvent::MineHit { .. }));
            self.answer = Some(PuzzleAnswer { pos, solved });
        }
        Ok(events)
    }
}

/// A candidate board from `seed`: the centre revealed to place the mines,
/// then every safe tile but the hidden ones, which `rng` picks among the
/// safe tiles that no revealed 0 would flood open.
fn candidate(seed: u64, rng: &mut GameRng) -> (Board, Vec<Pos>) {
    let config = PUZZLE_CONFIG;
    let mut board = Board::with_mine_hits(config, seed, MineHits::Survive)
        .expect("the puzzle config is a valid board");
    let centre = Pos::new(config.width / 2, config.height / 2);
    board
        .apply(Action::Reveal(centre))
        .expect("the first reveal of a new board is accepted");
    let positions: Vec<Pos> = (0..config.height)
        .flat_map(|y| (0..config.width).map(move |x| Pos::new(x, y)))
        .collect();
    let mine = |pos: Pos| board.mine_at(pos) == Some(true);
    let value = |pos: Pos| neighbours(pos).filter(|&n| mine(n)).count();
    let mut choices: Vec<Pos> = positions
        .iter()
        .copied()
        .filter(|&pos| {
            !mine(pos)
                && board.view().tile(pos) == Some(TileView::Hidden)
                && value(pos) > 0
                && neighbours(pos).all(|n| mine(n) || value(n) > 0)
        })
        .collect();
    let count = choices.len().min(PUZZLE_HIDDEN);
    rng.partial_shuffle(&mut choices, count);
    choices.truncate(count);
    let safe: Vec<Pos> = positions
        .into_iter()
        .filter(|&pos| !mine(pos) && !choices.contains(&pos))
        .collect();
    for pos in safe {
        if board.view().tile(pos) == Some(TileView::Hidden) {
            board
                .apply(Action::Reveal(pos))
                .expect("revealing a hidden safe tile is accepted");
        }
    }
    (board, choices)
}

/// Whether `board` hides [`PUZZLE_HIDDEN`] safe tiles and an exact analysis
/// proves one of them safe.
fn proven(board: &Board, hidden: &[Pos]) -> bool {
    if hidden.len() != PUZZLE_HIDDEN {
        return false;
    }
    let analysis = analyse(board.view());
    analysis.is_exact()
        && hidden
            .iter()
            .any(|&pos| matches!(analysis.tile(pos), Some(Knowledge::Safe)))
}

/// The positions around `pos` on a puzzle board.
fn neighbours(pos: Pos) -> impl Iterator<Item = Pos> {
    let config = PUZZLE_CONFIG;
    (-1_i32..=1)
        .flat_map(|dy| (-1_i32..=1).map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| (dx, dy) != (0, 0))
        .filter_map(move |(dx, dy)| {
            let x = u16::try_from(i32::from(pos.x) + dx).ok()?;
            let y = u16::try_from(i32::from(pos.y) + dy).ok()?;
            (x < config.width && y < config.height).then_some(Pos::new(x, y))
        })
}
