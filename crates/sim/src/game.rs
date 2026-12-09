//! Playing one board to the end with an agent.

use mineswept_core::{
    Action, Board, BoardConfig, BoardStatus, BoardView, ConfigError, Rejection, TileView,
};

use crate::agent::{Agent, Move};

/// Why a game ended without being won or lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Abandoned {
    /// The agent chose an action the board refused.
    Refused {
        /// The refused action.
        action: Action,
        /// Why the board refused it.
        rejection: Rejection,
    },
    /// The game reached [`action_limit`] actions without finishing.
    ActionLimit,
}

/// How a game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Every safe tile was uncovered.
    Won,
    /// A mine was uncovered.
    Lost,
    /// The game stopped before it was won or lost.
    Abandoned(Abandoned),
}

impl Outcome {
    /// `won`, `lost` or `abandoned`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Won => "won",
            Self::Lost => "lost",
            Self::Abandoned(_) => "abandoned",
        }
    }
}

/// Everything about one played game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRecord {
    /// The board size.
    pub config: BoardConfig,
    /// The board's seed.
    pub seed: u64,
    /// Every move played, in order. A refused move is the last one.
    pub moves: Vec<Move>,
    /// How the game ended.
    pub outcome: Outcome,
    /// How many safe tiles were uncovered when the game ended.
    pub uncovered: u32,
}

impl GameRecord {
    /// The actions played, in order.
    pub fn actions(&self) -> impl Iterator<Item = Action> + '_ {
        self.moves.iter().map(|mv| mv.action)
    }

    /// How many moves were guesses.
    #[must_use]
    pub fn guesses(&self) -> usize {
        self.moves.iter().filter(|mv| mv.guess).count()
    }

    /// The share of the board's safe tiles uncovered when the game ended,
    /// from 0 to 1.
    #[must_use]
    pub fn uncovered_share(&self) -> f64 {
        let safe = self.config.tile_count() - self.config.mines;
        f64::from(self.uncovered) / f64::from(safe)
    }
}

/// The most actions a game may take: four per tile. Each tile needs at most
/// one reveal and one flag, so an agent that gets there is going round in
/// circles.
#[must_use]
pub fn action_limit(config: BoardConfig) -> usize {
    usize::try_from(config.tile_count())
        .unwrap_or(usize::MAX)
        .saturating_mul(4)
}

/// Plays the board with `config` and `seed` with `agent` until it is won,
/// lost or abandoned.
///
/// # Errors
///
/// Returns a [`ConfigError`] when `config` is not a playable board.
pub fn play(
    config: BoardConfig,
    seed: u64,
    agent: &mut dyn Agent,
) -> Result<GameRecord, ConfigError> {
    let mut board = Board::new(config, seed)?;
    let limit = action_limit(config);
    let mut moves = Vec::new();
    let outcome = loop {
        match board.status() {
            BoardStatus::Won => break Outcome::Won,
            BoardStatus::Lost => break Outcome::Lost,
            BoardStatus::NotStarted | BoardStatus::InProgress => {}
        }
        if moves.len() >= limit {
            break Outcome::Abandoned(Abandoned::ActionLimit);
        }
        let mv = agent.next_move(&board.view());
        moves.push(mv);
        if let Err(rejection) = board.apply(mv.action) {
            break Outcome::Abandoned(Abandoned::Refused {
                action: mv.action,
                rejection,
            });
        }
    };
    Ok(GameRecord {
        config,
        seed,
        moves,
        outcome,
        uncovered: uncovered_safe_tiles(board.view()),
    })
}

/// How many safe tiles are uncovered.
pub(crate) fn uncovered_safe_tiles(view: BoardView<'_>) -> u32 {
    let count = view
        .tiles()
        .filter(|&(_, tile)| matches!(tile, TileView::Revealed(_)))
        .count();
    u32::try_from(count).expect("a board has at most u32::MAX tiles")
}

#[cfg(test)]
mod tests {
    use mineswept_core::{BoardView, Pos};

    use super::*;

    /// Plays a fixed list of moves, then repeats the last one forever.
    struct Scripted(Vec<Move>, usize);

    impl Agent for Scripted {
        fn next_move(&mut self, _: &BoardView<'_>) -> Move {
            let mv = self.0[self.1.min(self.0.len() - 1)];
            self.1 += 1;
            mv
        }
    }

    fn scripted(actions: &[Action]) -> Scripted {
        Scripted(actions.iter().copied().map(Move::deduced).collect(), 0)
    }

    /// On a 2x2 board with 3 mines, the first reveal wins.
    #[test]
    fn won_game() {
        let config = BoardConfig::new(2, 2, 3);
        let record = play(config, 1, &mut scripted(&[Action::Reveal(Pos::new(0, 0))])).unwrap();
        assert_eq!(record.outcome, Outcome::Won);
        assert_eq!(record.moves.len(), 1);
        assert_eq!(record.uncovered, 1);
        assert!((record.uncovered_share() - 1.0).abs() < f64::EPSILON);
    }

    /// On a 2x2 board with 2 mines, after the safe first reveal, revealing
    /// every other tile in turn must hit a mine before the board is won.
    #[test]
    fn lost_game() {
        let config = BoardConfig::new(2, 2, 2);
        let actions = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(x, y)| Action::Reveal(Pos::new(x, y)));
        let lost = (0..20)
            .map(|seed| play(config, seed, &mut scripted(&actions)).unwrap())
            .find(|record| record.outcome == Outcome::Lost)
            .expect("some seed loses");
        assert!(lost.uncovered < 2);
    }

    #[test]
    fn refused_action_ends_the_game() {
        let config = BoardConfig::new(4, 4, 3);
        let corner = Action::Reveal(Pos::new(0, 0));
        let record = play(
            config,
            3,
            &mut scripted(&[corner, Action::Reveal(Pos::new(9, 9))]),
        )
        .unwrap();
        assert_eq!(
            record.outcome,
            Outcome::Abandoned(Abandoned::Refused {
                action: Action::Reveal(Pos::new(9, 9)),
                rejection: Rejection::OutOfBounds(Pos::new(9, 9)),
            })
        );
        assert_eq!(
            record.moves.last().unwrap().action,
            Action::Reveal(Pos::new(9, 9))
        );
    }

    #[test]
    fn runaway_agent_hits_the_action_limit() {
        let config = BoardConfig::new(4, 4, 3);
        let record = play(
            config,
            3,
            &mut scripted(&[Action::ToggleFlag(Pos::new(0, 0))]),
        )
        .unwrap();
        assert_eq!(record.outcome, Outcome::Abandoned(Abandoned::ActionLimit));
        assert_eq!(record.moves.len(), action_limit(config));
        assert_eq!(record.moves.len(), 64);
    }

    #[test]
    fn invalid_config_is_an_error() {
        let config = BoardConfig::new(2, 2, 4);
        assert!(play(config, 0, &mut scripted(&[Action::Reveal(Pos::new(0, 0))])).is_err());
    }
}
