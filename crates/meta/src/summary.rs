//! Run summaries: what a profile records of one run, folded from its events.

use mineswept_run::{RoomKind, RunEvent};

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ending {
    /// A room on the last floor was cleared.
    Won,
    /// Health ran out.
    Lost,
    /// Neither: the run was left before it ended.
    Abandoned,
}

/// What a profile records of one run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RunSummary {
    /// The ladder level the run was played at.
    pub level: u8,
    /// How it ended.
    pub ending: Ending,
    /// The deepest floor reached, counted from 1: the start room's floor is
    /// floor 1.
    pub floor: u8,
    /// Elite rooms whose boards were won.
    pub elites: u32,
    /// Puzzles answered with a safe tile.
    pub puzzles: u32,
}

impl RunSummary {
    /// The summary of a run played at `level` whose events, in order, are
    /// `events`: the same as observing each with a [`Tally`].
    #[must_use]
    pub fn from_events<'a>(level: u8, events: impl IntoIterator<Item = &'a RunEvent>) -> Self {
        let mut tally = Tally::new(level);
        for event in events {
            tally.observe(event);
        }
        tally.summary()
    }
}

/// Folds a run's events, one at a time, into a [`RunSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    summary: RunSummary,
    /// Whether the room entered last is an elite.
    in_elite: bool,
}

impl Tally {
    /// A tally for a run played at `level`, before any event: abandoned on
    /// floor 1, with nothing cleared.
    #[must_use]
    pub const fn new(level: u8) -> Self {
        Self {
            summary: RunSummary {
                level,
                ending: Ending::Abandoned,
                floor: 1,
                elites: 0,
                puzzles: 0,
            },
            in_elite: false,
        }
    }

    /// Takes in the run's next event.
    pub fn observe(&mut self, event: &RunEvent) {
        let summary = &mut self.summary;
        match event {
            RunEvent::RoomEntered { room, kind, .. } => {
                self.in_elite = *kind == RoomKind::Elite;
                let floor = u8::try_from(room.floor + 1).unwrap_or(u8::MAX);
                summary.floor = summary.floor.max(floor);
            }
            RunEvent::RoomCleared { .. } if self.in_elite => summary.elites += 1,
            RunEvent::PuzzleAnswered { solved: true, .. } => summary.puzzles += 1,
            RunEvent::RunWon => summary.ending = Ending::Won,
            RunEvent::RunLost => summary.ending = Ending::Lost,
            _ => {}
        }
    }

    /// The summary of the events observed so far.
    #[must_use]
    pub const fn summary(&self) -> RunSummary {
        self.summary
    }
}

#[cfg(test)]
mod tests {
    use mineswept_core::{Action, BoardConfig, BoardStatus, Pos, TileView};
    use mineswept_run::{Encounter, MapPos, Run, RunAction, RunStatus};

    use super::*;

    fn entered(floor: usize, kind: RoomKind) -> RunEvent {
        RunEvent::RoomEntered {
            room: MapPos::new(floor, 3),
            kind,
            danger: 0,
            board: kind.has_board().then(|| (BoardConfig::new(9, 9, 10), 1)),
        }
    }

    fn cleared(floor: usize) -> RunEvent {
        RunEvent::RoomCleared {
            room: MapPos::new(floor, 3),
        }
    }

    fn answered(solved: bool) -> RunEvent {
        RunEvent::PuzzleAnswered {
            pos: Pos::new(0, 0),
            solved,
        }
    }

    #[test]
    fn won_run() {
        let mut events = Vec::new();
        for floor in 1..6 {
            events.push(entered(floor, RoomKind::Ordinary));
            events.push(cleared(floor));
        }
        events.push(RunEvent::RunWon);
        let summary = RunSummary::from_events(0, &events);
        assert_eq!(summary.ending, Ending::Won);
        assert_eq!(summary.floor, 6);
    }

    #[test]
    fn lost_run() {
        let events = [
            cleared(0),
            entered(1, RoomKind::Ordinary),
            cleared(1),
            entered(2, RoomKind::Shop),
            RunEvent::HealthLost { health: 0 },
            RunEvent::RunLost,
        ];
        let summary = RunSummary::from_events(0, &events);
        assert_eq!(summary.ending, Ending::Lost);
        assert_eq!(summary.floor, 3);
    }

    #[test]
    fn abandoned_run() {
        assert_eq!(
            RunSummary::from_events(2, &[]),
            RunSummary {
                level: 2,
                ending: Ending::Abandoned,
                floor: 1,
                elites: 0,
                puzzles: 0,
            }
        );
        let events = [cleared(0), entered(1, RoomKind::Elite)];
        let summary = RunSummary::from_events(0, &events);
        assert_eq!(summary.ending, Ending::Abandoned);
        assert_eq!(summary.floor, 2);
        assert_eq!(summary.elites, 0, "entered, not cleared");
    }

    #[test]
    fn elites_and_puzzles_counted() {
        let puzzle = RoomKind::Encounter(Encounter::Puzzle);
        let events = [
            cleared(0),
            entered(1, RoomKind::Elite),
            cleared(1),
            entered(2, puzzle),
            answered(true),
            cleared(2),
            entered(3, RoomKind::Elite),
            cleared(3),
            entered(4, puzzle),
            answered(false),
            cleared(4),
            entered(5, RoomKind::Ordinary),
            cleared(5),
            RunEvent::RunWon,
        ];
        let summary = RunSummary::from_events(0, &events);
        assert_eq!((summary.elites, summary.puzzles), (2, 1));
        assert_eq!(summary.ending, Ending::Won);
    }

    /// Plays a real run badly: reveals the first hidden tile of each board,
    /// and moves on to the first reachable room, until the run ends.
    fn careless_run(seed: u64) -> (Run, Vec<RunEvent>) {
        let mut run = Run::new(seed);
        let mut events = Vec::new();
        while run.view().status() == RunStatus::InProgress {
            let view = run.view();
            let hidden = view
                .board()
                .filter(|board| {
                    matches!(
                        board.status(),
                        BoardStatus::NotStarted | BoardStatus::InProgress
                    )
                })
                .and_then(|board| {
                    board
                        .tiles()
                        .find(|(_, tile)| *tile == TileView::Hidden)
                        .map(|(pos, _)| pos)
                });
            let next = view.map().reachable().next().expect("a room").column;
            // An answered puzzle refuses more reveals: move on instead.
            let played =
                hidden.and_then(|pos| run.apply(RunAction::Board(Action::Reveal(pos))).ok());
            let new = match played {
                Some(new) => new,
                None => run.apply(RunAction::Enter(next)).expect("a legal move"),
            };
            events.extend(new);
        }
        (run, events)
    }

    #[test]
    fn real_runs() {
        for seed in 0..20 {
            let (run, events) = careless_run(seed);
            let summary = RunSummary::from_events(0, &events);
            let view = run.view();
            let ending = match view.status() {
                RunStatus::Won => Ending::Won,
                RunStatus::Lost => Ending::Lost,
                RunStatus::InProgress => unreachable!(),
            };
            assert_eq!(summary.ending, ending, "seed {seed}");
            assert_eq!(usize::from(summary.floor), view.floor() + 1, "seed {seed}");
            assert_eq!(
                summary,
                RunSummary::from_events(0, &events),
                "same events, same summary"
            );

            // A run stopped part-way is abandoned where it stood.
            let part = &events[..events.len() / 2];
            assert_eq!(RunSummary::from_events(0, part).ending, Ending::Abandoned);
        }
    }
}
