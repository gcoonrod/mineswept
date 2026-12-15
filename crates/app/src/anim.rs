//! Plays the run's events back over time, so changes read as a sequence
//! (a flood fill ripples outward instead of appearing at once), and moves
//! between the board, the map and the end of the run as they play.

use std::collections::VecDeque;

use bevy::diagnostic::FrameCount;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use mineswept_core::{GameEvent, Pos};
use mineswept_run::RunEvent;

use crate::game::Game;
use crate::view::{self, Shown, Tile, TileIndex};
use crate::{AppState, ClickLatency, Outcome};

/// One action's events finish playing within about this long.
const BATCH_SECONDS: f32 = 0.35;
/// No event waits longer than this behind the previous one.
const MAX_INTERVAL: f32 = 0.03;
/// Length of the scale "pop" when a tile changes.
const POP_SECONDS: f32 = 0.14;
/// How long a cleared room stays on screen before the map is shown.
pub const ROOM_PAUSE_SECONDS: f32 = 0.6;

/// Events returned by the run, waiting to be shown.
#[derive(Resource, Debug, Default)]
pub struct EventQueue {
    events: VecDeque<RunEvent>,
    /// Seconds between consecutive events.
    interval: f32,
    /// Seconds accumulated towards the next event.
    elapsed: f32,
}

impl EventQueue {
    /// Queues one action's events after any still playing, and re-paces the
    /// queue so it drains within about [`BATCH_SECONDS`]. If nothing was
    /// playing, the first event is due on the next step.
    pub fn push_batch(&mut self, events: impl IntoIterator<Item = RunEvent>) {
        let was_idle = self.events.is_empty();
        self.events.extend(events);
        #[allow(clippy::cast_precision_loss)] // queue lengths are small
        let len = self.events.len().max(1) as f32;
        self.interval = (BATCH_SECONDS / len).min(MAX_INTERVAL);
        if was_idle {
            self.elapsed = self.interval;
        }
    }

    /// Advances time by `delta` seconds and returns the events due now, in
    /// order.
    pub fn due(&mut self, delta: f32) -> Vec<RunEvent> {
        if self.events.is_empty() {
            self.elapsed = 0.0;
            return Vec::new();
        }
        self.elapsed += delta;
        let mut due = Vec::new();
        while self.elapsed >= self.interval {
            let Some(event) = self.events.pop_front() else {
                break;
            };
            self.elapsed -= self.interval;
            due.push(event);
        }
        due
    }

    /// Drops everything queued.
    pub fn clear(&mut self) {
        self.events.clear();
        self.elapsed = 0.0;
    }

    /// Whether nothing is waiting to be shown.
    #[cfg_attr(
        not(feature = "dev"),
        allow(dead_code, reason = "used by scripted runs and tests")
    )]
    pub fn is_idle(&self) -> bool {
        self.events.is_empty()
    }
}

/// The pause on a cleared room before the map is shown; `None` when not
/// pausing.
#[derive(Resource, Debug, Default)]
pub struct RoomPause(pub Option<Timer>);

/// A short scale animation when a tile changes.
#[derive(Component)]
struct Pop(Timer);

pub fn plugin(app: &mut App) {
    app.init_resource::<EventQueue>()
        .init_resource::<RoomPause>()
        .add_systems(Update, (play_events, end_room_pause, animate_pops).chain())
        .add_systems(OnEnter(AppState::Map), despawn_board)
        .add_systems(OnEnter(AppState::Profile), despawn_board);
}

/// What playing one event asks of the screen flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flow {
    /// Nothing beyond drawing.
    Stay,
    /// Pause on the cleared room, then show the map.
    PauseThenMap,
    /// The run or board is over: `true` for a win.
    End(bool),
    /// A new room with a board was entered: show its board.
    EnterRoom,
}

/// How an event moves the screen flow. On a single board, `GameWon` and
/// `GameLost` end the game; in a run, the run's own events do. A room
/// without a board (`has_board` false, for the room the run is in now) is
/// entered and cleared without leaving the map.
fn flow(event: &RunEvent, in_run: bool, has_board: bool) -> Flow {
    match event {
        RunEvent::Board(GameEvent::GameWon) if !in_run => Flow::End(true),
        RunEvent::Board(GameEvent::GameLost { .. }) if !in_run => Flow::End(false),
        RunEvent::RoomCleared { .. } if has_board => Flow::PauseThenMap,
        RunEvent::RunWon => Flow::End(true),
        RunEvent::RunLost => Flow::End(false),
        RunEvent::RoomEntered { board: Some(_), .. } => Flow::EnterRoom,
        _ => Flow::Stay,
    }
}

/// Writes played events onto tile entities.
#[derive(SystemParam)]
struct TileWriter<'w, 's> {
    index: Res<'w, TileIndex>,
    tiles: Query<'w, 's, (&'static Tile, &'static mut Shown, &'static mut Sprite)>,
    labels: Query<'w, 's, (&'static mut Text2d, &'static mut TextColor)>,
    commands: Commands<'w, 's>,
}

impl TileWriter<'_, '_> {
    fn shown(&self, pos: Pos) -> Option<Shown> {
        let entity = self.index.get(pos)?;
        self.tiles.get(entity).ok().map(|(_, shown, _)| *shown)
    }

    fn show(&mut self, pos: Pos, shown: Shown, color: Color, text: &str, text_color: Color) {
        let Some(entity) = self.index.get(pos) else {
            return;
        };
        let Ok((tile, mut current, mut sprite)) = self.tiles.get_mut(entity) else {
            return;
        };
        *current = shown;
        sprite.color = color;
        if let Ok((mut label, mut label_color)) = self.labels.get_mut(tile.label) {
            text.clone_into(&mut label.0);
            label_color.0 = text_color;
        }
        self.commands
            .entity(entity)
            .insert(Pop(Timer::from_seconds(POP_SECONDS, TimerMode::Once)));
    }
}

fn play_events(
    time: Res<Time>,
    real_time: Res<Time<Real>>,
    frame_count: Res<FrameCount>,
    game: Res<Game>,
    mut queue: ResMut<EventQueue>,
    mut pause: ResMut<RoomPause>,
    mut latency: ResMut<ClickLatency>,
    mut tiles: TileWriter,
    mut outcome: ResMut<Outcome>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let due = queue.due(time.delta_secs());
    if due.is_empty() {
        return;
    }
    if let Some((clicked_at, clicked_frame)) = latency.clicked.take() {
        latency.measured = Some((
            real_time.elapsed().saturating_sub(clicked_at),
            frame_count.0.wrapping_sub(clicked_frame),
        ));
    }
    let in_run = game.run_view().is_some();
    let board = game.board_view();
    for event in due {
        let flow = flow(&event, in_run, board.is_some());
        if flow == Flow::EnterRoom
            && let Some(board) = board
        {
            // Choices are only made on the map, so the run's board is
            // already this room's.
            view::spawn_board(&mut tiles.commands, board);
        }
        if let Some(state) = follow(flow, &mut pause, &mut outcome) {
            next_state.set(state);
        }
        let RunEvent::Board(event) = event else {
            continue;
        };
        match event {
            GameEvent::TileRevealed { pos, value } => {
                let text = if value == 0 {
                    String::new()
                } else {
                    value.to_string()
                };
                let color = view::number_color(value);
                tiles.show(pos, Shown::Revealed, view::REVEALED, &text, color);
            }
            GameEvent::FlagChanged { pos, flagged: true } => {
                tiles.show(pos, Shown::Flagged, view::FLAGGED, "F", Color::WHITE);
            }
            GameEvent::FlagChanged {
                pos,
                flagged: false,
            } => {
                tiles.show(pos, Shown::Hidden, view::HIDDEN, "", Color::WHITE);
            }
            GameEvent::MineHit { pos } => {
                tiles.show(pos, Shown::Final, view::DETONATED, "*", Color::WHITE);
            }
            GameEvent::GameLost { mines, wrong_flags } => {
                // Correct flags and the detonated mine keep their look.
                for pos in mines {
                    if tiles.shown(pos) == Some(Shown::Hidden) {
                        tiles.show(pos, Shown::Final, view::MINE, "*", Color::WHITE);
                    }
                }
                for pos in wrong_flags {
                    tiles.show(pos, Shown::Final, view::WRONG_FLAG, "X", Color::BLACK);
                }
            }
            // GameEvent is non-exhaustive: kinds this view does not know are skipped.
            _ => {}
        }
    }
}

/// Applies `flow` to the pause and the outcome, and returns the state to
/// switch to, if any.
fn follow(flow: Flow, pause: &mut RoomPause, outcome: &mut Outcome) -> Option<AppState> {
    match flow {
        Flow::Stay => None,
        Flow::PauseThenMap => {
            pause.0 = Some(Timer::from_seconds(ROOM_PAUSE_SECONDS, TimerMode::Once));
            None
        }
        Flow::End(won) => {
            pause.0 = None;
            outcome.0 = Some(won);
            Some(AppState::GameOver)
        }
        Flow::EnterRoom => Some(AppState::Playing),
    }
}

/// Shows the map once a cleared room's pause is over.
fn end_room_pause(
    time: Res<Time>,
    mut pause: ResMut<RoomPause>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Some(timer) = &mut pause.0 else {
        return;
    };
    if timer.tick(time.delta()).is_finished() {
        pause.0 = None;
        next_state.set(AppState::Map);
    }
}

/// The cleared board is never shown again once the map is up.
fn despawn_board(mut commands: Commands, tiles: Query<Entity, With<Tile>>) {
    for tile in &tiles {
        commands.entity(tile).despawn();
    }
}

fn animate_pops(
    time: Res<Time>,
    mut pops: Query<(Entity, &mut Pop, &mut Transform)>,
    mut commands: Commands,
) {
    for (entity, mut pop, mut transform) in &mut pops {
        pop.0.tick(time.delta());
        let t = pop.0.fraction();
        // Ease out from 70% to full size.
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        transform.scale = Vec3::splat(0.7 + 0.3 * eased);
        if pop.0.is_finished() {
            transform.scale = Vec3::ONE;
            commands.entity(entity).remove::<Pop>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flag(x: u16) -> RunEvent {
        RunEvent::Board(GameEvent::FlagChanged {
            pos: Pos::new(x, 0),
            flagged: true,
        })
    }

    fn reveal(x: u16) -> RunEvent {
        RunEvent::Board(GameEvent::TileRevealed {
            pos: Pos::new(x, 0),
            value: 0,
        })
    }

    #[test]
    fn single_event_is_due_on_the_first_step() {
        let mut queue = EventQueue::default();
        queue.push_batch([flag(0)]);
        assert_eq!(queue.due(1.0 / 60.0), vec![flag(0)]);
        assert!(queue.is_idle());
    }

    #[test]
    fn first_event_is_due_even_on_a_tiny_step() {
        let mut queue = EventQueue::default();
        queue.push_batch([flag(0), flag(1)]);
        assert_eq!(queue.due(0.0001), vec![flag(0)]);
    }

    #[test]
    fn fifty_events_play_within_the_batch_time() {
        let mut queue = EventQueue::default();
        queue.push_batch((0..50).map(reveal));
        let step = 1.0 / 60.0;
        let mut played = Vec::new();
        let mut elapsed = 0.0;
        while !queue.is_idle() {
            elapsed += step;
            played.extend(queue.due(step));
            assert!(elapsed < 1.0, "queue never drained");
        }
        assert_eq!(played, (0..50).map(reveal).collect::<Vec<_>>());
        assert!(elapsed <= BATCH_SECONDS + step, "took {elapsed} s");
    }

    #[test]
    fn no_gap_between_events_exceeds_the_maximum() {
        for count in [1, 2, 5, 12, 50, 200] {
            let mut queue = EventQueue::default();
            queue.push_batch((0..count).map(reveal));
            let step = 0.001;
            let mut since_last = 0.0;
            while !queue.is_idle() {
                since_last += step;
                if !queue.due(step).is_empty() {
                    assert!(
                        since_last <= MAX_INTERVAL + step,
                        "{count} events: gap {since_last}"
                    );
                    since_last = 0.0;
                }
            }
        }
    }

    #[test]
    fn batch_pushed_during_playback_plays_after_queued_events() {
        let mut queue = EventQueue::default();
        queue.push_batch((0..5).map(reveal));
        let mut played = queue.due(1.0 / 60.0);
        queue.push_batch([flag(9)]);
        while !queue.is_idle() {
            played.extend(queue.due(1.0 / 60.0));
        }
        let mut expected: Vec<RunEvent> = (0..5).map(reveal).collect();
        expected.push(flag(9));
        assert_eq!(played, expected);
    }

    #[test]
    fn clear_drops_everything() {
        let mut queue = EventQueue::default();
        queue.push_batch((0..5).map(reveal));
        queue.clear();
        assert!(queue.is_idle());
        assert_eq!(queue.due(1.0), Vec::new());
    }

    #[test]
    fn single_boards_end_on_their_own_events() {
        let won = RunEvent::Board(GameEvent::GameWon);
        assert_eq!(flow(&won, false, true), Flow::End(true));
        assert_eq!(
            flow(&won, true, true),
            Flow::Stay,
            "a run's room clears instead"
        );
        let lost = RunEvent::Board(GameEvent::GameLost {
            mines: vec![],
            wrong_flags: vec![],
        });
        assert_eq!(flow(&lost, false, true), Flow::End(false));
        assert_eq!(flow(&flag(0), true, true), Flow::Stay);
    }

    #[test]
    fn runs_flow_through_rooms_and_the_map() {
        let room = mineswept_run::MapPos::new(0, 2);
        assert_eq!(
            flow(&RunEvent::RoomCleared { room }, true, true),
            Flow::PauseThenMap
        );
        assert_eq!(flow(&RunEvent::RunWon, true, true), Flow::End(true));
        assert_eq!(flow(&RunEvent::RunLost, true, true), Flow::End(false));
        assert_eq!(
            flow(&RunEvent::HealthLost { health: 2 }, true, true),
            Flow::Stay
        );
        let gold = RunEvent::GoldEarned {
            amount: 10,
            total: 10,
        };
        assert_eq!(flow(&gold, true, true), Flow::Stay);
        assert_eq!(
            flow(&RunEvent::HintUsed { charges: 1 }, true, true),
            Flow::Stay
        );
        let stock = mineswept_run::Stock::FULL;
        assert_eq!(
            flow(&RunEvent::ShopOpened { stock }, true, true),
            Flow::Stay
        );
        for event in [
            RunEvent::RelicsOffered {
                relics: vec![mineswept_run::Relic::Heart],
            },
            RunEvent::RelicTaken {
                relic: mineswept_run::Relic::Heart,
            },
            RunEvent::RelicUsed {
                relic: mineswept_run::Relic::Charm,
            },
        ] {
            assert_eq!(flow(&event, true, true), Flow::Stay);
        }
        let bought = RunEvent::Bought {
            item: mineswept_run::ShopItem::Hint,
            gold: 5,
            stock,
        };
        assert_eq!(flow(&bought, true, true), Flow::Stay);
        let entered = RunEvent::RoomEntered {
            room,
            kind: mineswept_run::RoomKind::Ordinary,
            danger: 1,
            board: Some((mineswept_core::BoardConfig::new(9, 9, 12), 1)),
        };
        assert_eq!(flow(&entered, true, true), Flow::EnterRoom);
    }

    /// A puzzle is played like a room's board: entering it shows its
    /// board, its events change nothing, and its answer's clearing pauses,
    /// then shows the map.
    #[test]
    fn puzzles_play_like_boards() {
        let room = mineswept_run::MapPos::new(1, 2);
        let entered = RunEvent::RoomEntered {
            room,
            kind: mineswept_run::RoomKind::Encounter(mineswept_run::Encounter::Puzzle),
            danger: 0,
            board: Some((mineswept_core::BoardConfig::new(6, 6, 8), 9)),
        };
        assert_eq!(flow(&entered, true, true), Flow::EnterRoom);
        let pos = mineswept_core::Pos::new(1, 1);
        for event in [
            RunEvent::PuzzleOpened {
                reward: mineswept_run::Gain::Gold(40),
                relic: None,
            },
            RunEvent::Board(GameEvent::MineHit { pos }),
            RunEvent::PuzzleAnswered { pos, solved: false },
        ] {
            assert_eq!(flow(&event, true, true), Flow::Stay, "{event:?}");
        }
        assert_eq!(
            flow(&RunEvent::RoomCleared { room }, true, true),
            Flow::PauseThenMap
        );
    }

    /// A room without a board is entered and cleared on the map: no board
    /// to show and no pause, and its encounter's events change nothing.
    #[test]
    fn encounter_rooms_stay_on_the_map() {
        let room = mineswept_run::MapPos::new(1, 2);
        let encounter = mineswept_run::Encounter::Treasure;
        let entered = RunEvent::RoomEntered {
            room,
            kind: mineswept_run::RoomKind::Encounter(encounter),
            danger: 0,
            board: None,
        };
        for event in [
            entered,
            RunEvent::RoomCleared { room },
            RunEvent::EncounterOpened {
                encounter,
                relic: None,
            },
            RunEvent::GoldGained {
                amount: 30,
                total: 30,
            },
            RunEvent::Healed { health: 3 },
            RunEvent::GoldSpent {
                amount: 20,
                total: 10,
            },
            RunEvent::HintChargesChanged { charges: 4 },
            RunEvent::HealthLost { health: 2 },
        ] {
            assert_eq!(flow(&event, true, false), Flow::Stay, "{event:?}");
        }
        assert_eq!(flow(&RunEvent::RunWon, true, false), Flow::End(true));
    }

    /// The last room's clear and the run's win come in one batch: the run
    /// ends, and the pause the clear started never shows the map.
    #[test]
    fn a_won_run_cancels_the_room_pause() {
        let room = mineswept_run::MapPos::new(5, 2);
        let (mut pause, mut outcome) = (RoomPause::default(), Outcome::default());
        let states: Vec<Option<AppState>> = [RunEvent::RoomCleared { room }, RunEvent::RunWon]
            .iter()
            .map(|event| follow(flow(event, true, true), &mut pause, &mut outcome))
            .collect();
        assert_eq!(states, [None, Some(AppState::GameOver)]);
        assert!(pause.0.is_none());
        assert_eq!(outcome.0, Some(true));
    }

    #[test]
    fn a_cleared_room_pauses() {
        let room = mineswept_run::MapPos::new(0, 2);
        let (mut pause, mut outcome) = (RoomPause::default(), Outcome::default());
        let state = follow(
            flow(&RunEvent::RoomCleared { room }, true, true),
            &mut pause,
            &mut outcome,
        );
        assert_eq!(state, None);
        assert!(pause.0.is_some());
        assert_eq!(outcome.0, None);
    }
}
