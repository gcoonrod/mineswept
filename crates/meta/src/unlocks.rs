//! Milestones, and the content each unlocks.
//!
//! A new profile has the fresh content: [`FRESH_RELICS`], [`FRESH_EVENTS`]
//! and the Standard loadout. Every other relic, event and loadout is
//! unlocked, for good, by exactly one [`Milestone`]. This module is the one
//! table of those rules: which content is fresh, which milestone unlocks
//! each thing, and each milestone's threshold.

use mineswept_run::{Event, Loadout, Relic};

use crate::summary::{Ending, RunSummary};

/// The relics a new profile has.
pub const FRESH_RELICS: [Relic; 4] = [Relic::Heart, Relic::Purse, Relic::Satchel, Relic::Charm];

/// The events a new profile has.
pub const FRESH_EVENTS: [Event; 3] = [Event::Herbalist, Event::Prospector, Event::Tinker];

/// The floors whose reaching is a milestone: [`Milestone::Floor3`] and
/// [`Milestone::Floor5`].
pub const FLOOR_MILESTONES: [u8; 2] = [3, 5];

/// Elite boards cleared in one run for [`Milestone::TwoElites`].
pub const ELITES_IN_A_RUN: u32 = 2;

/// Puzzles solved over all runs for [`Milestone::ThreePuzzles`].
pub const PUZZLES_SOLVED: u64 = 3;

/// Relics owned at the end of one run for [`Milestone::ThreeRelics`].
pub const RELICS_IN_A_RUN: u8 = 3;

/// Gold held at the end of a won or lost run for [`Milestone::Hoard`].
pub const HOARD_GOLD: u32 = 100;

/// Something a profile earns once, by recording a run that meets it, and
/// keeps for good.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Milestone {
    /// A run reached floor 3.
    Floor3,
    /// A run reached floor 5.
    Floor5,
    /// A run cleared [`ELITES_IN_A_RUN`] elite boards.
    TwoElites,
    /// The profile's puzzles solved reached [`PUZZLES_SOLVED`].
    ThreePuzzles,
    /// A run ended owning [`RELICS_IN_A_RUN`] relics.
    ThreeRelics,
    /// A won or lost run ended holding [`HOARD_GOLD`] gold or more.
    Hoard,
    /// A run was won.
    Win,
}

/// Content a milestone unlocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unlock {
    /// A relic joins the profile's relic pool.
    Relic(Relic),
    /// An event joins the profile's event pool.
    Event(Event),
    /// A loadout may be chosen.
    Loadout(Loadout),
}

impl Milestone {
    /// Every milestone, in order.
    pub const ALL: [Self; 7] = [
        Self::Floor3,
        Self::Floor5,
        Self::TwoElites,
        Self::ThreePuzzles,
        Self::ThreeRelics,
        Self::Hoard,
        Self::Win,
    ];

    /// Its name in a saved profile.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Floor3 => "floor-3",
            Self::Floor5 => "floor-5",
            Self::TwoElites => "two-elites",
            Self::ThreePuzzles => "three-puzzles",
            Self::ThreeRelics => "three-relics",
            Self::Hoard => "hoard",
            Self::Win => "win",
        }
    }

    /// The milestone with this saved name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|milestone| milestone.name() == name)
    }

    /// What earns it, in words for players.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Floor3 => "Reach floor 3",
            Self::Floor5 => "Reach floor 5",
            Self::TwoElites => "Clear 2 elites in one run",
            Self::ThreePuzzles => "Solve 3 puzzles",
            Self::ThreeRelics => "Own 3 relics in one run",
            Self::Hoard => "End a run with 100 gold",
            Self::Win => "Win a run",
        }
    }

    /// The content it unlocks.
    #[must_use]
    pub const fn unlocks(self) -> &'static [Unlock] {
        match self {
            Self::Floor3 => &[Unlock::Relic(Relic::Spyglass)],
            Self::Floor5 => &[
                Unlock::Relic(Relic::Compass),
                Unlock::Loadout(Loadout::Scout),
            ],
            Self::TwoElites => &[Unlock::Relic(Relic::Detector)],
            Self::ThreePuzzles => &[Unlock::Event(Event::Sapper)],
            Self::ThreeRelics => &[Unlock::Event(Event::Shrine)],
            Self::Hoard => &[
                Unlock::Event(Event::Idol),
                Unlock::Loadout(Loadout::Hoarder),
            ],
            Self::Win => &[Unlock::Relic(Relic::Lantern)],
        }
    }

    /// Whether recording `summary` meets it, when the profile's puzzles
    /// solved, this run's included, come to `puzzles_after`.
    #[must_use]
    pub fn met(self, summary: &RunSummary, puzzles_after: u64) -> bool {
        match self {
            Self::Floor3 => summary.floor >= FLOOR_MILESTONES[0],
            Self::Floor5 => summary.floor >= FLOOR_MILESTONES[1],
            Self::TwoElites => summary.elites >= ELITES_IN_A_RUN,
            Self::ThreePuzzles => puzzles_after >= PUZZLES_SOLVED,
            Self::ThreeRelics => summary.relics >= RELICS_IN_A_RUN,
            Self::Hoard => summary.ending != Ending::Abandoned && summary.gold >= HOARD_GOLD,
            Self::Win => summary.ending == Ending::Won,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unlockers(unlock: Unlock) -> Vec<Milestone> {
        Milestone::ALL
            .into_iter()
            .filter(|milestone| milestone.unlocks().contains(&unlock))
            .collect()
    }

    #[test]
    fn every_content_fresh_or_unlocked_once() {
        for relic in Relic::ALL {
            let count = unlockers(Unlock::Relic(relic)).len();
            let fresh = FRESH_RELICS.contains(&relic);
            assert_eq!(count, usize::from(!fresh), "{relic:?}");
        }
        for event in Event::ALL {
            let count = unlockers(Unlock::Event(event)).len();
            let fresh = FRESH_EVENTS.contains(&event);
            assert_eq!(count, usize::from(!fresh), "{event:?}");
        }
        for loadout in Loadout::ALL {
            let count = unlockers(Unlock::Loadout(loadout)).len();
            let fresh = loadout == Loadout::Standard;
            assert_eq!(count, usize::from(!fresh), "{loadout:?}");
        }
    }

    #[test]
    fn names_round_trip() {
        for milestone in Milestone::ALL {
            assert_eq!(Milestone::from_name(milestone.name()), Some(milestone));
        }
        assert_eq!(Milestone::from_name("dragon"), None);
        let mut sorted = Milestone::ALL;
        sorted.sort();
        assert_eq!(sorted, Milestone::ALL, "ALL is in order");
    }

    fn summary() -> RunSummary {
        RunSummary {
            level: 0,
            ending: Ending::Lost,
            floor: 1,
            elites: 0,
            puzzles: 0,
            relics: 0,
            gold: 0,
        }
    }

    #[test]
    fn thresholds() {
        let at = |milestone: Milestone, summary: RunSummary| milestone.met(&summary, 0);
        assert!(!at(
            Milestone::Floor3,
            RunSummary {
                floor: 2,
                ..summary()
            }
        ));
        assert!(at(
            Milestone::Floor3,
            RunSummary {
                floor: 3,
                ..summary()
            }
        ));
        assert!(!at(
            Milestone::Floor5,
            RunSummary {
                floor: 4,
                ..summary()
            }
        ));
        assert!(at(
            Milestone::Floor5,
            RunSummary {
                floor: 5,
                ..summary()
            }
        ));
        assert!(at(
            Milestone::Floor5,
            RunSummary {
                floor: 6,
                ..summary()
            }
        ));
        assert!(!at(
            Milestone::TwoElites,
            RunSummary {
                elites: 1,
                ..summary()
            }
        ));
        assert!(at(
            Milestone::TwoElites,
            RunSummary {
                elites: 2,
                ..summary()
            }
        ));
        assert!(!at(
            Milestone::ThreeRelics,
            RunSummary {
                relics: 2,
                ..summary()
            }
        ));
        assert!(at(
            Milestone::ThreeRelics,
            RunSummary {
                relics: 3,
                ..summary()
            }
        ));
        assert!(!at(
            Milestone::Hoard,
            RunSummary {
                gold: 99,
                ..summary()
            }
        ));
        assert!(at(
            Milestone::Hoard,
            RunSummary {
                gold: 100,
                ..summary()
            }
        ));
        assert!(!at(Milestone::Win, summary()));
        let won = RunSummary {
            ending: Ending::Won,
            ..summary()
        };
        assert!(at(Milestone::Win, won));
        assert!(at(Milestone::Hoard, RunSummary { gold: 100, ..won }));

        assert!(!Milestone::ThreePuzzles.met(&summary(), 2));
        assert!(Milestone::ThreePuzzles.met(&summary(), 3));
    }

    #[test]
    fn hoard_needs_an_ending() {
        let abandoned = RunSummary {
            ending: Ending::Abandoned,
            gold: 150,
            ..summary()
        };
        assert!(!Milestone::Hoard.met(&abandoned, 0));
    }
}
