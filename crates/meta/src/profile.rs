//! The profile: records added up from run summaries.

use std::collections::BTreeMap;

use crate::summary::{Ending, RunSummary};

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
/// ladder level played at.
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
}

impl Profile {
    /// A new profile: every record 0, and no levels.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one run. An abandoned run counts as played and not won; a level's
    /// best floor only ever rises.
    pub fn record(&mut self, summary: &RunSummary) {
        let won = u64::from(summary.ending == Ending::Won);
        self.runs += 1;
        self.wins += won;
        self.elites += u64::from(summary.elites);
        self.puzzles += u64::from(summary.puzzles);
        let level = self.levels.entry(summary.level).or_default();
        level.runs += 1;
        level.wins += won;
        level.best_floor = level.best_floor.max(summary.floor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(ending: Ending, floor: u8) -> RunSummary {
        RunSummary {
            level: 0,
            ending,
            floor,
            elites: 0,
            puzzles: 0,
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
    }

    #[test]
    fn first_run_recorded() {
        let mut profile = Profile::new();
        profile.record(&RunSummary {
            elites: 1,
            ..summary(Ending::Lost, 3)
        });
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
}
