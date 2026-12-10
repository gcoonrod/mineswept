//! Runs for Mineswept: a seeded descent through rooms, played as one game.
//!
//! A [`Run`] is a path across a [`Map`]: a grid of rooms with one row per
//! floor, [`MAP_WIDTH`] rooms wide. The run starts in the middle room of the
//! first floor and visits one room on each floor; once a room's board is
//! won, the player moves to a room touching it on the next floor
//! ([`RunAction::Enter`]). Boards grow larger and denser with depth
//! ([`FLOORS`]), and elite rooms hold harder boards ([`elite_config`]).
//! A room's kind and danger number, the count of elites around it, stay
//! fogged until the player enters it.
//!
//! The player starts with [`STARTING_HEALTH`]; every mine revealed costs
//! one, and the board goes on (its mines are detonated, see
//! [`MineHits::Survive`]). The run is lost when health reaches 0, and won by
//! clearing a room on the last floor.
//!
//! Clearing a room earns gold ([`ROOM_GOLD`], or [`ELITE_GOLD`] for an
//! elite). The run starts with [`STARTING_HINTS`] hint charges, spent by
//! [`RunAction::Hint`]; the hint itself comes from the board view.
//!
//! Floors 2 to 5 each have a shop room, which the player sees once it is
//! within two floors above, and two columns either side of, a room they
//! have entered. A shop room has an ordinary board; once it is won, the
//! shop opens ([`Stock`]) and sells hint charges and healing for gold
//! ([`RunAction::Buy`]) until the player moves on.
//!
//! Like a board, a run is driven by actions and answers with events, and is
//! fully reproducible from its seed and the actions played
//! ([`Run::replay`]). The map, and each room's board seed ([`room_seed`]),
//! depend only on the run's seed and the room's map position.
//!
//! ```
//! use mineswept_core::{Action, Pos};
//! use mineswept_run::{MapPos, MapTile, Run, RunAction, RunEvent, STARTING_HEALTH};
//!
//! let mut run = Run::new(42);
//! assert_eq!(run.view().health(), STARTING_HEALTH);
//! assert_eq!(run.view().position(), MapPos::new(0, 2));
//!
//! // Only the room entered is out of the fog.
//! let map = run.view().map();
//! assert!(matches!(map.tile(MapPos::new(0, 2)), MapTile::Entered { .. }));
//! assert!(matches!(map.tile(MapPos::new(1, 2)), MapTile::Fogged { .. }));
//!
//! // The first reveal of a board is always safe.
//! let events = run.apply(RunAction::Board(Action::Reveal(Pos::new(4, 4)))).unwrap();
//! assert!(matches!(events[0], RunEvent::Board(_)));
//!
//! // Moving on is refused until the room's board is won.
//! assert!(run.apply(RunAction::Enter(2)).is_err());
//! ```
//!
//! This crate must never depend on a game engine.

#![forbid(unsafe_code)]

use mineswept_core::{
    Action, Board, BoardConfig, BoardStatus, BoardView, GameEvent, GameRng, MineHits, Rejection,
};

mod chances;
mod map;
#[cfg(test)]
mod tests;

pub use chances::elite_chances;
pub use map::{FLOOR_COUNT, MAP_WIDTH, Map, MapPos, RoomKind, elite_config, has_shop, room_config};

/// Health at the start of a run.
pub const STARTING_HEALTH: u8 = 3;

/// The most health a run can have: healing never goes above it.
pub const MAX_HEALTH: u8 = STARTING_HEALTH;

/// Hint charges a new shop stocks.
pub const SHOP_HINTS: u8 = 2;

/// Healings a new shop stocks.
pub const SHOP_HEALS: u8 = 1;

/// The price of a hint charge in a shop.
pub const HINT_PRICE: u32 = 15;

/// The price of healing in a shop.
pub const HEAL_PRICE: u32 = 25;

/// How many floors above a room entered the player sees shops.
pub const SHOP_SIGHT_FLOORS: usize = 2;

/// How many columns either side of a room entered the player sees shops.
pub const SHOP_SIGHT_COLUMNS: usize = 2;

/// Hint charges at the start of a run: each [`RunAction::Hint`] spends one.
pub const STARTING_HINTS: u8 = 2;

/// Gold for clearing an ordinary room.
pub const ROOM_GOLD: u32 = 10;

/// Gold for clearing an elite room.
pub const ELITE_GOLD: u32 = 25;

/// The ordinary board of each floor, never easier than the floor before.
/// Elite rooms are harder: see [`elite_config`]. Tuned with `mineswept-sim
/// runs` so that its solver agent wins about half its runs.
pub const FLOORS: [BoardConfig; 6] = [
    BoardConfig::new(9, 9, 10),
    BoardConfig::new(9, 9, 13),
    BoardConfig::new(12, 12, 27),
    BoardConfig::new(16, 16, 49),
    BoardConfig::new(16, 16, 55),
    BoardConfig::new(30, 16, 106),
];

/// Mixed into the run's seed to derive room seeds.
const ROOM_SALT: u64 = 0x5255_4E5F_524F_4F4D;

/// The start room's column on the first floor: the middle.
pub const START_COLUMN: usize = MAP_WIDTH / 2;

/// The board seed of the room at `room` in a run seeded with `run_seed`.
/// It depends on nothing else, so neither the path taken nor anything drawn
/// elsewhere in the run changes which board a room gets.
#[must_use]
pub fn room_seed(run_seed: u64, room: MapPos) -> u64 {
    let index = room
        .floor
        .saturating_mul(MAP_WIDTH)
        .saturating_add(room.column);
    // usize fits in u64 on every supported platform.
    let index = u64::try_from(index).unwrap_or(u64::MAX);
    GameRng::new(run_seed ^ ROOM_SALT.wrapping_mul(index.wrapping_add(1))).next_u64()
}

/// Something a shop sells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShopItem {
    /// One hint charge.
    Hint,
    /// One health, never above [`MAX_HEALTH`].
    Heal,
}

impl ShopItem {
    /// Every item, in the order shops list them.
    pub const ALL: [Self; 2] = [Self::Hint, Self::Heal];

    /// Its price in gold.
    #[must_use]
    pub const fn price(self) -> u32 {
        match self {
            Self::Hint => HINT_PRICE,
            Self::Heal => HEAL_PRICE,
        }
    }
}

/// What an open shop has left to sell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Stock {
    /// Hint charges left.
    pub hints: u8,
    /// Healings left.
    pub heals: u8,
}

impl Stock {
    /// A new shop's stock.
    pub const FULL: Self = Self {
        hints: SHOP_HINTS,
        heals: SHOP_HEALS,
    };

    /// How many of `item` are left.
    #[must_use]
    pub const fn left(self, item: ShopItem) -> u8 {
        match item {
            ShopItem::Hint => self.hints,
            ShopItem::Heal => self.heals,
        }
    }

    const fn take(&mut self, item: ShopItem) {
        match item {
            ShopItem::Hint => self.hints -= 1,
            ShopItem::Heal => self.heals -= 1,
        }
    }
}

/// Something the player does in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunAction {
    /// An action on the current room's board.
    Board(Action),
    /// Leave a cleared room for the room in this column on the next floor,
    /// which must touch it: the same column or one to either side.
    Enter(usize),
    /// Spend a hint charge on the current room's board. The run only counts
    /// the charge: the hint itself is a function of the board view, which
    /// frontends compute (with `mineswept_solver::hint`).
    Hint,
    /// Buy an item in the open shop: see [`Stock`].
    Buy(ShopItem),
}

/// Something that happened in a run as the result of a [`RunAction`].
///
/// For one action the events come in this order: the board's events, each
/// mine hit followed by the health lost; then, if the board was won,
/// [`RunEvent::RoomCleared`], [`RunEvent::GoldEarned`], then
/// [`RunEvent::ShopOpened`] in a shop room or [`RunEvent::RunWon`] on the
/// last floor; and [`RunEvent::RunLost`] if health reached 0. Losing takes precedence: a board won by the same action that takes the
/// last health clears nothing and earns nothing.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunEvent {
    /// An event on the current room's board.
    Board(GameEvent),
    /// A mine cost health; `health` is what is left.
    HealthLost {
        /// Health left.
        health: u8,
    },
    /// The room's board was won.
    RoomCleared {
        /// The room's map position.
        room: MapPos,
    },
    /// The player moved on to a new room, whose board is not yet started.
    /// Its kind and danger number are now out of the fog.
    RoomEntered {
        /// The room's map position.
        room: MapPos,
        /// Ordinary or elite.
        kind: RoomKind,
        /// How many of its neighbours on the map are elites.
        danger: u8,
        /// Its board's size and mine count.
        config: BoardConfig,
        /// Its board's seed.
        seed: u64,
    },
    /// Gold for clearing a room.
    GoldEarned {
        /// Gold earned by this room.
        amount: u32,
        /// Gold now held.
        total: u32,
    },
    /// A hint charge was spent.
    HintUsed {
        /// Charges left.
        charges: u8,
    },
    /// A shop room's board was won, and its shop opened.
    ShopOpened {
        /// What it sells.
        stock: Stock,
    },
    /// An item was bought; the view shows its effect.
    Bought {
        /// The item.
        item: ShopItem,
        /// Gold left.
        gold: u32,
        /// The shop's stock left.
        stock: Stock,
    },
    /// A room on the last floor was cleared.
    RunWon,
    /// Health reached 0.
    RunLost,
}

/// Why a [`RunAction`] was refused. A refused action never changes the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunRejection {
    /// The board refused the action.
    Board(Rejection),
    /// The current room's board is not won yet.
    RoomNotCleared,
    /// The room named is not on the next floor next to the current room.
    Unreachable,
    /// The run is already won or lost.
    RunOver,
    /// A hint was asked for with no charges left.
    NoHintCharges,
    /// A hint was asked for on a board already won.
    NothingToHint,
    /// A purchase was asked for in a room that isn't a shop.
    NotAShop,
    /// A purchase was asked for in a shop room whose board isn't won.
    ShopClosed,
    /// The shop has none of the item left.
    SoldOut,
    /// Healing was asked for at full health.
    FullHealth,
    /// The item costs more than the gold held.
    NotEnoughGold,
}

/// Where a run is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunStatus {
    /// Being played.
    InProgress,
    /// A room on the last floor was cleared.
    Won,
    /// Health ran out.
    Lost,
}

/// A run: a path of rooms across its map, one per floor, with health.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    seed: u64,
    map: Map,
    /// The rooms entered, in order; the last is the current room.
    path: Vec<MapPos>,
    board: Board,
    health: u8,
    gold: u32,
    hint_charges: u8,
    /// The open shop's stock: set while the current room is a shop whose
    /// board is won.
    shop: Option<Stock>,
    status: RunStatus,
}

impl Run {
    /// A new run, in the middle room of the first floor with full health.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let map = Map::generate(seed);
        let start = MapPos::new(0, START_COLUMN);
        Self {
            seed,
            board: room_board(seed, &map, start),
            map,
            path: vec![start],
            health: STARTING_HEALTH,
            gold: 0,
            hint_charges: STARTING_HINTS,
            shop: None,
            status: RunStatus::InProgress,
        }
    }

    /// The run's seed.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// What the player may see of the run.
    #[must_use]
    pub const fn view(&self) -> RunView<'_> {
        RunView { run: self }
    }

    /// Plays one action. Returns the events it caused, in order, or the
    /// reason it was refused.
    ///
    /// # Errors
    ///
    /// Returns a [`RunRejection`] when the action is not allowed. A refused
    /// action leaves the run exactly as it was.
    pub fn apply(&mut self, action: RunAction) -> Result<Vec<RunEvent>, RunRejection> {
        if self.status != RunStatus::InProgress {
            return Err(RunRejection::RunOver);
        }
        match action {
            RunAction::Enter(column) => {
                if self.board.status() != BoardStatus::Won {
                    return Err(RunRejection::RoomNotCleared);
                }
                let room = Map::reachable(self.position())
                    .find(|room| room.column == column)
                    .ok_or(RunRejection::Unreachable)?;
                self.board = room_board(self.seed, &self.map, room);
                self.path.push(room);
                self.shop = None;
                Ok(vec![RunEvent::RoomEntered {
                    room,
                    kind: self.map.kind(room),
                    danger: self.map.danger(room),
                    config: self.board.config(),
                    seed: self.board.seed(),
                }])
            }
            RunAction::Board(action) => {
                let board_events = self.board.apply(action).map_err(RunRejection::Board)?;
                let mut events = Vec::with_capacity(board_events.len() + 2);
                for event in board_events {
                    let hit = matches!(event, GameEvent::MineHit { .. });
                    events.push(RunEvent::Board(event));
                    if hit && self.health > 0 {
                        self.health -= 1;
                        events.push(RunEvent::HealthLost {
                            health: self.health,
                        });
                    }
                }
                if self.health == 0 {
                    self.status = RunStatus::Lost;
                    events.push(RunEvent::RunLost);
                } else if self.board.status() == BoardStatus::Won {
                    let room = self.position();
                    events.push(RunEvent::RoomCleared { room });
                    let kind = self.map.kind(room);
                    let amount = match kind {
                        RoomKind::Ordinary | RoomKind::Shop => ROOM_GOLD,
                        RoomKind::Elite => ELITE_GOLD,
                    };
                    self.gold += amount;
                    events.push(RunEvent::GoldEarned {
                        amount,
                        total: self.gold,
                    });
                    if kind == RoomKind::Shop {
                        self.shop = Some(Stock::FULL);
                        events.push(RunEvent::ShopOpened { stock: Stock::FULL });
                    }
                    if room.floor + 1 == FLOOR_COUNT {
                        self.status = RunStatus::Won;
                        events.push(RunEvent::RunWon);
                    }
                }
                Ok(events)
            }
            RunAction::Hint => {
                if self.board.status() == BoardStatus::Won {
                    return Err(RunRejection::NothingToHint);
                }
                if self.hint_charges == 0 {
                    return Err(RunRejection::NoHintCharges);
                }
                self.hint_charges -= 1;
                Ok(vec![RunEvent::HintUsed {
                    charges: self.hint_charges,
                }])
            }
            RunAction::Buy(item) => {
                self.can_buy(item)?;
                let Some(stock) = self.shop.as_mut() else {
                    return Err(RunRejection::ShopClosed);
                };
                stock.take(item);
                let stock = *stock;
                self.gold -= item.price();
                match item {
                    ShopItem::Hint => self.hint_charges += 1,
                    ShopItem::Heal => self.health += 1,
                }
                Ok(vec![RunEvent::Bought {
                    item,
                    gold: self.gold,
                    stock,
                }])
            }
        }
    }

    /// Whether [`RunAction::Buy`] of `item` would be accepted, and if not,
    /// the first reason in this order: the room isn't a shop, its board
    /// isn't won, the item is sold out, healing at full health, or too
    /// little gold. A finished run refuses with [`RunRejection::RunOver`].
    fn can_buy(&self, item: ShopItem) -> Result<(), RunRejection> {
        if self.status != RunStatus::InProgress {
            return Err(RunRejection::RunOver);
        }
        if self.map.kind(self.position()) != RoomKind::Shop {
            return Err(RunRejection::NotAShop);
        }
        let stock = self.shop.ok_or(RunRejection::ShopClosed)?;
        if stock.left(item) == 0 {
            return Err(RunRejection::SoldOut);
        }
        if item == ShopItem::Heal && self.health >= MAX_HEALTH {
            return Err(RunRejection::FullHealth);
        }
        if self.gold < item.price() {
            return Err(RunRejection::NotEnoughGold);
        }
        Ok(())
    }

    /// The current room.
    fn position(&self) -> MapPos {
        *self.path.last().expect("a run is always in a room")
    }

    /// Plays `actions` on a new run seeded with `seed`, returning the run
    /// and every event in order.
    ///
    /// # Errors
    ///
    /// Returns the index of the first refused action and why.
    pub fn replay(
        seed: u64,
        actions: &[RunAction],
    ) -> Result<(Self, Vec<RunEvent>), (usize, RunRejection)> {
        let mut run = Self::new(seed);
        let mut events = Vec::new();
        for (index, &action) in actions.iter().enumerate() {
            events.extend(run.apply(action).map_err(|rejection| (index, rejection))?);
        }
        Ok((run, events))
    }
}

/// The board of the room at `room` in a run seeded with `seed`: its kind
/// decides its size, its position its seed. It survives mine hits, because
/// mines cost health instead.
fn room_board(seed: u64, map: &Map, room: MapPos) -> Board {
    Board::with_mine_hits(
        room_config(room.floor, map.kind(room)),
        room_seed(seed, room),
        MineHits::Survive,
    )
    .expect("the floor table and elite configs hold valid boards")
}

/// A read-only view of a run, exposing only what the player may see.
#[derive(Debug, Clone, Copy)]
pub struct RunView<'a> {
    run: &'a Run,
}

impl<'a> RunView<'a> {
    /// Health left.
    #[must_use]
    pub const fn health(&self) -> u8 {
        self.run.health
    }

    /// Gold held.
    #[must_use]
    pub const fn gold(&self) -> u32 {
        self.run.gold
    }

    /// Hint charges left.
    #[must_use]
    pub const fn hint_charges(&self) -> u8 {
        self.run.hint_charges
    }

    /// The current room's floor, 0-based.
    #[must_use]
    pub fn floor(&self) -> usize {
        self.run.position().floor
    }

    /// How many floors the run has.
    #[must_use]
    pub const fn floor_count(&self) -> usize {
        FLOOR_COUNT
    }

    /// The current room's map position.
    #[must_use]
    pub fn position(&self) -> MapPos {
        self.run.position()
    }

    /// The map, as far as the player can see it.
    #[must_use]
    pub const fn map(&self) -> MapView<'a> {
        MapView { run: self.run }
    }

    /// Where the run is.
    #[must_use]
    pub const fn status(&self) -> RunStatus {
        self.run.status
    }

    /// The current room's board, as the player sees it.
    #[must_use]
    pub const fn board(&self) -> BoardView<'a> {
        self.run.board.view()
    }

    /// The open shop's stock: `Some` while the current room is a shop whose
    /// board is won.
    #[must_use]
    pub const fn shop(&self) -> Option<Stock> {
        self.run.shop
    }

    /// Whether buying `item` now would be accepted.
    ///
    /// # Errors
    ///
    /// The [`RunRejection`] that [`RunAction::Buy`] would give.
    pub fn can_buy(&self, item: ShopItem) -> Result<(), RunRejection> {
        self.run.can_buy(item)
    }
}

/// What the player can see of a map position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MapTile {
    /// Neither entered nor scouted: its kind and danger number are hidden,
    /// unless it is a shop in sight.
    Fogged {
        /// Whether it is a known shop ([`MapView::known_shop`]).
        shop: bool,
    },
    /// Not entered, but next to an entered room on the side that room
    /// scouts ([`Map::scouted`]): its danger number shows, its kind does
    /// not, unless it is a shop in sight.
    Scouted {
        /// How many of its neighbours on the map are elites.
        danger: u8,
        /// Whether it is a known shop ([`MapView::known_shop`]).
        shop: bool,
    },
    /// Entered at some point in the run, the current room included.
    Entered {
        /// Ordinary or elite.
        kind: RoomKind,
        /// How many of its neighbours on the map are elites.
        danger: u8,
    },
}

/// A read-only view of a run's map, exposing only what the player may see:
/// every position, the current room and where it leads, the kind and
/// danger number of the rooms entered, the danger number of the rooms
/// they scouted, and the shops in sight.
#[derive(Debug, Clone, Copy)]
pub struct MapView<'a> {
    run: &'a Run,
}

impl MapView<'_> {
    /// Rooms on each floor.
    #[must_use]
    pub const fn width(&self) -> usize {
        MAP_WIDTH
    }

    /// Floors on the map.
    #[must_use]
    pub const fn floors(&self) -> usize {
        FLOOR_COUNT
    }

    /// The current room.
    #[must_use]
    pub fn current(&self) -> MapPos {
        self.run.position()
    }

    /// What the player can see of `pos`: entered, scouted by an entered
    /// room, or fogged, with known shops marked. Positions off the map read
    /// as fogged.
    #[must_use]
    pub fn tile(&self, pos: MapPos) -> MapTile {
        let map = &self.run.map;
        let shop = self.known_shop(pos);
        if self.run.path.contains(&pos) {
            MapTile::Entered {
                kind: map.kind(pos),
                danger: map.danger(pos),
            }
        } else if pos.on_map() && self.run.path.iter().any(|&room| map.scouted(room) == pos) {
            MapTile::Scouted {
                danger: map.danger(pos),
                shop,
            }
        } else {
            MapTile::Fogged { shop }
        }
    }

    /// Whether the player sees whether `pos` is a shop: it is on a floor
    /// with a shop, at most [`SHOP_SIGHT_FLOORS`] above and
    /// [`SHOP_SIGHT_COLUMNS`] either side of a room entered.
    #[must_use]
    pub fn in_shop_sight(&self, pos: MapPos) -> bool {
        pos.on_map()
            && has_shop(pos.floor)
            && self.run.path.iter().any(|room| {
                room.floor < pos.floor
                    && pos.floor <= room.floor + SHOP_SIGHT_FLOORS
                    && room.column.abs_diff(pos.column) <= SHOP_SIGHT_COLUMNS
            })
    }

    /// Whether `pos` is a shop the player knows of: in sight, or entered.
    #[must_use]
    pub fn known_shop(&self, pos: MapPos) -> bool {
        pos.on_map()
            && self.run.map.kind(pos) == RoomKind::Shop
            && (self.in_shop_sight(pos) || self.run.path.contains(&pos))
    }

    /// The rooms [`RunAction::Enter`] accepts from the current room once it
    /// is cleared, in column order.
    pub fn reachable(&self) -> impl Iterator<Item = MapPos> {
        Map::reachable(self.run.position())
    }
}
