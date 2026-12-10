# Design

## Context

**`mineswept-sim` today** plays single boards:
- **Agents:** `Agent::next_move(&BoardView) -> Move`, built by `AgentKind::build(seed)`. The agents are `random`, `rules` and `solver`.
- **Playing:** `play_boards` plays one board up to `action_limit(config)` actions.
- **Batches:** `run_batch` draws game seeds from `GameRng::new(base_seed)` and fills a `BatchReport` (with a Wilson interval). It is printed by the `run` subcommand of a small hand-written flag parser in `main.rs`.

**`mineswept-run` gives us:**
- `Run::new(seed)`, `apply(RunAction)` and `RunView` (health, floor, board, status, map);
- `MapView`, which exposes `tile`, `current`, `reachable`, `width` and `floors`;
- `Map::generate`: floor 0 has no elites; each later floor draws `1 + below(2)` elites, then picks that many columns uniformly (`partial_shuffle`);
- `FLOORS` and `elite_config` (`mines + max(1, mines / 4)`).

**Agents next to detonated mines:**
- The `solver` agent goes through `mineswept-solver`, which already reads detonated tiles as known mines (`run-core`).
- The `rules` agent's `single_number_move` counts only `Hidden` and `Flagged` neighbours, so it misreads numbers beside a detonated mine.
- The `random` agent only reveals `Hidden` tiles, so it's unaffected.

**Crates touched:**
- `crates/run`: elite chances, and the tuned constants.
- `crates/sim`: run play, path policies, run batches, the CLI, and the rules-agent fix. It gains a dependency on `mineswept-run`.
- `crates/app` has no code changes; the README is updated.
- Everything stays engine-free.

## Goals / Non-Goals

**Goals:**
- Fast, reproducible run statistics for any board agent and path policy.
- An exact elite-chance calculation from the player's view of the map.
- A floor table meeting the difficulty target, with the measurements recorded.

**Non-Goals:**
- Run replay files.
- Elite chances in the game.
- Making the difficulty check part of CI: it needs a release build and takes too long unoptimised.

## Decisions

### Elite chances: exact, by dynamic programming over floors (`crates/run`)

```rust
/// For each column of the next floor, its chance of being an elite. Empty on the last floor.
pub fn elite_chances(map: MapView<'_>) -> Vec<f64>;
```

**The generator's distribution:**
- Floor `f ≥ 1` gets 1 elite with probability ½ (then 5 columns, each with probability ⅕), or 2 elites with probability ½ (then 10 pairs, each with probability ¹⁄₁₀).
- So each of a floor's 15 possible layouts has a prior weight: 2 for a single elite, 1 for a pair (out of 20).
- Floors are independent.

**What the player has seen:**
- the kind of every room entered;
- the danger number of every room entered, which covers its own floor and the floors either side.

**Every constraint involves at most three neighbouring floors**, so:
- the unknown floors are 1 to `current + 1`;
- the DP walks floors bottom to top, with a state of (layout of floor `k−1`, layout of floor `k`), at most 15 × 15 states;
- moving to floor `k+1` checks every entered room on floor `k` against its danger number, and every entered room on `k+1` against its kind;
- floors above `current + 1` hold no entered rooms and no constraints, so they don't change the answer;
- the marginal chance of each column of floor `current + 1` is its share of the total weight.

**Cost:** at most 5 steps × 225 states × 15 transitions, so each call is cheap enough for every room choice of thousands of runs.

**Coupling to the generator:** the weights restate the generator's rules. The `Map::generate` doc points at this module, and a test checks the chances against counting over brute-force enumerated maps, so a change to the generator that isn't mirrored here fails.

**Alternatives:**
- Monte Carlo sampling. Rejected: the result wouldn't be exact, and it's slower.
- Brute force over all 15⁵ maps. Rejected: about 760k maps per call is too slow for batches, though it stays as the test reference.

### Run play in `crates/sim`

```rust
pub trait PathPolicy { fn choose(&mut self, run: &RunView<'_>) -> usize; }   // a column of the next floor
pub enum PathKind { Random, Cautious }  // build(seed) -> Box<dyn PathPolicy>, from_name, Display
pub struct RunRecord {
    pub seed: u64, pub actions: Vec<RunAction>, pub outcome: RunOutcome,
    pub floor: usize,            // the floor it ended on, 0-based
    pub health: u8, pub mines_hit: u32, pub elites: u32, pub guesses: u32,
}
pub enum RunOutcome { Won, Lost, Abandoned(Abandoned) }
pub fn play_run(seed: u64, agent: AgentKind, path: PathKind) -> RunRecord;
```

- **Board agents** are built fresh for each room, with `agent.build(seed ^ ROOM_AGENT_SALT.wrapping_mul(floor + 1))`. A room's agent choices then depend only on the run's seed and the floor. The solver agent's cache of proven tiles starts empty in each room.
- **Each room is played like `play_boards`**, through `run.apply(RunAction::Board(..))`, up to `action_limit(config)` actions. A refused action or the limit abandons the run.
- **Moving on:** once the room is cleared, the path policy's column is played as `RunAction::Enter`.
- **The random policy** uses `GameRng::new(seed ^ PATH_SALT)`.
- **The cautious policy** takes the reachable room with the lowest elite chance, breaking ties as the spec says.
- **The record keeps every `RunAction`,** so a test replays it with `Run::replay`.

### Run batches and the `runs` subcommand

- **`run_runs(agent, path, runs, base_seed) -> RunBatchReport`** mirrors `run_batch`: same seed drawing, the same `wilson_interval`, `KEPT_LOSSES` lost seeds, and a `Display` impl.
- **Its fields:** won, lost and abandoned; `ended_on: [u32; FLOOR_COUNT]` (the floors where lost and abandoned runs ended); the health total over wins; mines hit; elites; and guesses.
- **The CLI** adds `runs [--agent A] [--path random|cautious] [--runs N] [--seed S]`, with defaults `solver`, `cautious`, 1000 and 0. It reuses `Flags`, and the usage text grows by two lines.

### Rules agent

`single_number_move` counts `Detonated` together with `Flagged`. On ordinary boards nothing changes, because a detonated tile only exists on a lost board, and the agent is never asked to move on one. So existing batch results and pinned replays stay the same.

### Tuning

- **Knobs:** the mine counts in `FLOORS`, and the elite bonus in `elite_config`. Board sizes and `STARTING_HEALTH` stay fixed, per the spec.
- **Procedure:**
  1. Measure the baseline with `cargo run --release -p mineswept-sim -- runs`, for the solver with cautious and random paths, and the rules agent with random paths, 2,000 runs each.
  2. Raise mine counts, keeping "Harder with depth", and re-measure until the solver with cautious paths lands in 45–55% and the rules agent's runs mostly end on floors 1 to 4.
  3. Record each step's table in tasks.md, and the final one in the README.
- **The check:** an `#[ignore]`d test in `crates/sim`, run with `cargo test --release -p mineswept-sim -- --ignored difficulty`, asserts the target. It runs locally, and its output is recorded in tasks.md.
- **Updates that follow:**
  - the run crate's elite-config test table and its floor-order test;
  - `crates/run` doc tables and the README tables;
  - the `run-view` scripted examples that cite mine counts in the HUD.

  Pinned room seeds and map layouts don't move.

## Risks / Trade-offs

- **[The solver slows down on denser late boards]** Its analysis grows with the frontier. → Measure the batch time and record it. If 2,000 runs take too long, report 1,000-run numbers with their interval, and say so.
- **[Tuning to one agent]** The solver is stronger than people at deduction, and plays no worse at guessing. → The rules-agent target bounds the other end. The user's own play of the run view stays the real test.
- **[The elite-chance code duplicates generator rules]** → The brute-force test against enumerated maps catches drift. The generator's docs name the dependency.
- **[Harder boards change the game's feel]** → This is intended. Health, healing and relics (v0.4) will be tuned against the same simulator.
