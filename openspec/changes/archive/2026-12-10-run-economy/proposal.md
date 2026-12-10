# Proposal

## Why

v0.4 (economy/relics) gives runs something to earn and something to spend. The first step needs neither shops nor relics, only two things in place.

**Hints have to become scarce.** Inside a run today, hints are free and unlimited; the HUD only counts them. A player who presses H whenever stuck plays like the simulator's `solver` agent, and the floors are tuned to that agent's 50% win rate. So hints decide the difficulty, and nothing can be worth buying. As decided in exploration, hints in a run become charges, a resource the player spends.

**Gold has to exist** before shops (the `shop-rooms` card) and elite rewards (the `relics` card) can use it. Elites earn more than ordinary rooms: the first step toward making elites a gamble rather than a pure penalty.

This card belongs to **v0.4 (economy/relics)**.

## What Changes

- **Hint charges:**
  - A run starts with 2 hint charges.
  - Showing a hint in a run is a new run action. It spends a charge, and it is refused when no charges are left or the board is finished.
  - The hint itself stays a pure function of the board view, computed by the frontend, so the run crate still doesn't depend on the solver, and a replay reproduces every charge spent.
- **Gold:**
  - A run starts with 0 gold.
  - Clearing an ordinary room earns 10 gold, and clearing an elite earns 25, the last floor included.
  - Gold is shown, and kept up to date, but nothing spends it yet.
- **Run view:** exposes gold and hint charges.
- **Game:**
  - In a run, H spends a charge to show a hint.
  - The HUD shows charges left, "Hints 2", and gold, "Gold 30".
  - With no charges left, H shows nothing and the HUD says so.
  - Showing the same hint again costs nothing.
  - Single boards keep free hints and the count of hints used.
- **Simulator:**
  - `runs --hints` makes the board agent spend a charge whenever it would otherwise guess, and play the hint instead.
  - Run statistics report hints used and gold earned per run.
  - The rules agent with hints is measured and recorded, and becomes the reference player for later tuning.
- **README:** hint charges, gold, and the new measurements.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `run`: new requirements for hint charges and gold; the run view gains gold and charges.
- `board-view`: the hint key spends a charge in a run, and single boards keep free hints.
- `run-view`: the run HUD shows gold and hint charges, and a new run resets both.
- `sim`: hint use in simulated runs, run statistics with hints and gold, and a `--hints` option for `runs`.

## Out of scope

- **Spending gold:** shops (`shop-rooms`), and relics and elite relic picks (`relics`).
- **Retuning, and the hint-using reference target** (`economy-tuning`). The `difficulty` target stays as it is, because the `solver` agent with no hint charges plays exactly as before.
- **Rest and treasure rooms** (v0.5).

## Impact

- **`crates/run`:**
  - `RunAction::Hint`;
  - `RunEvent::HintUsed` and `RunEvent::GoldEarned`;
  - two new `RunRejection` variants;
  - `RunView::gold` and `RunView::hint_charges`;
  - `STARTING_HINTS`, `ROOM_GOLD` and `ELITE_GOLD`.

  `RunEvent` is already `#[non_exhaustive]`. The new `RunAction` and `RunRejection` variants break exhaustive matches in `app` and `sim`, which are updated here.
- **`crates/app`:** hint handling in runs, and HUD text. Rules stay in `run`.
- **`crates/sim`:** the hint option in `play_run`, run statistics, the CLI, and tests.
- **No new dependencies.** The `run` crate still uses the solver only in tests.
