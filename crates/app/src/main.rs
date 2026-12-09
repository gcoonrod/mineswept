//! Mineswept, rendered with Bevy.
//!
//! The game rules live in `mineswept-core`; this crate only shows them:
//!
//! - the whole [`Board`] lives in the [`Game`] resource, the only source of
//!   truth;
//! - clicks become [`PlayerAction`] messages, applied to the board;
//! - the board's events are queued and played back as animation
//!   ([`anim`]);
//! - tile entities are a view, changed only by played events ([`view`]).

#![allow(
    clippy::needless_pass_by_value, // Bevy system params are passed by value
    clippy::too_many_arguments,
    clippy::type_complexity
)]

mod anim;
mod camera;
mod config;
#[cfg(feature = "dev")]
mod dev;
mod hint;
mod hud;
mod input;
mod view;

use std::time::Duration;

use bevy::prelude::*;
use bevy::sprite::{SpritePickingMode, SpritePickingSettings};
use mineswept_core::{Action, Board};

use crate::config::Settings;

/// Screen flow. v0.3's run states will grow from this.
#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum AppState {
    /// A board is being played.
    #[default]
    Playing,
    /// The last board's final event has been played.
    GameOver,
}

/// The single source of truth: the core board.
#[derive(Resource)]
struct Game {
    board: Board,
}

/// How the last board ended (`true` for a win), set when its final event is
/// played.
#[derive(Resource, Default)]
struct Outcome(Option<bool>);

/// A player action on its way to the board.
#[derive(Message, Debug, Clone, Copy)]
struct PlayerAction(Action);

/// A request to throw away the board and start a new one.
#[derive(Message, Debug, Clone, Copy)]
struct NewGame {
    seed: u64,
}

/// Click-to-screen latency, measured by the game and logged by developer
/// diagnostics.
#[derive(Resource, Default)]
struct ClickLatency {
    /// Real time and frame of the last accepted click not yet shown.
    clicked: Option<(Duration, u32)>,
    /// Time and frames from that click to its first visible change.
    measured: Option<(Duration, u32)>,
}

fn main() -> AppExit {
    #[allow(unused_mut)] // only developer builds change the settings
    let mut settings = Settings::default();
    #[cfg(feature = "dev")]
    let dev_plugin = dev::DevPlugin::from_env(&mut settings);

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Mineswept".into(),
            resolution: (1280, 800).into(),
            // On the web, the canvas fills the page and follows its size.
            fit_canvas_to_parent: true,
            present_mode: settings.present_mode,
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(view::BACKGROUND))
    // Tiles are plain coloured squares: pick by their whole rectangle.
    .insert_resource(SpritePickingSettings {
        picking_mode: SpritePickingMode::BoundingBox,
        ..default()
    })
    .insert_resource(settings)
    .insert_resource(Game {
        board: Board::new(settings.board, settings.first_seed)
            .expect("board settings are validated"),
    })
    .init_state::<AppState>()
    .init_resource::<Outcome>()
    .init_resource::<ClickLatency>()
    .add_message::<PlayerAction>()
    .add_message::<NewGame>()
    .add_plugins((
        view::plugin,
        camera::plugin,
        anim::plugin,
        input::plugin,
        hud::plugin,
        hint::plugin,
    ))
    .add_systems(
        Startup,
        |settings: Res<Settings>, mut new_game: MessageWriter<NewGame>| {
            new_game.write(NewGame {
                seed: settings.first_seed,
            });
        },
    )
    .add_systems(
        Update,
        (
            start_new_game,
            apply_actions.run_if(in_state(AppState::Playing)),
        )
            .chain(),
    );
    #[cfg(feature = "dev")]
    app.add_plugins(dev_plugin);
    app.run()
}

/// Replaces the board and resets everything derived from it.
fn start_new_game(
    mut requests: MessageReader<NewGame>,
    settings: Res<Settings>,
    mut game: ResMut<Game>,
    mut outcome: ResMut<Outcome>,
    mut queue: ResMut<anim::EventQueue>,
    mut latency: ResMut<ClickLatency>,
    mut next_state: ResMut<NextState<AppState>>,
    mut commands: Commands,
    tiles: Query<Entity, With<view::Tile>>,
) {
    let Some(request) = requests.read().last() else {
        return;
    };
    game.board = Board::new(settings.board, request.seed).expect("board settings are validated");
    outcome.0 = None;
    queue.clear();
    latency.clicked = None;
    for tile in &tiles {
        commands.entity(tile).despawn();
    }
    view::spawn_board(&mut commands, &game.board);
    next_state.set(AppState::Playing);
    info!("new board, seed {}", request.seed);
}

/// Applies player actions to the board and queues the resulting events.
fn apply_actions(
    mut actions: MessageReader<PlayerAction>,
    mut game: ResMut<Game>,
    mut queue: ResMut<anim::EventQueue>,
    mut latency: ResMut<ClickLatency>,
) {
    for PlayerAction(action) in actions.read() {
        match game.board.apply(*action) {
            Ok(events) => queue.push_batch(events),
            Err(rejection) => {
                // Nothing will change on screen, so there is no latency to measure.
                latency.clicked = None;
                debug!("refused {action:?}: {rejection}");
            }
        }
    }
}
