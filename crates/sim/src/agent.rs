//! The interface between the simulator and the agents that play boards.

use mineswept_core::{Action, BoardView, GameRng};

/// One action chosen by an agent, and whether the agent knew it was safe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
    /// The action to apply to the board.
    pub action: Action,
    /// `true` when the agent could not prove the action safe.
    pub guess: bool,
}

impl Move {
    /// An action the agent proved safe (or that the rules make safe, such as
    /// a board's first reveal).
    #[must_use]
    pub const fn deduced(action: Action) -> Self {
        Self {
            action,
            guess: false,
        }
    }

    /// An action the agent could not prove safe.
    #[must_use]
    pub const fn guessed(action: Action) -> Self {
        Self {
            action,
            guess: true,
        }
    }
}

/// Something that plays boards, one action at a time.
///
/// An agent only ever receives a [`BoardView`], which hides the mines while
/// the board is in play. The runner never asks an agent to move on a
/// finished board.
pub trait Agent {
    /// Chooses the next action for a board that is not finished.
    fn next_move(&mut self, view: &BoardView<'_>) -> Move;
}

/// Mixed into a game's seed to seed its agent, so the agent's random choices
/// are independent of the board's mine placement, which uses the seed as is.
pub const AGENT_SALT: u64 = 0xA6E7_5EED_D1CE_0001;

/// The random number generator an agent playing the game with `seed` uses.
#[must_use]
pub fn agent_rng(seed: u64) -> GameRng {
    GameRng::new(seed ^ AGENT_SALT)
}
