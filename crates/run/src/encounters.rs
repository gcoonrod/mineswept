//! Encounters: rooms without a board. The map decides which rooms are
//! encounters and of which kind ([`Map::encounter`](crate::Map::encounter));
//! this module says what each kind offers.
//!
//! An encounter room is cleared as soon as it is entered, and its options
//! open at once. The player may choose one ([`RunAction::Choose`]) or move
//! on, which leaves the encounter behind.
//!
//! [`RunAction::Choose`]: crate::RunAction::Choose

pub use crate::map::{ENCOUNTER_CHANCE, ENCOUNTER_KINDS, ENCOUNTER_WEIGHTS, Encounter};

/// The health a rest heals, never above the run's maximum. A tuning value.
pub const REST_HEAL: u8 = 2;

/// The gold a treasure gives. A tuning value.
pub const TREASURE_GOLD: u32 = 30;

/// One of an encounter's options: what choosing it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EncounterOption {
    /// Heal this much health, up to the maximum. Refused at full health.
    Rest {
        /// The most health healed.
        heal: u8,
    },
    /// Gain this much gold.
    Treasure {
        /// The gold gained.
        gold: u32,
    },
}

impl Encounter {
    /// What this encounter offers, in the order the player sees them.
    #[must_use]
    pub const fn options(self) -> &'static [EncounterOption] {
        match self {
            Self::Rest => &[EncounterOption::Rest { heal: REST_HEAL }],
            Self::Treasure => &[EncounterOption::Treasure {
                gold: TREASURE_GOLD,
            }],
        }
    }
}
