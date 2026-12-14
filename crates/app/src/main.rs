//! Mineswept, rendered with Bevy.
//!
//! The game rules live in `mineswept-core` and `mineswept-run`; this crate
//! only shows them:
//!
//! - the whole run (or, as a developer option, a single board) lives in the
//!   [`Game`] resource, the only source of truth;
//! - clicks become [`PlayerAction`] and [`ChooseRoom`] messages, applied to
//!   the run;
//! - the run's events are queued and played back as animation ([`anim`]);
//! - tile and map entities are a view, changed only by played events
//!   ([`view`], [`map_view`]).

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
mod game;
mod hint;
mod hud;
mod input;
mod map_view;
mod panel;
mod view;

use std::time::Duration;

use bevy::prelude::*;
use bevy::sprite::{SpritePickingMode, SpritePickingSettings};
use mineswept_core::Action;

use crate::config::Settings;
use crate::game::Game;

/// Screen flow.
#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum AppState {
    /// A board is being played: a run's room, or a single board.
    #[default]
    Playing,
    /// A room was cleared: the map is shown, to choose the next room.
    Map,
    /// The run (or single board) is over, and its final event has played.
    GameOver,
}

/// How the run or single board ended (`true` for a win), set when its final
/// event is played.
#[derive(Resource, Default)]
struct Outcome(Option<bool>);

/// A player action on its way to the board.
#[derive(Message, Debug, Clone, Copy)]
struct PlayerAction(Action);

/// The player chose the room in this column on the next floor.
#[derive(Message, Debug, Clone, Copy)]
struct ChooseRoom(usize);

/// A request to throw away the run (or board) and start a new one.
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
    .insert_resource(Game::with_setup(
        settings.single_board,
        settings.setup,
        settings.first_seed,
    ))
    .init_state::<AppState>()
    .init_resource::<Outcome>()
    .init_resource::<ClickLatency>()
    .add_message::<PlayerAction>()
    .add_message::<ChooseRoom>()
    .add_message::<NewGame>()
    .add_plugins((
        view::plugin,
        map_view::plugin,
        camera::plugin,
        anim::plugin,
        input::plugin,
        hud::plugin,
        hint::plugin,
        panel::plugin,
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
            apply_room_choice.run_if(in_state(AppState::Map)),
            apply_panel_choices.run_if(in_state(AppState::Map)),
        )
            .chain(),
    );
    #[cfg(feature = "dev")]
    app.add_plugins(dev_plugin);
    app.run()
}

/// Replaces the run (or board) and resets everything derived from it.
fn start_new_game(
    mut requests: MessageReader<NewGame>,
    settings: Res<Settings>,
    mut game: ResMut<Game>,
    mut outcome: ResMut<Outcome>,
    mut queue: ResMut<anim::EventQueue>,
    mut pause: ResMut<anim::RoomPause>,
    mut latency: ResMut<ClickLatency>,
    mut next_state: ResMut<NextState<AppState>>,
    mut commands: Commands,
    tiles: Query<Entity, With<view::Tile>>,
) {
    let Some(request) = requests.read().last() else {
        return;
    };
    *game = Game::with_setup(settings.single_board, settings.setup, request.seed);
    outcome.0 = None;
    queue.clear();
    pause.0 = None;
    latency.clicked = None;
    for tile in &tiles {
        commands.entity(tile).despawn();
    }
    if let Some(board) = game.board_view() {
        view::spawn_board(&mut commands, board);
    }
    next_state.set(AppState::Playing);
    let what = if game.run_view().is_some() {
        "run"
    } else {
        "board"
    };
    info!("new {what}, seed {}", request.seed);
}

/// Applies player actions to the current board and queues the resulting
/// events.
fn apply_actions(
    mut actions: MessageReader<PlayerAction>,
    mut game: ResMut<Game>,
    mut queue: ResMut<anim::EventQueue>,
    mut latency: ResMut<ClickLatency>,
) {
    for PlayerAction(action) in actions.read() {
        match game.act(*action) {
            Ok(events) => queue.push_batch(events),
            Err(rejection) => {
                // Nothing will change on screen, so there is no latency to measure.
                latency.clicked = None;
                debug!("refused {action:?}: {rejection}");
            }
        }
    }
}

/// Buys the items, takes the relics and chooses the encounter options the
/// player clicks in the panel, and queues the events.
fn apply_panel_choices(
    mut choices: MessageReader<panel::ChoosePanelRow>,
    mut game: ResMut<Game>,
    mut queue: ResMut<anim::EventQueue>,
) {
    for panel::ChoosePanelRow(choice) in choices.read() {
        let result = match *choice {
            panel::PanelChoice::Buy(item) => game.buy(item),
            panel::PanelChoice::Take(relic) => game.take_relic(relic),
            panel::PanelChoice::Choose(index) => game.choose(index),
        };
        match result {
            Ok(events) => queue.push_batch(events),
            Err(rejection) => info!("refused {choice:?}: {rejection}"),
        }
    }
}

/// Enters the rooms the player chooses on the map, and queues the events.
fn apply_room_choice(
    mut choices: MessageReader<ChooseRoom>,
    mut game: ResMut<Game>,
    mut queue: ResMut<anim::EventQueue>,
) {
    for ChooseRoom(column) in choices.read() {
        match game.enter(*column) {
            Ok(events) => queue.push_batch(events),
            Err(rejection) => info!("refused room in column {column}: {rejection}"),
        }
    }
}
