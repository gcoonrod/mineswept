//! Run setups: what a run may draw, and what it starts with.
//!
//! A [`RunSetup`] is the whole input a run needs besides its seed: a
//! [`RelicPool`] (the relics offers, shops, events and puzzles may draw), an
//! [`EventPool`] (the events the map may place), a [`Loadout`] (the
//! run's starting values) and a ladder level (see [`ladder`](crate::ladder)).
//! [`RunSetup::default`] is every relic, every event, [`Loadout::Standard`]
//! and level 0: the game as it was before setups, so
//! [`Run::new`](crate::Run::new) is [`Run::with_setup`](crate::Run::with_setup)
//! with the default.
//!
//! A pool only filters draws: it never adds a draw or reorders them, so a
//! setup changes only the draws that would land outside it.

use crate::STARTING_HINTS;
use crate::encounters::{EVENT_COUNT, Event};
use crate::relics::Relic;

/// Gold the Hoarder loadout starts with.
pub const HOARDER_GOLD: u32 = 60;

/// Defines a pool type: a set of `$item`s over the indices of `$all`.
macro_rules! pool {
    ($(#[$doc:meta])* $name:ident, $item:ty, $all:expr, $count:expr) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(u16);

        impl $name {
            /// Every one.
            pub const FULL: Self = Self((1 << $count) - 1);

            /// None at all.
            pub const EMPTY: Self = Self(0);

            /// The bit of `item`: its index in the `ALL` list.
            const fn bit(item: $item) -> u16 {
                let mut index = 0;
                while index < $count {
                    if $all[index] as u8 == item as u8 {
                        return 1 << index;
                    }
                    index += 1;
                }
                0
            }

            /// Whether `item` is in the pool.
            #[must_use]
            pub const fn contains(self, item: $item) -> bool {
                self.0 & Self::bit(item) != 0
            }

            /// The pool with `item` added.
            #[must_use]
            pub const fn with(self, item: $item) -> Self {
                Self(self.0 | Self::bit(item))
            }

            /// The pool's members, in `ALL` order.
            pub fn iter(self) -> impl Iterator<Item = $item> {
                $all.into_iter().filter(move |&item| self.contains(item))
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::FULL
            }
        }

        impl FromIterator<$item> for $name {
            fn from_iter<I: IntoIterator<Item = $item>>(items: I) -> Self {
                items.into_iter().fold(Self::EMPTY, Self::with)
            }
        }
    };
}

pool!(
    /// The relics a run's offers, shops, events and puzzles may draw.
    RelicPool,
    Relic,
    Relic::ALL,
    Relic::ALL.len()
);

pool!(
    /// The events a run's map may place.
    EventPool,
    Event,
    Event::ALL,
    EVENT_COUNT
);

/// What a run starts with, besides full health. Loadouts are sidegrades: each trades something
/// for something else, and wins about as often as Standard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Loadout {
    /// The usual start: [`STARTING_HINTS`] hint charges.
    #[default]
    Standard,
    /// Compass instead of hint charges.
    Scout,
    /// [`HOARDER_GOLD`] gold instead of hint charges.
    Hoarder,
}

impl Loadout {
    /// Every loadout.
    pub const ALL: [Self; 3] = [Self::Standard, Self::Scout, Self::Hoarder];

    /// Its name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Scout => "Scout",
            Self::Hoarder => "Hoarder",
        }
    }

    /// The relic the run starts owning, if any.
    #[must_use]
    pub const fn relic(self) -> Option<Relic> {
        match self {
            Self::Scout => Some(Relic::Compass),
            Self::Standard | Self::Hoarder => None,
        }
    }

    /// Hint charges at the start.
    #[must_use]
    pub const fn hint_charges(self) -> u8 {
        match self {
            Self::Scout | Self::Hoarder => 0,
            Self::Standard => STARTING_HINTS,
        }
    }

    /// Gold at the start.
    #[must_use]
    pub const fn gold(self) -> u32 {
        match self {
            Self::Hoarder => HOARDER_GOLD,
            Self::Standard | Self::Scout => 0,
        }
    }
}

/// Everything a run is created from besides its seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RunSetup {
    /// The relics the run may draw.
    pub relics: RelicPool,
    /// The events the map may place.
    pub events: EventPool,
    /// What the run starts with.
    pub loadout: Loadout,
    /// The ladder level, from 0 to [`MAX_LEVEL`](crate::ladder::MAX_LEVEL).
    pub level: u8,
}

impl RunSetup {
    /// The default setup: every relic, every event, the Standard loadout,
    /// level 0.
    pub const DEFAULT: Self = Self::with_loadout(Loadout::Standard);

    /// Every relic and every event, with `loadout`, at level 0.
    #[must_use]
    pub const fn with_loadout(loadout: Loadout) -> Self {
        Self {
            relics: RelicPool::FULL,
            events: EventPool::FULL,
            loadout,
            level: 0,
        }
    }

    /// This setup at ladder level `level`.
    #[must_use]
    pub const fn at_level(self, level: u8) -> Self {
        Self { level, ..self }
    }
}

impl Default for RunSetup {
    fn default() -> Self {
        Self::DEFAULT
    }
}
