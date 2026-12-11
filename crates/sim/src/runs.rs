//! Playing whole runs: a board agent plays each room, and a path policy
//! chooses the next room on the map.

use std::fmt;

use mineswept_core::{Action, BoardConfig, BoardStatus, GameEvent, GameRng, TileView};
use mineswept_run::{
    FLOOR_COUNT, MAP_WIDTH, MapPos, Relic, RoomKind, Run, RunAction, RunEvent, RunRejection,
    RunStatus, RunView, ShopItem, elite_chances,
};
use mineswept_solver::{HintKind, hint};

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
/// go to the column nearest the middle, then to the lower column.
fn cautious_choice(chances: &[f64], reachable: impl Iterator<Item = usize>) -> Option<usize> {
    let middle = MAP_WIDTH / 2;
    reachable.min_by(|&a, &b| {
        chances[a]
            .total_cmp(&chances[b])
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

/// Everything about one simulated run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRecord {
    /// The run's seed.
    pub seed: u64,
    /// Every action played, in order. A refused action is the last one.
    pub actions: Vec<RunAction>,
    /// How the run ended.
    pub outcome: RunOutcome,
    /// The floor the run ended on, 0-based.
    pub floor: usize,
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

/// What the agent buys next in an open shop, given whether it may buy each
/// item now: healing first, then the relic, then hint charges when `hints`
/// is on.
fn next_purchase(can_buy: impl Fn(ShopItem) -> bool, hints: bool) -> Option<ShopItem> {
    if can_buy(ShopItem::Heal) {
        Some(ShopItem::Heal)
    } else if can_buy(ShopItem::Relic) {
        Some(ShopItem::Relic)
    } else if hints && can_buy(ShopItem::Hint) {
        Some(ShopItem::Hint)
    } else {
        None
    }
}

/// The board action to play for an agent's `action`. Agents may choose to
/// reveal a tile Detector flagged, which the board refuses: the flag is
/// removed first, and the agent asks again on its next move.
fn unflag_first(run: &Run, action: Action) -> Action {
    match action {
        Action::Reveal(pos) if run.view().board().tile(pos) == Some(TileView::Flagged) => {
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

/// The current board's size and mine count.
fn board_config(run: &Run) -> BoardConfig {
    let board = run.view().board();
    BoardConfig::new(board.width(), board.height(), board.mine_count())
}

/// Plays the run with `seed` to the end: a fresh `agent` plays each room's
/// board, and a `path` policy chooses each next room.
///
/// With `hints`, whenever the agent's move would be a guess and a hint
/// charge is left, the charge is spent ([`RunAction::Hint`]) and the hint
/// is played instead: a safe or guessed tile revealed, or a wrong flag
/// removed. The agent isn't told; its next move reads the new view.
///
/// # Panics
///
/// Never in practice: a board in play always has a hint.
#[must_use]
pub fn play_run(seed: u64, agent: AgentKind, path: PathKind, hints: bool) -> RunRecord {
    let mut run = Run::new(seed);
    let mut policy = path.build(seed);
    let mut room_agent = agent.build(room_agent_seed(seed, 0));
    let mut room_actions = 0;
    let mut record = RunRecord {
        seed,
        actions: Vec::new(),
        outcome: RunOutcome::Won,
        floor: 0,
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
    };
    record.outcome = loop {
        match run.view().status() {
            RunStatus::Won => break RunOutcome::Won,
            RunStatus::Lost => break RunOutcome::Lost,
            RunStatus::InProgress => {}
        }
        let action = if run.view().board().status() == BoardStatus::Won {
            let view = run.view();
            if let Some(relic) = view.offer().and_then(preferred) {
                RunAction::TakeRelic(relic)
            } else {
                match next_purchase(|item| view.can_buy(item).is_ok(), hints) {
                    Some(item) => RunAction::Buy(item),
                    None => RunAction::Enter(policy.choose(&view)),
                }
            }
        } else {
            if room_actions >= action_limit(board_config(&run)) {
                break RunOutcome::Abandoned(RunAbandoned::ActionLimit);
            }
            room_actions += 1;
            let mv = room_agent.next_move(&run.view().board());
            if mv.guess && hints && run.view().hint_charges() > 0 {
                record.actions.push(RunAction::Hint);
                if let Err(rejection) = run.apply(RunAction::Hint) {
                    break RunOutcome::Abandoned(RunAbandoned::Refused {
                        action: RunAction::Hint,
                        rejection,
                    });
                }
                record.hints_used += 1;
                let shown = hint(run.view().board()).expect("a board in play has a hint");
                record.guesses += u32::from(matches!(shown.kind, HintKind::Guess { .. }));
                RunAction::Board(match shown.kind {
                    HintKind::WrongFlag => Action::ToggleFlag(shown.pos),
                    HintKind::Safe | HintKind::Guess { .. } => Action::Reveal(shown.pos),
                })
            } else {
                let action = unflag_first(&run, mv.action);
                // Removing a Detector flag is no guess: the agent picks the
                // tile again on its next move, and that reveal counts.
                record.guesses += u32::from(mv.guess && action == mv.action);
                RunAction::Board(action)
            }
        };
        record.actions.push(action);
        let events = match run.apply(action) {
            Ok(events) => events,
            Err(rejection) => {
                break RunOutcome::Abandoned(RunAbandoned::Refused { action, rejection });
            }
        };
        for event in events {
            match event {
                RunEvent::Board(GameEvent::MineHit { .. }) => record.mines_hit += 1,
                RunEvent::RoomEntered { room, kind, .. } => {
                    record.elites += u32::from(kind == RoomKind::Elite);
                    room_agent = agent.build(room_agent_seed(seed, room.floor));
                    room_actions = 0;
                }
                RunEvent::GoldEarned { amount, .. } => record.gold_earned += amount,
                RunEvent::Bought { item, .. } => {
                    record.gold_spent += item.price();
                    match item {
                        ShopItem::Hint => record.hints_bought += 1,
                        ShopItem::Heal => record.heals_bought += 1,
                        ShopItem::Relic => {}
                    }
                }
                RunEvent::RelicTaken { .. } => record.relics += 1,
                _ => {}
            }
        }
    };
    record.floor = run.view().floor();
    record.health = run.view().health();
    record
}

/// What happened over a batch of simulated runs.
#[derive(Debug, Clone, PartialEq)]
pub struct RunBatchReport {
    /// The board agent.
    pub agent: AgentKind,
    /// The path policy.
    pub path: PathKind,
    /// Whether the agent spent hint charges instead of guessing.
    pub hints: bool,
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
    /// For each floor, the runs lost or abandoned there.
    pub ended_on: [u32; FLOOR_COUNT],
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
    /// The seeds of the first [`KEPT_LOSSES`] lost runs, in play order.
    pub first_losses: Vec<u64>,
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

    /// The share of runs that ended (lost or abandoned) before `floor`,
    /// 0-based: those that never cleared a room on it.
    #[must_use]
    pub fn ended_before(&self, floor: usize) -> f64 {
        let ended: u32 = self.ended_on[..floor.min(FLOOR_COUNT)].iter().sum();
        f64::from(ended) / f64::from(self.runs.max(1))
    }
}

/// Plays `runs` runs with a board `agent` and a `path` policy, spending hint
/// charges instead of guessing when `hints` is set ([`play_run`]). Run `i`
/// uses the `i`-th value drawn from `GameRng::new(base_seed)` as its seed.
#[must_use]
pub fn run_runs(
    agent: AgentKind,
    path: PathKind,
    hints: bool,
    runs: u32,
    base_seed: u64,
) -> RunBatchReport {
    let mut seeds = GameRng::new(base_seed);
    let mut report = RunBatchReport {
        agent,
        path,
        hints,
        base_seed,
        runs,
        won: 0,
        lost: 0,
        abandoned: 0,
        ended_on: [0; FLOOR_COUNT],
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
        first_losses: Vec::new(),
    };
    for _ in 0..runs {
        let seed = seeds.next_u64();
        let record = play_run(seed, agent, path, hints);
        report.hints_used += u64::from(record.hints_used);
        report.gold_earned += u64::from(record.gold_earned);
        report.gold_spent += u64::from(record.gold_spent);
        report.hints_bought += u64::from(record.hints_bought);
        report.heals_bought += u64::from(record.heals_bought);
        report.relics += u64::from(record.relics);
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

fn percent(fraction: f64) -> String {
    format!("{:.1}%", fraction * 100.0)
}

impl fmt::Display for RunBatchReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (low, high) = self.win_interval();
        let hints = if self.hints { ", hints on" } else { "" };
        writeln!(
            f,
            "agent {}, path {}{hints}, {} runs, base seed {}",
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
        for floor in 1..=FLOOR_COUNT {
            write!(f, "{floor:>6}")?;
        }
        writeln!(f)?;
        write!(f, "runs              ")?;
        for ended in self.ended_on {
            write!(f, "{ended:>6}")?;
        }
        writeln!(f)?;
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
        if !self.first_losses.is_empty() {
            let seeds: Vec<String> = self.first_losses.iter().map(u64::to_string).collect();
            writeln!(f, "first losses (run seeds): {}", seeds.join(", "))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use mineswept_run::relics::SATCHEL_HINTS;
    use mineswept_run::{BASE_MAX_HEALTH, STARTING_HINTS, Stock};

    use super::*;

    #[test]
    fn solver_runs_end_won_or_lost() {
        for path in PathKind::ALL {
            for seed in 0..15 {
                let record = play_run(seed, AgentKind::Solver, path, false);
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
                        play_run(seed, agent, path, false),
                        play_run(seed, agent, path, false),
                        "{agent} {path} {seed}"
                    );
                }
            }
        }
    }

    /// The shop rules for one purchase, as `Run` applies them.
    fn shop_model(health: u8, gold: u32, stock: Stock) -> impl Fn(ShopItem) -> bool {
        move |item| {
            stock.left(item) > 0
                && !(item == ShopItem::Heal && health >= BASE_MAX_HEALTH)
                && gold >= item.price()
        }
    }

    #[test]
    fn healing_first_then_charges() {
        let (mut health, mut gold, mut stock) = (2, 40, Stock::FULL);
        let mut bought = Vec::new();
        while let Some(item) = next_purchase(shop_model(health, gold, stock), true) {
            bought.push(item);
            gold -= item.price();
            match item {
                ShopItem::Hint => stock.hints -= 1,
                ShopItem::Heal => {
                    stock.heals -= 1;
                    health += 1;
                }
                ShopItem::Relic => stock.relics -= 1,
            }
        }
        assert_eq!(bought, [ShopItem::Heal, ShopItem::Hint]);
        assert_eq!(gold, 0);
        // With hints off, no charges; at full health, no healing.
        assert_eq!(next_purchase(shop_model(3, 100, Stock::FULL), false), None);
        assert_eq!(
            next_purchase(shop_model(3, 100, Stock::FULL), true),
            Some(ShopItem::Hint)
        );
    }

    #[test]
    fn simulated_runs_shop_and_replay() {
        let (mut heals, mut charges) = (0, 0);
        for seed in 0..30 {
            for hints in [false, true] {
                let record = play_run(seed, AgentKind::Solver, PathKind::Cautious, hints);
                let (run, events) = Run::replay(seed, &record.actions).unwrap();
                assert_eq!(run.view().health(), record.health);
                assert_eq!(run.view().gold(), record.gold_earned - record.gold_spent);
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
            let record = play_run(seed, AgentKind::Solver, PathKind::Cautious, false);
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
    fn the_relic_before_charges() {
        let stock = Stock::with_relic(Some(Relic::Compass));
        assert_eq!(
            next_purchase(shop_model(3, 65, stock), true),
            Some(ShopItem::Relic)
        );
        // 15 gold left: one charge.
        let stock = Stock { relics: 0, ..stock };
        assert_eq!(
            next_purchase(shop_model(3, 15, stock), true),
            Some(ShopItem::Hint)
        );
        // Hurt with 65 gold: healing comes first, then 40 gold buys no relic.
        assert_eq!(
            next_purchase(
                shop_model(2, 65, Stock::with_relic(Some(Relic::Heart))),
                true
            ),
            Some(ShopItem::Heal)
        );
        assert_eq!(
            next_purchase(
                shop_model(3, 40, Stock::with_relic(Some(Relic::Heart))),
                false
            ),
            None
        );
    }

    #[test]
    fn hints_replace_guesses() {
        let mut spent = 0;
        for seed in 0..30 {
            let without = play_run(seed, AgentKind::Rules, PathKind::Random, false);
            assert_eq!(without.hints_used, 0);
            assert!(!without.actions.contains(&RunAction::Hint));
            let (run, _) = Run::replay(seed, &without.actions).unwrap();
            let satchel = u8::from(run.view().relics().contains(&Relic::Satchel));
            assert_eq!(
                run.view().hint_charges(),
                STARTING_HINTS + satchel * SATCHEL_HINTS
            );

            let with = play_run(seed, AgentKind::Rules, PathKind::Random, true);
            assert_eq!(
                with,
                play_run(seed, AgentKind::Rules, PathKind::Random, true)
            );
            let (run, _) = Run::replay(seed, &with.actions).unwrap();
            assert_eq!(run.view().health(), with.health);
            assert_eq!(run.view().gold(), with.gold_earned - with.gold_spent);
            let hints = with
                .actions
                .iter()
                .filter(|&&a| a == RunAction::Hint)
                .count();
            assert_eq!(hints, usize::try_from(with.hints_used).unwrap());
            assert!(with.hints_used <= u32::from(STARTING_HINTS) + with.hints_bought);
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
                let record = play_run(seed, agent, PathKind::Random, false);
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
            let record = play_run(seed, AgentKind::Solver, PathKind::Random, false);
            let mut run = Run::new(seed);
            for &action in &record.actions {
                if matches!(action, RunAction::Enter(_)) {
                    let view = run.view();
                    let chances = elite_chances(view.map());
                    let reachable: Vec<usize> = view.map().reachable().map(|r| r.column).collect();
                    let lowest = reachable
                        .iter()
                        .map(|&c| chances[c])
                        .fold(f64::INFINITY, f64::min);
                    let choice = CautiousPath.choose(&view);
                    assert!(reachable.contains(&choice), "seed {seed}");
                    assert_eq!(chances[choice], lowest, "seed {seed}");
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
        let report = run_runs(AgentKind::Rules, PathKind::Random, false, 300, 7);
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
        let first = run_runs(AgentKind::Random, PathKind::Random, false, 100, 3);
        let second = run_runs(AgentKind::Random, PathKind::Random, false, 100, 3);
        assert_eq!(first, second);
        assert_eq!(first.to_string(), second.to_string());
    }

    /// The difficulty target: run in release with
    /// `cargo test --release -p mineswept-sim -- --ignored difficulty`.
    #[test]
    #[ignore = "plays 4,000 runs: release builds only"]
    fn difficulty() {
        let solver = run_runs(AgentKind::Solver, PathKind::Cautious, false, 2_000, 0);
        let rules = run_runs(AgentKind::Rules, PathKind::Random, false, 2_000, 0);
        println!("{solver}\n{rules}");
        let rate = solver.win_rate();
        assert!((0.45..=0.55).contains(&rate), "solver wins {rate}");
        // Floors 1 to 4 are 0 to 3.
        assert!(
            rules.ended_before(4) > 0.5,
            "rules end early in {}",
            rules.ended_before(4)
        );
    }

    /// Reading the map pays: with scouted danger numbers, cautious paths
    /// enter at most three quarters as many elites as random ones. Run in
    /// release with `cargo test --release -p mineswept-sim -- --ignored scouting_pays`.
    #[test]
    #[ignore = "plays 4,000 runs: release builds only"]
    fn scouting_pays() {
        let cautious = run_runs(AgentKind::Solver, PathKind::Cautious, false, 2_000, 0);
        let random = run_runs(AgentKind::Solver, PathKind::Random, false, 2_000, 0);
        println!("{cautious}\n{random}");
        let (c, r) = (cautious.mean_elites(), random.mean_elites());
        assert!(
            c <= 0.75 * r,
            "cautious {c:.2} against random {r:.2} elites per run"
        );
    }

    #[test]
    fn solver_beats_rules() {
        let solver = run_runs(AgentKind::Solver, PathKind::Cautious, false, 40, 11);
        let rules = run_runs(AgentKind::Rules, PathKind::Cautious, false, 40, 11);
        assert!(solver.won > rules.won, "solver {solver}\nrules {rules}");
    }
}
