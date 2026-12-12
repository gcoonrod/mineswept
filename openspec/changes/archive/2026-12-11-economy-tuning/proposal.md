# Proposal

## Why

v0.4 (economy/relics) added gold, shops and relics with starting values, and each card left a question for this one. Its measurements say the economy doesn't work yet:

- Buying hint charges makes the solver *lose* more (53.1% to 49.0%). The solver's guess already is the hint's guess, so a charge buys it nothing.
- The rules agent wins 0% of runs, so nothing can be measured against it.
- Relic offers reward elites, which shrank the edge of reading the map: cautious paths beat random ones by 17 points, down from 24.

The two simulated players sit at the extremes: one plays perfectly and the other can barely play. The economy needs a reference player in between, one who guesses badly, so a hint, a healing or a relic is worth something to it. This card adds that player, sets targets for what the economy should do for it, and tunes the numbers to meet them. It is the last card of **v0.4 (economy/relics)**.

## What Changes

- **A fallible agent** (`fallible`) joins the simulator. It plays every move the solver proves, but when it must guess it picks a random covered tile next to the numbers instead of the safest one. It is the reference player for the economy.
- **Shopping options for measurement.** Simulated runs can be told not to buy a given item (`--skip-buy hint,heal,relic`), so the worth of each purchase is measured by playing the same seeds with and without it.
- **New statistics:** mean floors cleared per run, shop visits per run, the share of shop visits with at least one purchase, and the share that leave something the agent wanted unbought for lack of gold.
- **Economy targets**, checked by an ignored test like `difficulty`. On 2,000 runs from base seed 0, in a release build:
  - **Every purchase can pay:** for the fallible agent on cautious paths with hints, buying each of hint charges, healing and the shop's relic raises its mean floors cleared, compared with the same seeds without it, by at least 0.05 floors per purchase. With hints on, the simulator buys charges first.
  - **Scouting still pays:** the solver wins at least 20 points more on cautious paths than on random ones.
  - **Gold is a real choice:** for the fallible agent on cautious paths with hints, at least 60% of shop visits buy something, and at least 50% leave something it wanted unbought for lack of gold.
- **Tuning.** The numbers change until the targets are met, and the `difficulty` target still holds: prices, stock, gold per room, starting charges, the shop relic chances, offer size, and relic strengths such as Purse's gold. Small rule changes are allowed where numbers can't meet a target, for example making elites less rewarding to the random path. Every change is recorded with the measurement that justified it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sim`: the fallible agent, the option to skip buying items, the new economy statistics, and the `runs` subcommand's `--skip-buy` option.
- `run`: the economy targets, beside the difficulty target, and the gold, shop and shop relic values chosen in tuning.
- `run-view`: the HUD and shop panel scenarios that quote those values.

## Impact

- `crates/sim`: the new agent, the run options and statistics, the CLI, and the ignored `economy` test.
- `crates/run`: constants, and any small rule changes the tuning needs. Pinned values in its tests follow.
- `crates/app`: only text that quotes changed values (shop rows, relic effects), and its tests.
- README: the shop and relic tables, the simulator section, and the measurements.
- Not in scope: new items, relics or room types; meta-progression; changing the board sizes or the `difficulty` target itself.
