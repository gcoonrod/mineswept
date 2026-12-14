//! The profile: records added up from run summaries.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;

use mineswept_run::{EventPool, Loadout, RelicPool, RunSetup};

use crate::summary::{Ending, RunSummary};
use crate::unlocks::{FRESH_EVENTS, FRESH_RELICS, Milestone, Unlock};

/// What a profile keeps for one ladder level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct LevelRecord {
    /// Runs played at this level.
    pub runs: u64,
    /// Runs won at this level.
    pub wins: u64,
    /// The deepest floor any run at this level reached, counted from 1.
    pub best_floor: u8,
}

/// What a player keeps across runs: records over every run, and for each
/// ladder level played at, and the milestones earned, which unlock content.
///
/// The totals duplicate the sums over levels on purpose: a saved profile
/// whose totals and levels disagree is damaged, and reading it fails.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Profile {
    /// Runs played, abandoned ones included.
    pub runs: u64,
    /// Runs won.
    pub wins: u64,
    /// Elite rooms whose boards were won.
    pub elites: u64,
    /// Puzzles answered with a safe tile.
    pub puzzles: u64,
    /// The records for each ladder level played at, by level.
    pub levels: BTreeMap<u8, LevelRecord>,
    /// The milestones earned.
    pub milestones: BTreeSet<Milestone>,
}

/// A profile was asked for the setup of a loadout it hasn't unlocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockedLoadout(pub Loadout);

impl fmt::Display for LockedLoadout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the {} loadout is locked", self.0.name())
    }
}

impl Error for LockedLoadout {}

impl Profile {
    /// A new profile: every record 0, and no levels.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one run, and returns the milestones it newly earned, in order.
    /// An abandoned run counts as played and not won; a level's best floor
    /// only ever rises.
    pub fn record(&mut self, summary: &RunSummary) -> Vec<Milestone> {
        let won = u64::from(summary.ending == Ending::Won);
        self.runs += 1;
        self.wins += won;
        self.elites += u64::from(summary.elites);
        self.puzzles += u64::from(summary.puzzles);
        let level = self.levels.entry(summary.level).or_default();
        level.runs += 1;
        level.wins += won;
        level.best_floor = level.best_floor.max(summary.floor);
        let earned: Vec<Milestone> = Milestone::ALL
            .into_iter()
            .filter(|milestone| {
                !self.milestones.contains(milestone) && milestone.met(summary, self.puzzles)
            })
            .collect();
        self.milestones.extend(&earned);
        earned
    }

    /// The content unlocked by the milestones earned.
    fn unlocked(&self) -> impl Iterator<Item = Unlock> + '_ {
        self.milestones
            .iter()
            .flat_map(|milestone| milestone.unlocks().iter().copied())
    }

    /// The relics runs may draw: the fresh ones and those unlocked.
    #[must_use]
    pub fn relic_pool(&self) -> RelicPool {
        let unlocked = self.unlocked().filter_map(|unlock| match unlock {
            Unlock::Relic(relic) => Some(relic),
            _ => None,
        });
        FRESH_RELICS.into_iter().chain(unlocked).collect()
    }

    /// The events maps may place: the fresh ones and those unlocked.
    #[must_use]
    pub fn event_pool(&self) -> EventPool {
        let unlocked = self.unlocked().filter_map(|unlock| match unlock {
            Unlock::Event(event) => Some(event),
            _ => None,
        });
        FRESH_EVENTS.into_iter().chain(unlocked).collect()
    }

    /// The loadouts a run may start with: Standard and those unlocked, in
    /// [`Loadout::ALL`] order.
    #[must_use]
    pub fn loadouts(&self) -> Vec<Loadout> {
        Loadout::ALL
            .into_iter()
            .filter(|&loadout| {
                loadout == Loadout::Standard
                    || self
                        .unlocked()
                        .any(|unlock| unlock == Unlock::Loadout(loadout))
            })
            .collect()
    }

    /// The setup for a run with `loadout`: the unlocked pools.
    ///
    /// # Errors
    ///
    /// [`LockedLoadout`] if `loadout` isn't unlocked.
    pub fn setup(&self, loadout: Loadout) -> Result<RunSetup, LockedLoadout> {
        if !self.loadouts().contains(&loadout) {
            return Err(LockedLoadout(loadout));
        }
        Ok(RunSetup {
            relics: self.relic_pool(),
            events: self.event_pool(),
            loadout,
        })
    }
}

#[cfg(test)]
mod tests {
    use mineswept_run::{Event, Relic};

    use super::*;

    fn summary(ending: Ending, floor: u8) -> RunSummary {
        RunSummary {
            level: 0,
            ending,
            floor,
            elites: 0,
            puzzles: 0,
            relics: 0,
            gold: 0,
        }
    }

    #[test]
    fn new_profile() {
        let profile = Profile::new();
        assert_eq!(
            (profile.runs, profile.wins, profile.elites, profile.puzzles),
            (0, 0, 0, 0)
        );
        assert!(profile.levels.is_empty());
        assert!(profile.milestones.is_empty());
    }

    #[test]
    fn first_run_recorded() {
        let mut profile = Profile::new();
        let earned = profile.record(&RunSummary {
            elites: 1,
            ..summary(Ending::Lost, 3)
        });
        assert_eq!(earned, [Milestone::Floor3]);
        assert_eq!(profile.milestones, BTreeSet::from([Milestone::Floor3]));
        assert_eq!(
            (profile.runs, profile.wins, profile.elites, profile.puzzles),
            (1, 0, 1, 0)
        );
        assert_eq!(
            profile.levels,
            BTreeMap::from([(
                0,
                LevelRecord {
                    runs: 1,
                    wins: 0,
                    best_floor: 3
                }
            )])
        );
    }

    #[test]
    fn best_floor_only_rises() {
        let mut profile = Profile::new();
        profile.record(&summary(Ending::Lost, 4));
        profile.record(&summary(Ending::Lost, 2));
        assert_eq!(profile.levels[&0].best_floor, 4);
        assert_eq!(profile.levels[&0].runs, 2);
        assert_eq!(profile.runs, 2);
    }

    #[test]
    fn abandoned_run_recorded() {
        let mut profile = Profile::new();
        profile.record(&summary(Ending::Won, 6));
        profile.record(&summary(Ending::Abandoned, 2));
        assert_eq!((profile.runs, profile.wins), (2, 1));
        assert_eq!((profile.levels[&0].runs, profile.levels[&0].wins), (2, 1));
    }

    #[test]
    fn levels_kept_apart() {
        let mut profile = Profile::new();
        profile.record(&summary(Ending::Won, 6));
        profile.record(&RunSummary {
            level: 1,
            ..summary(Ending::Lost, 2)
        });
        assert_eq!(profile.levels.len(), 2);
        assert_eq!(profile.levels[&1].best_floor, 2);
        assert_eq!(profile.levels[&1].wins, 0);
    }

    fn everything() -> Profile {
        Profile {
            milestones: Milestone::ALL.into_iter().collect(),
            ..Profile::new()
        }
    }

    #[test]
    fn new_profiles_content() {
        let profile = Profile::new();
        assert_eq!(
            profile.relic_pool().iter().collect::<Vec<_>>(),
            FRESH_RELICS
        );
        let mut events: Vec<Event> = profile.event_pool().iter().collect();
        let mut fresh = FRESH_EVENTS.to_vec();
        let key = |event: &Event| Event::ALL.iter().position(|e| e == event);
        events.sort_by_key(key);
        fresh.sort_by_key(key);
        assert_eq!(events, fresh);
        assert_eq!(profile.loadouts(), [Loadout::Standard]);
    }

    #[test]
    fn earned_once() {
        let mut profile = Profile::new();
        assert_eq!(
            profile.record(&summary(Ending::Lost, 3)),
            [Milestone::Floor3]
        );
        assert_eq!(profile.record(&summary(Ending::Lost, 4)), []);
        assert_eq!(profile.milestones.len(), 1);
    }

    #[test]
    fn several_at_once() {
        let mut profile = Profile::new();
        let earned = profile.record(&RunSummary {
            elites: 2,
            relics: 3,
            gold: 120,
            ..summary(Ending::Won, 6)
        });
        assert_eq!(
            earned,
            [
                Milestone::Floor3,
                Milestone::Floor5,
                Milestone::TwoElites,
                Milestone::ThreeRelics,
                Milestone::Hoard,
                Milestone::Win,
            ]
        );
    }

    #[test]
    fn puzzles_across_runs() {
        let mut profile = Profile::new();
        let puzzles = |n| RunSummary {
            puzzles: n,
            ..summary(Ending::Lost, 1)
        };
        assert_eq!(profile.record(&puzzles(2)), []);
        assert_eq!(profile.record(&puzzles(1)), [Milestone::ThreePuzzles]);
    }

    #[test]
    fn milestones_at_any_level() {
        let mut profile = Profile::new();
        let earned = profile.record(&RunSummary {
            level: 3,
            ..summary(Ending::Lost, 3)
        });
        assert_eq!(earned, [Milestone::Floor3]);
    }

    #[test]
    fn unlocked_relic() {
        let mut profile = Profile::new();
        profile.record(&summary(Ending::Lost, 3));
        let pool = profile.relic_pool();
        assert!(pool.contains(Relic::Spyglass));
        assert!(FRESH_RELICS.into_iter().all(|relic| pool.contains(relic)));
        assert!(!pool.contains(Relic::Compass));
    }

    #[test]
    fn everything_unlocked() {
        let profile = everything();
        assert_eq!(profile.relic_pool(), RelicPool::FULL);
        assert_eq!(profile.event_pool(), EventPool::FULL);
        assert_eq!(profile.loadouts(), Loadout::ALL);
    }

    #[test]
    fn fresh_setup() {
        let setup = Profile::new().setup(Loadout::Standard);
        assert_eq!(
            setup,
            Ok(RunSetup {
                relics: FRESH_RELICS.into_iter().collect(),
                events: FRESH_EVENTS.into_iter().collect(),
                loadout: Loadout::Standard,
            })
        );
    }

    #[test]
    fn locked_loadout() {
        let mut profile = Profile::new();
        profile.record(&summary(Ending::Lost, 4));
        let error = profile.setup(Loadout::Scout).expect_err("locked");
        assert_eq!(error, LockedLoadout(Loadout::Scout));
        assert_eq!(error.to_string(), "the Scout loadout is locked");
        profile.record(&summary(Ending::Lost, 5));
        assert_eq!(
            profile.setup(Loadout::Scout).map(|setup| setup.loadout),
            Ok(Loadout::Scout)
        );
    }

    #[test]
    fn fully_unlocked_setup() {
        let profile = everything();
        assert_eq!(profile.setup(Loadout::Standard), Ok(RunSetup::DEFAULT));
        for loadout in Loadout::ALL {
            assert_eq!(profile.setup(loadout), Ok(RunSetup::with_loadout(loadout)));
        }
    }
}
