//! Playing whole runs: a board agent plays each room, and a path policy
//! chooses the next room on the map.

use std::fmt;

use mineswept_core::{Action, BoardConfig, BoardStatus, BoardView, GameEvent, GameRng, TileView};
use mineswept_meta::{Profile, RunSummary, Tally};
use mineswept_run::{
    BOSS_FLOOR, Cost, Encounter, EncounterOption, Event, EventPool, Gain, Loadout, MAP_WIDTH,
    MapPos, RUN_FLOORS, Relic, RelicPool, RoomKind, Run, RunAction, RunEvent, RunRejection,
    RunSetup, RunStatus, RunView, ShopItem, elite_chances,
};
use mineswept_solver::{HintKind, analyse, hint};

use crate::agent::Move;
use crate::agents::AgentKind;
use crate::batch::{KEPT_LOSSES, wilson_interval};
use crate::game::action_limit;

/// Mixed into a run's seed, with the floor, to seed each room's board agent.
const ROOM_AGENT_SALT: u64 = 0x524F_4F4D_A6E7_0001;
/// Mixed into a run's seed to seed the random path policy.
const PATH_SALT: u64 = 0x5041_5448_5EED_0001;

/// Chooses the next room once a room is cleared.
pub trait PathPolicy {
    /// The column of the next floor to enter: one of the rooms reachable
    /// from the current room. Only asked when there is a next floor.
    fn choose(&mut self, run: &RunView<'_>) -> usize;
}

/// Picks uniformly among the reachable rooms.
#[derive(Debug, Clone)]
pub struct RandomPath {
    rng: GameRng,
}

impl RandomPath {
    /// The random path policy for the run with `seed`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            rng: GameRng::new(seed ^ PATH_SALT),
        }
    }
}

impl PathPolicy for RandomPath {
    fn choose(&mut self, run: &RunView<'_>) -> usize {
        let rooms: Vec<MapPos> = run.map().reachable().collect();
        let count = u64::try_from(rooms.len()).expect("at most 3 rooms");
        let pick = usize::try_from(self.rng.below(count)).expect("below 3");
        rooms[pick].column
    }
}

/// Takes the reachable room least likely to be an elite, judged from the
/// danger numbers seen ([`elite_chances`]). Ties go to the room nearest the
/// middle column, then to the lower column.
#[derive(Debug, Clone, Copy, Default)]
pub struct CautiousPath;

impl PathPolicy for CautiousPath {
    fn choose(&mut self, run: &RunView<'_>) -> usize {
        let map = run.map();
        cautious_choice(&elite_chances(map), map.reachable().map(|room| room.column))
            .expect("a cleared room below the last floor has rooms above it")
    }
}

/// The column among `reachable` with the lowest chance in `chances`; ties
/// go to the column nearest the middle, then to the lower column. A column
/// without a chance, the boss room's, counts as 0: it is never an elite.
fn cautious_choice(chances: &[f64], reachable: impl Iterator<Item = usize>) -> Option<usize> {
    let middle = MAP_WIDTH / 2;
    let chance = |column: usize| chances.get(column).copied().unwrap_or(0.0);
    reachable.min_by(|&a, &b| {
        chance(a)
            .total_cmp(&chance(b))
            .then(a.abs_diff(middle).cmp(&b.abs_diff(middle)))
            .then(a.cmp(&b))
    })
}

/// The built-in path policies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathKind {
    /// [`RandomPath`].
    Random,
    /// [`CautiousPath`].
    Cautious,
}

impl PathKind {
    /// Every policy.
    pub const ALL: [Self; 2] = [Self::Random, Self::Cautious];

    /// The policy's name on the command line.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::Cautious => "cautious",
        }
    }

    /// The policy with this name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// A fresh policy for the run with `seed`.
    #[must_use]
    pub fn build(self, seed: u64) -> Box<dyn PathPolicy> {
        match self {
            Self::Random => Box::new(RandomPath::new(seed)),
            Self::Cautious => Box::new(CautiousPath),
        }
    }
}

impl fmt::Display for PathKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Why a run stopped before it was won or lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunAbandoned {
    /// The run refused an action.
    Refused {
        /// The refused action.
        action: RunAction,
        /// Why.
        rejection: RunRejection,
    },
    /// A room reached the board action limit without being cleared.
    ActionLimit,
}

/// How a simulated run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOutcome {
    /// A room on the last floor was cleared.
    Won,
    /// Health ran out.
    Lost,
    /// The run stopped before it was won or lost.
    Abandoned(RunAbandoned),
}

/// How a simulated run fared in the boss room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BossEnding {
    /// The run ended before the boss room.
    #[default]
    NotReached,
    /// The boss was beaten: the run is won.
    Beaten,
    /// The boss mine was revealed.
    Revealed,
    /// A tile other than the boss was marked.
    WrongMark,
    /// Health ran out on the boss board.
    Health,
    /// The run was abandoned in the boss room.
    Abandoned,
}

/// Everything about one simulated run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRecord {
    /// The run's seed.
    pub seed: u64,
    /// Every action played, in order. A refused action is the last one.
    pub actions: Vec<RunAction>,
    /// How the run ended.
    pub outcome: RunOutcome,
    /// The floor the run ended on, 0-based: [`BOSS_FLOOR`] in the boss
    /// room.
    pub floor: usize,
    /// How the run fared in the boss room.
    pub boss: BossEnding,
    /// Health left.
    pub health: u8,
    /// Mines revealed.
    pub mines_hit: u32,
    /// Elite rooms entered.
    pub elites: u32,
    /// Board moves the agents could not prove safe, hinted guesses included.
    pub guesses: u32,
    /// Hint charges spent.
    pub hints_used: u32,
    /// Gold earned by clearing rooms.
    pub gold_earned: u32,
    /// Gold spent in shops.
    pub gold_spent: u32,
    /// Hint charges bought in shops.
    pub hints_bought: u32,
    /// Healings bought in shops.
    pub heals_bought: u32,
    /// Relics gained, from offers and shops.
    pub relics: u32,
    /// Relics bought in shops.
    pub relics_bought: u32,
    /// Shops left after their board was won.
    pub shop_visits: u32,
    /// Shop visits with at least one purchase.
    pub shop_buys: u32,
    /// Shop visits left wanting: see [`RunOptions::wants`].
    pub shop_wanting: u32,
    /// Encounter rooms entered.
    pub encounters: u32,
    /// Rests taken in encounter rooms.
    pub rests: u32,
    /// Gold gained from treasures.
    pub treasure_gold: u32,
    /// Event rooms entered.
    pub events: u32,
    /// Event options chosen.
    pub event_choices: u32,
    /// Gold gained from event options.
    pub event_gold: u32,
    /// Gold spent on event options.
    pub event_gold_spent: u32,
    /// Hint charges gained from event options.
    pub event_hints_gained: u32,
    /// Hint charges given for event options.
    pub event_hints_given: u32,
    /// Puzzle rooms entered.
    pub puzzles: u32,
    /// Puzzles solved.
    pub puzzles_solved: u32,
    /// Gold gained from solved puzzles.
    pub puzzle_gold: u32,
    /// Hint charges gained from solved puzzles.
    pub puzzle_hints: u32,
    /// What a profile records of the run, summarised from its setup, at
    /// its ladder level.
    pub summary: RunSummary,
    /// Folds the run's events into `summary`.
    tally: Tally,
    /// The run's ladder level, which sets shop prices.
    level: u8,
}

impl RunRecord {
    /// Floors cleared: all of them for a won run, else the floors below the
    /// one it ended on.
    #[must_use]
    pub fn floors_cleared(&self) -> usize {
        if self.outcome == RunOutcome::Won {
            RUN_FLOORS
        } else {
            self.floor
        }
    }
}

/// The order simulated runs prefer relics in: those that save health
/// first, then those that inform, then gold and charges.
pub const RELIC_PREFERENCE: [Relic; 8] = [
    Relic::Heart,
    Relic::Charm,
    Relic::Lantern,
    Relic::Detector,
    Relic::Spyglass,
    Relic::Compass,
    Relic::Purse,
    Relic::Satchel,
];

/// The relic a simulated run takes from `offer`: the first in
/// [`RELIC_PREFERENCE`].
fn preferred(offer: &[Relic]) -> Option<Relic> {
    RELIC_PREFERENCE
        .into_iter()
        .find(|relic| offer.contains(relic))
}

/// Shop items a simulated run never buys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Skip(u8);

impl Skip {
    /// No items skipped.
    pub const NONE: Self = Self(0);

    const fn bit(item: ShopItem) -> u8 {
        match item {
            ShopItem::Hint => 1,
            ShopItem::Heal => 2,
            ShopItem::Relic => 4,
        }
    }

    /// These skips, and `item` too.
    #[must_use]
    pub const fn with(self, item: ShopItem) -> Self {
        Self(self.0 | Self::bit(item))
    }

    /// Whether `item` is skipped.
    #[must_use]
    pub const fn contains(self, item: ShopItem) -> bool {
        self.0 & Self::bit(item) != 0
    }

    /// The skipped items, in [`ShopItem::ALL`] order.
    pub fn items(self) -> impl Iterator<Item = ShopItem> {
        ShopItem::ALL
            .into_iter()
            .filter(move |&item| self.contains(item))
    }
}

/// How a simulated run plays, beyond its agent and path policy.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct RunOptions {
    /// Spend hint charges instead of guessing, and buy charges in shops.
    pub hints: bool,
    /// Shop items never bought.
    pub skip: Skip,
    /// A shop item bought before any other whenever it can be, unless
    /// skipped.
    pub first: Option<ShopItem>,
    /// The pools and loadout the run is created from.
    pub setup: RunSetup,
}

impl RunOptions {
    /// Hints on, nothing skipped.
    #[must_use]
    pub const fn with_hints() -> Self {
        Self {
            hints: true,
            skip: Skip::NONE,
            first: None,
            setup: RunSetup::DEFAULT,
        }
    }

    /// Whether the agent's shopping would buy `item`, gold and stock
    /// allowing: healing and relics, and hint charges with hints on, unless
    /// skipped. (Healing is refused at full health by the run itself.)
    #[must_use]
    pub const fn wants(self, item: ShopItem) -> bool {
        !self.skip.contains(item) && (self.hints || !matches!(item, ShopItem::Hint))
    }
}

/// What the agent buys next in an open shop, given whether it may buy each
/// item now: the options' first item if any, then hint charges (with hints
/// on), then healing, then the relic, each only if `options` wants it. Charges come first because they
/// are worth the most per gold to an agent that guesses badly; an agent
/// that doesn't spend hints never buys them.
fn next_purchase(can_buy: impl Fn(ShopItem) -> bool, options: RunOptions) -> Option<ShopItem> {
    options
        .first
        .into_iter()
        .chain([ShopItem::Hint, ShopItem::Heal, ShopItem::Relic])
        .find(|&item| options.wants(item) && can_buy(item))
}

/// Whether the agent leaves this shop wanting: it still holds an item the
/// agent would buy, refused only for lack of gold.
fn left_wanting(
    can_buy: impl Fn(ShopItem) -> Result<(), RunRejection>,
    options: RunOptions,
) -> bool {
    ShopItem::ALL
        .into_iter()
        .any(|item| options.wants(item) && can_buy(item) == Err(RunRejection::NotEnoughGold))
}

/// The board action to play for an agent's `action`. Agents may choose to
/// reveal a tile Detector flagged, which the board refuses: the flag is
/// removed first, and the agent asks again on its next move.
fn unflag_first(run: &Run, action: Action) -> Action {
    match action {
        Action::Reveal(pos)
            if run.view().board().and_then(|board| board.tile(pos)) == Some(TileView::Flagged) =>
        {
            Action::ToggleFlag(pos)
        }
        _ => action,
    }
}

/// The board agent's seed for the room on `floor` of the run with `seed`.
fn room_agent_seed(seed: u64, floor: usize) -> u64 {
    let floor = u64::try_from(floor).expect("a floor fits in u64");
    seed ^ ROOM_AGENT_SALT.wrapping_mul(floor + 1)
}

/// The current board's size and mine count. The room must have a board.
fn board_config(run: &Run) -> BoardConfig {
    let board = run.view().board().expect("a room with a board");
    BoardConfig::new(board.width(), board.height(), board.mine_count())
}

impl RunRecord {
    /// A record of a run from `setup` not yet played.
    /// Records where `run`, now over, ended: its floor, its health and
    /// how it fared in the boss room.
    fn finish(&mut self, run: &Run) {
        self.floor = run.view().floor();
        self.health = run.view().health();
        self.boss = boss_ending(run, self.outcome);
    }

    fn new(seed: u64, setup: RunSetup) -> Self {
        let tally = Tally::with_setup(setup);
        Self {
            seed,
            summary: tally.summary(),
            tally,
            level: setup.level,
            actions: Vec::new(),
            outcome: RunOutcome::Won,
            floor: 0,
            boss: BossEnding::NotReached,
            health: 0,
            mines_hit: 0,
            elites: 0,
            guesses: 0,
            hints_used: 0,
            gold_earned: 0,
            gold_spent: 0,
            hints_bought: 0,
            heals_bought: 0,
            relics: 0,
            relics_bought: 0,
            shop_visits: 0,
            shop_buys: 0,
            shop_wanting: 0,
            encounters: 0,
            rests: 0,
            treasure_gold: 0,
            events: 0,
            event_choices: 0,
            event_gold: 0,
            event_gold_spent: 0,
            event_hints_gained: 0,
            event_hints_given: 0,
            puzzles: 0,
            puzzles_solved: 0,
            puzzle_gold: 0,
            puzzle_hints: 0,
        }
    }

    /// Counts what `event` says happened. `bought_here` tracks whether the
    /// open shop sold anything on this visit. `puzzle` is the reward of the
    /// puzzle open and unanswered when the action was played, if any: a
    /// mine revealed in it is no mine hit.
    fn count(&mut self, event: &RunEvent, bought_here: &mut bool, puzzle: Option<Gain>) {
        self.tally.observe(event);
        self.summary = self.tally.summary();
        match *event {
            RunEvent::Board(GameEvent::MineHit { .. }) => {
                self.mines_hit += u32::from(puzzle.is_none());
            }
            RunEvent::PuzzleOpened { .. } => self.puzzles += 1,
            RunEvent::PuzzleAnswered { solved: true, .. } => {
                self.puzzles_solved += 1;
                match puzzle {
                    Some(Gain::Gold(gold)) => self.puzzle_gold += gold,
                    Some(Gain::HintCharges(hints)) => self.puzzle_hints += u32::from(hints),
                    _ => {}
                }
            }
            RunEvent::RoomEntered { kind, .. } => {
                self.elites += u32::from(kind == RoomKind::Elite);
                self.encounters += u32::from(!kind.has_board());
                self.events += u32::from(matches!(kind, RoomKind::Encounter(Encounter::Event(_))));
            }
            RunEvent::EncounterChosen { option, .. } => self.count_choice(option),
            RunEvent::GoldEarned { amount, .. } => self.gold_earned += amount,
            RunEvent::ShopOpened { .. } => *bought_here = false,
            RunEvent::Bought { item, .. } => {
                *bought_here = true;
                self.gold_spent += item.price_at(self.level);
                match item {
                    ShopItem::Hint => self.hints_bought += 1,
                    ShopItem::Heal => self.heals_bought += 1,
                    ShopItem::Relic => self.relics_bought += 1,
                }
            }
            RunEvent::RelicTaken { .. } => self.relics += 1,
            _ => {}
        }
    }

    /// Counts an encounter option chosen: a rest, a treasure's gold, or an
    /// event's choice with the gold it gained or cost. A choice is applied
    /// whole, so its gold can be counted here.
    fn count_choice(&mut self, option: EncounterOption) {
        if option == Encounter::Rest.options()[0] {
            self.rests += 1;
            return;
        }
        let (gold, hints) = match option.gain {
            Gain::Gold(gold) => (gold, 0),
            Gain::HintCharges(hints) => (0, hints),
            Gain::Heal(_) | Gain::Relic => (0, 0),
        };
        if option == Encounter::Treasure.options()[0] {
            self.treasure_gold += gold;
            return;
        }
        self.event_choices += 1;
        self.event_gold += gold;
        self.event_hints_gained += u32::from(hints);
        match option.cost {
            Cost::Gold(spent) => self.event_gold_spent += spent,
            Cost::HintCharge => self.event_hints_given += 1,
            Cost::None | Cost::Health(_) => {}
        }
    }

    /// Counts a shop visit as the run leaves the shop.
    fn leave_shop(&mut self, bought: bool, wanting: bool) {
        self.shop_visits += 1;
        self.shop_buys += u32::from(bought);
        self.shop_wanting += u32::from(wanting);
    }
}

/// The encounter option the simulated player chooses: the first that
/// `can_choose` accepts, skipping any that costs health unless at full
/// health. `None` moves on without choosing.
fn encounter_choice(
    options: &[EncounterOption],
    can_choose: impl Fn(usize) -> bool,
    full_health: bool,
) -> Option<usize> {
    (0..options.len()).find(|&index| {
        can_choose(index) && (full_health || !matches!(options[index].cost, Cost::Health(_)))
    })
}

/// Plays the run with `seed` to the end: a fresh `agent` plays each room's
/// board, and a `path` policy chooses each next room.
///
/// With `options.hints`, whenever the agent's move would be a guess and a
/// hint charge is left, the charge is spent ([`RunAction::Hint`]) and the
/// hint is played instead: a safe or guessed tile revealed, or a wrong flag
/// removed. The agent isn't told; its next move reads the new view. Items in
/// `options.skip` are never bought.
///
/// # Panics
///
/// Never in practice: a board in play always has a hint.
#[must_use]
pub fn play_run(seed: u64, agent: AgentKind, path: PathKind, options: RunOptions) -> RunRecord {
    let hints = options.hints;
    let mut run = Run::with_setup(seed, options.setup);
    let mut policy = path.build(seed);
    let mut room_agent = agent.build(room_agent_seed(seed, 0));
    let mut room_actions = 0;
    let mut record = RunRecord::new(seed, options.setup);
    // Whether the open shop sold anything on this visit.
    let mut bought_here = false;
    record.outcome = loop {
        match run.view().status() {
            RunStatus::Won => break RunOutcome::Won,
            RunStatus::Lost => break RunOutcome::Lost,
            RunStatus::InProgress => {}
        }
        // The room is done once its board is won, or its puzzle answered.
        let done = match run.view().puzzle() {
            Some(puzzle) => puzzle.answer.is_some(),
            None => run
                .view()
                .board()
                .is_none_or(|board| board.status() == BoardStatus::Won),
        };
        let action = if done {
            let view = run.view();
            if let Some(relic) = view.offer().and_then(preferred) {
                RunAction::TakeRelic(relic)
            } else if let Some(index) = view.encounter().and_then(|encounter| {
                let full = view.health() >= view.max_health();
                encounter_choice(encounter.options(), |i| view.can_choose(i).is_ok(), full)
            }) {
                RunAction::Choose(index)
            } else if let Some(item) = next_purchase(|item| view.can_buy(item).is_ok(), options) {
                RunAction::Buy(item)
            } else {
                if view.shop().is_some() {
                    record.leave_shop(
                        bought_here,
                        left_wanting(|item| view.can_buy(item), options),
                    );
                }
                RunAction::Enter(policy.choose(&view))
            }
        } else {
            if room_actions >= action_limit(board_config(&run)) {
                break RunOutcome::Abandoned(RunAbandoned::ActionLimit);
            }
            room_actions += 1;
            let board = run.view().board().expect("a room in play has a board");
            // No hint charge is spent on the boss's mark.
            let mark = boss_mark(board);
            let mv = mark.unwrap_or_else(|| room_agent.next_move(&board));
            let in_puzzle = run.view().puzzle().is_some();
            let hinted = mark.is_none() && hints && !in_puzzle;
            if mv.guess && hinted && run.view().hint_charges() > 0 {
                record.actions.push(RunAction::Hint);
                if let Err(rejection) = run.apply(RunAction::Hint) {
                    break RunOutcome::Abandoned(RunAbandoned::Refused {
                        action: RunAction::Hint,
                        rejection,
                    });
                }
                record.hints_used += 1;
                let board = run.view().board().expect("a room in play has a board");
                let shown = hint(board).expect("a board in play has a hint");
                record.guesses += u32::from(matches!(shown.kind, HintKind::Guess { .. }));
                RunAction::Board(match shown.kind {
                    HintKind::WrongFlag => Action::ToggleFlag(shown.pos),
                    HintKind::Safe | HintKind::Guess { .. } => Action::Reveal(shown.pos),
                })
            } else {
                let action = unflag_first(&run, mv.action);
                // Removing a Detector flag is no guess: the agent picks the
                // tile again on its next move, and that reveal counts. A
                // puzzle's answer is no board guess.
                record.guesses += u32::from(mv.guess && action == mv.action && !in_puzzle);
                RunAction::Board(action)
            }
        };
        record.actions.push(action);
        let puzzle = run
            .view()
            .puzzle()
            .filter(|puzzle| puzzle.answer.is_none())
            .map(|puzzle| puzzle.reward);
        let events = match run.apply(action) {
            Ok(events) => events,
            Err(rejection) => {
                break RunOutcome::Abandoned(RunAbandoned::Refused { action, rejection });
            }
        };
        for event in &events {
            // A fresh agent for each board: a room's, or a puzzle's.
            let fresh = match *event {
                RunEvent::RoomEntered { kind, .. } => kind.has_board(),
                RunEvent::PuzzleOpened { .. } => true,
                _ => false,
            };
            if fresh {
                room_agent = agent.build(room_agent_seed(seed, run.view().floor()));
                room_actions = 0;
            }
            record.count(event, &mut bought_here, puzzle);
        }
    };
    record.finish(&run);
    record
}

/// On a boss board waiting for the mark, the solver's mark, whichever agent
/// plays.
fn boss_mark(board: BoardView<'_>) -> Option<Move> {
    if board.status() != BoardStatus::AwaitingMark {
        return None;
    }
    analyse(board).recommend().map(|mark| Move {
        action: Action::MarkBoss(mark.pos),
        guess: mark.guess,
    })
}

/// How `run`, which ended with `outcome`, fared in the boss room.
fn boss_ending(run: &Run, outcome: RunOutcome) -> BossEnding {
    let view = run.view();
    if view.floor() != BOSS_FLOOR {
        return BossEnding::NotReached;
    }
    match outcome {
        RunOutcome::Won => BossEnding::Beaten,
        RunOutcome::Abandoned(_) => BossEnding::Abandoned,
        RunOutcome::Lost => {
            // The board's game-over details say how a boss board was lost;
            // a board still in play was lost to health.
            let over = view.board().and_then(|board| board.game_over().cloned());
            match over {
                Some(over) if over.mark.is_some() => BossEnding::WrongMark,
                Some(over) if over.hit.is_some() && over.hit == over.boss => BossEnding::Revealed,
                _ => BossEnding::Health,
            }
        }
    }
}

/// What happened over a batch of simulated runs.
#[derive(Debug, Clone, PartialEq)]
pub struct RunBatchReport {
    /// The board agent.
    pub agent: AgentKind,
    /// The path policy.
    pub path: PathKind,
    /// Hints and skipped items.
    pub options: RunOptions,
    /// The seed the runs' seeds were drawn from.
    pub base_seed: u64,
    /// Runs played.
    pub runs: u32,
    /// Runs won.
    pub won: u32,
    /// Runs lost.
    pub lost: u32,
    /// Runs abandoned.
    pub abandoned: u32,
    /// For each floor, the boss floor last, the runs lost or abandoned
    /// there.
    pub ended_on: [u32; RUN_FLOORS],
    /// Runs that reached the boss room.
    pub boss_reached: u32,
    /// Runs that beat the boss.
    pub boss_beaten: u32,
    /// Runs lost by revealing the boss mine.
    pub boss_revealed: u32,
    /// Runs lost by marking the wrong tile.
    pub boss_wrong_marks: u32,
    /// Runs whose health ran out on the boss board.
    pub boss_health: u32,
    /// Health left, summed over won runs.
    pub health_at_wins: u64,
    /// Mines hit over all runs.
    pub mines_hit: u64,
    /// Elite rooms entered over all runs.
    pub elites: u64,
    /// Guesses over all runs.
    pub guesses: u64,
    /// Hint charges spent over all runs.
    pub hints_used: u64,
    /// Gold earned, summed over all runs.
    pub gold_earned: u64,
    /// Gold spent, summed over all runs.
    pub gold_spent: u64,
    /// Hint charges bought, summed over all runs.
    pub hints_bought: u64,
    /// Healings bought, summed over all runs.
    pub heals_bought: u64,
    /// Relics gained over all runs.
    pub relics: u64,
    /// Relics bought in shops over all runs.
    pub relics_bought: u64,
    /// Floors cleared over all runs.
    pub floors_cleared: u64,
    /// Shop visits over all runs.
    pub shop_visits: u64,
    /// Shop visits with a purchase.
    pub shop_buys: u64,
    /// Shop visits left wanting.
    pub shop_wanting: u64,
    /// Encounter rooms entered over all runs.
    pub encounters: u64,
    /// Rests taken over all runs.
    pub rests: u64,
    /// Gold gained from treasures over all runs.
    pub treasure_gold: u64,
    /// Event rooms entered over all runs.
    pub events: u64,
    /// Event options chosen over all runs.
    pub event_choices: u64,
    /// Puzzle rooms entered over all runs.
    pub puzzles: u64,
    /// Puzzles solved over all runs.
    pub puzzles_solved: u64,
    /// The seeds of the first [`KEPT_LOSSES`] lost runs, in play order.
    pub first_losses: Vec<u64>,
    /// Every run recorded in one new profile, in play order.
    pub profile: Profile,
}

#[expect(
    clippy::cast_precision_loss,
    reason = "totals stay far below 2^52 in any batch that finishes"
)]
fn per(total: u64, count: u32) -> f64 {
    total as f64 / f64::from(count.max(1))
}

impl RunBatchReport {
    /// The share of runs won, from 0 to 1.
    #[must_use]
    pub fn win_rate(&self) -> f64 {
        f64::from(self.won) / f64::from(self.runs.max(1))
    }

    /// The 95% Wilson score interval of the win rate.
    #[must_use]
    pub fn win_interval(&self) -> (f64, f64) {
        wilson_interval(self.won, self.runs)
    }

    /// Mean health left in won runs, if any were won.
    #[must_use]
    pub fn mean_health_at_win(&self) -> Option<f64> {
        (self.won > 0).then(|| per(self.health_at_wins, self.won))
    }

    /// Mean mines hit per run.
    #[must_use]
    pub fn mean_mines_hit(&self) -> f64 {
        per(self.mines_hit, self.runs)
    }

    /// Mean elite rooms entered per run.
    #[must_use]
    pub fn mean_elites(&self) -> f64 {
        per(self.elites, self.runs)
    }

    /// Mean guesses per run.
    #[must_use]
    pub fn mean_guesses(&self) -> f64 {
        per(self.guesses, self.runs)
    }

    /// Mean hint charges spent per run.
    #[must_use]
    pub fn mean_hints_used(&self) -> f64 {
        per(self.hints_used, self.runs)
    }

    /// Mean gold earned per run.
    #[must_use]
    pub fn mean_gold_earned(&self) -> f64 {
        per(self.gold_earned, self.runs)
    }

    /// Mean gold spent per run.
    #[must_use]
    pub fn mean_gold_spent(&self) -> f64 {
        per(self.gold_spent, self.runs)
    }

    /// Mean hint charges bought per run.
    #[must_use]
    pub fn mean_hints_bought(&self) -> f64 {
        per(self.hints_bought, self.runs)
    }

    /// Mean healings bought per run.
    #[must_use]
    pub fn mean_heals_bought(&self) -> f64 {
        per(self.heals_bought, self.runs)
    }

    /// Relics gained per run.
    #[must_use]
    pub fn mean_relics(&self) -> f64 {
        per(self.relics, self.runs)
    }

    /// Relics bought in shops per run.
    #[must_use]
    pub fn mean_relics_bought(&self) -> f64 {
        per(self.relics_bought, self.runs)
    }

    /// How many of `item` were bought per run.
    #[must_use]
    pub fn mean_bought(&self, item: ShopItem) -> f64 {
        match item {
            ShopItem::Hint => self.mean_hints_bought(),
            ShopItem::Heal => self.mean_heals_bought(),
            ShopItem::Relic => self.mean_relics_bought(),
        }
    }

    /// Floors cleared per run: a won run clears them all.
    #[must_use]
    pub fn mean_floors_cleared(&self) -> f64 {
        per(self.floors_cleared, self.runs)
    }

    /// Shop visits per run.
    #[must_use]
    pub fn mean_shop_visits(&self) -> f64 {
        per(self.shop_visits, self.runs)
    }

    /// The share of shop visits with a purchase; 0 with no visits.
    #[must_use]
    pub fn buying_share(&self) -> f64 {
        share(self.shop_buys, self.shop_visits)
    }

    /// The share of shop visits left wanting; 0 with no visits.
    #[must_use]
    pub fn wanting_share(&self) -> f64 {
        share(self.shop_wanting, self.shop_visits)
    }

    /// Encounter rooms entered per run.
    #[must_use]
    pub fn mean_encounters(&self) -> f64 {
        per(self.encounters, self.runs)
    }

    /// Rests taken per run.
    #[must_use]
    pub fn mean_rests(&self) -> f64 {
        per(self.rests, self.runs)
    }

    /// Gold gained from treasures per run.
    #[must_use]
    pub fn mean_treasure_gold(&self) -> f64 {
        per(self.treasure_gold, self.runs)
    }

    /// Mean event rooms entered per run.
    #[must_use]
    pub fn mean_events(&self) -> f64 {
        per(self.events, self.runs)
    }

    /// Mean event options chosen per run.
    #[must_use]
    pub fn mean_event_choices(&self) -> f64 {
        per(self.event_choices, self.runs)
    }

    /// Mean puzzle rooms entered per run.
    #[must_use]
    pub fn mean_puzzles(&self) -> f64 {
        per(self.puzzles, self.runs)
    }

    /// Mean puzzles solved per run.
    #[must_use]
    pub fn mean_puzzles_solved(&self) -> f64 {
        per(self.puzzles_solved, self.runs)
    }

    /// The share of runs that ended (lost or abandoned) before `floor`,
    /// 0-based: those that never cleared a room on it.
    #[must_use]
    pub fn ended_before(&self, floor: usize) -> f64 {
        let ended: u32 = self.ended_on[..floor.min(RUN_FLOORS)].iter().sum();
        f64::from(ended) / f64::from(self.runs.max(1))
    }
}

/// Plays `runs` runs with a board `agent`, a `path` policy and `options`
/// ([`play_run`]). Run `i` uses the `i`-th value drawn from
/// `GameRng::new(base_seed)` as its seed.
#[must_use]
pub fn run_runs(
    agent: AgentKind,
    path: PathKind,
    options: RunOptions,
    runs: u32,
    base_seed: u64,
) -> RunBatchReport {
    let mut seeds = GameRng::new(base_seed);
    let mut report = RunBatchReport {
        agent,
        path,
        options,
        base_seed,
        runs,
        won: 0,
        lost: 0,
        abandoned: 0,
        ended_on: [0; RUN_FLOORS],
        boss_reached: 0,
        boss_beaten: 0,
        boss_revealed: 0,
        boss_wrong_marks: 0,
        boss_health: 0,
        health_at_wins: 0,
        mines_hit: 0,
        elites: 0,
        guesses: 0,
        hints_used: 0,
        gold_earned: 0,
        gold_spent: 0,
        hints_bought: 0,
        heals_bought: 0,
        relics: 0,
        relics_bought: 0,
        floors_cleared: 0,
        shop_visits: 0,
        shop_buys: 0,
        shop_wanting: 0,
        encounters: 0,
        rests: 0,
        treasure_gold: 0,
        events: 0,
        event_choices: 0,
        puzzles: 0,
        puzzles_solved: 0,
        first_losses: Vec::new(),
        profile: Profile::new(),
    };
    for _ in 0..runs {
        let seed = seeds.next_u64();
        let record = play_run(seed, agent, path, options);
        report.profile.record(&record.summary);
        report.floors_cleared += record.floors_cleared() as u64;
        report.boss_reached += u32::from(record.boss != BossEnding::NotReached);
        match record.boss {
            BossEnding::Beaten => report.boss_beaten += 1,
            BossEnding::Revealed => report.boss_revealed += 1,
            BossEnding::WrongMark => report.boss_wrong_marks += 1,
            BossEnding::Health => report.boss_health += 1,
            BossEnding::NotReached | BossEnding::Abandoned => {}
        }
        report.shop_visits += u64::from(record.shop_visits);
        report.shop_buys += u64::from(record.shop_buys);
        report.shop_wanting += u64::from(record.shop_wanting);
        report.encounters += u64::from(record.encounters);
        report.rests += u64::from(record.rests);
        report.treasure_gold += u64::from(record.treasure_gold);
        report.events += u64::from(record.events);
        report.event_choices += u64::from(record.event_choices);
        report.puzzles += u64::from(record.puzzles);
        report.puzzles_solved += u64::from(record.puzzles_solved);
        report.hints_used += u64::from(record.hints_used);
        report.gold_earned += u64::from(record.gold_earned);
        report.gold_spent += u64::from(record.gold_spent);
        report.hints_bought += u64::from(record.hints_bought);
        report.heals_bought += u64::from(record.heals_bought);
        report.relics += u64::from(record.relics);
        report.relics_bought += u64::from(record.relics_bought);
        report.mines_hit += u64::from(record.mines_hit);
        report.elites += u64::from(record.elites);
        report.guesses += u64::from(record.guesses);
        match record.outcome {
            RunOutcome::Won => {
                report.won += 1;
                report.health_at_wins += u64::from(record.health);
            }
            RunOutcome::Lost => {
                report.lost += 1;
                report.ended_on[record.floor] += 1;
                if report.first_losses.len() < KEPT_LOSSES {
                    report.first_losses.push(seed);
                }
            }
            RunOutcome::Abandoned(_) => {
                report.abandoned += 1;
                report.ended_on[record.floor] += 1;
            }
        }
    }
    report
}

/// `part` out of `whole`, or 0 when `whole` is 0.
#[allow(clippy::cast_precision_loss)] // counts far below 2^52
fn share(part: u64, whole: u64) -> f64 {
    if whole == 0 {
        0.0
    } else {
        part as f64 / whole as f64
    }
}

/// A shop item's name on the command line.
#[must_use]
pub const fn item_name(item: ShopItem) -> &'static str {
    match item {
        ShopItem::Hint => "hint",
        ShopItem::Heal => "heal",
        ShopItem::Relic => "relic",
    }
}

/// The shop item called `name` on the command line.
#[must_use]
pub fn item_from_name(name: &str) -> Option<ShopItem> {
    ShopItem::ALL
        .into_iter()
        .find(|&item| item_name(item) == name)
}

/// The lower-case name of `loadout`, as `--loadout` takes it.
#[must_use]
pub fn loadout_name(loadout: Loadout) -> String {
    loadout.name().to_lowercase()
}

/// The loadout named `name` in lower case, as `--loadout` takes it.
#[must_use]
pub fn loadout_from_name(name: &str) -> Option<Loadout> {
    Loadout::ALL
        .into_iter()
        .find(|&loadout| loadout_name(loadout) == name)
}

/// The relic named `name` in lower case, as `--relics` takes it.
#[must_use]
pub fn relic_from_name(name: &str) -> Option<Relic> {
    Relic::ALL
        .into_iter()
        .find(|relic| relic.name().to_lowercase() == name)
}

/// The event named `name` in lower case, as `--events` takes it.
#[must_use]
pub fn event_from_name(name: &str) -> Option<Event> {
    Event::ALL
        .into_iter()
        .find(|event| event.name().to_lowercase() == name)
}

/// The header's words for `setup`: empty for the default, else its
/// loadout, if not Standard, each pool that isn't full, and its ladder
/// level, if not 0.
fn setup_text(setup: RunSetup) -> String {
    let names = |names: Vec<&str>| names.join("+").to_lowercase();
    let mut parts = Vec::new();
    if setup.loadout != Loadout::Standard {
        parts.push(format!(", loadout {}", loadout_name(setup.loadout)));
    }
    if setup.relics != RelicPool::FULL {
        let relics = names(setup.relics.iter().map(Relic::name).collect());
        parts.push(format!(", relics {relics}"));
    }
    if setup.events != EventPool::FULL {
        let events = names(setup.events.iter().map(Event::name).collect());
        parts.push(format!(", events {events}"));
    }
    if setup.level > 0 {
        parts.push(format!(", level {}", setup.level));
    }
    parts.concat()
}

fn percent(fraction: f64) -> String {
    format!("{:.1}%", fraction * 100.0)
}

impl RunBatchReport {
    /// The report's lines on floors, shops and encounters.
    fn write_economy(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "floors cleared per run   {:>5.2}",
            self.mean_floors_cleared()
        )?;
        writeln!(
            f,
            "shop visits per run      {:>5.2}",
            self.mean_shop_visits()
        )?;
        writeln!(
            f,
            "visits with a purchase  {:>6}",
            percent(self.buying_share())
        )?;
        writeln!(
            f,
            "visits left wanting     {:>6}",
            percent(self.wanting_share())
        )?;
        writeln!(
            f,
            "encounters per run       {:>5.2}",
            self.mean_encounters()
        )?;
        writeln!(f, "rests taken per run      {:>5.2}", self.mean_rests())?;
        writeln!(
            f,
            "treasure gold per run    {:>6.1}",
            self.mean_treasure_gold()
        )?;
        writeln!(f, "events per run           {:>5.2}", self.mean_events())?;
        writeln!(
            f,
            "event choices per run    {:>5.2}",
            self.mean_event_choices()
        )?;
        writeln!(f, "puzzles per run          {:>5.2}", self.mean_puzzles())?;
        writeln!(
            f,
            "puzzles solved per run   {:>5.2}",
            self.mean_puzzles_solved()
        )?;
        Ok(())
    }
}

impl fmt::Display for RunBatchReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (low, high) = self.win_interval();
        let hints = if self.options.hints { ", hints on" } else { "" };
        let skip: Vec<&str> = self.options.skip.items().map(item_name).collect();
        let skip = if skip.is_empty() {
            String::new()
        } else {
            format!(", skipping {}", skip.join(","))
        };
        let first = self.options.first.map_or_else(String::new, |item| {
            format!(", buying {} first", item_name(item))
        });
        let setup = setup_text(self.options.setup);
        writeln!(
            f,
            "agent {}, path {}{hints}{skip}{first}{setup}, {} runs, base seed {}",
            self.agent, self.path, self.runs, self.base_seed
        )?;
        writeln!(
            f,
            "won        {:>6}  {}  (95% CI {} to {})",
            self.won,
            percent(self.win_rate()),
            percent(low),
            percent(high)
        )?;
        writeln!(f, "lost       {:>6}", self.lost)?;
        writeln!(f, "abandoned  {:>6}", self.abandoned)?;
        write!(f, "ended on floor    ")?;
        for floor in 1..=RUN_FLOORS {
            write!(f, "{floor:>6}")?;
        }
        writeln!(f)?;
        write!(f, "runs              ")?;
        for ended in self.ended_on {
            write!(f, "{ended:>6}")?;
        }
        writeln!(f)?;
        writeln!(
            f,
            "boss reached {}: beaten {}, lost on the boss {}, wrong marks {}, lost to health {}",
            self.boss_reached,
            self.boss_beaten,
            self.boss_revealed,
            self.boss_wrong_marks,
            self.boss_health
        )?;
        match self.mean_health_at_win() {
            Some(health) => writeln!(f, "health left after a win  {health:>5.2}")?,
            None => writeln!(f, "health left after a win      -")?,
        }
        writeln!(f, "mines hit per run        {:>5.2}", self.mean_mines_hit())?;
        writeln!(f, "elites entered per run   {:>5.2}", self.mean_elites())?;
        writeln!(f, "guesses per run          {:>5.2}", self.mean_guesses())?;
        writeln!(
            f,
            "hints used per run       {:>5.2}",
            self.mean_hints_used()
        )?;
        writeln!(
            f,
            "gold earned per run      {:>6.1}",
            self.mean_gold_earned()
        )?;
        writeln!(
            f,
            "gold spent per run       {:>6.1}",
            self.mean_gold_spent()
        )?;
        writeln!(
            f,
            "charges bought per run   {:>5.2}",
            self.mean_hints_bought()
        )?;
        writeln!(
            f,
            "healing bought per run   {:>5.2}",
            self.mean_heals_bought()
        )?;
        writeln!(f, "relics gained per run    {:>5.2}", self.mean_relics())?;
        writeln!(
            f,
            "relics bought per run    {:>5.2}",
            self.mean_relics_bought()
        )?;
        self.write_economy(f)?;
        if !self.first_losses.is_empty() {
            let seeds: Vec<String> = self.first_losses.iter().map(u64::to_string).collect();
            writeln!(f, "first losses (run seeds): {}", seeds.join(", "))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use mineswept_meta::Ending;
    use mineswept_run::ladder::NO_HINTS;
    use mineswept_run::relics::SATCHEL_HINTS;
    use mineswept_run::{BASE_MAX_HEALTH, Event, MAX_LEVEL, STARTING_HINTS, Stock};

    use super::*;

    #[test]
    fn solver_runs_end_won_or_lost() {
        for path in PathKind::ALL {
            for seed in 0..15 {
                let record = play_run(seed, AgentKind::Solver, path, RunOptions::default());
                assert!(
                    matches!(record.outcome, RunOutcome::Won | RunOutcome::Lost),
                    "{path} seed {seed}: {:?}",
                    record.outcome
                );
            }
        }
    }

    #[test]
    fn same_run_twice() {
        for agent in AgentKind::ALL {
            for path in PathKind::ALL {
                for seed in 0..5 {
                    assert_eq!(
                        play_run(seed, agent, path, RunOptions::default()),
                        play_run(seed, agent, path, RunOptions::default()),
                        "{agent} {path} {seed}"
                    );
                }
            }
        }
    }

    /// The shop rules for one purchase, as `Run` applies them, with the
    /// rejection.
    fn shop_rules(
        health: u8,
        gold: u32,
        stock: Stock,
    ) -> impl Fn(ShopItem) -> Result<(), RunRejection> {
        move |item| {
            if stock.left(item) == 0 {
                Err(RunRejection::SoldOut)
            } else if item == ShopItem::Heal && health >= BASE_MAX_HEALTH {
                Err(RunRejection::FullHealth)
            } else if gold < item.price() {
                Err(RunRejection::NotEnoughGold)
            } else {
                Ok(())
            }
        }
    }

    /// The shop rules for one purchase, as `Run` applies them.
    fn shop_model(health: u8, gold: u32, stock: Stock) -> impl Fn(ShopItem) -> bool {
        let rules = shop_rules(health, gold, stock);
        move |item| rules(item).is_ok()
    }

    /// Buys what `options` wants until nothing more can be bought, and
    /// returns the purchases, the gold left and whether the agent leaves
    /// wanting.
    fn shop_visit(
        mut health: u8,
        mut gold: u32,
        mut stock: Stock,
        options: RunOptions,
    ) -> (Vec<ShopItem>, u32, bool) {
        let mut bought = Vec::new();
        while let Some(item) = next_purchase(shop_model(health, gold, stock), options) {
            bought.push(item);
            gold -= item.price();
            match item {
                ShopItem::Hint => stock.hints -= 1,
                ShopItem::Heal => {
                    stock.heals -= 1;
                    health = BASE_MAX_HEALTH;
                }
                ShopItem::Relic => stock.relics -= 1,
            }
        }
        let wanting = left_wanting(shop_rules(health, gold, stock), options);
        (bought, gold, wanting)
    }

    #[test]
    fn skipping_an_item() {
        let skip_heal = RunOptions {
            hints: true,
            skip: Skip::NONE.with(ShopItem::Heal),
            first: None,
            setup: RunSetup::DEFAULT,
        };
        let (bought, gold, _) = shop_visit(2, 40, Stock::FULL, skip_heal);
        assert_eq!(bought, [ShopItem::Hint, ShopItem::Hint]);
        assert_eq!(gold, 10);
        // Skipping everything buys nothing.
        let all = RunOptions {
            hints: true,
            skip: Skip::NONE
                .with(ShopItem::Hint)
                .with(ShopItem::Heal)
                .with(ShopItem::Relic),
            first: None,
            setup: RunSetup::DEFAULT,
        };
        let stock = Stock::with_relic(Some(Relic::Heart));
        assert_eq!(shop_visit(2, 500, stock, all), (vec![], 500, false));
    }

    #[test]
    fn buying_an_item_first() {
        let relic_first = RunOptions {
            first: Some(ShopItem::Relic),
            ..RunOptions::with_hints()
        };
        let stock = Stock::with_relic(Some(Relic::Heart));
        let (bought, gold, _) = shop_visit(3, 45, stock, relic_first);
        assert_eq!(bought, [ShopItem::Relic, ShopItem::Hint]);
        assert_eq!(gold, 0);
        // A skipped item is never bought, first or not.
        let skipped = RunOptions {
            skip: Skip::NONE.with(ShopItem::Relic),
            ..relic_first
        };
        let (bought, _, _) = shop_visit(3, 45, stock, skipped);
        assert_eq!(bought, [ShopItem::Hint, ShopItem::Hint]);
    }

    #[test]
    fn leaving_wanting() {
        let stock = Stock::with_relic(Some(Relic::Compass));
        let (bought, gold, wanting) = shop_visit(3, 30, stock, RunOptions::with_hints());
        assert_eq!(bought, [ShopItem::Hint, ShopItem::Hint]);
        assert_eq!(gold, 0);
        assert!(wanting, "the relic was out of reach");
        // A skipped relic is not wanted.
        let skip_relic = RunOptions {
            hints: true,
            skip: Skip::NONE.with(ShopItem::Relic),
            first: None,
            setup: RunSetup::DEFAULT,
        };
        assert!(!shop_visit(3, 30, stock, skip_relic).2);
        // Healing at full health, and charges with hints off, are not
        // wanted; healing while hurt is.
        assert!(!shop_visit(3, 0, Stock::FULL, RunOptions::default()).2);
        assert!(shop_visit(2, 0, Stock::FULL, RunOptions::default()).2);
    }

    #[test]
    fn skipped_items_are_never_bought() {
        let options = RunOptions {
            hints: true,
            skip: Skip::NONE.with(ShopItem::Hint).with(ShopItem::Heal),
            first: None,
            setup: RunSetup::DEFAULT,
        };
        let mut visits = 0;
        for seed in 0..30 {
            let record = play_run(seed, AgentKind::Solver, PathKind::Cautious, options);
            assert_eq!((record.hints_bought, record.heals_bought), (0, 0));
            let (run, _) = Run::replay(seed, &record.actions).unwrap();
            assert_eq!(run.view().health(), record.health);
            visits += record.shop_visits;
            assert!(record.shop_buys <= record.shop_visits);
            assert!(record.shop_wanting <= record.shop_visits);
        }
        assert!(visits > 0);
    }

    #[test]
    fn floors_cleared_add_up() {
        let report = run_runs(
            AgentKind::Solver,
            PathKind::Cautious,
            RunOptions::default(),
            60,
            2,
        );
        let lost: u64 = report
            .ended_on
            .iter()
            .zip(0_u64..)
            .map(|(&runs, floor)| floor * u64::from(runs))
            .sum();
        let won = u64::from(report.won) * u64::try_from(RUN_FLOORS).unwrap();
        assert_eq!(report.floors_cleared, won + lost);
        let won_run = RunRecord {
            outcome: RunOutcome::Won,
            floor: BOSS_FLOOR,
            ..play_run(
                0,
                AgentKind::Solver,
                PathKind::Cautious,
                RunOptions::default(),
            )
        };
        assert_eq!(won_run.floors_cleared(), RUN_FLOORS);
    }

    /// Runs that reach the boss's mark play the solver's mark, whatever
    /// the agent, and none is abandoned.
    #[test]
    fn through_the_boss_room() {
        let mut marked = 0;
        for seed in 0..200 {
            let record = play_run(
                seed,
                AgentKind::Random,
                PathKind::Random,
                RunOptions::default(),
            );
            assert!(
                !matches!(record.outcome, RunOutcome::Abandoned(_)),
                "seed {seed}: {:?}",
                record.outcome
            );
            if let Some(RunAction::Board(Action::MarkBoss(_))) = record.actions.last() {
                marked += 1;
                assert!(
                    matches!(record.boss, BossEnding::Beaten | BossEnding::WrongMark),
                    "seed {seed}"
                );
            }
        }
        // The random agent never reaches the mark: the fallible agent with
        // hints does, and plays the solver's mark without spending a hint.
        let mut fallible = 0;
        for seed in 0..400 {
            let record = play_run(
                seed,
                AgentKind::Fallible,
                PathKind::Cautious,
                RunOptions::with_hints(),
            );
            let Some((RunAction::Board(Action::MarkBoss(_)), before)) = record.actions.split_last()
            else {
                continue;
            };
            assert_ne!(before.last(), Some(&RunAction::Hint), "seed {seed}");
            assert!(
                matches!(record.boss, BossEnding::Beaten | BossEnding::WrongMark),
                "seed {seed}"
            );
            fallible += 1;
            if fallible == 3 {
                break;
            }
        }
        assert_eq!(fallible, 3, "random {marked}");
    }

    #[test]
    fn boss_lines_add_up() {
        let report = run_runs(
            AgentKind::Solver,
            PathKind::Cautious,
            RunOptions::default(),
            300,
            0,
        );
        assert_eq!(report.boss_beaten, report.won);
        // Every run that reached the boss beat it or ended there; those
        // that ended there were lost in one of three ways, or abandoned.
        let ended_at_boss = report.ended_on[BOSS_FLOOR];
        assert_eq!(report.boss_reached, report.boss_beaten + ended_at_boss);
        assert!(
            report.boss_revealed + report.boss_wrong_marks + report.boss_health <= ended_at_boss
        );
        assert_eq!(report.boss_wrong_marks, 0);
        assert!(report.boss_reached > 0);
        assert!(report.to_string().contains("boss reached "), "{report}");
    }

    #[test]
    fn charges_first_then_healing() {
        let (mut health, mut gold, mut stock) = (2, 50, Stock::FULL);
        let mut bought = Vec::new();
        while let Some(item) =
            next_purchase(shop_model(health, gold, stock), RunOptions::with_hints())
        {
            bought.push(item);
            gold -= item.price();
            match item {
                ShopItem::Hint => stock.hints -= 1,
                ShopItem::Heal => {
                    stock.heals -= 1;
                    health = BASE_MAX_HEALTH;
                }
                ShopItem::Relic => stock.relics -= 1,
            }
        }
        assert_eq!(bought, [ShopItem::Hint, ShopItem::Hint, ShopItem::Heal]);
        assert_eq!(gold, 0);
        // 40 gold: two charges, and 10 gold is too little for healing.
        assert_eq!(
            shop_visit(2, 40, Stock::FULL, RunOptions::with_hints()),
            (vec![ShopItem::Hint, ShopItem::Hint], 10, true)
        );
        // With hints off, no charges: healing first.
        assert_eq!(
            shop_visit(2, 40, Stock::FULL, RunOptions::default()),
            (vec![ShopItem::Heal], 20, false)
        );
        // With hints off, no charges; at full health, no healing.
        assert_eq!(
            next_purchase(shop_model(3, 100, Stock::FULL), RunOptions::default()),
            None
        );
        assert_eq!(
            next_purchase(shop_model(3, 100, Stock::FULL), RunOptions::with_hints()),
            Some(ShopItem::Hint)
        );
    }

    /// Simulated runs rest when hurt, never at full health, and always open
    /// treasure; in events they take the first option they can, paying
    /// health only at full health; then they move on. None is abandoned in
    /// an encounter room.
    #[test]
    fn simulated_runs_meet_encounters() {
        let (mut rested, mut passed, mut opened, mut chose) = (0, 0, 0, 0);
        for seed in 0..60 {
            let record = play_run(
                seed,
                AgentKind::Solver,
                PathKind::Random,
                RunOptions::default(),
            );
            assert!(
                !matches!(record.outcome, RunOutcome::Abandoned(_)),
                "seed {seed}: {:?}",
                record.outcome
            );
            let mut run = Run::new(seed);
            for (i, &action) in record.actions.iter().enumerate() {
                if let Some(encounter) = run.view().encounter() {
                    let view = run.view();
                    let hurt = view.health() < view.max_health();
                    match (encounter, hurt) {
                        (Encounter::Treasure, _) | (Encounter::Rest, true) => {
                            assert_eq!(action, RunAction::Choose(0), "seed {seed} action {i}");
                            rested += u32::from(encounter == Encounter::Rest);
                            opened += u32::from(encounter == Encounter::Treasure);
                        }
                        (Encounter::Rest, false) => {
                            assert!(matches!(action, RunAction::Enter(_)), "seed {seed}");
                            passed += 1;
                        }
                        (Encounter::Event(_), _) => {
                            let expected = encounter_choice(
                                encounter.options(),
                                |i| view.can_choose(i).is_ok(),
                                !hurt,
                            );
                            match expected {
                                Some(index) => {
                                    assert_eq!(action, RunAction::Choose(index), "seed {seed}");
                                    chose += 1;
                                }
                                None => assert!(matches!(action, RunAction::Enter(_))),
                            }
                        }
                        (Encounter::Puzzle, _) => unreachable!("a puzzle opens no encounter"),
                    }
                }
                run.apply(action).unwrap();
            }
        }
        assert!(
            rested > 0 && passed > 0 && opened > 0 && chose > 0,
            "{rested} {passed} {opened} {chose}"
        );
    }

    #[test]
    fn paying_health_only_at_full_health() {
        let options = Encounter::Event(Event::Prospector).options();
        assert_eq!(encounter_choice(options, |_| true, true), Some(0));
        assert_eq!(encounter_choice(options, |_| true, false), None);
    }

    #[test]
    fn first_option_it_can_take() {
        // With 10 gold and 2 hint charges, a Sapper's lessons (20 gold)
        // are refused, so the simulated player sells notes.
        let options = Encounter::Event(Event::Sapper).options();
        assert_eq!(encounter_choice(options, |i| i == 1, true), Some(1));
        assert_eq!(encounter_choice(options, |_| false, true), None);
    }

    #[test]
    fn event_health_is_no_mine_hit() {
        // A Prospector's health cost counts as an event choice, never a
        // mine hit.
        let mut record = RunRecord::new(0, RunSetup::DEFAULT);
        let option = Encounter::Event(Event::Prospector).options()[0];
        let mut bought = false;
        for event in [
            RunEvent::EncounterChosen { index: 0, option },
            RunEvent::HealthLost { health: 2 },
            RunEvent::GoldGained {
                amount: 45,
                total: 45,
            },
        ] {
            record.count(&event, &mut bought, None);
        }
        assert_eq!(record.mines_hit, 0);
        assert_eq!(record.event_choices, 1);
        assert_eq!(record.event_gold, 45);
        assert_eq!(record.treasure_gold, 0);
    }

    #[test]
    fn failed_puzzle_is_no_mine_hit() {
        let mut record = RunRecord::new(0, RunSetup::DEFAULT);
        let mut bought = false;
        let room = MapPos::new(1, 0);
        let reward = Gain::Gold(40);
        record.count(
            &RunEvent::PuzzleOpened {
                reward,
                relic: None,
            },
            &mut bought,
            None,
        );
        let pos = mineswept_core::Pos::new(1, 1);
        for event in [
            RunEvent::Board(GameEvent::MineHit { pos }),
            RunEvent::PuzzleAnswered { pos, solved: false },
            RunEvent::RoomCleared { room },
        ] {
            record.count(&event, &mut bought, Some(reward));
        }
        assert_eq!((record.mines_hit, record.puzzles), (0, 1));
        assert_eq!((record.puzzles_solved, record.puzzle_gold), (0, 0));
    }

    /// The solver agent proves a tile safe in every puzzle, so it solves
    /// them all; hints are never spent in one; and runs through puzzles
    /// replay.
    #[test]
    fn solver_solves_every_puzzle() {
        let (mut puzzles, mut hinted) = (0, 0);
        for seed in 0..60 {
            let record = play_run(
                seed,
                AgentKind::Solver,
                PathKind::Random,
                RunOptions::with_hints(),
            );
            assert_eq!(record.puzzles_solved, record.puzzles, "seed {seed}");
            puzzles += record.puzzles;
            let mut run = Run::new(seed);
            for &action in &record.actions {
                let open = run.view().puzzle().is_some_and(|p| p.answer.is_none());
                assert!(!(open && action == RunAction::Hint), "seed {seed}");
                hinted += u32::from(action == RunAction::Hint);
                run.apply(action).unwrap();
            }
            assert_eq!(run.view().health(), record.health);
        }
        assert!(
            puzzles > 0 && hinted > 0,
            "{puzzles} puzzles, {hinted} hints"
        );
    }

    #[test]
    fn puzzles_counted() {
        let report = run_runs(
            AgentKind::Solver,
            PathKind::Random,
            RunOptions::default(),
            300,
            0,
        );
        let puzzles = report.mean_puzzles();
        assert!(
            puzzles > 0.0 && puzzles <= report.mean_encounters(),
            "{puzzles}"
        );
        assert_eq!(report.puzzles_solved, report.puzzles);
        let text = report.to_string();
        assert!(text.contains("puzzles per run"), "{text}");
        assert!(text.contains("puzzles solved per run"), "{text}");
    }

    /// Runs with a setup gain only pooled relics, place only pooled events,
    /// and replay from their seed and setup.
    #[test]
    fn setup_runs_stay_in_their_pools() {
        let relics = [Relic::Heart, Relic::Purse, Relic::Satchel, Relic::Charm];
        let events = [Event::Herbalist, Event::Prospector, Event::Tinker];
        let setup = RunSetup {
            relics: relics.into_iter().collect(),
            events: events.into_iter().collect(),
            loadout: Loadout::Hoarder,
            level: 0,
        };
        let options = RunOptions {
            setup,
            ..RunOptions::default()
        };
        let mut gained = 0;
        for seed in 0..40 {
            let record = play_run(seed, AgentKind::Solver, PathKind::Cautious, options);
            let (run, _) = Run::replay_with(seed, setup, &record.actions).unwrap();
            assert_eq!(run.view().setup(), setup);
            assert!(
                run.view()
                    .relics()
                    .iter()
                    .all(|relic| relics.contains(relic))
            );
            gained += run.view().relics().len();
            for floor in 0..mineswept_run::FLOOR_COUNT {
                for column in 0..MAP_WIDTH {
                    if let mineswept_run::MapTile::Entered {
                        kind: RoomKind::Encounter(Encounter::Event(event)),
                        ..
                    } = run.view().map().tile(MapPos::new(floor, column))
                    {
                        assert!(events.contains(&event), "seed {seed}: {event:?}");
                    }
                }
            }
        }
        assert!(gained > 0);
    }

    #[test]
    fn profile_recorded() {
        let report = run_runs(
            AgentKind::Solver,
            PathKind::Cautious,
            RunOptions::default(),
            300,
            0,
        );
        let profile = &report.profile;
        assert_eq!(profile.runs, 300);
        assert_eq!(profile.wins, u64::from(report.won));
        let level = profile.levels[&0];
        assert_eq!((level.runs, level.wins), (profile.runs, profile.wins));
        assert_eq!(profile.levels.len(), 1);
        // Elites cleared, not entered: a run can end in an elite room.
        assert!(
            profile.elites > 0 && profile.elites <= report.elites,
            "{}",
            profile.elites
        );
        assert_eq!(profile.puzzles, report.puzzles_solved);
        assert!(report.won > 0);
        // Floor 7: won runs beat the boss.
        assert_eq!(level.best_floor, 7);
    }

    #[test]
    fn summaries_match_runs() {
        for seed in 0..30 {
            let record = play_run(
                seed,
                AgentKind::Rules,
                PathKind::Random,
                RunOptions::default(),
            );
            let summary = record.summary;
            assert_eq!(usize::from(summary.floor), record.floor + 1, "seed {seed}");
            let ending = match record.outcome {
                RunOutcome::Won => Ending::Won,
                RunOutcome::Lost => Ending::Lost,
                RunOutcome::Abandoned(_) => Ending::Abandoned,
            };
            assert_eq!(summary.ending, ending, "seed {seed}");
            assert_eq!(summary.puzzles, record.puzzles_solved, "seed {seed}");
            assert!(summary.elites <= record.elites, "seed {seed}");
        }
    }

    #[test]
    fn encounters_counted() {
        let report = run_runs(
            AgentKind::Rules,
            PathKind::Random,
            RunOptions::default(),
            300,
            0,
        );
        let encounters = report.mean_encounters();
        assert!(encounters > 0.0 && encounters <= 4.0, "{encounters}");
        assert!(report.mean_rests() <= encounters);
        let events = report.mean_events();
        assert!(events > 0.0 && events <= encounters, "{events}");
        assert!(report.mean_event_choices() <= events);
        let text = report.to_string();
        assert!(text.contains("events per run"), "{text}");
        assert!(text.contains("event choices per run"), "{text}");
        assert!(text.contains("encounters per run"), "{text}");
        assert!(text.contains("treasure gold per run"), "{text}");
    }

    #[test]
    fn simulated_runs_shop_and_replay() {
        let (mut heals, mut charges) = (0, 0);
        for seed in 0..30 {
            for hints in [false, true] {
                let options = RunOptions {
                    hints,
                    skip: Skip::NONE,
                    first: None,
                    setup: RunSetup::DEFAULT,
                };
                let record = play_run(seed, AgentKind::Solver, PathKind::Cautious, options);
                let (run, events) = Run::replay(seed, &record.actions).unwrap();
                assert_eq!(run.view().health(), record.health);
                assert_eq!(
                    run.view().gold(),
                    record.gold_earned
                        + record.treasure_gold
                        + record.event_gold
                        + record.puzzle_gold
                        - record.gold_spent
                        - record.event_gold_spent
                );
                let bought = |item| {
                    events
                        .iter()
                        .filter(|e| matches!(e, RunEvent::Bought { item: i, .. } if *i == item))
                        .count()
                };
                assert_eq!(bought(ShopItem::Heal), record.heals_bought as usize);
                assert_eq!(bought(ShopItem::Hint), record.hints_bought as usize);
                assert_eq!(run.view().relics().len(), record.relics as usize);
                if !hints {
                    assert_eq!(record.hints_bought, 0);
                }
                heals += record.heals_bought;
                charges += record.hints_bought;
            }
        }
        assert!(heals > 0 && charges > 0, "{heals} {charges}");
    }

    #[test]
    fn the_preferred_relic_is_taken() {
        assert_eq!(
            preferred(&[Relic::Satchel, Relic::Detector, Relic::Purse]),
            Some(Relic::Detector)
        );
        assert_eq!(preferred(&[]), None);
        let mut taken = 0;
        for seed in 0..40 {
            let record = play_run(
                seed,
                AgentKind::Solver,
                PathKind::Cautious,
                RunOptions::default(),
            );
            // Replay step by step, checking each take against its offer.
            let mut run = Run::new(seed);
            for &action in &record.actions {
                if let RunAction::TakeRelic(relic) = action {
                    assert_eq!(run.view().offer().and_then(preferred), Some(relic));
                    taken += 1;
                }
                let _ = run.apply(action);
            }
        }
        assert!(taken > 0);
    }

    #[test]
    fn charges_before_the_relic() {
        let stock = Stock::with_relic(Some(Relic::Compass));
        // 60 gold: two charges, then the relic.
        assert_eq!(
            shop_visit(3, 60, stock, RunOptions::with_hints()),
            (
                vec![ShopItem::Hint, ShopItem::Hint, ShopItem::Relic],
                0,
                false
            )
        );
        // Without hints, 45 gold buys the relic.
        assert_eq!(
            shop_visit(3, 45, stock, RunOptions::default()),
            (vec![ShopItem::Relic], 15, false)
        );
        // Hurt with 45 gold and hints off: healing comes first, then 25
        // gold buys no relic.
        assert_eq!(
            next_purchase(
                shop_model(2, 45, Stock::with_relic(Some(Relic::Heart))),
                RunOptions::default()
            ),
            Some(ShopItem::Heal)
        );
        assert_eq!(
            next_purchase(
                shop_model(3, 25, Stock::with_relic(Some(Relic::Heart))),
                RunOptions::default()
            ),
            None
        );
    }

    #[test]
    fn hints_replace_guesses() {
        let mut spent = 0;
        for seed in 0..30 {
            let without = play_run(
                seed,
                AgentKind::Rules,
                PathKind::Random,
                RunOptions::default(),
            );
            assert_eq!(without.hints_used, 0);
            assert!(!without.actions.contains(&RunAction::Hint));
            let (run, _) = Run::replay(seed, &without.actions).unwrap();
            let satchel = u8::from(run.view().relics().contains(&Relic::Satchel));
            assert_eq!(
                u32::from(run.view().hint_charges()),
                u32::from(STARTING_HINTS + satchel * SATCHEL_HINTS)
                    + without.event_hints_gained
                    + without.puzzle_hints
                    - without.event_hints_given
            );

            let with = play_run(
                seed,
                AgentKind::Rules,
                PathKind::Random,
                RunOptions::with_hints(),
            );
            assert_eq!(
                with,
                play_run(
                    seed,
                    AgentKind::Rules,
                    PathKind::Random,
                    RunOptions::with_hints()
                )
            );
            let (run, _) = Run::replay(seed, &with.actions).unwrap();
            assert_eq!(run.view().health(), with.health);
            assert_eq!(
                run.view().gold(),
                with.gold_earned + with.treasure_gold + with.event_gold + with.puzzle_gold
                    - with.gold_spent
                    - with.event_gold_spent
            );
            let hints = with
                .actions
                .iter()
                .filter(|&&a| a == RunAction::Hint)
                .count();
            assert_eq!(hints, usize::try_from(with.hints_used).unwrap());
            assert!(
                with.hints_used
                    <= u32::from(STARTING_HINTS + SATCHEL_HINTS)
                        + with.hints_bought
                        + with.event_hints_gained
                        + with.puzzle_hints
            );
            // A run that guessed at all spends its charges before guessing
            // unaided: the first guesses become hints.
            if without.guesses >= u32::from(STARTING_HINTS) {
                assert!(with.hints_used >= u32::from(STARTING_HINTS), "seed {seed}");
            }
            spent += with.hints_used;
        }
        assert!(spent > 0);
    }

    #[test]
    fn records_replay() {
        for agent in AgentKind::ALL {
            for seed in 0..10 {
                let record = play_run(seed, agent, PathKind::Random, RunOptions::default());
                let (run, _) = Run::replay(seed, &record.actions).unwrap();
                assert_eq!(run.view().health(), record.health);
                assert_eq!(run.view().floor(), record.floor);
                let won = run.view().status() == RunStatus::Won;
                assert_eq!(won, record.outcome == RunOutcome::Won, "{agent} {seed}");
            }
        }
    }

    #[test]
    fn cautious_takes_the_lowest_chance() {
        // A proven elite in column 1, a proven ordinary room in column 2.
        let chances = [0.3, 1.0, 0.0, 0.5, 0.2];
        assert_eq!(cautious_choice(&chances, 1..=3), Some(2));
        // Ties: nearest the middle, then the lower column.
        let even = [0.5; MAP_WIDTH];
        assert_eq!(cautious_choice(&even, 1..=3), Some(2));
        assert_eq!(cautious_choice(&even, 0..=1), Some(1));
        let edges = [0.2, 0.9, 0.9, 0.9, 0.2];
        assert_eq!(cautious_choice(&edges, [0, 4].into_iter()), Some(0));
        assert_eq!(cautious_choice(&chances, std::iter::empty()), None);
    }

    /// At every room choice of many simulated runs, the cautious policy
    /// takes a reachable room with the lowest elite chance.
    #[test]
    fn cautious_follows_the_chances() {
        let mut choices = 0;
        for seed in 0..60 {
            let record = play_run(
                seed,
                AgentKind::Solver,
                PathKind::Random,
                RunOptions::default(),
            );
            let mut run = Run::new(seed);
            for &action in &record.actions {
                if matches!(action, RunAction::Enter(_)) {
                    let view = run.view();
                    let chances = elite_chances(view.map());
                    let reachable: Vec<usize> = view.map().reachable().map(|r| r.column).collect();
                    // No chances for the boss room: it is never an elite.
                    let chance = |c: usize| chances.get(c).copied().unwrap_or(0.0);
                    let lowest = reachable
                        .iter()
                        .map(|&c| chance(c))
                        .fold(f64::INFINITY, f64::min);
                    let choice = CautiousPath.choose(&view);
                    assert!(reachable.contains(&choice), "seed {seed}");
                    assert_eq!(chance(choice), lowest, "seed {seed}");
                    choices += 1;
                }
                run.apply(action).unwrap();
            }
        }
        assert!(choices > 100, "only {choices} choices");
    }

    #[test]
    fn random_reaches_every_column() {
        let run = Run::new(1);
        let mut seen = [false; MAP_WIDTH];
        for seed in 0..50 {
            seen[RandomPath::new(seed).choose(&run.view())] = true;
        }
        assert_eq!(seen, [false, true, true, true, false]);
    }

    #[test]
    fn batch_counts_add_up() {
        let report = run_runs(
            AgentKind::Rules,
            PathKind::Random,
            RunOptions::default(),
            300,
            7,
        );
        assert_eq!(report.won + report.lost + report.abandoned, 300);
        assert_eq!(
            report.ended_on.iter().sum::<u32>(),
            report.lost + report.abandoned
        );
        assert_eq!(report.abandoned, 0);
        assert!(report.first_losses.len() <= KEPT_LOSSES);
    }

    #[test]
    fn same_batch_twice() {
        let first = run_runs(
            AgentKind::Random,
            PathKind::Random,
            RunOptions::default(),
            100,
            3,
        );
        let second = run_runs(
            AgentKind::Random,
            PathKind::Random,
            RunOptions::default(),
            100,
            3,
        );
        assert_eq!(first, second);
        assert_eq!(first.to_string(), second.to_string());
    }

    /// The fewest floors cleared that each purchase of `item` must add, on
    /// average, for it to pay: 0.05, but 0.04 for healing, a steady but
    /// small benefit.
    fn pays(item: ShopItem) -> f64 {
        if item == ShopItem::Heal { 0.04 } else { 0.05 }
    }

    /// The economy targets (the `run` spec's "Economy targets"), on base
    /// seeds 0, 1 and 2: run in release with
    /// `cargo test --release -p mineswept-sim -- --ignored economy`.
    #[test]
    #[ignore = "plays 36,000 runs: release builds only"]
    fn economy() {
        let failures: Vec<String> = [0, 1, 2]
            .into_iter()
            .flat_map(|base_seed| {
                economy_misses(base_seed)
                    .into_iter()
                    .map(move |miss| format!("base seed {base_seed}: {miss}"))
            })
            .collect();
        assert!(failures.is_empty(), "{}", failures.join("; "));
    }

    /// The economy targets missed on 2,000 runs from `base_seed`, printing
    /// each measure.
    fn economy_misses(base_seed: u64) -> Vec<String> {
        let fallible = |skip, first| {
            run_runs(
                AgentKind::Fallible,
                PathKind::Cautious,
                RunOptions {
                    hints: true,
                    skip,
                    first,
                    setup: RunSetup::DEFAULT,
                },
                2_000,
                base_seed,
            )
        };
        let all = fallible(Skip::NONE, None);
        println!("{all}");
        let mut failures = Vec::new();
        for item in ShopItem::ALL {
            // Measured on forced buys: runs that buy the item first whenever
            // they can, against runs that never do. Healing and the relic
            // are measured without hint charges, so their gold is not
            // taken from charges.
            let base = if item == ShopItem::Hint {
                Skip::NONE
            } else {
                Skip::NONE.with(ShopItem::Hint)
            };
            let first = fallible(base, Some(item));
            let without = fallible(base.with(item), None);
            let gain = first.mean_floors_cleared() - without.mean_floors_cleared();
            let bought = first.mean_bought(item);
            let each = if bought > 0.0 { gain / bought } else { 0.0 };
            println!(
                "seed {base_seed} buying {}: {gain:+.3} floors per run, {bought:.2} bought per run, {each:+.3} floors each",
                item_name(item)
            );
            if gain <= 0.0 || each < pays(item) {
                failures.push(format!(
                    "buying {} gains {each:+.3} floors each",
                    item_name(item)
                ));
            }
        }
        let solver = |path| {
            run_runs(
                AgentKind::Solver,
                path,
                RunOptions::default(),
                2_000,
                base_seed,
            )
        };
        let gap = solver(PathKind::Cautious).win_rate() - solver(PathKind::Random).win_rate();
        println!(
            "seed {base_seed} scouting: cautious wins {:+.1} points over random",
            gap * 100.0
        );
        if gap < 0.20 {
            failures.push(format!(
                "cautious paths win only {:.1} points more",
                gap * 100.0
            ));
        }
        let (buying, wanting) = (all.buying_share(), all.wanting_share());
        println!(
            "seed {base_seed} shops: {:.1}% of visits buy, {:.1}% leave wanting",
            buying * 100.0,
            wanting * 100.0
        );
        if buying < 0.60 || wanting < 0.50 {
            failures.push(format!(
                "{:.1}% of visits buy and {:.1}% leave wanting",
                buying * 100.0,
                wanting * 100.0
            ));
        }
        failures
    }

    /// The difficulty target, the boss included: run in release with
    /// `cargo test --release -p mineswept-sim -- --ignored difficulty`.
    #[test]
    #[ignore = "plays 4,000 runs: release builds only"]
    fn difficulty() {
        let solver = run_runs(
            AgentKind::Solver,
            PathKind::Cautious,
            RunOptions::default(),
            2_000,
            0,
        );
        let rules = run_runs(
            AgentKind::Rules,
            PathKind::Random,
            RunOptions::default(),
            2_000,
            0,
        );
        println!("{solver}\n{rules}");
        let rate = solver.win_rate();
        assert!((0.45..=0.55).contains(&rate), "solver wins {rate}");
        // The boss is beatable: at least 80% of the runs that reach it win,
        // and the solver never marks wrong.
        let beaten = f64::from(solver.boss_beaten) / f64::from(solver.boss_reached.max(1));
        assert!(beaten >= 0.8, "the boss is beaten in {beaten} of its runs");
        assert_eq!(solver.boss_wrong_marks, 0);
        // Floors 1 to 4 are 0 to 3.
        assert!(
            rules.ended_before(4) > 0.5,
            "rules end early in {}",
            rules.ended_before(4)
        );
    }

    /// Loadouts are sidegrades: with the solver and cautious paths over
    /// 2,000 runs, Scout and Hoarder each win within 5 points of Standard.
    /// Run in release with
    /// `cargo test --release -p mineswept-sim -- --ignored loadouts_balanced`.
    #[test]
    #[ignore = "plays 6,000 runs: release builds only"]
    fn loadouts_balanced() {
        let rate = |loadout| {
            let options = RunOptions {
                setup: RunSetup::with_loadout(loadout),
                ..RunOptions::default()
            };
            let report = run_runs(AgentKind::Solver, PathKind::Cautious, options, 2_000, 0);
            let (low, high) = report.win_interval();
            println!(
                "{:<8} wins {:.1}% (95% CI {:.1}% to {:.1}%)",
                loadout.name(),
                report.win_rate() * 100.0,
                low * 100.0,
                high * 100.0
            );
            report.win_rate()
        };
        let standard = rate(Loadout::Standard);
        let misses: Vec<String> = [Loadout::Scout, Loadout::Hoarder]
            .into_iter()
            .filter_map(|loadout| {
                let gap = (rate(loadout) - standard) * 100.0;
                (gap.abs() > 5.0).then(|| format!("{} is {gap:+.1} points", loadout.name()))
            })
            .collect();
        assert!(misses.is_empty(), "{}", misses.join("; "));
    }

    /// Each ladder level is at least as hard as the one below: over 2,000
    /// runs at each level with the solver and cautious paths, no level wins
    /// more often than the one below, levels 1, 2, 3 and 5 win less (the
    /// solver never spends hints, so it can't feel level 4's), and level 5
    /// still wins at least 5%. Run in release with
    /// `cargo test --release -p mineswept-sim -- --ignored ladder`.
    #[test]
    #[ignore = "plays 12,000 runs: release builds only"]
    fn ladder() {
        let rates: Vec<f64> = (0..=MAX_LEVEL)
            .map(|level| {
                let options = RunOptions {
                    setup: RunSetup::DEFAULT.at_level(level),
                    ..RunOptions::default()
                };
                let report = run_runs(AgentKind::Solver, PathKind::Cautious, options, 2_000, 0);
                let (low, high) = report.win_interval();
                println!(
                    "level {level} wins {:.1}% (95% CI {:.1}% to {:.1}%)",
                    report.win_rate() * 100.0,
                    low * 100.0,
                    high * 100.0
                );
                report.win_rate()
            })
            .collect();
        let mut misses = Vec::new();
        for level in 1..=usize::from(MAX_LEVEL) {
            let (below, here) = (rates[level - 1], rates[level]);
            let must_fall = level != usize::from(NO_HINTS);
            if here > below || (must_fall && here >= below) {
                misses.push(format!("level {level} is not below level {}", level - 1));
            }
        }
        if rates[usize::from(MAX_LEVEL)] < 0.05 {
            misses.push("level 5 wins under 5%".to_owned());
        }
        assert!(misses.is_empty(), "{}", misses.join("; "));
    }

    /// Reading the map pays: with scouted danger numbers, cautious paths
    /// enter at most three quarters as many elites as random ones. Run in
    /// release with `cargo test --release -p mineswept-sim -- --ignored scouting_pays`.
    #[test]
    #[ignore = "plays 4,000 runs: release builds only"]
    fn scouting_pays() {
        let cautious = run_runs(
            AgentKind::Solver,
            PathKind::Cautious,
            RunOptions::default(),
            2_000,
            0,
        );
        let random = run_runs(
            AgentKind::Solver,
            PathKind::Random,
            RunOptions::default(),
            2_000,
            0,
        );
        println!("{cautious}\n{random}");
        let (c, r) = (cautious.mean_elites(), random.mean_elites());
        assert!(
            c <= 0.75 * r,
            "cautious {c:.2} against random {r:.2} elites per run"
        );
    }

    #[test]
    fn solver_beats_rules() {
        let solver = run_runs(
            AgentKind::Solver,
            PathKind::Cautious,
            RunOptions::default(),
            40,
            11,
        );
        let rules = run_runs(
            AgentKind::Rules,
            PathKind::Cautious,
            RunOptions::default(),
            40,
            11,
        );
        assert!(solver.won > rules.won, "solver {solver}\nrules {rules}");
    }
}
