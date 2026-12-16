//! Run summaries: what a profile records of one run, folded from its events.

use mineswept_run::{RoomKind, RunEvent, RunSetup};

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ending {
    /// The boss was beaten.
    Won,
    /// Health ran out, or the boss was revealed or marked wrongly.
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
    /// Relics owned at the end, the loadout's relic included.
    pub relics: u8,
    /// Gold held at the end.
    pub gold: u32,
}

impl RunSummary {
    /// The summary of a run played at `level` with the default setup, whose
    /// events, in order, are `events`: the same as observing each with a
    /// [`Tally`].
    #[must_use]
    pub fn from_events<'a>(level: u8, events: impl IntoIterator<Item = &'a RunEvent>) -> Self {
        Self::from_events_with(RunSetup::DEFAULT.at_level(level), events)
    }

    /// The summary of a run played from `setup`, at its ladder level, whose
    /// events, in order, are `events`.
    #[must_use]
    pub fn from_events_with<'a>(
        setup: RunSetup,
        events: impl IntoIterator<Item = &'a RunEvent>,
    ) -> Self {
        let mut tally = Tally::with_setup(setup);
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
    /// A tally for a run played at `level` with the default setup, before
    /// any event.
    #[must_use]
    pub const fn new(level: u8) -> Self {
        Self::with_setup(RunSetup::DEFAULT.at_level(level))
    }

    /// A tally for a run played from `setup`, at its ladder level, before
    /// any event: abandoned on floor 1, with nothing cleared, holding the
    /// loadout's gold and relic.
    #[must_use]
    pub const fn with_setup(setup: RunSetup) -> Self {
        Self {
            summary: RunSummary {
                level: setup.level,
                ending: Ending::Abandoned,
                floor: 1,
                elites: 0,
                puzzles: 0,
                relics: match setup.loadout.relic() {
                    Some(_) => 1,
                    None => 0,
                },
                gold: setup.loadout.gold(),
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
            RunEvent::RelicTaken { .. } => summary.relics = summary.relics.saturating_add(1),
            RunEvent::GoldEarned { total, .. }
            | RunEvent::GoldGained { total, .. }
            | RunEvent::GoldSpent { total, .. }
            | RunEvent::Bought { gold: total, .. } => summary.gold = *total,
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
    use mineswept_run::{
        Encounter, Loadout, MapPos, Relic, Run, RunAction, RunStatus, ShopItem, Stock,
    };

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
        // The boss room, on floor 7.
        events.push(RunEvent::RoomEntered {
            room: mineswept_run::BOSS_ROOM,
            kind: RoomKind::Boss,
            danger: 0,
            board: None,
        });
        events.push(RunEvent::RoomCleared {
            room: mineswept_run::BOSS_ROOM,
        });
        events.push(RunEvent::RunWon);
        let summary = RunSummary::from_events(0, &events);
        assert_eq!(summary.ending, Ending::Won);
        assert_eq!(summary.floor, 7);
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
                relics: 0,
                gold: 0,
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

    /// Plays a real run simply from `setup`: reveals a tile the solver
    /// knows is safe, or else the first hidden one, takes the first relic offered, buys what it can,
    /// chooses each event's first option, and moves on to the first
    /// reachable room, until the run ends.
    fn careless_run(seed: u64, setup: RunSetup) -> (Run, Vec<RunEvent>) {
        let mut run = Run::with_setup(seed, setup);
        let mut events = Vec::new();
        while run.view().status() == RunStatus::InProgress {
            let view = run.view();
            let reveal = view
                .board()
                .filter(|board| {
                    matches!(
                        board.status(),
                        BoardStatus::NotStarted | BoardStatus::InProgress
                    )
                })
                .and_then(|board| {
                    let safe = mineswept_solver::analyse(board).safe_tiles().next();
                    safe.or_else(|| {
                        board
                            .tiles()
                            .find(|(_, tile)| *tile == TileView::Hidden)
                            .map(|(pos, _)| pos)
                    })
                });
            let offered = view.offer().and_then(|offer| offer.first().copied());
            let next = view.map().reachable().next().map(|room| room.column);
            // An answered puzzle refuses more reveals: move on instead.
            let tries = reveal
                .map(|pos| RunAction::Board(Action::Reveal(pos)))
                .into_iter()
                .chain(offered.map(RunAction::TakeRelic))
                .chain(ShopItem::ALL.map(RunAction::Buy))
                .chain([RunAction::Choose(0)])
                .chain(next.map(RunAction::Enter));
            let new = tries
                .into_iter()
                .find_map(|action| run.apply(action).ok())
                .expect("a legal move");
            events.extend(new);
        }
        (run, events)
    }

    #[test]
    fn relic_and_gold_events() {
        let mut tally = Tally::new(0);
        tally.observe(&RunEvent::RelicTaken {
            relic: Relic::Heart,
        });
        assert_eq!(tally.summary().relics, 1);
        tally.observe(&RunEvent::GoldEarned {
            amount: 12,
            total: 12,
        });
        assert_eq!(tally.summary().gold, 12);
        tally.observe(&RunEvent::GoldGained {
            amount: 30,
            total: 42,
        });
        assert_eq!(tally.summary().gold, 42);
        tally.observe(&RunEvent::GoldSpent {
            amount: 10,
            total: 32,
        });
        assert_eq!(tally.summary().gold, 32);
        tally.observe(&RunEvent::Bought {
            item: ShopItem::Hint,
            gold: 7,
            stock: Stock {
                hints: 0,
                heals: 1,
                relic: None,
                relics: 0,
            },
        });
        assert_eq!(tally.summary().gold, 7);
        assert_eq!(tally.summary().relics, 1);
    }

    #[test]
    fn relics_and_gold_at_the_end() {
        let scout = RunSetup::with_loadout(Loadout::Scout);
        let events = [
            RunEvent::RelicTaken {
                relic: Relic::Heart,
            },
            RunEvent::GoldEarned {
                amount: 60,
                total: 60,
            },
            RunEvent::RelicTaken {
                relic: Relic::Purse,
            },
            RunEvent::GoldSpent {
                amount: 15,
                total: 45,
            },
        ];
        let summary = RunSummary::from_events_with(scout, &events);
        assert_eq!((summary.relics, summary.gold), (3, 45));

        let hoarder = Tally::with_setup(RunSetup::with_loadout(Loadout::Hoarder).at_level(1));
        assert_eq!(
            (hoarder.summary().relics, hoarder.summary().gold),
            (0, mineswept_run::HOARDER_GOLD)
        );
        assert_eq!(hoarder.summary().level, 1);
    }

    #[test]
    fn summary_matches_the_run() {
        let (mut taken, mut gold) = (0, 0);
        for loadout in Loadout::ALL {
            let setup = RunSetup::with_loadout(loadout);
            for seed in 0..20 {
                let (run, events) = careless_run(seed, setup);
                let summary = RunSummary::from_events_with(setup, &events);
                let view = run.view();
                assert_eq!(
                    usize::from(summary.relics),
                    view.relics().len(),
                    "{loadout:?} seed {seed}"
                );
                assert_eq!(summary.gold, view.gold(), "{loadout:?} seed {seed}");
                taken += view.relics().len() - usize::from(loadout.relic().is_some());
                gold += view.gold();
            }
        }
        assert!(taken > 0 && gold > 0, "careless runs take relics and gold");
    }

    #[test]
    fn summary_at_a_level() {
        let setup = RunSetup::DEFAULT.at_level(2);
        let (run, events) = careless_run(5, setup);
        let summary = RunSummary::from_events_with(setup, &events);
        assert_eq!(summary.level, 2);
        assert_eq!(summary.gold, run.view().gold());
        assert_eq!(Tally::new(3).summary().level, 3);
    }

    #[test]
    fn real_runs() {
        for seed in 0..20 {
            let (run, events) = careless_run(seed, RunSetup::DEFAULT);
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
