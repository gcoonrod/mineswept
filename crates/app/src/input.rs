//! Turns clicks and keys into messages. Never changes the board itself.

use bevy::diagnostic::FrameCount;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use mineswept_core::{Action, BoardStatus, Pos, TileView};

use crate::config::{Settings, fresh_seed};
use crate::game::Game;
use crate::view::Tile;
use crate::{AppState, ClickLatency, LeaveRun, NewGame, PlayerAction};

pub fn plugin(app: &mut App) {
    app.add_systems(Update, restart_on_key);
}

/// The action a click sends: left reveals a hidden tile or chords a revealed
/// one, right toggles a flag, middle chords.
pub fn click_action(button: PointerButton, tile: Option<TileView>, pos: Pos) -> Action {
    match button {
        PointerButton::Primary => match tile {
            Some(TileView::Revealed(_)) => Action::Chord(pos),
            _ => Action::Reveal(pos),
        },
        PointerButton::Secondary => Action::ToggleFlag(pos),
        PointerButton::Middle => Action::Chord(pos),
    }
}

/// The action a click sends while a boss board waits for the mark: any
/// button on a covered tile marks it, and a revealed tile ignores clicks.
pub fn mark_action(tile: Option<TileView>, pos: Pos) -> Option<Action> {
    matches!(tile, Some(TileView::Hidden | TileView::Flagged)).then_some(Action::MarkBoss(pos))
}

/// Observer on every tile.
pub fn on_tile_click(
    click: On<PointerClick>,
    tiles: Query<&Tile>,
    game: Res<Game>,
    real_time: Res<Time<Real>>,
    frame_count: Res<FrameCount>,
    mut latency: ResMut<ClickLatency>,
    mut actions: MessageWriter<PlayerAction>,
) {
    let Ok(tile) = tiles.get(click.entity) else {
        return;
    };
    let Some(board) = game.board_view() else {
        return;
    };
    let action = if board.status() == BoardStatus::AwaitingMark {
        let Some(action) = mark_action(board.tile(tile.pos), tile.pos) else {
            return;
        };
        action
    } else {
        click_action(click.button, board.tile(tile.pos), tile.pos)
    };
    latency.clicked = Some((real_time.elapsed(), frame_count.0));
    actions.write(PlayerAction(action));
}

/// R leaves the run for the profile screen, at any time. Single boards, and
/// runs started by developer overrides, restart at once with a fresh seed.
pub fn restart_on_key(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    mut leave: MessageWriter<LeaveRun>,
    mut new_game: MessageWriter<NewGame>,
) {
    if !keys.just_pressed(KeyCode::KeyR) || *state.get() == AppState::Profile {
        return;
    }
    if settings.single_board.is_some() || settings.skip_screen {
        new_game.write(NewGame {
            seed: fresh_seed(),
            setup: settings.setup,
            recorded: false,
        });
    } else {
        leave.write(LeaveRun);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: Pos = Pos::new(3, 4);

    #[test]
    fn left_click_on_a_hidden_tile_reveals() {
        let action = click_action(PointerButton::Primary, Some(TileView::Hidden), POS);
        assert_eq!(action, Action::Reveal(POS));
    }

    #[test]
    fn left_click_on_a_revealed_number_chords() {
        let action = click_action(PointerButton::Primary, Some(TileView::Revealed(2)), POS);
        assert_eq!(action, Action::Chord(POS));
    }

    #[test]
    fn left_click_on_a_flag_tries_to_reveal() {
        // The board refuses it; the screen does not change.
        let action = click_action(PointerButton::Primary, Some(TileView::Flagged), POS);
        assert_eq!(action, Action::Reveal(POS));
    }

    #[test]
    fn right_click_toggles_a_flag() {
        for tile in [TileView::Hidden, TileView::Flagged, TileView::Revealed(1)] {
            let action = click_action(PointerButton::Secondary, Some(tile), POS);
            assert_eq!(action, Action::ToggleFlag(POS));
        }
    }

    #[test]
    fn middle_click_chords() {
        for tile in [TileView::Hidden, TileView::Revealed(3)] {
            let action = click_action(PointerButton::Middle, Some(tile), POS);
            assert_eq!(action, Action::Chord(POS));
        }
    }

    #[test]
    fn marking_a_tile() {
        for tile in [TileView::Hidden, TileView::Flagged] {
            assert_eq!(mark_action(Some(tile), POS), Some(Action::MarkBoss(POS)));
        }
    }

    #[test]
    fn revealed_tiles_ignore_clicks() {
        for tile in [TileView::Revealed(2), TileView::Detonated] {
            assert_eq!(mark_action(Some(tile), POS), None);
        }
        assert_eq!(mark_action(None, POS), None);
    }
}
