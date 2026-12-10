//! `MINESWEPT_NO_GUESS=1` with single boards (`MINESWEPT_BOARD`): every
//! board is swapped, at the player's first reveal, for one that can be won
//! without guessing. Runs keep their boards.
//!
//! Where mines go depends on the first tile revealed, so the swap waits for
//! it. The new board has the same size and flags and nothing uncovered, so
//! the tiles on screen are unchanged; the HUD shows the new seed.

use bevy::prelude::*;
use mineswept_core::{Action, BoardStatus, TileView};
use mineswept_solver::{SwapError, no_guess_board};

use crate::game::{Game, Play};
use crate::{AppState, PlayerAction, apply_actions, start_new_game};

pub fn plugin(app: &mut App) {
    info!("MINESWEPT_NO_GUESS: boards are swapped for no-guess boards at the first reveal");
    app.add_systems(
        Update,
        swap_for_no_guess
            .after(start_new_game)
            .before(apply_actions)
            .run_if(in_state(AppState::Playing)),
    );
}

/// Before this frame's actions are applied: if the board has not started and
/// an action reveals a hidden tile, swaps the board for its no-guess version
/// for that tile.
fn swap_for_no_guess(mut actions: MessageReader<PlayerAction>, mut game: ResMut<Game>) {
    let Play::Board(board) = &mut game.play else {
        return;
    };
    for PlayerAction(action) in actions.read() {
        if board.status() != BoardStatus::NotStarted {
            return;
        }
        let Action::Reveal(first) = *action else {
            continue;
        };
        if board.view().tile(first) != Some(TileView::Hidden) {
            continue;
        }
        let base_seed = board.seed();
        match no_guess_board(board, first) {
            Ok((swapped, found)) => {
                *board = swapped;
                info!(
                    "no-guess board: seed {} after {} attempts (base seed {base_seed})",
                    found.seed, found.attempts
                );
            }
            Err(SwapError::Generate(error)) => {
                warn!("{error} from base seed {base_seed}; playing it as it is");
            }
            Err(SwapError::Started) => unreachable!("checked above"),
        }
        return;
    }
}
