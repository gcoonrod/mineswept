//! Hints: H shows the solver's hint for the board as a coloured frame around
//! one tile, and describes it in the HUD. The hint comes from
//! `mineswept-solver`; this module only shows it.

use bevy::prelude::*;
use mineswept_run::RunRejection;
use mineswept_solver::{Hint, HintKind, hint};

use crate::game::Game;
use crate::view::{GAP, TILE_SIZE, TileIndex};
use crate::{AppState, NewGame, PlayerAction, apply_actions, start_new_game};

/// Frame colour for a proven-safe tile.
pub const HINT_SAFE: Color = Color::srgb(0.35, 0.8, 0.45);
/// Frame colour for a wrong flag.
pub const HINT_WRONG_FLAG: Color = Color::srgb(0.85, 0.35, 0.75);
/// Frame colour for the safest guess.
pub const HINT_GUESS: Color = Color::srgb(0.95, 0.75, 0.25);

/// The hint on screen, how many hints the current single board has used,
/// and whether the run just ran out of hint charges.
#[derive(Resource, Debug, Default)]
pub struct Hints {
    /// Shown until the next action, a new room or a new run.
    pub shown: Option<Hint>,
    /// Hints given on the current single board. Runs count charges instead.
    pub used: u32,
    /// H was pressed in a run with no charges left; shown until the next
    /// action, a new room or a new run.
    pub out_of_charges: bool,
}

/// The frame drawn behind the hinted tile, showing in the gap around it.
#[derive(Component)]
struct HintFrame;

pub fn plugin(app: &mut App) {
    app.init_resource::<Hints>()
        .add_systems(Startup, spawn_frame)
        .add_systems(OnExit(AppState::Playing), |mut hints: ResMut<Hints>| {
            // Leaving the board (for the map or the end) ends its hint.
            clear_hint(&mut hints);
        })
        .add_systems(
            Update,
            (
                reset_on_new_board.after(start_new_game),
                clear_on_action.after(apply_actions),
                hint_on_key
                    .after(reset_on_new_board)
                    .after(clear_on_action)
                    .run_if(in_state(AppState::Playing)),
                update_frame.after(hint_on_key),
            ),
        );
}

fn spawn_frame(mut commands: Commands) {
    commands.spawn((
        HintFrame,
        Sprite::from_color(HINT_SAFE, Vec2::splat(TILE_SIZE + 2.0 * GAP)),
        Transform::from_xyz(0.0, 0.0, -0.5),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

/// H shows the hint for the board as it is now. Asking again before
/// anything changes shows the same hint and costs nothing. In a run a new
/// hint spends a charge; with none left, no hint is shown.
pub fn hint_on_key(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Game>,
    mut hints: ResMut<Hints>,
) {
    if keys.just_pressed(KeyCode::KeyH) {
        press_hint(&mut game, &mut hints);
    }
}

/// What pressing H does: see [`hint_on_key`].
fn press_hint(game: &mut Game, hints: &mut Hints) {
    let Some(next) = game.board_view().and_then(hint) else {
        return;
    };
    if hints.shown == Some(next) {
        return;
    }
    match game.use_hint() {
        Ok(()) => {
            hints.shown = Some(next);
            hints.used += 1;
        }
        Err(RunRejection::NoHintCharges) => hints.out_of_charges = true,
        Err(rejection) => debug!("hint refused: {rejection:?}"),
    }
}

/// Clears the hint shown and the out-of-charges notice.
fn clear_hint(hints: &mut Hints) {
    hints.shown = None;
    hints.out_of_charges = false;
}

/// Any action, even a refused one, clears the hint.
fn clear_on_action(mut actions: MessageReader<PlayerAction>, mut hints: ResMut<Hints>) {
    if actions.read().count() > 0 {
        clear_hint(&mut hints);
    }
}

fn reset_on_new_board(mut requests: MessageReader<NewGame>, mut hints: ResMut<Hints>) {
    if requests.read().count() > 0 {
        *hints = Hints::default();
    }
}

fn update_frame(
    hints: Res<Hints>,
    index: Res<TileIndex>,
    tiles: Query<&Transform, Without<HintFrame>>,
    frame: Single<(&mut Transform, &mut Sprite, &mut Visibility), With<HintFrame>>,
) {
    let (mut transform, mut sprite, mut visibility) = frame.into_inner();
    let target = hints.shown.and_then(|shown| {
        let tile = tiles.get(index.get(shown.pos)?).ok()?;
        Some((tile.translation, shown.kind))
    });
    let Some((translation, kind)) = target else {
        *visibility = Visibility::Hidden;
        return;
    };
    transform.translation = translation.with_z(-0.5);
    sprite.color = match kind {
        HintKind::Safe => HINT_SAFE,
        HintKind::WrongFlag => HINT_WRONG_FLAG,
        HintKind::Guess { .. } => HINT_GUESS,
    };
    *visibility = Visibility::Visible;
}

/// The HUD's description of a hint.
pub fn hint_text(kind: HintKind) -> String {
    match kind {
        HintKind::Safe => "hint: safe".into(),
        HintKind::WrongFlag => "hint: wrong flag".into(),
        HintKind::Guess { chance } => format!("hint: guess, {} mine", percent(chance)),
    }
}

/// A chance as a whole percentage; `<1%` and `>99%` at the ends.
fn percent(chance: f64) -> String {
    let value = chance * 100.0;
    if value < 0.5 {
        "<1%".into()
    } else if value > 99.5 {
        ">99%".into()
    } else {
        format!("{value:.0}%")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts() {
        assert_eq!(hint_text(HintKind::Safe), "hint: safe");
        assert_eq!(hint_text(HintKind::WrongFlag), "hint: wrong flag");
        assert_eq!(
            hint_text(HintKind::Guess { chance: 0.12 }),
            "hint: guess, 12% mine"
        );
    }

    #[test]
    fn percentages() {
        assert_eq!(percent(0.0), "<1%");
        assert_eq!(percent(0.004), "<1%");
        assert_eq!(percent(0.006), "1%");
        assert_eq!(percent(0.125), "12%");
        assert_eq!(percent(0.126), "13%");
        assert_eq!(percent(1.0 / 3.0), "33%");
        assert_eq!(percent(0.996), ">99%");
    }

    fn charges(game: &Game) -> u8 {
        game.run_view().unwrap().hint_charges()
    }

    /// The hint key's rules in a run: a new hint spends a charge, the same
    /// hint again is free, an action clears it, and with no charges left
    /// nothing is shown until the notice is cleared.
    #[test]
    fn hint_key_in_a_run() {
        let mut game = Game::new(None, 0);
        let mut hints = Hints::default();

        press_hint(&mut game, &mut hints);
        assert!(hints.shown.is_some());
        assert_eq!(charges(&game), 1);
        press_hint(&mut game, &mut hints);
        assert_eq!(charges(&game), 1, "the same hint again is free");

        // After an action, the next hint is new and costs a charge.
        let shown = hints.shown.unwrap();
        game.act(mineswept_core::Action::Reveal(shown.pos)).unwrap();
        clear_hint(&mut hints);
        press_hint(&mut game, &mut hints);
        assert!(hints.shown.is_some());
        assert_eq!(charges(&game), 0);

        game.act(mineswept_core::Action::Reveal(hints.shown.unwrap().pos))
            .unwrap();
        clear_hint(&mut hints);
        press_hint(&mut game, &mut hints);
        assert_eq!(hints.shown, None);
        assert!(hints.out_of_charges);
        assert_eq!(charges(&game), 0);

        clear_hint(&mut hints);
        assert!(!hints.out_of_charges);
    }

    /// In a puzzle the run refuses hints, which would give the answer
    /// away: nothing is shown and no charge is spent.
    #[test]
    fn no_hint_in_a_puzzle() {
        let mut game = crate::game::in_puzzle();
        let before = charges(&game);
        let mut hints = Hints::default();
        press_hint(&mut game, &mut hints);
        assert_eq!(hints.shown, None);
        assert!(!hints.out_of_charges);
        assert_eq!((charges(&game), hints.used), (before, 0));
    }

    #[test]
    fn hint_key_on_a_single_board_is_free() {
        let mut game = Game::new(Some(mineswept_core::BoardConfig::new(9, 9, 10)), 0);
        let mut hints = Hints::default();
        let mut presses = 0;
        while presses < 4
            && game.board_view().unwrap().status() == mineswept_core::BoardStatus::InProgress
            || presses == 0
        {
            press_hint(&mut game, &mut hints);
            presses += 1;
            let shown = hints.shown.expect("always a hint");
            game.act(mineswept_core::Action::Reveal(shown.pos)).unwrap();
            clear_hint(&mut hints);
        }
        assert_eq!(hints.used, presses, "every hint counted, none refused");
        assert!(presses > 1);
        assert!(!hints.out_of_charges);
    }
}
