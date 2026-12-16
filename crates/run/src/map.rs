//! The dungeon map: a grid of rooms, one row per floor, some of them elites.
//!
//! A run visits one room on each floor. From a room the player moves to one
//! of the rooms touching it on the next floor ([`Map::reachable`]). Each room
//! has a danger number ([`Map::danger`]): how many of its neighbours are
//! elites, like a minesweeper number. Floors 2 to 5 each have one shop
//! ([`Map::shop`]) and, by default, one encounter room ([`Map::encounter`]),
//! a room without a board. The player sees a room's kind and danger number only
//! once they have entered it, and a shop once it is in sight; see
//! [`MapView`](crate::MapView).

use mineswept_core::{BoardConfig, GameRng};

use crate::FLOORS;
use crate::encounters::{EVENT_COUNT, Event};
use crate::ladder::floor_config;
use crate::setup::EventPool;

/// Rooms on each floor of the map.
pub const MAP_WIDTH: usize = 5;

/// Floors of the map's grid, one row each. The boss floor comes after them:
/// see [`BOSS_ROOM`].
pub const FLOOR_COUNT: usize = FLOORS.len();

/// The boss floor's index: the floor after the grid's last.
pub const BOSS_FLOOR: usize = FLOOR_COUNT;

/// Floors in a run: the grid's and the boss floor.
pub const RUN_FLOORS: usize = FLOOR_COUNT + 1;

/// The boss room, alone on the boss floor, in the middle column. It is
/// reachable from every room on the grid's last floor, and beating its boss
/// board wins the run.
pub const BOSS_ROOM: MapPos = MapPos::new(BOSS_FLOOR, MAP_WIDTH / 2);

/// Mixed into the run's seed to derive the map's generator.
const MAP_SALT: u64 = 0x4D41_505F_454C_4954;

/// A room's place on the map, both 0-based.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MapPos {
    /// The floor: the map's row.
    pub floor: usize,
    /// The column on that floor, below [`MAP_WIDTH`].
    pub column: usize,
}

impl MapPos {
    /// The room at `column` on `floor`.
    #[must_use]
    pub const fn new(floor: usize, column: usize) -> Self {
        Self { floor, column }
    }

    /// Whether the position is on the map's grid. The boss room is not:
    /// see [`MapPos::is_boss_room`].
    #[must_use]
    pub const fn on_map(self) -> bool {
        self.floor < FLOOR_COUNT && self.column < MAP_WIDTH
    }

    /// Whether the position is the boss room ([`BOSS_ROOM`]).
    #[must_use]
    pub const fn is_boss_room(self) -> bool {
        self.floor == BOSS_ROOM.floor && self.column == BOSS_ROOM.column
    }
}

/// What kind of room a map position holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoomKind {
    /// The floor's ordinary board.
    Ordinary,
    /// A harder board of the same size: see [`elite_config`].
    Elite,
    /// The floor's ordinary board, and a shop once it is won.
    Shop,
    /// An encounter: no room board. Its options open as soon as it is
    /// entered, or, for a puzzle, its puzzle opens.
    Encounter(Encounter),
    /// The boss room: a boss board ([`BOSS_BOARD`](crate::BOSS_BOARD)),
    /// whose mark wins or loses the run.
    Boss,
}

impl RoomKind {
    /// Whether rooms of this kind have a board to play.
    #[must_use]
    pub const fn has_board(self) -> bool {
        !matches!(self, Self::Encounter(_))
    }
}

/// What an encounter room holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Encounter {
    /// A place to rest: heals.
    Rest,
    /// A chest: gives gold.
    Treasure,
    /// A one-off choice event: a trade.
    Event(Event),
    /// A puzzle: a small board, almost solved, asking which tile is safe.
    Puzzle,
}

/// How many kinds of encounter there are: rest, treasure, event and
/// puzzle, the width of [`ENCOUNTER_WEIGHTS`].
pub const ENCOUNTER_KINDS: usize = 4;

/// The chance, in percent, that a floor has an encounter room, by floor
/// index. A tuning table: the map draws the same whatever it holds, so
/// changing it moves nothing else.
pub const ENCOUNTER_CHANCE: [u64; FLOOR_COUNT] = [0, 100, 100, 100, 100, 0];

/// The weight of each encounter kind (rest, treasure, event, puzzle), by floor
/// index. A tuning table, like [`ENCOUNTER_CHANCE`]; a floor whose
/// weights are all 0 has no encounter.
pub const ENCOUNTER_WEIGHTS: [[u64; ENCOUNTER_KINDS]; FLOOR_COUNT] = [
    [0, 0, 0, 0],
    [1, 1, 2, 1],
    [1, 1, 2, 1],
    [1, 1, 2, 1],
    [1, 1, 2, 1],
    [0, 0, 0, 0],
];

/// The encounter tables the map is drawn with: the defaults, or others in
/// tests.
#[derive(Debug, Clone, Copy)]
pub(crate) struct EncounterTables {
    pub(crate) chance: [u64; FLOOR_COUNT],
    pub(crate) weights: [[u64; ENCOUNTER_KINDS]; FLOOR_COUNT],
}

impl EncounterTables {
    /// The tables in use: [`ENCOUNTER_CHANCE`] and [`ENCOUNTER_WEIGHTS`].
    pub(crate) const DEFAULT: Self = Self {
        chance: ENCOUNTER_CHANCE,
        weights: ENCOUNTER_WEIGHTS,
    };
}

/// Whether `floor` has a shop: every floor but the first and the last.
#[must_use]
pub const fn has_shop(floor: usize) -> bool {
    floor > 0 && floor + 1 < FLOOR_COUNT
}

/// A run's whole map, fog and all. Frontends read the player's view of it
/// instead, through [`MapView`](crate::MapView).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Map {
    elites: [[bool; MAP_WIDTH]; FLOOR_COUNT],
    /// Whether each room scouts the room to its left (else to its right).
    scouts_left: [[bool; MAP_WIDTH]; FLOOR_COUNT],
    /// Each floor's shop column, on the floors that have one.
    shops: [Option<usize>; FLOOR_COUNT],
    /// Each floor's encounter room, if it has one: its column and kind.
    encounters: [Option<(usize, Encounter)>; FLOOR_COUNT],
}

impl Map {
    /// The map of a run seeded with `run_seed`. It depends on nothing else.
    ///
    /// The first floor has no elites; every later floor has 1 or 2, with even
    /// odds, in uniformly chosen columns (2 or 3 from ladder level
    /// [`CROWDED`](crate::ladder::CROWDED) up: see [`Map::generate_with`]).
    /// [`elite_chances`](crate::elite_chances) restates these rules: change
    /// both together.
    ///
    /// Each room also gets a scout side, drawn after every elite so that the
    /// elites of a seed never move: see [`Map::scouted`]. Last come the
    /// shops, so that neither elites nor scout sides move: each floor with
    /// one ([`has_shop`]) puts it in a column without an elite, uniformly.
    /// After the shops come the encounter rooms, so that nothing before them
    /// moves: see [`ENCOUNTER_CHANCE`].
    ///
    /// Every event may be placed: a run's event pool
    /// ([`RunSetup`](crate::RunSetup)) changes no draw, only the kind of an
    /// event room whose event is outside it, which then holds the first
    /// pooled event not yet placed, in shuffled order, or else a treasure.
    #[must_use]
    pub fn generate(run_seed: u64) -> Self {
        Self::generate_with(run_seed, EncounterTables::DEFAULT, EventPool::FULL, 0)
    }

    /// [`Map::generate`], with the given encounter tables and event pool, at
    /// ladder `level`. Each floor after the first draws its elite count as
    /// at level 0, plus [`extra_elites`](crate::ladder::extra_elites), so
    /// levels below [`CROWDED`](crate::ladder::CROWDED) make the same maps.
    pub(crate) fn generate_with(
        run_seed: u64,
        tables: EncounterTables,
        pool: EventPool,
        level: u8,
    ) -> Self {
        let mut rng = GameRng::new(run_seed ^ MAP_SALT);
        let mut elites = [[false; MAP_WIDTH]; FLOOR_COUNT];
        // Draw order is part of the map format: floors in order, each its
        // count and then its columns. Later draws must come after these.
        for row in elites.iter_mut().skip(1) {
            let count = 1
                + usize::try_from(rng.below(2)).expect("0 or 1")
                + crate::ladder::extra_elites(level);
            let mut columns: [usize; MAP_WIDTH] = core::array::from_fn(|column| column);
            rng.partial_shuffle(&mut columns, count);
            for &column in &columns[..count] {
                row[column] = true;
            }
        }
        // Then one scout draw per room, floor by floor, column by column; an
        // edge room's draw is made and then overridden, so the count is fixed.
        let mut scouts_left = [[false; MAP_WIDTH]; FLOOR_COUNT];
        for row in &mut scouts_left {
            for (column, left) in row.iter_mut().enumerate() {
                let drawn = rng.below(2) == 0;
                *left = match column {
                    0 => false,
                    c if c == MAP_WIDTH - 1 => true,
                    _ => drawn,
                };
            }
        }
        // Then one shop draw per floor with a shop, in floor order: an
        // index among the floor's columns without an elite, left to right.
        let mut shops = [None; FLOOR_COUNT];
        for (floor, shop) in shops.iter_mut().enumerate() {
            if !has_shop(floor) {
                continue;
            }
            let free: Vec<usize> = (0..MAP_WIDTH).filter(|&c| !elites[floor][c]).collect();
            let count = u64::try_from(free.len()).expect("at most 5 columns");
            let index = usize::try_from(rng.below(count)).expect("below 5");
            *shop = Some(free[index]);
        }
        // Then three encounter draws on every floor, whatever the tables
        // hold, so that tuning them never moves another floor's draws: a
        // roll against the floor's chance, an index among the columns with
        // neither an elite nor the shop, left to right, and a kind by weight.
        let mut encounters = [None; FLOOR_COUNT];
        let mut kinds: [Option<(usize, usize)>; FLOOR_COUNT] = [None; FLOOR_COUNT];
        for floor in 0..FLOOR_COUNT {
            let roll = rng.below(100);
            let free: Vec<usize> = (0..MAP_WIDTH)
                .filter(|&c| !elites[floor][c] && shops[floor] != Some(c))
                .collect();
            let count = u64::try_from(free.len()).expect("at most 5 columns");
            let index = usize::try_from(rng.below(count)).expect("below 5");
            let weights = tables.weights[floor];
            let total: u64 = weights.iter().sum();
            let mut pick = rng.below(total.max(1));
            if roll >= tables.chance[floor] || total == 0 {
                continue;
            }
            let kind = weights
                .iter()
                .position(|&weight| {
                    let here = pick < weight;
                    pick = pick.saturating_sub(weight);
                    here
                })
                .expect("the pick is below the total weight");
            kinds[floor] = Some((free[index], kind));
        }
        // Then one shuffle of the events, whatever the tables and the pool
        // hold, giving each floor its own slot: no event repeats, and tuning
        // one floor never changes another floor's event. Nothing is drawn
        // after it, so the pool, applied here, moves no draw.
        let mut events = Event::ALL;
        rng.partial_shuffle(&mut events, EVENT_COUNT);
        let mut placed = EventPool::EMPTY;
        for (floor, encounter) in encounters.iter_mut().enumerate() {
            let Some((column, kind)) = kinds[floor] else {
                continue;
            };
            let kind = match kind {
                0 => Encounter::Rest,
                1 => Encounter::Treasure,
                2 => {
                    let open = |event: Event| pool.contains(event) && !placed.contains(event);
                    let event = Some(events[floor])
                        .filter(|&event| open(event))
                        .or_else(|| events.into_iter().find(|&event| open(event)));
                    event.map_or(Encounter::Treasure, |event| {
                        placed = placed.with(event);
                        Encounter::Event(event)
                    })
                }
                _ => Encounter::Puzzle,
            };
            *encounter = Some((column, kind));
        }
        Self {
            elites,
            scouts_left,
            shops,
            encounters,
        }
    }

    /// A map with elites exactly where `elites` says, every room scouting
    /// inward from the edges and otherwise right, and no shops, for tests.
    #[cfg(test)]
    pub(crate) fn from_elites(elites: [[bool; MAP_WIDTH]; FLOOR_COUNT]) -> Self {
        let mut scouts_left = [[false; MAP_WIDTH]; FLOOR_COUNT];
        for row in &mut scouts_left {
            row[MAP_WIDTH - 1] = true;
        }
        Self {
            elites,
            scouts_left,
            shops: [None; FLOOR_COUNT],
            encounters: [None; FLOOR_COUNT],
        }
    }

    /// The column of `floor`'s shop, if it has one.
    ///
    /// # Panics
    ///
    /// Panics if `floor` is not below [`FLOOR_COUNT`].
    #[must_use]
    pub fn shop(&self, floor: usize) -> Option<usize> {
        self.shops[floor]
    }

    /// The column and kind of `floor`'s encounter room, if it has one.
    ///
    /// # Panics
    ///
    /// Panics if `floor` is not below [`FLOOR_COUNT`].
    #[must_use]
    pub fn encounter(&self, floor: usize) -> Option<(usize, Encounter)> {
        self.encounters[floor]
    }

    /// The room `pos` scouts: its neighbour on the same floor, to the left or
    /// right as the seed decided. Rooms at the edges scout inward. Entering
    /// `pos` reveals that room's danger number, but not its kind.
    ///
    /// # Panics
    ///
    /// Panics if `pos` is off the map.
    #[must_use]
    pub fn scouted(&self, pos: MapPos) -> MapPos {
        assert!(pos.on_map(), "{pos:?} is off the map");
        if self.scouts_left[pos.floor][pos.column] {
            MapPos::new(pos.floor, pos.column - 1)
        } else {
            MapPos::new(pos.floor, pos.column + 1)
        }
    }

    /// The kind of room at `pos`: [`RoomKind::Boss`] for the boss room.
    ///
    /// # Panics
    ///
    /// Panics if `pos` is neither on the map nor the boss room.
    #[must_use]
    pub fn kind(&self, pos: MapPos) -> RoomKind {
        if pos.is_boss_room() {
            return RoomKind::Boss;
        }
        assert!(pos.on_map(), "{pos:?} is off the map");
        if self.elites[pos.floor][pos.column] {
            RoomKind::Elite
        } else if self.shops[pos.floor] == Some(pos.column) {
            RoomKind::Shop
        } else if let Some((_, kind)) =
            self.encounters[pos.floor].filter(|&(column, _)| column == pos.column)
        {
            RoomKind::Encounter(kind)
        } else {
            RoomKind::Ordinary
        }
    }

    /// The danger number of `pos`: how many of its up to 8 neighbours, on
    /// its own floor and the floors on either side, are elites. The boss
    /// room is off the grid and has none: 0, which the player's view never
    /// shows ([`MapTile::Boss`](crate::MapTile::Boss)).
    ///
    /// # Panics
    ///
    /// Panics if `pos` is neither on the map nor the boss room.
    #[must_use]
    pub fn danger(&self, pos: MapPos) -> u8 {
        if pos.is_boss_room() {
            return 0;
        }
        assert!(pos.on_map(), "{pos:?} is off the map");
        let count = neighbours(pos)
            .filter(|&n| self.kind(n) == RoomKind::Elite)
            .count();
        u8::try_from(count).expect("at most 8 neighbours")
    }

    /// The rooms the player may move to from `pos`: those touching it on the
    /// next floor, in column order. From the grid's last floor, only the
    /// boss room, whatever the column; none from the boss room.
    pub fn reachable(pos: MapPos) -> impl Iterator<Item = MapPos> {
        let next = pos.floor + 1;
        let to_boss = next == BOSS_FLOOR;
        let grid = (pos.column.saturating_sub(1)..=pos.column + 1)
            .map(move |column| MapPos::new(next, column))
            .filter(move |n| !to_boss && n.on_map());
        grid.chain(to_boss.then_some(BOSS_ROOM))
    }
}

/// The rooms around `pos` on the map, up to 8.
fn neighbours(pos: MapPos) -> impl Iterator<Item = MapPos> {
    (pos.floor.saturating_sub(1)..=pos.floor + 1)
        .flat_map(move |floor| {
            (pos.column.saturating_sub(1)..=pos.column + 1)
                .map(move |column| MapPos::new(floor, column))
        })
        .filter(move |&n| n != pos && n.on_map())
}

/// The board of an elite room on `floor` at ladder `level`: the floor's
/// ordinary board ([`floor_config`]), with half again as many mines (at
/// least one more).
///
/// # Panics
///
/// Panics if `floor` is not below [`FLOOR_COUNT`].
#[must_use]
pub const fn elite_config(floor: usize, level: u8) -> BoardConfig {
    let ordinary = floor_config(floor, level);
    let extra = if ordinary.mines / 2 > 1 {
        ordinary.mines / 2
    } else {
        1
    };
    BoardConfig::new(ordinary.width, ordinary.height, ordinary.mines + extra)
}

/// The board size and mine count of a room of `kind` on `floor` at ladder
/// `level`, if it has a board.
///
/// # Panics
///
/// Panics if `floor` is not below [`FLOOR_COUNT`].
#[must_use]
pub const fn room_config(floor: usize, kind: RoomKind, level: u8) -> Option<BoardConfig> {
    match kind {
        RoomKind::Ordinary | RoomKind::Shop => Some(floor_config(floor, level)),
        RoomKind::Elite => Some(elite_config(floor, level)),
        RoomKind::Boss => Some(crate::BOSS_BOARD),
        RoomKind::Encounter(_) => None,
    }
}
