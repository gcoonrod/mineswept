//! Plays the board's events back over time, so changes read as a sequence
//! (a flood fill ripples outward instead of appearing at once).

use std::collections::VecDeque;

use bevy::diagnostic::FrameCount;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use mineswept_core::{GameEvent, Pos};

use crate::view::{self, Shown, Tile, TileIndex};
use crate::{AppState, ClickLatency, Outcome};

/// One action's events finish playing within about this long.
const BATCH_SECONDS: f32 = 0.35;
/// No event waits longer than this behind the previous one.
const MAX_INTERVAL: f32 = 0.03;
/// Length of the scale "pop" when a tile changes.
const POP_SECONDS: f32 = 0.14;

/// Events returned by the board, waiting to be shown.
#[derive(Resource, Debug, Default)]
pub struct EventQueue {
    events: VecDeque<GameEvent>,
    /// Seconds between consecutive events.
    interval: f32,
    /// Seconds accumulated towards the next event.
    elapsed: f32,
}

impl EventQueue {
    /// Queues one action's events after any still playing, and re-paces the
    /// queue so it drains within about [`BATCH_SECONDS`]. If nothing was
    /// playing, the first event is due on the next step.
    pub fn push_batch(&mut self, events: impl IntoIterator<Item = GameEvent>) {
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
    pub fn due(&mut self, delta: f32) -> Vec<GameEvent> {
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

/// A short scale animation when a tile changes.
#[derive(Component)]
struct Pop(Timer);

pub fn plugin(app: &mut App) {
    app.init_resource::<EventQueue>()
        .add_systems(Update, (play_events, animate_pops).chain());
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
    mut queue: ResMut<EventQueue>,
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
    for event in due {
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
                outcome.0 = Some(false);
                next_state.set(AppState::GameOver);
            }
            GameEvent::GameWon => {
                outcome.0 = Some(true);
                next_state.set(AppState::GameOver);
            }
            // GameEvent is non-exhaustive: kinds this view does not know are skipped.
            _ => {}
        }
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

    fn flag(x: u16) -> GameEvent {
        GameEvent::FlagChanged {
            pos: Pos::new(x, 0),
            flagged: true,
        }
    }

    fn reveal(x: u16) -> GameEvent {
        GameEvent::TileRevealed {
            pos: Pos::new(x, 0),
            value: 0,
        }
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
        let mut expected: Vec<GameEvent> = (0..5).map(reveal).collect();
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
}
