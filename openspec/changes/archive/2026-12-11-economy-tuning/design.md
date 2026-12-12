# Design

## Context

See proposal.md for why. The current state:

- **Agents** (`crates/sim/src/agents.rs`): `random`, `rules` and `solver`.
  - `rules` guesses a uniformly random covered tile.
  - `solver` reveals proven-safe tiles, then plays `analyse(view).recommend()`, the tile least likely to be a mine.
  - Agents see only the board view and get a seed per room (`room_agent_seed`).
- **Simulated runs** (`crates/sim/src/runs.rs`): `play_run(seed, agent, path, hints)`.
  - `hints` gates two things at once: spending charges on guesses, and buying charges.
  - The shopping policy is `next_purchase`: heal, then relic, then charges. Relics come from `preferred`.
  - `RunRecord` and `RunBatchReport` hold the statistics. Ignored tests `difficulty` and `scouting_pays` check the tuning.
- **Economy constants:**
  - `crates/run/src/lib.rs`: `STARTING_HINTS` 2, `ROOM_GOLD` 10, `ELITE_GOLD` 25, `HINT_PRICE` 15, `HEAL_PRICE` 25, `SHOP_HINTS` 2, `SHOP_HEALS` 1.
  - `crates/run/src/relics.rs`: `OFFER_SIZE` 3, `RELIC_PRICE` 50, `PURSE_GOLD` 5, `SATCHEL_HINTS` 2, and the shop relic chance in fifths.
- **Measured** (relics card, 2,000 runs): solver cautious wins 53.1%, cautious with hints 49.0%, random 36.4%. It earns about 55 gold per run and gains 0.28 relics.

The change touches `crates/sim` (agent, options, statistics, CLI, tests) and `crates/run` (constants, and any small rule changes). `crates/app` changes only where its text or tests quote a value. Bevy holds no game rules, and that stays true.

## Goals / Non-Goals

**Goals:**
- A reference player that guesses worse than the solver but deduces as well, so hints, healing and relics change its outcomes.
- Measures that are paired and robust: the same seeds with and without an item, compared on floors cleared, not only on wins.
- One ignored test, `economy`, that checks all three targets, like `difficulty`.
- Every tuning step recorded in tasks.md with its measurement.

**Non-Goals:**
- Making shopping smarter than the fixed policy. The agent's choices stay simple so measurements stay explainable.
- Changing what the `difficulty` target measures.
- Balancing relics against each other. Only the shop relic as an item must pay.

## Decisions

### The fallible agent guesses at random on the frontier

When nothing is proven, it reveals a uniformly random covered, unflagged tile next to an uncovered number. If no such tile exists, it picks among all covered tiles. Its generator is seeded like the rules agent's.

- This models a player who reads every number correctly but doesn't weigh probabilities. That is a common human level, and it sits between `rules`, who misses multi-number deductions, and `solver`.
- A hint's guess is the safest tile, so a charge improves exactly the moves this agent plays badly. That is the gap the economy needs.
- **Alternatives:**
  - The solver with a fixed chance of a random guess adds a tuning knob with no meaning.
  - The rules agent with better guesses still misses deductions and wins about 0%.
- On the first reveal of a board there are no numbers, so it picks any covered tile. Every first reveal is safe anyway.

### Paired measurements on floors cleared

"Buying X pays" compares two batches over the same 2,000 seeds: one buys everything, and one skips X. Seeds, maps and room boards are the same in both, so the difference comes from the purchase.

- The measure is mean floors cleared per run: a won run counts 6, and a run lost on floor f counts f − 1.
- The fallible agent may win few runs. Floors cleared still moves when an item helps, where a win rate near zero would hide it.
- **Alternatives:**
  - Win rate is noisier at low rates.
  - Health left is biased toward healing.

### Charges first, and paying measured per purchase (decided during tuning)

The first tuning rounds (tasks.md 4.2) showed that the original target couldn't be met:

- **Healing and relics displace charges.** The agent bought them before charges, and charges are worth more per gold to it, so skipping them freed gold for charges and helped. Over the same seeds, healing instead of two charges helped in 22 runs and hurt in 48.
- **Bought with spare gold, they help, but rarely.** They come up in about 1 run in 6 or fewer, so their gain averaged over every run stays below any fixed per-run bar.

So, as decided with the user:

- **Shopping order:** with hints on, the agent buys charges first, then healing, then the relic. With hints off it buys no charges, so its order is unchanged, and so is the `difficulty` measurement.
- **The bar:** an item pays when buying it raises floors cleared, and the gain per purchase (the per-run gain divided by the item's purchases per run) is at least 0.05 floors. The report counts relics bought separately from relics taken, to give that division.

**Alternatives:**
- Stronger items, by rule (healing to full, a pick of 2 relics in shops): a bigger game change.
- Only requiring that healing and relics never hurt: too weak a guarantee.

### Run options replace the `hints` flag

`play_run(seed, agent, path, options)` takes `RunOptions { hints: bool, skip: SkipSet }`.

- `hints` keeps its meaning: spend charges on guesses, and buy charges.
- `skip` lists the shop items never bought.
- The CLI's `--hints` and the new `--skip-buy hint,heal,relic` build it. `RunOptions::default()` is no hints and no skips.
- Existing callers that passed `false` or `true` move to `RunOptions::default()` or `RunOptions::with_hints()`.

### Shop statistics are counted when the agent leaves

A shop visit is counted when the agent enters the next room with a shop open, or when the run ends there. At that moment, the visit:

- **bought something** if any `Bought` event happened in it;
- **left wanting** if the stock still holds an item the policy would buy, ignoring gold, that is not skipped. That means healing while hurt, the relic, or charges with hints on. With more gold the agent would have bought it, so `can_buy` must refuse only for `NotEnoughGold`.

### Tuning order: economy levers first, small rules last

The harness extends the scratch `tune.sh` approach. It rewrites the constants, builds release, and prints the solver, rules and fallible batches. Levers are tried in this order, and each kept step is recorded:

1. **Hint charges:** price, shop stock, starting charges. These are cheap levers, and they are now meaningful to the reference player.
2. **Gold and healing:** room and elite gold, heal price and stock. They set how often the agent must choose.
3. **Relic supply:** shop relic chance and price, offer size, Purse's gold. These also move the scouting gap.
4. **Small rules:** only when numbers can't meet a target. Candidates, in order of preference:
   - offers draw fewer relics on elites entered blind (no danger number seen);
   - elites give a smaller relic choice than their gold suggests (e.g. 2 relics);
   - shops restock one hint charge per visit.

   Each rule gets a spec delta and tests in the same task.

The `difficulty` target must still pass after each step. If an economy lever moves it out of range, the economy lever is reconsidered before the floor table is retuned, because retuning boards changes what every measurement means.

### Values move into the specs as they are chosen

The `run` spec states current values: 10 gold, 15 per charge, 20% to 80%, and so on. When tuning changes one, the requirement that states it is added to this change's `run` delta as MODIFIED. Scenarios that quote it are updated too, and so are the sim scenarios that use prices ("Healing first", "Leaving wanting"). The deltas therefore end the card matching the code.

## Risks / Trade-offs

- **[The targets may conflict]** Scarce gold makes every purchase worth more, but a scarce item may be bought too rarely to raise floors cleared. → Tune gold scarcity (target 3) last. If the two can't both hold, pause and ask, rather than weakening a target alone.
- **[Paired differences are small]** A purchase bought in 10% of runs moves the mean only a little. → Compare means over the same seeds. Record the size of each difference with the share of runs that bought the item. If a difference is under 0.02 floors, record it as unmet and keep tuning.
- **[The fallible agent is too weak or too strong]** If it clears almost no floors, or almost wins like the solver, purchases barely matter. → Measure it first, before tuning. If it clears fewer than 2 floors per run, pause and ask before changing its definition.
- **[Long measurements]** Each batch takes about 10 s in release, and the `economy` test runs 6 of them. → The test is ignored, like `difficulty`, and runs only on request.
- **[Value changes ripple into tests and text]** Prices appear in app panel tests, sim scenarios and the README. → One task updates them all after the values settle.
