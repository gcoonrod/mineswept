//! Runs for Mineswept: a seeded descent through rooms, played as one game.
//!
//! A [`Run`] is a fixed list of board rooms, one per floor ([`FLOORS`]),
//! growing larger and denser with depth. The player starts with
//! [`STARTING_HEALTH`]; every mine revealed costs one, and the board goes on
//! (its mines are detonated, see [`MineHits::Survive`]). The run is lost
//! when health reaches 0, and won by clearing the last room.
//!
//! Like a board, a run is driven by actions and answers with events, and is
//! fully reproducible from its seed and the actions played
//! ([`Run::replay`]). Each room's board seed depends only on the run's seed
//! and the room's position ([`room_seed`]).
//!
//! ```
//! use mineswept_core::{Action, Pos};
//! use mineswept_run::{Run, RunAction, RunEvent, STARTING_HEALTH};
//!
//! let mut run = Run::new(42);
//! assert_eq!(run.view().health(), STARTING_HEALTH);
//! assert_eq!(run.view().room(), 0);
//!
//! // The first reveal of a board is always safe.
//! let events = run.apply(RunAction::Board(Action::Reveal(Pos::new(4, 4)))).unwrap();
//! assert!(matches!(events[0], RunEvent::Board(_)));
//!
//! // Moving on is refused until the room's board is won.
//! assert!(run.apply(RunAction::NextRoom).is_err());
//! ```
//!
//! This crate must never depend on a game engine.

#![forbid(unsafe_code)]

use mineswept_core::{
    Action, Board, BoardConfig, BoardStatus, BoardView, GameEvent, GameRng, MineHits, Rejection,
};

#[cfg(test)]
mod tests;

/// Health at the start of a run.
pub const STARTING_HEALTH: u8 = 3;

/// The board of each room, one room per floor, never easier than the last.
pub const FLOORS: [BoardConfig; 6] = [
    BoardConfig::new(9, 9, 10),
    BoardConfig::new(9, 9, 12),
    BoardConfig::new(12, 12, 22),
    BoardConfig::new(16, 16, 40),
    BoardConfig::new(16, 16, 46),
    BoardConfig::new(30, 16, 99),
];

/// Mixed into the run's seed to derive room seeds.
const ROOM_SALT: u64 = 0x5255_4E5F_524F_4F4D;

/// The board seed of room `room` (0-based) in a run seeded with `run_seed`.
/// It depends on nothing else, so nothing played or drawn elsewhere in the
/// run changes which board a room gets.
#[must_use]
pub fn room_seed(run_seed: u64, room: usize) -> u64 {
    // usize fits in u64 on every supported platform.
    let index = u64::try_from(room).unwrap_or(u64::MAX);
    GameRng::new(run_seed ^ ROOM_SALT.wrapping_mul(index.wrapping_add(1))).next_u64()
}

/// Something the player does in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunAction {
    /// An action on the current room's board.
    Board(Action),
    /// Leave a cleared room for the next one.
    NextRoom,
}

/// Something that happened in a run as the result of a [`RunAction`].
///
/// For one action the events come in this order: the board's events, each
/// mine hit followed by the health lost; then [`RunEvent::RoomCleared`] (and
/// [`RunEvent::RunWon`] for the last room) if the board was won; and
/// [`RunEvent::RunLost`] if health reached 0. Losing takes precedence: a
/// board won by the same action that takes the last health clears nothing.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunEvent {
    /// An event on the current room's board.
    Board(GameEvent),
    /// A mine cost health; `health` is what is left.
    HealthLost {
        /// Health left.
        health: u8,
    },
    /// The room's board was won.
    RoomCleared {
        /// The room, 0-based.
        room: usize,
    },
    /// The player moved on to a new room, whose board is not yet started.
    RoomEntered {
        /// The room, 0-based.
        room: usize,
        /// Its board's size and mine count.
        config: BoardConfig,
        /// Its board's seed.
        seed: u64,
    },
    /// The last room was cleared.
    RunWon,
    /// Health reached 0.
    RunLost,
}

/// Why a [`RunAction`] was refused. A refused action never changes the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunRejection {
    /// The board refused the action.
    Board(Rejection),
    /// The current room's board is not won yet.
    RoomNotCleared,
    /// The run is already won or lost.
    RunOver,
}

/// Where a run is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunStatus {
    /// Being played.
    InProgress,
    /// The last room was cleared.
    Won,
    /// Health ran out.
    Lost,
}

/// A run: rooms of boards, played in order, with health.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    seed: u64,
    room: usize,
    board: Board,
    health: u8,
    status: RunStatus,
}

impl Run {
    /// A new run, in its first room with full health.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            room: 0,
            board: room_board(seed, 0),
            health: STARTING_HEALTH,
            status: RunStatus::InProgress,
        }
    }

    /// The run's seed.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// What the player may see of the run.
    #[must_use]
    pub const fn view(&self) -> RunView<'_> {
        RunView { run: self }
    }

    /// Plays one action. Returns the events it caused, in order, or the
    /// reason it was refused.
    ///
    /// # Errors
    ///
    /// Returns a [`RunRejection`] when the action is not allowed. A refused
    /// action leaves the run exactly as it was.
    pub fn apply(&mut self, action: RunAction) -> Result<Vec<RunEvent>, RunRejection> {
        if self.status != RunStatus::InProgress {
            return Err(RunRejection::RunOver);
        }
        match action {
            RunAction::NextRoom => {
                if self.board.status() != BoardStatus::Won {
                    return Err(RunRejection::RoomNotCleared);
                }
                self.room += 1;
                self.board = room_board(self.seed, self.room);
                Ok(vec![RunEvent::RoomEntered {
                    room: self.room,
                    config: self.board.config(),
                    seed: self.board.seed(),
                }])
            }
            RunAction::Board(action) => {
                let board_events = self.board.apply(action).map_err(RunRejection::Board)?;
                let mut events = Vec::with_capacity(board_events.len() + 2);
                for event in board_events {
                    let hit = matches!(event, GameEvent::MineHit { .. });
                    events.push(RunEvent::Board(event));
                    if hit && self.health > 0 {
                        self.health -= 1;
                        events.push(RunEvent::HealthLost {
                            health: self.health,
                        });
                    }
                }
                if self.health == 0 {
                    self.status = RunStatus::Lost;
                    events.push(RunEvent::RunLost);
                } else if self.board.status() == BoardStatus::Won {
                    events.push(RunEvent::RoomCleared { room: self.room });
                    if self.room + 1 == FLOORS.len() {
                        self.status = RunStatus::Won;
                        events.push(RunEvent::RunWon);
                    }
                }
                Ok(events)
            }
        }
    }

    /// Plays `actions` on a new run seeded with `seed`, returning the run
    /// and every event in order.
    ///
    /// # Errors
    ///
    /// Returns the index of the first refused action and why.
    pub fn replay(
        seed: u64,
        actions: &[RunAction],
    ) -> Result<(Self, Vec<RunEvent>), (usize, RunRejection)> {
        let mut run = Self::new(seed);
        let mut events = Vec::new();
        for (index, &action) in actions.iter().enumerate() {
            events.extend(run.apply(action).map_err(|rejection| (index, rejection))?);
        }
        Ok((run, events))
    }
}

/// The board of room `room` in a run seeded with `seed`: it survives mine
/// hits, because mines cost health instead.
fn room_board(seed: u64, room: usize) -> Board {
    Board::with_mine_hits(FLOORS[room], room_seed(seed, room), MineHits::Survive)
        .expect("the floor table holds valid boards")
}

/// A read-only view of a run, exposing only what the player may see.
#[derive(Debug, Clone, Copy)]
pub struct RunView<'a> {
    run: &'a Run,
}

impl<'a> RunView<'a> {
    /// Health left.
    #[must_use]
    pub const fn health(&self) -> u8 {
        self.run.health
    }

    /// The current room, 0-based.
    #[must_use]
    pub const fn room(&self) -> usize {
        self.run.room
    }

    /// How many rooms the run has.
    #[must_use]
    pub const fn room_count(&self) -> usize {
        FLOORS.len()
    }

    /// Where the run is.
    #[must_use]
    pub const fn status(&self) -> RunStatus {
        self.run.status
    }

    /// The current room's board, as the player sees it.
    #[must_use]
    pub const fn board(&self) -> BoardView<'a> {
        self.run.board.view()
    }
}
