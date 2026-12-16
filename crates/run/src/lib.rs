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
//! After the map's last floor comes the boss floor: a single room,
//! [`BOSS_ROOM`], reachable from every room below it. It holds a boss board
//! ([`BOSS_BOARD`]): one mine is the boss, counting 2 in the numbers, and a
//! cleared board waits for the boss mark.
//!
//! The player starts with [`STARTING_HEALTH`]; every ordinary mine revealed
//! costs one, and the board goes on (its mines are detonated, see
//! [`MineHits::Survive`]). The run is lost when health reaches 0, when the
//! boss mine is revealed, or when the mark is wrong, and won by marking the
//! boss.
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
//! Floors 2 to 5 also each have an encounter room, hidden until entered: a
//! room without a board, which offers options instead ([`encounters`]): a
//! rest, a treasure, or a one-off choice event ([`Event`]) whose options
//! trade health, gold or hint charges for something else. It is cleared as
//! soon as it is entered; the player may choose an option
//! ([`RunAction::Choose`]) before moving on. Or it is a puzzle
//! ([`puzzles`]): a small board, almost solved, whose answer is one reveal
//! ([`RunAction::Board`]). A safe tile pays the puzzle's reward, a mine
//! costs nothing, and the player moves on once it is answered.
//!
//! Relics ([`Relic`]) are lasting effects. Winning an elite's board offers
//! a pick of up to three ([`RunAction::TakeRelic`]), and half of all shops
//! stock one. The [`relics`] module lists
//! where each acts.
//!
//! A run is created from a seed and a setup ([`RunSetup`], see [`setup`]):
//! a relic pool and an event pool, which limit what its offers, shops,
//! events and puzzles may draw and what events its map may place, and a
//! loadout ([`Loadout`]), what it starts with, and a ladder level (see
//! [`ladder`]), which makes the run harder level by level. A pool only
//! filters draws, so the default setup (every relic, every event, the
//! Standard loadout, level 0) is the game as it was before setups:
//! [`Run::new`] uses it.
//!
//! Like a board, a run is driven by actions and answers with events, and is
//! fully reproducible from its seed, its setup and the actions played
//! ([`Run::replay_with`], or [`Run::replay`] for the default setup). The
//! map's layout, and each room's board seed ([`room_seed`]), depend only on
//! the run's seed and the room's map position.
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
    Action, Board, BoardConfig, BoardStatus, BoardView, GameEvent, GameRng, MineHits, Pos,
    Rejection,
};

mod chances;
pub mod encounters;
pub mod ladder;
mod map;
pub mod puzzles;
pub mod relics;
pub mod setup;
#[cfg(test)]
mod tests;

pub use chances::elite_chances;
pub use encounters::{Cost, Encounter, EncounterOption, Event, Gain};
pub use ladder::{MAX_LEVEL, floor_config};
pub use map::{
    BOSS_FLOOR, BOSS_ROOM, FLOOR_COUNT, MAP_WIDTH, Map, MapPos, RUN_FLOORS, RoomKind, elite_config,
    has_shop, room_config,
};
use puzzles::Puzzle;
pub use puzzles::{PuzzleAnswer, PuzzleView};
pub use relics::{BASE_MAX_HEALTH, OFFER_SIZE, RELIC_PRICE, Relic};
pub use setup::{EventPool, HOARDER_GOLD, Loadout, RelicPool, RunSetup};

/// Health at the start of a run below ladder level [`ladder::FRAIL`],
/// which lowers it.
pub const STARTING_HEALTH: u8 = BASE_MAX_HEALTH;

/// Hint charges a new shop stocks.
pub const SHOP_HINTS: u8 = 2;

/// Healings a new shop stocks.
pub const SHOP_HEALS: u8 = 1;

/// The price of a hint charge in a shop.
pub const HINT_PRICE: u32 = 15;

/// The price of healing in a shop.
pub const HEAL_PRICE: u32 = 20;

/// How many floors above a room entered the player sees shops.
pub const SHOP_SIGHT_FLOORS: usize = 2;

/// How many columns either side of a room entered the player sees shops.
pub const SHOP_SIGHT_COLUMNS: usize = 2;

/// Hint charges at the start of a run with the Standard loadout below
/// [`ladder::NO_HINTS`]: each
/// [`RunAction::Hint`] spends one.
pub const STARTING_HINTS: u8 = 2;

/// Gold for clearing an ordinary room.
pub const ROOM_GOLD: u32 = 18;

/// Gold for clearing an elite room.
pub const ELITE_GOLD: u32 = 18;

/// The ordinary board of each floor, never easier than the floor before.
/// Elite rooms are harder: see [`elite_config`]. Tuned with `mineswept-sim
/// runs` so that its solver agent wins about half its runs.
pub const FLOORS: [BoardConfig; 6] = [
    BoardConfig::new(9, 9, 10),
    BoardConfig::new(9, 9, 14),
    BoardConfig::new(12, 12, 28),
    BoardConfig::new(16, 16, 51),
    BoardConfig::new(16, 16, 57),
    BoardConfig::new(30, 16, 108),
];

/// The boss room's board ([`map::BOSS_ROOM`]), the same at every ladder
/// level: a boss board, whose boss mine counts 2 in the numbers. Tuned with
/// `mineswept-sim runs`, with the floor table.
pub const BOSS_BOARD: BoardConfig = BoardConfig::new(16, 16, 40);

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
    /// Healing: restores the run to its maximum health.
    Heal,
    /// The shop's relic, if it has one: see [`Stock::relic`].
    Relic,
}

impl ShopItem {
    /// Every item, in the order shops list them.
    pub const ALL: [Self; 3] = [Self::Hint, Self::Heal, Self::Relic];

    /// Its price in gold at ladder level 0: see [`ShopItem::price_at`].
    #[must_use]
    pub const fn price(self) -> u32 {
        match self {
            Self::Hint => HINT_PRICE,
            Self::Heal => HEAL_PRICE,
            Self::Relic => RELIC_PRICE,
        }
    }

    /// Its price in gold at ladder `level`: higher from
    /// [`ladder::PRICEY`] up.
    #[must_use]
    pub const fn price_at(self, level: u8) -> u32 {
        ladder::price(self, level)
    }
}

/// What an open shop has left to sell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Stock {
    /// Hint charges left.
    pub hints: u8,
    /// Healings left.
    pub heals: u8,
    /// The relic the shop stocked, if any, even once sold.
    pub relic: Option<Relic>,
    /// Relics left: 1 until the relic is bought, 0 without one.
    pub relics: u8,
}

impl Stock {
    /// A new shop's stock, before any relic.
    pub const FULL: Self = Self {
        hints: SHOP_HINTS,
        heals: SHOP_HEALS,
        relic: None,
        relics: 0,
    };

    /// A new shop's stock with `relic`.
    #[must_use]
    pub const fn with_relic(relic: Option<Relic>) -> Self {
        Self {
            relic,
            relics: if relic.is_some() { 1 } else { 0 },
            ..Self::FULL
        }
    }

    /// How many of `item` are left.
    #[must_use]
    pub const fn left(self, item: ShopItem) -> u8 {
        match item {
            ShopItem::Hint => self.hints,
            ShopItem::Heal => self.heals,
            ShopItem::Relic => self.relics,
        }
    }

    const fn take(&mut self, item: ShopItem) {
        match item {
            ShopItem::Hint => self.hints -= 1,
            ShopItem::Heal => self.heals -= 1,
            ShopItem::Relic => self.relics -= 1,
        }
    }
}

/// Something the player does in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunAction {
    /// An action on the current room's board, or on the open puzzle's
    /// board, where a reveal is the answer: see [`puzzles`].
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
    /// Take one of the relics an elite offers.
    TakeRelic(Relic),
    /// Choose the option at this index in the open encounter: see
    /// [`Encounter::options`].
    Choose(usize),
}

/// Something that happened in a run as the result of a [`RunAction`].
///
/// For one action the events come in this order: the board's events, each
/// mine hit followed by the health lost; then, if the board was won,
/// [`RunEvent::RoomCleared`], [`RunEvent::GoldEarned`], then
/// [`RunEvent::ShopOpened`] in a shop room, [`RunEvent::RelicsOffered`] in
/// an elite, or [`RunEvent::RunWon`] on the last floor; and
/// [`RunEvent::RunLost`] if health reached 0. Entering a room without a
/// board gives [`RunEvent::RoomEntered`], [`RunEvent::RoomCleared`], then
/// [`RunEvent::EncounterOpened`], or [`RunEvent::RunWon`] on the last
/// floor; choosing an option gives [`RunEvent::EncounterChosen`] and its
/// effect. Entering a puzzle gives [`RunEvent::RoomEntered`], with the
/// puzzle's board, then [`RunEvent::PuzzleOpened`]; its answer gives the
/// board's events (a mine hit costs nothing), [`RunEvent::PuzzleAnswered`],
/// the reward's gain if solved, then [`RunEvent::RoomCleared`], or also
/// [`RunEvent::RunWon`] on the last floor. On a board's first reveal,
/// Lantern and Detector act after the reveal's events and before the win:
/// each [`RunEvent::RelicUsed`] is followed by its board events. Charm's
/// [`RunEvent::RelicUsed`] replaces [`RunEvent::HealthLost`]. Losing takes precedence: a board won by the same action that takes the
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
    /// The room was cleared: its board was won, or it is an encounter room
    /// and was just entered.
    RoomCleared {
        /// The room's map position.
        room: MapPos,
    },
    /// The player moved on to a new room, whose board, if it has one, is not
    /// yet started. Its kind and danger number are now out of the fog.
    RoomEntered {
        /// The room's map position.
        room: MapPos,
        /// What kind of room it is.
        kind: RoomKind,
        /// How many of its neighbours on the map are elites.
        danger: u8,
        /// Its board's size and mine count, and its seed: `None` in a room
        /// without a board.
        board: Option<(BoardConfig, u64)>,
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
    /// An elite's board was won, and these relics are offered.
    RelicsOffered {
        /// The relics, in the order drawn.
        relics: Vec<Relic>,
    },
    /// A relic was taken, from an offer or a shop; its effect applies now.
    RelicTaken {
        /// The relic.
        relic: Relic,
    },
    /// A relic acted: Charm absorbed a mine, or Lantern or Detector set up
    /// a board. Board events for the relic's reveal or flag follow.
    RelicUsed {
        /// The relic.
        relic: Relic,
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
    /// An encounter room was entered, and its options are open.
    EncounterOpened {
        /// The encounter.
        encounter: Encounter,
        /// The relic an option would gain, if one does and a relic is left.
        relic: Option<Relic>,
    },
    /// An encounter's option was chosen; its effect follows.
    EncounterChosen {
        /// Its index in [`Encounter::options`].
        index: usize,
        /// The option.
        option: EncounterOption,
    },
    /// Health was restored.
    Healed {
        /// Health now.
        health: u8,
    },
    /// Gold was spent other than in a shop: an encounter option's cost.
    GoldSpent {
        /// Gold spent.
        amount: u32,
        /// Gold now held.
        total: u32,
    },
    /// Hint charges were given or gained other than by a hint or a shop:
    /// an encounter option's cost or gain.
    HintChargesChanged {
        /// Charges now held.
        charges: u8,
    },
    /// Gold was gained other than for clearing a room.
    GoldGained {
        /// Gold gained.
        amount: u32,
        /// Gold now held.
        total: u32,
    },
    /// A puzzle room was entered, and its puzzle is open.
    PuzzleOpened {
        /// What solving it gains.
        reward: Gain,
        /// The relic a relic reward names.
        relic: Option<Relic>,
    },
    /// The open puzzle was answered; if solved, its reward's gain follows.
    PuzzleAnswered {
        /// The tile revealed.
        pos: Pos,
        /// Whether it was safe.
        solved: bool,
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
    /// A relic was asked for with no offer open.
    NoOffer,
    /// A relic was asked for that the offer doesn't hold.
    NotOffered,
    /// A board action or a hint was asked for in a room without a board.
    NoBoard,
    /// An encounter's option was asked for with no encounter open.
    NoEncounter,
    /// The open encounter has no option at that index.
    NoSuchOption,
    /// An option's health cost would take the last health.
    TooHurt,
    /// An option would gain a relic, and none is left to gain.
    NoRelicLeft,
    /// A chord was asked for on a puzzle's board.
    PuzzleChord,
    /// A board action was asked for on a puzzle already answered.
    PuzzleAnswered,
    /// A hint was asked for in a puzzle, which it would answer.
    NoHintsInPuzzles,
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
    setup: RunSetup,
    map: Map,
    /// The rooms entered, in order; the last is the current room.
    path: Vec<MapPos>,
    /// The current room's board: `None` in a room without one.
    board: Option<Board>,
    health: u8,
    gold: u32,
    hint_charges: u8,
    /// The open shop's stock: set while the current room is a shop whose
    /// board is won.
    shop: Option<Stock>,
    /// The relics owned, in the order taken.
    relics: Vec<Relic>,
    /// The open relic offer: set while the current room is an elite whose
    /// board is won, until a relic is taken.
    offer: Option<Vec<Relic>>,
    /// The open encounter: set when an encounter room is entered, until an
    /// option is chosen or the player moves on.
    encounter: Option<Encounter>,
    /// The relic the open encounter names for its relic gain, if any.
    encounter_relic: Option<Relic>,
    /// The open puzzle: set when a puzzle room is entered, until the player
    /// moves on.
    puzzle: Option<Puzzle>,
    /// Whether Charm can still absorb a mine on this board.
    charm_ready: bool,
    status: RunStatus,
}

impl Run {
    /// A new run with the default setup ([`RunSetup::default`]), in the
    /// middle room of the first floor with full health.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self::with_setup(seed, RunSetup::default())
    }

    /// A new run seeded with `seed`, drawing from `setup`'s pools and
    /// starting as its loadout says, in the middle room of the first floor
    /// with full health. The loadout's relic, if any, is owned from the
    /// start, as if taken, whatever the relic pool holds.
    #[must_use]
    pub fn with_setup(seed: u64, setup: RunSetup) -> Self {
        let map = Map::generate_with(
            seed,
            map::EncounterTables::DEFAULT,
            setup.events,
            setup.level,
        );
        let start = MapPos::new(0, START_COLUMN);
        let loadout = setup.loadout;
        let mut run = Self {
            seed,
            setup,
            board: room_board(seed, start, map.kind(start), setup.level),
            map,
            path: vec![start],
            health: relics::max_health(&[], setup.level),
            gold: loadout.gold(),
            hint_charges: ladder::starting_hints(loadout, setup.level),
            shop: None,
            relics: Vec::new(),
            offer: None,
            encounter: None,
            encounter_relic: None,
            puzzle: None,
            charm_ready: true,
            status: RunStatus::InProgress,
        };
        if let Some(relic) = loadout.relic() {
            run.take_relic(relic);
        }
        run
    }

    /// The run's maximum health: its level's, raised by Heart.
    fn max_health(&self) -> u8 {
        relics::max_health(&self.relics, self.setup.level)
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
                if !self.cleared() {
                    return Err(RunRejection::RoomNotCleared);
                }
                let room = Map::reachable(self.position())
                    .find(|room| room.column == column)
                    .ok_or(RunRejection::Unreachable)?;
                Ok(self.enter(room))
            }
            RunAction::Board(action) if self.puzzle.is_some() => self.play_puzzle(action),
            RunAction::Board(action) => self.play_board(action),
            RunAction::Hint => {
                if self.puzzle.is_some() {
                    return Err(RunRejection::NoHintsInPuzzles);
                }
                let board = self.board.as_ref().ok_or(RunRejection::NoBoard)?;
                if matches!(board.status(), BoardStatus::Won | BoardStatus::AwaitingMark) {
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
                self.gold -= item.price_at(self.setup.level);
                let mut events = vec![RunEvent::Bought {
                    item,
                    gold: self.gold,
                    stock,
                }];
                match item {
                    ShopItem::Hint => self.hint_charges += 1,
                    ShopItem::Heal => self.health = self.max_health(),
                    ShopItem::Relic => {
                        if let Some(relic) = stock.relic {
                            events.push(self.take_relic(relic));
                        }
                    }
                }
                Ok(events)
            }
            RunAction::TakeRelic(relic) => {
                let offer = self.offer.as_ref().ok_or(RunRejection::NoOffer)?;
                if !offer.contains(&relic) {
                    return Err(RunRejection::NotOffered);
                }
                self.offer = None;
                Ok(vec![self.take_relic(relic)])
            }
            RunAction::Choose(index) => self.choose(index),
        }
    }

    /// Chooses the open encounter's option at `index`: pays its cost, then
    /// applies its gain. See [`RunAction::Choose`].
    fn choose(&mut self, index: usize) -> Result<Vec<RunEvent>, RunRejection> {
        let option = self.can_choose(index)?;
        let relic = self.encounter_relic;
        self.encounter = None;
        self.encounter_relic = None;
        let mut events = vec![RunEvent::EncounterChosen { index, option }];
        match option.cost {
            Cost::None => {}
            Cost::Gold(amount) => {
                self.gold -= amount;
                events.push(RunEvent::GoldSpent {
                    amount,
                    total: self.gold,
                });
            }
            Cost::Health(amount) => {
                self.health -= amount;
                events.push(RunEvent::HealthLost {
                    health: self.health,
                });
            }
            Cost::HintCharge => {
                self.hint_charges -= 1;
                events.push(RunEvent::HintChargesChanged {
                    charges: self.hint_charges,
                });
            }
        }
        events.extend(self.gain(option.gain, relic));
        Ok(events)
    }

    /// Applies `gain`, with `relic` the relic a relic gain names, and
    /// returns its event: none for a relic gain with no relic named.
    fn gain(&mut self, gain: Gain, relic: Option<Relic>) -> Option<RunEvent> {
        match gain {
            Gain::Heal(heal) => {
                self.health = self.health.saturating_add(heal).min(self.max_health());
                Some(RunEvent::Healed {
                    health: self.health,
                })
            }
            Gain::Gold(gold) => {
                self.gold += gold;
                Some(RunEvent::GoldGained {
                    amount: gold,
                    total: self.gold,
                })
            }
            Gain::HintCharges(amount) => {
                self.hint_charges = self.hint_charges.saturating_add(amount);
                Some(RunEvent::HintChargesChanged {
                    charges: self.hint_charges,
                })
            }
            Gain::Relic => relic.map(|relic| self.take_relic(relic)),
        }
    }

    /// Plays an action on the open puzzle's board: a flag toggle, or a
    /// reveal that answers it. See [`RunAction::Board`].
    fn play_puzzle(&mut self, action: Action) -> Result<Vec<RunEvent>, RunRejection> {
        let room = self.position();
        let Some(puzzle) = self.puzzle.as_mut() else {
            return Err(RunRejection::NoBoard);
        };
        if puzzle.answered() {
            return Err(RunRejection::PuzzleAnswered);
        }
        if matches!(action, Action::Chord(_)) {
            return Err(RunRejection::PuzzleChord);
        }
        let board_events = puzzle.play(action).map_err(RunRejection::Board)?;
        let view = puzzle.view();
        // A puzzle's mine costs nothing: its events are not charged.
        let mut events: Vec<RunEvent> = board_events.into_iter().map(RunEvent::Board).collect();
        let Some(answer) = view.answer else {
            return Ok(events);
        };
        events.push(RunEvent::PuzzleAnswered {
            pos: answer.pos,
            solved: answer.solved,
        });
        if answer.solved {
            events.extend(self.gain(view.reward, view.relic));
        }
        events.push(RunEvent::RoomCleared { room });
        Ok(events)
    }

    /// Whether the current room is cleared: its board is won, or it has
    /// none and any puzzle in it is answered.
    fn cleared(&self) -> bool {
        match &self.board {
            Some(board) => board.status() == BoardStatus::Won,
            None => self.puzzle.as_ref().is_none_or(Puzzle::answered),
        }
    }

    /// Moves into `room`, closing whatever the last room had open. A room
    /// without a board is cleared at once and opens its encounter; on the
    /// last floor, that wins the run.
    fn enter(&mut self, room: MapPos) -> Vec<RunEvent> {
        let kind = self.map.kind(room);
        self.board = room_board(self.seed, room, kind, self.setup.level);
        self.path.push(room);
        self.shop = None;
        self.offer = None;
        self.encounter = None;
        self.encounter_relic = None;
        self.puzzle = (kind == RoomKind::Encounter(Encounter::Puzzle))
            .then(|| Puzzle::generate(self.seed, room, self.setup.relics, &self.relics));
        self.charm_ready = true;
        let board = self
            .board
            .as_ref()
            .or(self.puzzle.as_ref().map(Puzzle::board));
        let mut events = vec![RunEvent::RoomEntered {
            room,
            kind,
            danger: self.map.danger(room),
            board: board.map(|b| (b.config(), b.seed())),
        }];
        if let Some(puzzle) = &self.puzzle {
            let view = puzzle.view();
            events.push(RunEvent::PuzzleOpened {
                reward: view.reward,
                relic: view.relic,
            });
        } else if let RoomKind::Encounter(encounter) = kind {
            events.push(RunEvent::RoomCleared { room });
            {
                let relic = match encounter {
                    Encounter::Event(event) if event.offers_relic() => {
                        relics::event_relic(self.seed, room, self.setup.relics, &self.relics)
                    }
                    _ => None,
                };
                self.encounter = Some(encounter);
                self.encounter_relic = relic;
                events.push(RunEvent::EncounterOpened { encounter, relic });
            }
        }
        events
    }

    /// The option at `index` in the open encounter, if [`RunAction::Choose`]
    /// would accept it, and if not the first reason in this order: the run
    /// is over, no encounter is open, no such option, the cost can't be
    /// paid (too little gold, no hint charge, or a health cost that would
    /// take the last health), or the gain would be empty (healing at full
    /// health, or no relic left).
    fn can_choose(&self, index: usize) -> Result<EncounterOption, RunRejection> {
        if self.status != RunStatus::InProgress {
            return Err(RunRejection::RunOver);
        }
        let encounter = self.encounter.ok_or(RunRejection::NoEncounter)?;
        let option = *encounter
            .options()
            .get(index)
            .ok_or(RunRejection::NoSuchOption)?;
        match option.cost {
            Cost::Gold(amount) if self.gold < amount => return Err(RunRejection::NotEnoughGold),
            Cost::Health(amount) if self.health <= amount => return Err(RunRejection::TooHurt),
            Cost::HintCharge if self.hint_charges == 0 => {
                return Err(RunRejection::NoHintCharges);
            }
            Cost::None | Cost::Gold(_) | Cost::Health(_) | Cost::HintCharge => {}
        }
        match option.gain {
            Gain::Heal(_) if self.health >= self.max_health() => Err(RunRejection::FullHealth),
            Gain::Relic if self.encounter_relic.is_none() => Err(RunRejection::NoRelicLeft),
            _ => Ok(option),
        }
    }

    /// Plays an action on the current room's board: see [`Run::apply`].
    fn play_board(&mut self, action: Action) -> Result<Vec<RunEvent>, RunRejection> {
        let board = self.board.as_mut().ok_or(RunRejection::NoBoard)?;
        let first = board.status() == BoardStatus::NotStarted;
        let board_events = board.apply(action).map_err(RunRejection::Board)?;
        let mut events = Vec::with_capacity(board_events.len() + 2);
        self.push_board_events(board_events, &mut events);
        if first && self.health > 0 {
            self.set_up_board(&mut events);
        }
        let lost = self
            .board
            .as_ref()
            .is_some_and(|board| board.status() == BoardStatus::Lost);
        if lost || self.health == 0 {
            // Only a boss board is ever lost: on the boss, or by a wrong mark.
            self.status = RunStatus::Lost;
            events.push(RunEvent::RunLost);
        } else if self.cleared() {
            let room = self.position();
            events.push(RunEvent::RoomCleared { room });
            let kind = self.map.kind(room);
            if kind == RoomKind::Boss {
                // Beating the boss wins the run: no gold, shop or offer.
                self.status = RunStatus::Won;
                events.push(RunEvent::RunWon);
                return Ok(events);
            }
            let amount = if kind == RoomKind::Elite {
                ELITE_GOLD
            } else {
                ROOM_GOLD
            } + relics::gold_bonus(&self.relics);
            self.gold += amount;
            events.push(RunEvent::GoldEarned {
                amount,
                total: self.gold,
            });
            if kind == RoomKind::Shop {
                let relic = relics::shop_relic(self.seed, room, self.setup.relics, &self.relics);
                let stock = Stock::with_relic(relic);
                self.shop = Some(stock);
                events.push(RunEvent::ShopOpened { stock });
            }
            if kind == RoomKind::Elite {
                let offered = relics::offer(self.seed, room, self.setup.relics, &self.relics);
                if !offered.is_empty() {
                    self.offer = Some(offered.clone());
                    events.push(RunEvent::RelicsOffered { relics: offered });
                }
            }
        }
        Ok(events)
    }

    /// Adds `relic` to those owned and applies what it does when taken.
    fn take_relic(&mut self, relic: Relic) -> RunEvent {
        self.relics.push(relic);
        match relic {
            Relic::Heart => self.health += 1,
            Relic::Satchel => self.hint_charges += relics::SATCHEL_HINTS,
            _ => {}
        }
        RunEvent::RelicTaken { relic }
    }

    /// Wraps a board's events, charging health for each mine hit unless
    /// Charm absorbs it. The boss mine is not charged: its hit loses the
    /// board, and with it the run.
    fn push_board_events(&mut self, board_events: Vec<GameEvent>, events: &mut Vec<RunEvent>) {
        for event in board_events {
            // A chord can hit ordinary mines before the boss: only the
            // boss's own hit goes uncharged.
            let charged = match event {
                GameEvent::MineHit { pos } => self
                    .board
                    .as_ref()
                    .is_none_or(|board| board.boss_at(pos) != Some(true)),
                _ => false,
            };
            events.push(RunEvent::Board(event));
            if !charged || self.health == 0 {
                continue;
            }
            if self.charm_ready && self.relics.contains(&Relic::Charm) {
                self.charm_ready = false;
                events.push(RunEvent::RelicUsed {
                    relic: Relic::Charm,
                });
            } else {
                self.health -= 1;
                events.push(RunEvent::HealthLost {
                    health: self.health,
                });
            }
        }
    }

    /// After a board's first reveal: Lantern reveals a safe tile, then
    /// Detector flags a mine, while the board is in play.
    fn set_up_board(&mut self, events: &mut Vec<RunEvent>) {
        let room = self.position();
        for (relic, draw) in [
            (Relic::Lantern, relics::Draw::Lantern),
            (Relic::Detector, relics::Draw::Detector),
        ] {
            let Some(board) = self.board.as_mut() else {
                return;
            };
            if !self.relics.contains(&relic) || board.status() != BoardStatus::InProgress {
                continue;
            }
            let rng = relics::draw_rng(self.seed, room, draw);
            let action = match relic {
                Relic::Lantern => relics::lantern_tile(board, rng).map(Action::Reveal),
                _ => relics::detector_tile(board, rng).map(Action::ToggleFlag),
            };
            let Some(action) = action else {
                continue;
            };
            let Ok(board_events) = board.apply(action) else {
                continue;
            };
            events.push(RunEvent::RelicUsed { relic });
            self.push_board_events(board_events, events);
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
        if item == ShopItem::Heal && self.health >= self.max_health() {
            return Err(RunRejection::FullHealth);
        }
        if self.gold < item.price_at(self.setup.level) {
            return Err(RunRejection::NotEnoughGold);
        }
        Ok(())
    }

    /// The current room.
    fn position(&self) -> MapPos {
        *self.path.last().expect("a run is always in a room")
    }

    /// Plays `actions` on a new run seeded with `seed` and the default
    /// setup, returning the run and every event in order. A run with another
    /// setup replays only with [`Run::replay_with`].
    ///
    /// # Errors
    ///
    /// Returns the index of the first refused action and why.
    pub fn replay(
        seed: u64,
        actions: &[RunAction],
    ) -> Result<(Self, Vec<RunEvent>), (usize, RunRejection)> {
        Self::replay_with(seed, RunSetup::default(), actions)
    }

    /// Plays `actions` on a new run seeded with `seed` from `setup`,
    /// returning the run and every event in order.
    ///
    /// # Errors
    ///
    /// Returns the index of the first refused action and why.
    pub fn replay_with(
        seed: u64,
        setup: RunSetup,
        actions: &[RunAction],
    ) -> Result<(Self, Vec<RunEvent>), (usize, RunRejection)> {
        let mut run = Self::with_setup(seed, setup);
        let mut events = Vec::new();
        for (index, &action) in actions.iter().enumerate() {
            events.extend(run.apply(action).map_err(|rejection| (index, rejection))?);
        }
        Ok((run, events))
    }
}

/// The board of the room at `room`, of `kind`, in a run seeded with `seed`,
/// if it has one: its kind decides its size, its position its seed. It
/// survives mine hits, because mines cost health instead.
fn room_board(seed: u64, room: MapPos, kind: RoomKind, level: u8) -> Option<Board> {
    let config = room_config(room.floor, kind, level)?;
    let seed = room_seed(seed, room);
    let board = if kind == RoomKind::Boss {
        Board::with_boss(config, seed, MineHits::Survive)
    } else {
        Board::with_mine_hits(config, seed, MineHits::Survive)
    };
    Some(board.expect("the floor table, elite configs and boss board are valid boards"))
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

    /// The most health the run can have: healing stops there.
    #[must_use]
    pub fn max_health(&self) -> u8 {
        self.run.max_health()
    }

    /// What the run was created from besides its seed.
    #[must_use]
    pub const fn setup(&self) -> RunSetup {
        self.run.setup
    }

    /// The relics owned, in the order taken.
    #[must_use]
    pub fn relics(&self) -> &'a [Relic] {
        &self.run.relics
    }

    /// The open relic offer: `Some` after an elite's board is won, until a
    /// relic is taken or the player moves on.
    #[must_use]
    pub fn offer(&self) -> Option<&'a [Relic]> {
        self.run.offer.as_deref()
    }

    /// The current room's floor, 0-based.
    #[must_use]
    pub fn floor(&self) -> usize {
        self.run.position().floor
    }

    /// How many floors the run has: the map's and the boss floor.
    #[must_use]
    pub const fn floor_count(&self) -> usize {
        RUN_FLOORS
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

    /// The current room's board, as the player sees it, or the open
    /// puzzle's: `None` in a room without either.
    #[must_use]
    pub fn board(&self) -> Option<BoardView<'a>> {
        self.run
            .board
            .as_ref()
            .or(self.run.puzzle.as_ref().map(Puzzle::board))
            .map(Board::view)
    }

    /// The open puzzle: `Some` from entering a puzzle room until the player
    /// moves on. Its board is [`RunView::board`].
    #[must_use]
    pub fn puzzle(&self) -> Option<PuzzleView> {
        self.run.puzzle.as_ref().map(Puzzle::view)
    }

    /// The open encounter: `Some` from entering an encounter room until an
    /// option is chosen or the player moves on.
    #[must_use]
    pub const fn encounter(&self) -> Option<Encounter> {
        self.run.encounter
    }

    /// The relic the open encounter would give for an option that gains a
    /// relic: named when the encounter opens, `None` when no option gains
    /// one or no relic is left.
    #[must_use]
    pub const fn encounter_relic(&self) -> Option<Relic> {
        self.run.encounter_relic
    }

    /// Whether choosing the open encounter's option at `index` now would be
    /// accepted.
    ///
    /// # Errors
    ///
    /// The [`RunRejection`] that [`RunAction::Choose`] would give.
    pub fn can_choose(&self, index: usize) -> Result<EncounterOption, RunRejection> {
        self.run.can_choose(index)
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

    /// The price of `item` in gold in this run: its price at the run's
    /// ladder level ([`ShopItem::price_at`]).
    #[must_use]
    pub const fn price(&self, item: ShopItem) -> u32 {
        item.price_at(self.run.setup.level)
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
    /// The boss room ([`BOSS_ROOM`]): always shown as the boss, with no
    /// danger number.
    Boss,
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
    /// The run's ladder level, which sets how many elites each floor has.
    #[must_use]
    pub const fn level(&self) -> u8 {
        self.run.setup.level
    }

    /// Rooms on each floor.
    #[must_use]
    pub const fn width(&self) -> usize {
        MAP_WIDTH
    }

    /// Floors of the map's grid; the boss room ([`BOSS_ROOM`]) comes after
    /// them.
    #[must_use]
    pub const fn floors(&self) -> usize {
        FLOOR_COUNT
    }

    /// The current room.
    #[must_use]
    pub fn current(&self) -> MapPos {
        self.run.position()
    }

    /// What the player can see of `pos`: the boss room, entered, scouted
    /// by an entered room, or fogged, with known shops marked. Positions off
    /// the map read as fogged.
    #[must_use]
    pub fn tile(&self, pos: MapPos) -> MapTile {
        let map = &self.run.map;
        if pos.is_boss_room() {
            return MapTile::Boss;
        }
        let shop = self.known_shop(pos);
        if self.run.path.contains(&pos) {
            MapTile::Entered {
                kind: map.kind(pos),
                danger: map.danger(pos),
            }
        } else if pos.on_map() && self.scouted(pos) {
            MapTile::Scouted {
                danger: map.danger(pos),
                shop,
            }
        } else {
            MapTile::Fogged { shop }
        }
    }

    /// Whether an entered room scouts `pos`: it is on that room's scout
    /// side, or, with Spyglass, on either side.
    fn scouted(self, pos: MapPos) -> bool {
        let both = relics::scouts_both_sides(&self.run.relics);
        // The boss room, off the grid, scouts nothing.
        self.run
            .path
            .iter()
            .filter(|room| room.on_map())
            .any(|&room| {
                self.run.map.scouted(room) == pos
                    || (both && room.floor == pos.floor && room.column.abs_diff(pos.column) == 1)
            })
    }

    /// Whether the player sees whether `pos` is a shop: it is on a floor
    /// with a shop, at most [`SHOP_SIGHT_FLOORS`] above (three with Compass)
    /// and [`SHOP_SIGHT_COLUMNS`] either side of a room entered.
    #[must_use]
    pub fn in_shop_sight(&self, pos: MapPos) -> bool {
        let floors = relics::shop_sight_floors(&self.run.relics);
        pos.on_map()
            && has_shop(pos.floor)
            && self.run.path.iter().any(|room| {
                room.floor < pos.floor
                    && pos.floor <= room.floor + floors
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
