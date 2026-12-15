//! The built-in agents.

use std::collections::VecDeque;
use std::fmt;

use mineswept_core::{Action, BoardStatus, BoardView, GameRng, Pos, TileView};

use crate::agent::{Agent, Move, agent_rng};

/// Reveals a uniformly chosen covered, unflagged tile every turn. Never
/// flags. The floor any other agent should beat.
#[derive(Debug, Clone)]
pub struct RandomAgent {
    rng: GameRng,
}

impl RandomAgent {
    /// The random agent for the game with `seed`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            rng: agent_rng(seed),
        }
    }
}

impl Agent for RandomAgent {
    fn next_move(&mut self, view: &BoardView<'_>) -> Move {
        let action = Action::Reveal(random_covered(*view, &mut self.rng));
        if view.status() == BoardStatus::NotStarted {
            // The first reveal of a board is always safe.
            Move::deduced(action)
        } else {
            Move::guessed(action)
        }
    }
}

/// Plays whatever a single uncovered number proves, and guesses at random
/// only when nothing is proven.
///
/// For each uncovered number, in row-major order: if its known mines
/// (flagged or, on a board that survives mine hits, detonated neighbours)
/// already account for its number, its first hidden neighbour is safe and is
/// revealed; if its hidden neighbours and known mines together equal its
/// number, its first hidden neighbour is a mine and is flagged. The agent
/// only flags proven mines, so its flag counts can be trusted.
#[derive(Debug, Clone)]
pub struct RulesAgent {
    rng: GameRng,
}

impl RulesAgent {
    /// The rules agent for the game with `seed`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            rng: agent_rng(seed),
        }
    }
}

impl Agent for RulesAgent {
    fn next_move(&mut self, view: &BoardView<'_>) -> Move {
        if view.status() == BoardStatus::NotStarted {
            return Move::deduced(Action::Reveal(random_covered(*view, &mut self.rng)));
        }
        single_number_move(*view)
            .unwrap_or_else(|| Move::guessed(Action::Reveal(random_covered(*view, &mut self.rng))))
    }
}

/// Plays what the solver proves, and the solver's safest guess when nothing
/// is proven. Never flags, and makes no random choices.
///
/// It keeps the proven-safe tiles of its last analysis and plays them in
/// order, skipping any a flood fill has since uncovered, and analyses the
/// board again only once they are used up. Uncovering a proven-safe tile
/// only adds information, so the remaining proofs stay valid.
#[derive(Debug, Clone, Default)]
pub struct SolverAgent {
    proven: VecDeque<Pos>,
}

impl SolverAgent {
    /// A solver agent. Its games depend only on the board's seed.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Agent for SolverAgent {
    fn next_move(&mut self, view: &BoardView<'_>) -> Move {
        while let Some(pos) = self.proven.pop_front() {
            if view.tile(pos) == Some(TileView::Hidden) {
                return Move::deduced(Action::Reveal(pos));
            }
        }
        let analysis = mineswept_solver::analyse(*view);
        self.proven = analysis
            .safe_tiles()
            .filter(|&pos| view.tile(pos) == Some(TileView::Hidden))
            .collect();
        if let Some(pos) = self.proven.pop_front() {
            return Move::deduced(Action::Reveal(pos));
        }
        match analysis.recommend() {
            Some(next) => Move {
                action: Action::Reveal(next.pos),
                guess: next.guess,
            },
            // The runner never asks about a finished board.
            None => Move::guessed(Action::Reveal(Pos::new(0, 0))),
        }
    }
}

/// Plays what the solver proves, like [`SolverAgent`], but guesses like a
/// player who reads the numbers without weighing chances: a uniformly
/// chosen covered, unflagged tile next to an uncovered number, or any
/// covered, unflagged tile when none is next to one. Never flags.
///
/// The reference player for the run economy: a hint's guess is the safest
/// tile, so a hint charge improves exactly the moves it plays badly.
#[derive(Debug, Clone)]
pub struct FallibleAgent {
    rng: GameRng,
    proven: VecDeque<Pos>,
}

impl FallibleAgent {
    /// The fallible agent for the game with `seed`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            rng: agent_rng(seed),
            proven: VecDeque::new(),
        }
    }
}

impl Agent for FallibleAgent {
    fn next_move(&mut self, view: &BoardView<'_>) -> Move {
        if view.status() == BoardStatus::NotStarted {
            // The first reveal of a board is always safe.
            return Move::deduced(Action::Reveal(random_covered(*view, &mut self.rng)));
        }
        while let Some(pos) = self.proven.pop_front() {
            if view.tile(pos) == Some(TileView::Hidden) {
                return Move::deduced(Action::Reveal(pos));
            }
        }
        self.proven = mineswept_solver::analyse(*view)
            .safe_tiles()
            .filter(|&pos| view.tile(pos) == Some(TileView::Hidden))
            .collect();
        if let Some(pos) = self.proven.pop_front() {
            return Move::deduced(Action::Reveal(pos));
        }
        let frontier = frontier(*view);
        let pos = match u64::try_from(frontier.len()) {
            Ok(len) if len > 0 => {
                let index = usize::try_from(self.rng.below(len)).expect("below the length");
                frontier[index]
            }
            _ => random_covered(*view, &mut self.rng),
        };
        Move::guessed(Action::Reveal(pos))
    }
}

/// The covered, unflagged tiles next to an uncovered number, row by row.
fn frontier(view: BoardView<'_>) -> Vec<Pos> {
    view.tiles()
        .filter(|&(_, tile)| tile == TileView::Hidden)
        .map(|(pos, _)| pos)
        .filter(|&pos| {
            neighbours(view, pos)
                .any(|near| matches!(view.tile(near), Some(TileView::Revealed(n)) if n > 0))
        })
        .collect()
}

/// The first move a single uncovered number proves, if any.
fn single_number_move(view: BoardView<'_>) -> Option<Move> {
    for (pos, tile) in view.tiles() {
        let TileView::Revealed(number) = tile else {
            continue;
        };
        if number == 0 {
            continue;
        }
        let mut hidden = None;
        let mut hidden_count = 0_u8;
        let mut flags = 0_u8;
        for neighbour in neighbours(view, pos) {
            match view.tile(neighbour) {
                Some(TileView::Hidden) => {
                    hidden.get_or_insert(neighbour);
                    hidden_count += 1;
                }
                // A detonated mine is as known as a flagged one.
                Some(TileView::Flagged | TileView::Detonated) => flags += 1,
                _ => {}
            }
        }
        let Some(first_hidden) = hidden else {
            continue;
        };
        if flags == number {
            return Some(Move::deduced(Action::Reveal(first_hidden)));
        }
        if flags + hidden_count == number {
            return Some(Move::deduced(Action::ToggleFlag(first_hidden)));
        }
    }
    None
}

/// The up to eight tiles around `pos` that lie on the board.
pub(crate) fn neighbours(view: BoardView<'_>, pos: Pos) -> impl Iterator<Item = Pos> + use<> {
    let (width, height) = (view.width(), view.height());
    let xs = pos.x.saturating_sub(1)..=(pos.x + 1).min(width - 1);
    let ys = pos.y.saturating_sub(1)..=(pos.y + 1).min(height - 1);
    ys.flat_map(move |y| xs.clone().map(move |x| Pos::new(x, y)))
        .filter(move |&other| other != pos)
}

/// A uniformly chosen covered, unflagged tile. While a board is in play one
/// always exists, unless an agent flagged safe tiles; then this returns the
/// top-left tile, which the board refuses, and the game is abandoned.
fn random_covered(view: BoardView<'_>, rng: &mut GameRng) -> Pos {
    let covered: Vec<Pos> = view
        .tiles()
        .filter(|&(_, tile)| tile == TileView::Hidden)
        .map(|(pos, _)| pos)
        .collect();
    let Ok(len) = u64::try_from(covered.len()) else {
        unreachable!("a board has at most u32::MAX tiles");
    };
    if len == 0 {
        return Pos::new(0, 0);
    }
    let index = usize::try_from(rng.below(len)).expect("the index is below the length");
    covered[index]
}

/// The built-in agents, by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentKind {
    /// [`RandomAgent`].
    Random,
    /// [`RulesAgent`].
    Rules,
    /// [`SolverAgent`].
    Solver,
    /// [`FallibleAgent`].
    Fallible,
}

impl AgentKind {
    /// Every built-in agent.
    pub const ALL: [Self; 4] = [Self::Random, Self::Rules, Self::Solver, Self::Fallible];

    /// The agent's name on the command line and in replays.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::Rules => "rules",
            Self::Solver => "solver",
            Self::Fallible => "fallible",
        }
    }

    /// The agent called `name`, if there is one.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// A fresh agent of this kind for the game with `seed`.
    #[must_use]
    pub fn build(self, seed: u64) -> Box<dyn Agent> {
        match self {
            Self::Random => Box::new(RandomAgent::new(seed)),
            Self::Rules => Box::new(RulesAgent::new(seed)),
            Self::Solver => Box::new(SolverAgent::new()),
            Self::Fallible => Box::new(FallibleAgent::new(seed)),
        }
    }
}

impl fmt::Display for AgentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use mineswept_core::{Board, BoardConfig, BoardView};

    use super::*;
    use crate::game::{Outcome, play};

    const SMALL: BoardConfig = BoardConfig::new(9, 9, 10);

    #[test]
    fn same_seed_same_game() {
        for kind in AgentKind::ALL {
            for seed in 0..20 {
                let first = play(SMALL, seed, kind.build(seed).as_mut()).unwrap();
                let second = play(SMALL, seed, kind.build(seed).as_mut()).unwrap();
                assert_eq!(first, second, "{kind} with seed {seed}");
            }
        }
    }

    #[test]
    fn first_move_is_never_a_guess() {
        for kind in AgentKind::ALL {
            for seed in 0..50 {
                let record = play(SMALL, seed, kind.build(seed).as_mut()).unwrap();
                assert!(!record.moves[0].guess, "{kind} with seed {seed}");
            }
        }
    }

    /// Rules agent plays only proven moves: checked against the mines of the
    /// finished board.
    #[test]
    fn rules_agent_deductions_are_sound() {
        for seed in 0..1000 {
            let record = play(SMALL, seed, &mut RulesAgent::new(seed)).unwrap();
            assert!(
                matches!(record.outcome, Outcome::Won | Outcome::Lost),
                "seed {seed}: {:?}",
                record.outcome
            );
            let mut board = Board::new(SMALL, seed).unwrap();
            for action in record.actions() {
                board.apply(action).unwrap();
            }
            let mines = &board.view().game_over().expect("finished").mines;
            for mv in record.moves.iter().filter(|mv| !mv.guess) {
                match mv.action {
                    Action::Reveal(pos) => {
                        assert!(!mines.contains(&pos), "seed {seed}: revealed mine {pos}");
                    }
                    Action::ToggleFlag(pos) => {
                        assert!(mines.contains(&pos), "seed {seed}: flagged safe {pos}");
                    }
                    Action::Chord(pos) | Action::MarkBoss(pos) => {
                        panic!("seed {seed}: unexpected {:?} at {pos}", mv.action)
                    }
                }
            }
        }
    }

    /// Whether `pos` holds a mine: probed on a copy, unflagging it first.
    fn is_mine(board: &Board, pos: Pos) -> bool {
        let mut copy = board.clone();
        if copy.view().tile(pos) == Some(TileView::Flagged) {
            copy.apply(Action::ToggleFlag(pos)).unwrap();
        }
        copy.apply(Action::Reveal(pos))
            .unwrap()
            .iter()
            .any(|event| matches!(event, mineswept_core::GameEvent::MineHit { .. }))
    }

    /// On boards that survive mine hits, the rules agent's deductions stay
    /// sound next to detonated mines.
    #[test]
    fn rules_agent_reads_detonated_mines() {
        let mut beside_detonated = 0;
        for seed in 0..300 {
            let mut board =
                Board::with_mine_hits(SMALL, seed, mineswept_core::MineHits::Survive).unwrap();
            let mut agent = RulesAgent::new(seed);
            for _ in 0..400 {
                if board.status() == mineswept_core::BoardStatus::Won {
                    break;
                }
                let mv = agent.next_move(&board.view());
                if !mv.guess && board.view().mines_hit() > 0 {
                    let (Action::Reveal(pos) | Action::ToggleFlag(pos)) = mv.action else {
                        panic!("seed {seed}: unexpected {:?}", mv.action);
                    };
                    let flagging = matches!(mv.action, Action::ToggleFlag(_));
                    assert_eq!(
                        is_mine(&board, pos),
                        flagging,
                        "seed {seed}: {:?}",
                        mv.action
                    );
                    beside_detonated += 1;
                }
                board.apply(mv.action).unwrap();
            }
        }
        assert!(
            beside_detonated > 100,
            "only {beside_detonated} deductions after a mine hit"
        );
    }

    /// Solver agent plays only proven moves: no deduced move uncovers a mine.
    #[test]
    fn solver_agent_deductions_are_sound() {
        for seed in 0..1000 {
            let record = play(SMALL, seed, &mut SolverAgent::new()).unwrap();
            assert!(
                matches!(record.outcome, Outcome::Won | Outcome::Lost),
                "seed {seed}: {:?}",
                record.outcome
            );
            let mut board = Board::new(SMALL, seed).unwrap();
            for action in record.actions() {
                board.apply(action).unwrap();
            }
            let mines = &board.view().game_over().expect("finished").mines;
            for mv in &record.moves {
                let Action::Reveal(pos) = mv.action else {
                    panic!("seed {seed}: the solver agent played {:?}", mv.action);
                };
                if !mv.guess {
                    assert!(!mines.contains(&pos), "seed {seed}: revealed mine {pos}");
                }
            }
        }
    }

    /// Fallible agent: deduced moves never uncover a mine, and guesses are
    /// next to a number whenever some covered tile is.
    #[test]
    fn fallible_agent_deductions_are_sound_and_guesses_on_the_frontier() {
        struct Checked(FallibleAgent, u32);
        impl Agent for Checked {
            fn next_move(&mut self, view: &BoardView<'_>) -> Move {
                let mv = self.0.next_move(view);
                let Action::Reveal(pos) = mv.action else {
                    panic!("the fallible agent played {:?}", mv.action);
                };
                assert_eq!(view.tile(pos), Some(TileView::Hidden));
                let edge = frontier(*view);
                if mv.guess && !edge.is_empty() {
                    assert!(edge.contains(&pos), "{pos} is off the frontier");
                    self.1 += 1;
                }
                mv
            }
        }
        let mut guesses = 0;
        for seed in 0..500 {
            let mut agent = Checked(FallibleAgent::new(seed), 0);
            let record = play(SMALL, seed, &mut agent).unwrap();
            guesses += agent.1;
            let mut board = Board::new(SMALL, seed).unwrap();
            for action in record.actions() {
                board.apply(action).unwrap();
            }
            let mines = &board.view().game_over().expect("finished").mines;
            for mv in record.moves.iter().filter(|mv| !mv.guess) {
                let Action::Reveal(pos) = mv.action else {
                    unreachable!()
                };
                assert!(!mines.contains(&pos), "seed {seed}: revealed mine {pos}");
            }
        }
        assert!(guesses > 0);
    }

    /// Random agent's moves: checks each move against the view it was chosen
    /// from.
    #[test]
    fn random_agent_reveals_covered_unflagged_tiles() {
        struct Checked(RandomAgent);
        impl Agent for Checked {
            fn next_move(&mut self, view: &BoardView<'_>) -> Move {
                let mv = self.0.next_move(view);
                let Action::Reveal(pos) = mv.action else {
                    panic!("random agent played {:?}", mv.action);
                };
                assert_eq!(view.tile(pos), Some(TileView::Hidden));
                mv
            }
        }
        for seed in 0..200 {
            let record = play(SMALL, seed, &mut Checked(RandomAgent::new(seed))).unwrap();
            assert!(matches!(record.outcome, Outcome::Won | Outcome::Lost));
            assert!(record.moves[1..].iter().all(|mv| mv.guess));
        }
    }

    #[test]
    fn agent_names_round_trip() {
        for kind in AgentKind::ALL {
            assert_eq!(AgentKind::from_name(kind.name()), Some(kind));
        }
        assert_eq!(AgentKind::from_name("oracle"), None);
    }

    #[test]
    fn neighbours_stay_on_the_board() {
        let board = Board::new(BoardConfig::new(3, 2, 1), 0).unwrap();
        let view = board.view();
        let corner: Vec<Pos> = neighbours(view, Pos::new(0, 0)).collect();
        assert_eq!(corner, [Pos::new(1, 0), Pos::new(0, 1), Pos::new(1, 1)]);
        assert_eq!(neighbours(view, Pos::new(1, 1)).count(), 5);
    }
}
