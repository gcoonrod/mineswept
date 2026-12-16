//! Relics: lasting effects a run picks up from elite offers and shops.
//!
//! Each relic acts at fixed hook points of the run, all listed here:
//!
//! | Hook | Called | Relics |
//! |---|---|---|
//! | taking a relic | [`RunAction::TakeRelic`](crate::RunAction::TakeRelic), or buying one | Heart, Satchel |
//! | [`max_health`] | health checks | Heart |
//! | [`gold_bonus`] | a room's gold | Purse |
//! | a mine hit | each mine revealed | Charm |
//! | board setup | after a board's first reveal | Lantern, Detector |
//! | [`scouts_both_sides`] | the map view's scouting | Spyglass |
//! | [`shop_sight_floors`] | the map view's shop sight | Compass |
//!
//! Every draw (offers, shop relics, Lantern's and Detector's tiles) comes
//! from the run's seed and the room, through [`draw_rng`]. None depends on
//! where elites are, so [`elite_chances`](crate::elite_chances) stays exact.

use mineswept_core::{Board, GameRng, Pos, TileView};

use crate::setup::RelicPool;
use crate::{FLOOR_COUNT, MapPos, room_seed};

/// A relic: a lasting effect on the run, owned at most once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Relic {
    /// +1 maximum and current health.
    Heart,
    /// +5 gold for each room cleared.
    Purse,
    /// +2 hint charges when taken.
    Satchel,
    /// The first mine revealed on each board costs no health.
    Charm,
    /// Each room entered scouts both its neighbours.
    Spyglass,
    /// Shops are seen three floors ahead instead of two.
    Compass,
    /// After a board's first reveal, one more safe tile is revealed.
    Lantern,
    /// After a board's first reveal, one hidden mine is flagged.
    Detector,
}

impl Relic {
    /// Every relic, in the order offers draw from.
    pub const ALL: [Self; 8] = [
        Self::Heart,
        Self::Purse,
        Self::Satchel,
        Self::Charm,
        Self::Spyglass,
        Self::Compass,
        Self::Lantern,
        Self::Detector,
    ];

    /// Its name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Heart => "Heart",
            Self::Purse => "Purse",
            Self::Satchel => "Satchel",
            Self::Charm => "Charm",
            Self::Spyglass => "Spyglass",
            Self::Compass => "Compass",
            Self::Lantern => "Lantern",
            Self::Detector => "Detector",
        }
    }

    /// What it does, in a few words.
    #[must_use]
    pub const fn effect(self) -> &'static str {
        match self {
            Self::Heart => "+1 max health",
            Self::Purse => "+5 gold per room",
            Self::Satchel => "+2 hint charges",
            Self::Charm => "first mine per board is free",
            Self::Spyglass => "rooms scout both sides",
            Self::Compass => "see shops 3 floors ahead",
            Self::Lantern => "opens a safe tile on each board",
            Self::Detector => "flags a mine on each board",
        }
    }
}

/// Relics an elite offers, at most.
pub const OFFER_SIZE: usize = 3;
/// The price of a shop's relic.
pub const RELIC_PRICE: u32 = 30;
/// The health a run starts with, and its maximum without Heart.
pub const BASE_MAX_HEALTH: u8 = 3;
/// Extra gold per room with Purse.
pub const PURSE_GOLD: u32 = 5;
/// Hint charges Satchel gives.
pub const SATCHEL_HINTS: u8 = 2;
/// Shop sight with Compass, in floors.
pub const COMPASS_SIGHT_FLOORS: usize = 3;
/// The chance, in percent, that a shop stocks a relic, by floor index.
/// Floors 1 and 6 have no shops. The same chance on every floor, rather than
/// one rising with depth, puts more relics where they have floors left to
/// pay off.
pub const SHOP_RELIC_CHANCE: [u64; FLOOR_COUNT] = [0, 50, 50, 50, 50, 0];

/// What a draw is for: each has its own stream, so no draw moves another.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Draw {
    Offer,
    Shop,
    Lantern,
    Detector,
    Event,
    Puzzle,
}

impl Draw {
    const fn salt(self) -> u64 {
        match self {
            Self::Offer => 0x4F46_4645_525F_5245,
            Self::Shop => 0x5348_4F50_5F52_454C,
            Self::Lantern => 0x4C41_4E54_4552_4E21,
            Self::Detector => 0x4445_5445_4354_4F52,
            Self::Event => 0x4556_454E_545F_5245,
            Self::Puzzle => 0x5055_5A5A_4C45_5F52,
        }
    }
}

/// The generator for `draw` in `room` of a run seeded with `run_seed`.
pub(crate) fn draw_rng(run_seed: u64, room: MapPos, draw: Draw) -> GameRng {
    GameRng::new(room_seed(run_seed, room) ^ draw.salt())
}

/// The relics in `pool` and not in `owned`, in [`Relic::ALL`] order. With
/// the full pool, these are the relics not owned, as before pools existed.
fn available(pool: RelicPool, owned: &[Relic]) -> Vec<Relic> {
    pool.iter().filter(|relic| !owned.contains(relic)).collect()
}

/// The relics an elite in `room` offers: up to [`OFFER_SIZE`] available.
pub(crate) fn offer(run_seed: u64, room: MapPos, pool: RelicPool, owned: &[Relic]) -> Vec<Relic> {
    let mut left = available(pool, owned);
    let count = left.len().min(OFFER_SIZE);
    draw_rng(run_seed, room, Draw::Offer).partial_shuffle(&mut left, count);
    left.truncate(count);
    left
}

/// The relic a shop in `room` stocks, if any. Whether it has one is drawn
/// first, ignoring the pool and what is owned; then which, among the relics
/// available.
pub(crate) fn shop_relic(
    run_seed: u64,
    room: MapPos,
    pool: RelicPool,
    owned: &[Relic],
) -> Option<Relic> {
    let mut rng = draw_rng(run_seed, room, Draw::Shop);
    let chance = SHOP_RELIC_CHANCE.get(room.floor).copied().unwrap_or(0);
    if rng.below(100) >= chance {
        return None;
    }
    let left = available(pool, owned);
    let count = u64::try_from(left.len()).ok().filter(|&n| n > 0)?;
    let index = usize::try_from(rng.below(count)).ok()?;
    left.get(index).copied()
}

/// The relic an event in `room` names for its relic gain: drawn uniformly
/// among the relics available, or `None` when none is.
pub(crate) fn event_relic(
    run_seed: u64,
    room: MapPos,
    pool: RelicPool,
    owned: &[Relic],
) -> Option<Relic> {
    let left = available(pool, owned);
    let count = u64::try_from(left.len()).ok().filter(|&n| n > 0)?;
    let index = usize::try_from(draw_rng(run_seed, room, Draw::Event).below(count)).ok()?;
    left.get(index).copied()
}

/// The maximum health of a run at ladder `level` owning `owned`.
pub(crate) fn max_health(owned: &[Relic], level: u8) -> u8 {
    BASE_MAX_HEALTH - crate::ladder::max_health_cut(level) + u8::from(owned.contains(&Relic::Heart))
}

/// Gold added to each room's.
pub(crate) fn gold_bonus(owned: &[Relic]) -> u32 {
    if owned.contains(&Relic::Purse) {
        PURSE_GOLD
    } else {
        0
    }
}

/// Whether each room entered scouts both its neighbours.
pub(crate) fn scouts_both_sides(owned: &[Relic]) -> bool {
    owned.contains(&Relic::Spyglass)
}

/// How many floors above a room entered the player sees shops.
pub(crate) fn shop_sight_floors(owned: &[Relic]) -> usize {
    if owned.contains(&Relic::Compass) {
        COMPASS_SIGHT_FLOORS
    } else {
        crate::SHOP_SIGHT_FLOORS
    }
}

/// Every position of `board`, row by row.
fn positions(board: &Board) -> impl Iterator<Item = Pos> {
    let config = board.config();
    (0..config.height).flat_map(move |y| (0..config.width).map(move |x| Pos::new(x, y)))
}

/// Picks one of `tiles` with `rng`.
fn pick(tiles: &[Pos], mut rng: GameRng) -> Option<Pos> {
    let count = u64::try_from(tiles.len()).ok().filter(|&n| n > 0)?;
    tiles.get(usize::try_from(rng.below(count)).ok()?).copied()
}

/// Lantern's tile on a started board: a hidden safe tile with no mines
/// around it if any is hidden, else any hidden safe tile.
pub(crate) fn lantern_tile(board: &Board, rng: GameRng) -> Option<Pos> {
    let view = board.view();
    let safe: Vec<Pos> = positions(board)
        .filter(|&pos| view.tile(pos) == Some(TileView::Hidden))
        .filter(|&pos| board.mine_at(pos) == Some(false))
        .collect();
    let zeros: Vec<Pos> = safe
        .iter()
        .copied()
        .filter(|&pos| {
            let (x, y) = (i32::from(pos.x), i32::from(pos.y));
            (-1..=1).all(|dy| {
                (-1..=1).all(|dx| {
                    let near = u16::try_from(x + dx)
                        .ok()
                        .zip(u16::try_from(y + dy).ok())
                        .map(|(nx, ny)| Pos::new(nx, ny));
                    near.is_none_or(|near| board.mine_at(near) != Some(true))
                })
            })
        })
        .collect();
    pick(if zeros.is_empty() { &safe } else { &zeros }, rng)
}

/// Detector's tile on a started board: a hidden mine, not flagged.
pub(crate) fn detector_tile(board: &Board, rng: GameRng) -> Option<Pos> {
    let view = board.view();
    let mines: Vec<Pos> = positions(board)
        .filter(|&pos| view.tile(pos) == Some(TileView::Hidden))
        .filter(|&pos| board.mine_at(pos) == Some(true))
        // Never the boss: flagging it would give the mark away.
        .filter(|&pos| board.boss_at(pos) != Some(true))
        .collect();
    pick(&mines, rng)
}
