//! Mineswept, rendered with Bevy.
//!
//! The game rules live in `mineswept-core` and `mineswept-run`; this crate
//! only shows them:
//!
//! - the game opens on the profile screen ([`profile_screen`]), where the
//!   next run is chosen; every run comes back to it;
//! - the whole run (or, as a developer option, a single board) lives in the
//!   [`Game`] resource, the only source of truth;
//! - a run started from the profile screen is recorded in the profile when it
//!   ends or is left, and the profile is saved ([`saving`]);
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
mod profile_screen;
mod saving;
mod view;

use std::time::Duration;

use bevy::prelude::*;
use bevy::sprite::{SpritePickingMode, SpritePickingSettings};
use mineswept_core::Action;
use mineswept_run::RunSetup;

use crate::config::Settings;
use crate::game::Game;
use crate::saving::{LastRecord, Saved, Store};

/// Screen flow.
#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum AppState {
    /// The profile screen: the next run is chosen.
    #[default]
    Profile,
    /// A board is being played: a run's room, or a single board.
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
    /// The run's setup (ignored for single boards).
    setup: RunSetup,
    /// Whether the run is recorded in the profile: only runs started from
    /// the profile screen are.
    recorded: bool,
}

/// A request to leave the run for the profile screen.
#[derive(Message, Debug, Clone, Copy)]
struct LeaveRun;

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
    #[allow(unused_mut)] // only developer builds change the store
    let mut store = Store::player();
    #[cfg(feature = "dev")]
    let dev_plugin = dev::DevPlugin::from_env(&mut settings, &mut store);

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
    // Read once logging is up, so a problem with the profile is logged.
    .insert_resource(Saved::load(store))
    .insert_resource(profile_screen::Seeds {
        first: Some(settings.first_seed),
    })
    .init_resource::<LastRecord>()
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
    .add_message::<LeaveRun>()
    .add_plugins((
        view::plugin,
        map_view::plugin,
        camera::plugin,
        anim::plugin,
        input::plugin,
        hud::plugin,
        hint::plugin,
        panel::plugin,
        profile_screen::plugin,
    ))
    .add_systems(Startup, start_without_screen)
    .add_systems(
        Update,
        (
            leave_run,
            start_new_game,
            apply_actions
                .run_if(in_state(AppState::Playing))
                .run_if(staying),
            apply_room_choice
                .run_if(in_state(AppState::Map))
                .run_if(staying),
            apply_panel_choices
                .run_if(in_state(AppState::Map))
                .run_if(staying),
            record_finished,
        )
            .chain()
            .after(profile_screen::ScreenSystems),
    );
    #[cfg(feature = "dev")]
    app.add_plugins(dev_plugin);
    app.run()
}

/// Players start on the profile screen; single boards and developer
/// overrides start at once. The first seed stays for the first run started
/// from the screen too, so a script that opens it plays a known seed.
fn start_without_screen(settings: Res<Settings>, mut new_game: MessageWriter<NewGame>) {
    if settings.single_board.is_some() || settings.skip_screen {
        new_game.write(NewGame {
            seed: settings.first_seed,
            setup: settings.setup,
            recorded: false,
        });
    }
}

/// Records the run being left as abandoned, if it is recorded and was
/// played.
fn record_abandoned(game: &mut Game, saved: &mut Saved, last: &mut LastRecord) {
    if let Some(summary) = game.abandon() {
        *last = saved.record(&summary);
    }
}

/// Records a run that was just won or lost, as soon as its last action is
/// applied: before its events play, so quitting meanwhile loses nothing.
fn record_finished(mut game: ResMut<Game>, mut saved: ResMut<Saved>, mut last: ResMut<LastRecord>) {
    if let Some(summary) = game.finished() {
        *last = saved.record(&summary);
    }
}

/// Leaves the run for the profile screen: records it as abandoned if it
/// was played, and discards its board, playback and banner.
fn leave_run(
    mut requests: MessageReader<LeaveRun>,
    state: Res<State<AppState>>,
    mut game: ResMut<Game>,
    mut saved: ResMut<Saved>,
    mut last: ResMut<LastRecord>,
    mut queue: ResMut<anim::EventQueue>,
    mut pause: ResMut<anim::RoomPause>,
    mut outcome: ResMut<Outcome>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if requests.read().last().is_none() || *state.get() == AppState::Profile {
        return;
    }
    record_abandoned(&mut game, &mut saved, &mut last);
    queue.clear();
    pause.0 = None;
    outcome.0 = None;
    next_state.set(AppState::Profile);
    info!("left the run for the profile screen");
}

/// Whether no leave for the profile screen is pending. Once the player
/// leaves, the run's moves and choices made in the same frame are dropped:
/// played, they would queue events that bring the abandoned run back.
fn staying(next_state: Res<NextState<AppState>>) -> bool {
    !matches!(
        *next_state,
        NextState::Pending(AppState::Profile) | NextState::PendingIfDifferent(AppState::Profile)
    )
}

/// Replaces the run (or board) and resets everything derived from it.
fn start_new_game(
    mut requests: MessageReader<NewGame>,
    settings: Res<Settings>,
    mut game: ResMut<Game>,
    mut saved: ResMut<Saved>,
    mut last: ResMut<LastRecord>,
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
    record_abandoned(&mut game, &mut saved, &mut last);
    *last = LastRecord::default();
    *game = if request.recorded && settings.single_board.is_none() {
        Game::recorded(request.setup, request.seed)
    } else {
        Game::with_setup(settings.single_board, request.setup, request.seed)
    };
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

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use mineswept_core::{BoardStatus, Pos, TileView};
    use mineswept_meta::{Ending, Profile, RunSummary};
    use mineswept_run::{Loadout, Relic, RunEvent, RunStatus};
    use mineswept_solver::analyse;

    use super::*;
    use crate::profile_screen::{Choice, Pick, PickChoice, Seeds};

    /// The game's flow without rendering, from `settings`, with a profile
    /// kept in memory.
    fn app(settings: Settings, profile: Profile) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(settings)
            .insert_resource(Seeds {
                first: Some(settings.first_seed),
            })
            .init_resource::<LastRecord>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(Game::with_setup(None, RunSetup::DEFAULT, 0))
            .init_state::<AppState>()
            .init_resource::<Outcome>()
            .init_resource::<ClickLatency>()
            .init_resource::<anim::EventQueue>()
            .init_resource::<anim::RoomPause>()
            .add_message::<PlayerAction>()
            .add_message::<ChooseRoom>()
            .add_message::<NewGame>()
            .add_message::<LeaveRun>()
            .add_message::<panel::ChoosePanelRow>()
            .add_plugins(profile_screen::plugin)
            .add_systems(Startup, start_without_screen)
            .add_systems(
                Update,
                (
                    leave_run,
                    start_new_game,
                    apply_actions
                        .run_if(in_state(AppState::Playing))
                        .run_if(staying),
                    record_finished,
                )
                    .chain()
                    .after(profile_screen::ScreenSystems),
            );
        let mut saved = Saved::load(Store::Memory);
        saved.profile = profile;
        app.insert_resource(saved);
        app.update();
        app
    }

    fn settings() -> Settings {
        Settings {
            first_seed: 4,
            ..Settings::default()
        }
    }

    fn state(app: &App) -> AppState {
        *app.world().resource::<State<AppState>>().get()
    }

    fn profile(app: &App) -> &Profile {
        &app.world().resource::<Saved>().profile
    }

    fn send<M: Message>(app: &mut App, message: M) {
        app.world_mut().write_message(message);
        // One frame to apply it, one for the state to change.
        app.update();
        app.update();
    }

    fn pick(app: &mut App, pick: Pick) {
        send(app, PickChoice(pick));
    }

    fn won_at(level: u8) -> RunSummary {
        RunSummary {
            level,
            ending: Ending::Won,
            floor: 6,
            elites: 0,
            puzzles: 0,
            relics: 0,
            gold: 0,
        }
    }

    #[test]
    fn launch_shows_the_profile_screen() {
        let app = app(settings(), Profile::new());
        assert_eq!(state(&app), AppState::Profile);
        assert_eq!(*app.world().resource::<Choice>(), Choice::default());
    }

    #[test]
    fn start_plays_the_profiles_setup() {
        let mut app = app(settings(), Profile::new());
        pick(&mut app, Pick::Start);
        assert_eq!(state(&app), AppState::Playing);
        let game = app.world().resource::<Game>();
        let run = game.run_view().unwrap();
        assert_eq!((run.floor(), game.seed()), (0, 4));
        // Pools from the profile: the fresh content only.
        assert_eq!(
            run.setup(),
            Profile::new().setup(Loadout::Standard, 0).unwrap()
        );
    }

    #[test]
    fn start_with_scout() {
        let mut floor_5 = Profile::new();
        floor_5.record(&RunSummary {
            ending: Ending::Lost,
            floor: 5,
            ..won_at(0)
        });
        let mut app = app(settings(), floor_5);
        pick(&mut app, Pick::Loadout(Loadout::Scout));
        pick(&mut app, Pick::Start);
        let run = app.world().resource::<Game>().run_view().unwrap();
        assert_eq!(run.relics(), [Relic::Compass]);
        assert_eq!(run.hint_charges(), 0);
    }

    #[test]
    fn locked_choices_change_nothing() {
        let mut app = app(settings(), Profile::new());
        pick(&mut app, Pick::Loadout(Loadout::Scout));
        pick(&mut app, Pick::Level(1));
        assert_eq!(*app.world().resource::<Choice>(), Choice::default());
    }

    #[test]
    fn leaving_records_only_played_runs() {
        let mut app = app(settings(), Profile::new());
        pick(&mut app, Pick::Start);
        send(&mut app, LeaveRun);
        assert_eq!(state(&app), AppState::Profile);
        assert_eq!(profile(&app).runs, 0, "an untouched run isn't recorded");
        pick(&mut app, Pick::Start);
        send(&mut app, PlayerAction(Action::ToggleFlag(Pos::new(0, 0))));
        send(&mut app, LeaveRun);
        assert_eq!(state(&app), AppState::Profile);
        assert_eq!((profile(&app).runs, profile(&app).wins), (1, 0));
    }

    #[test]
    fn moves_with_leaving_are_dropped() {
        let mut app = app(settings(), Profile::new());
        pick(&mut app, Pick::Start);
        app.world_mut().write_message(LeaveRun);
        app.world_mut()
            .write_message(PlayerAction(Action::Reveal(Pos::new(4, 4))));
        app.update();
        app.update();
        assert_eq!(state(&app), AppState::Profile);
        assert!(app.world().resource::<anim::EventQueue>().is_idle());
        assert_eq!(profile(&app).runs, 0, "the move after leaving isn't played");
    }

    #[test]
    fn same_choice_again() {
        let mut won = Profile::new();
        won.record(&won_at(0));
        let mut app = app(settings(), won);
        pick(&mut app, Pick::Level(1));
        pick(&mut app, Pick::Start);
        assert_eq!(
            app.world()
                .resource::<Game>()
                .run_view()
                .unwrap()
                .setup()
                .level,
            1
        );
        send(&mut app, LeaveRun);
        assert_eq!(app.world().resource::<Choice>().level, 1);
    }

    #[test]
    fn lost_run_recorded_before_it_plays() {
        let mut app = app(settings(), Profile::new());
        pick(&mut app, Pick::Start);
        for _ in 0..1_000 {
            let game = app.world().resource::<Game>();
            if game.run_view().unwrap().status() == RunStatus::Lost {
                break;
            }
            let view = game.board_view().unwrap();
            if view.status() == BoardStatus::Won {
                let column = (0..5)
                    .find(|&column| app.world_mut().resource_mut::<Game>().enter(column).is_ok());
                assert!(column.is_some());
                continue;
            }
            let analysis = analyse(view);
            let at = analysis
                .mines()
                .find(|&at| view.tile(at) == Some(TileView::Hidden))
                .or_else(|| analysis.recommend().map(|best| best.pos))
                .unwrap();
            send(&mut app, PlayerAction(Action::Reveal(at)));
        }
        // Nothing plays the queued events here, yet the loss is recorded.
        assert!(!app.world().resource::<anim::EventQueue>().is_idle());
        assert_eq!((profile(&app).runs, profile(&app).wins), (1, 0));
        let queued: Vec<RunEvent> = app.world_mut().resource_mut::<anim::EventQueue>().due(1e9);
        assert!(queued.contains(&RunEvent::RunLost));
    }

    #[test]
    fn overrides_start_at_once_unrecorded() {
        let skip = Settings {
            skip_screen: true,
            setup: RunSetup::with_loadout(Loadout::Scout),
            ..settings()
        };
        let mut app = app(skip, Profile::new());
        app.update();
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(
            app.world().resource::<Game>().run_view().unwrap().relics(),
            [Relic::Compass]
        );
        send(&mut app, PlayerAction(Action::ToggleFlag(Pos::new(0, 0))));
        send(
            &mut app,
            NewGame {
                seed: 9,
                setup: skip.setup,
                recorded: false,
            },
        );
        assert_eq!(state(&app), AppState::Playing);
        assert_eq!(profile(&app).runs, 0, "override runs aren't recorded");
    }
}
