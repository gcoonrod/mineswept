//! The ladder: levels of difficulty above the game as it is.
//!
//! A run is played at a ladder level from 0 to [`MAX_LEVEL`], given by its
//! [`RunSetup`](crate::RunSetup). Level 0 adds nothing. Each level above it
//! adds one modifier, and a run has the modifiers of its level and every
//! level below it:
//!
//! | Level | Adds |
//! |---|---|
//! | [`PRICEY`] (1) | shop prices 25% higher, rounded up |
//! | [`CROWDED`] (2) | one more elite room on every floor after the first |
//! | [`DENSE`] (3) | 10% more mines, rounded up, on floors 4 to 6 |
//! | [`NO_HINTS`] (4) | no starting hint charges |
//! | [`FRAIL`] (5) | maximum health 1 lower |
//!
//! The order climbs gently: the first level costs little, and the biggest
//! step, a third of the health, comes last.
//!
//! Every rule tests `level >= N`, so a level above [`MAX_LEVEL`] plays as
//! [`MAX_LEVEL`]. The rest of the crate asks this module for every value a
//! level changes.

use mineswept_core::BoardConfig;

use crate::setup::Loadout;
use crate::{FLOORS, ShopItem};

/// The highest ladder level.
pub const MAX_LEVEL: u8 = 5;

/// The modifiers come in this order, one per level.
const _: () = assert!(PRICEY < CROWDED && CROWDED < DENSE && DENSE < NO_HINTS && NO_HINTS < FRAIL);

/// The level from which every floor after the first has one more elite.
pub const CROWDED: u8 = 2;

/// The level from which floors [`DENSE_FLOORS`] have 10% more mines.
pub const DENSE: u8 = 3;

/// The floors, counted from 0, whose boards [`DENSE`] makes denser: floors
/// 4 to 6.
pub const DENSE_FLOORS: core::ops::Range<usize> = 3..6;

/// The level from which shop prices are 25% higher.
pub const PRICEY: u8 = 1;

/// The level from which runs start with no hint charges.
pub const NO_HINTS: u8 = 4;

/// The level from which maximum health is 1 lower.
pub const FRAIL: u8 = 5;

/// How much lower the maximum health is at `level`.
#[must_use]
pub const fn max_health_cut(level: u8) -> u8 {
    if level >= FRAIL { 1 } else { 0 }
}

/// How many more elites each floor after the first has at `level`.
#[must_use]
pub const fn extra_elites(level: u8) -> usize {
    if level >= CROWDED { 1 } else { 0 }
}

/// The ordinary board of `floor` at `level`: [`FLOORS`], with 10% more
/// mines, rounded up, on [`DENSE_FLOORS`] from [`DENSE`] up.
///
/// # Panics
///
/// Panics if `floor` is not below [`FLOOR_COUNT`](crate::FLOOR_COUNT).
#[must_use]
pub const fn floor_config(floor: usize, level: u8) -> BoardConfig {
    let base = FLOORS[floor];
    if level >= DENSE && floor >= DENSE_FLOORS.start && floor < DENSE_FLOORS.end {
        BoardConfig::new(base.width, base.height, (base.mines * 11).div_ceil(10))
    } else {
        base
    }
}

/// The price of `item` at `level`: [`ShopItem::price`], 25% higher,
/// rounded up, from [`PRICEY`] up.
#[must_use]
pub const fn price(item: ShopItem, level: u8) -> u32 {
    let base = item.price();
    if level >= PRICEY {
        (base * 5).div_ceil(4)
    } else {
        base
    }
}

/// The hint charges a run with `loadout` starts with at `level`.
#[must_use]
pub const fn starting_hints(loadout: Loadout, level: u8) -> u8 {
    if level >= NO_HINTS {
        0
    } else {
        loadout.hint_charges()
    }
}

/// What `level` adds to the level below it, in words for players. Levels
/// above [`MAX_LEVEL`] add nothing more.
#[must_use]
pub const fn adds(level: u8) -> &'static str {
    match level {
        0 => "No modifiers",
        PRICEY => "Shop prices +25%",
        CROWDED => "One more elite on every floor after the first",
        DENSE => "10% more mines on floors 4 to 6",
        NO_HINTS => "No starting hint charges",
        FRAIL => "Maximum health 1 lower",
        _ => "Nothing more",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::STARTING_HINTS;

    #[test]
    fn thresholds() {
        assert_eq!(
            (max_health_cut(4), max_health_cut(5), max_health_cut(9)),
            (0, 1, 1)
        );
        assert_eq!(
            (extra_elites(1), extra_elites(2), extra_elites(9)),
            (0, 1, 1)
        );
        assert_eq!(price(ShopItem::Hint, 0), 15);
        assert_eq!(price(ShopItem::Hint, 1), 19);
        assert_eq!(starting_hints(Loadout::Standard, 3), STARTING_HINTS);
        assert_eq!(starting_hints(Loadout::Standard, 4), 0);
        assert_eq!(floor_config(3, 2), FLOORS[3]);
    }

    #[test]
    fn rounding() {
        let mines = |floor| floor_config(floor, DENSE).mines;
        assert_eq!((mines(3), mines(4), mines(5)), (57, 63, 119));
        assert_eq!(
            (mines(0), mines(1), mines(2)),
            (FLOORS[0].mines, FLOORS[1].mines, FLOORS[2].mines)
        );
        let prices = ShopItem::ALL.map(|item| price(item, PRICEY));
        assert_eq!(prices, [19, 25, 38]);
    }

    #[test]
    fn levels_stack() {
        let top = MAX_LEVEL;
        assert_eq!(max_health_cut(top), 1);
        assert_eq!(extra_elites(top), 1);
        assert_eq!(floor_config(3, top).mines, 57);
        assert_eq!(price(ShopItem::Hint, top), 19);
        for loadout in Loadout::ALL {
            assert_eq!(starting_hints(loadout, top), 0);
        }
        const { assert!(FRAIL == MAX_LEVEL) };
    }

    #[test]
    fn level_words() {
        assert_eq!(adds(NO_HINTS), "No starting hint charges");
        let lines: Vec<&str> = (0..=MAX_LEVEL).map(adds).collect();
        for (level, line) in lines.iter().enumerate() {
            assert_ne!(*line, "Nothing more", "level {level}");
            assert_eq!(lines.iter().filter(|other| *other == line).count(), 1);
        }
    }
}
