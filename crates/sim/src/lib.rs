//! Headless play of Mineswept boards and runs.
//!
//! Agents ([`Agent`]) play seeded boards through the same action-in,
//! events-out interface as the game, seeing only what a player sees. The
//! simulator plays batches of games for statistics ([`run_batch`]) and
//! records single games as replays ([`Replay`]) that reproduce them exactly.
//! It also plays whole runs ([`play_run`], [`run_runs`]): an agent plays
//! each room, and a path policy ([`PathPolicy`]) chooses the next room.

#![forbid(unsafe_code)]

mod agent;
mod agents;
mod batch;
mod game;
mod progress;
pub mod replay;
mod runs;

pub use agent::{AGENT_SALT, Agent, Move, agent_rng};
pub use agents::{AgentKind, FallibleAgent, RandomAgent, RulesAgent, SolverAgent};
pub use batch::{BatchReport, KEPT_LOSSES, run_batch, wilson_interval};
pub use game::{
    Abandoned, Boards, GameRecord, NoGuessResult, Outcome, action_limit, play, play_boards,
};
pub use progress::{ProgressReport, progress};
pub use replay::{Ending, Replay, record_text};
pub use runs::{
    BossEnding, CautiousPath, PathKind, PathPolicy, RandomPath, RunAbandoned, RunBatchReport,
    RunOptions, RunOutcome, RunRecord, Skip, event_from_name, item_from_name, item_name,
    loadout_from_name, loadout_name, play_run, relic_from_name, run_runs,
};

use mineswept_core::BoardConfig;

/// The board size as `W,H,M`, the form the app's `MINESWEPT_BOARD` uses.
#[must_use]
pub fn board_spec(config: BoardConfig) -> String {
    format!("{},{},{}", config.width, config.height, config.mines)
}

/// Reads a board size written as `W,H,M` and checks it is playable.
///
/// ```
/// use mineswept_sim::parse_board;
///
/// assert_eq!(parse_board("16, 16, 40").unwrap().mines, 40);
/// assert!(parse_board("3,3,9").is_err());
/// ```
///
/// # Errors
///
/// Returns a message when the text is not three numbers or the board is not
/// playable.
pub fn parse_board(text: &str) -> Result<BoardConfig, String> {
    let parts: Vec<&str> = text.split(',').map(str::trim).collect();
    let [width, height, mines] = parts[..] else {
        return Err(format!("{text:?} is not a board size: expected W,H,M"));
    };
    let number = |part: &str| format!("{part:?} is not a valid number in board size {text:?}");
    let config = BoardConfig::new(
        width.parse().map_err(|_| number(width))?,
        height.parse().map_err(|_| number(height))?,
        mines.parse().map_err(|_| number(mines))?,
    );
    config
        .validate()
        .map_err(|error| format!("board size {text:?}: {error}"))?;
    Ok(config)
}
