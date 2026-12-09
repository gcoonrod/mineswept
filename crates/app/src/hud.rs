//! Counters and the game-over banner, built with `bevy_ui`.

use bevy::prelude::*;

use crate::hint::{Hints, hint_text};
use crate::{AppState, Game, Outcome};

#[derive(Component)]
struct Counters;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_counters)
        .add_systems(Update, update_counters)
        .add_systems(OnEnter(AppState::GameOver), spawn_banner);
}

fn spawn_counters(mut commands: Commands) {
    commands.spawn((
        Counters,
        Text::new(""),
        TextFont::from_font_size(FontSize::Px(18.0)),
        TextColor(Color::srgb(0.85, 0.87, 0.92)),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(14),
            ..default()
        },
    ));
}

/// Counts come from the board, so during a flood fill they can run ahead of
/// the animation by up to ~350 ms (accepted for v0.1).
fn update_counters(
    game: Res<Game>,
    hints: Res<Hints>,
    state: Res<State<AppState>>,
    mut counters: Single<&mut Text, With<Counters>>,
) {
    let view = game.board.view();
    let status = match state.get() {
        AppState::Playing => "playing",
        AppState::GameOver => "over",
    };
    counters.0 = format!(
        "Mines {}   Flags {}   Hints {}   Seed {}   ({status})",
        view.mine_count(),
        view.flags_placed(),
        hints.used,
        game.board.seed(),
    );
    if let Some(shown) = hints.shown {
        counters.0.push('\n');
        counters.0.push_str(&hint_text(shown.kind));
    }
}

/// Despawned automatically when the state leaves `GameOver`.
fn spawn_banner(mut commands: Commands, outcome: Res<Outcome>) {
    let message = match outcome.0 {
        Some(true) => "Board cleared!  Press R for a new board",
        _ => "Boom.  Press R to try again",
    };
    commands.spawn((
        DespawnOnExit(AppState::GameOver),
        Text::new(message),
        TextFont::from_font_size(FontSize::Px(20.0)),
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(18),
            left: px(14),
            ..default()
        },
    ));
}
