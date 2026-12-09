# Proposal

## Why

This card belongs to milestone **v0.2 (solver + headless sim)** and follows `headless-sim`.

The simulator's `rules` agent wins 80.3% of 9×9 boards with 10 mines (95% CI 79.5% to 81.1%), 48.6% on 16×16 with 40, and 1.7% on 30×16 with 99. It only uses what a single number proves, and it guesses at random. Those figures understate how winnable boards are, so they can't yet be used to tune difficulty.

The rest of the roadmap needs a real solver:
- **No-guess board generation (a later v0.2 card):** a board is guess-free exactly when the solver can finish it from the first click without guessing.
- **The hint API (a later v0.2 card):** a hint is a proven-safe tile, or the least risky one.
- **Difficulty numbers for v0.3 to v0.5:** boss boards and the prices of anti-guess relics.

This card builds that solver and measures it in the simulator.

## What Changes

- **A new engine-free crate `crates/solver` (`mineswept-solver`).** It analyses a `BoardView`, so it sees only what a player sees, and reports for every covered tile:
  - **proven safe:** no mine layout consistent with the view puts a mine there.
  - **proven mine:** every consistent layout puts a mine there.
  - **otherwise, its chance of holding a mine:** counted over every consistent layout, using the total mine count, including covered tiles that touch no number.
- **Analysis of a board in progress:**
  - The covered tiles that touch numbers are split into independent groups.
  - Each group is solved by exhaustive search, and the groups are combined through the total mine count.
  - Proofs are exact. Chances are floating-point numbers computed in a fixed order, so they're identical on every platform, the web build included.
  - A group too large to search within a fixed budget is reported as not exactly solved, rather than hanging the game.
- **A recommended move:**
  - a proven-safe tile if there is one;
  - otherwise the tile least likely to hold a mine, with fixed tie-breaking, marked as a guess.
- **A third simulator agent, `solver`:**
  - it plays the recommended move and never flags, since flags aren't needed to win;
  - it's listed with `random` and `rules` in `mineswept-sim run --agent`.
- **Measured results:** the solver's win rate over 10,000 games on 9,9,10, 16,16,40 and 30,16,99, compared with `rules`, recorded in the tasks and the README.

## Capabilities

### New Capabilities
- `solver`: analysis of a player's view of a board. Covers proofs of safe tiles and mines, mine chances for every covered tile, the search budget, reproducibility, and the recommended move.

### Modified Capabilities
- `sim`: adds a requirement for the `solver` agent. The existing requirements are unchanged.

## Impact

- **New crate:** `crates/solver`, a library depending only on `mineswept-core`, with no Bevy and no new third-party dependency.
- **`crates/sim`:**
  - a dependency on `mineswept-solver`;
  - a `SolverAgent`;
  - a new `AgentKind::Solver` named `solver`.
- **Replays:** existing replays and agent names are unchanged.
- **Unchanged:** `crates/core` and `crates/app`.
- **CI:** the crate is a workspace member, so `scripts/ci.sh` covers it; the hosted run must stay under 5 minutes.
- **Out of scope:**
  - no-guess board generation
  - the hint API and any hint UI in the app
  - guess choices that weigh how much a guess would reveal, rather than only how safe it is
  - multi-threaded solving
