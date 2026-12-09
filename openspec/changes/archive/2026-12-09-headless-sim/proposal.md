# Proposal

## Why

This card belongs to milestone **v0.2 (solver + headless sim)**.

Every board so far has been played by hand, so there are no answers yet to questions like these:
- How often can a 9×9 board with 10 mines be won without guessing?
- How many guesses does a typical board force?
- Does a rule change make boards easier or harder?

Later milestones depend on these numbers:
- **v0.3 dungeon:** the fogged map's danger numbers.
- **v0.4 economy and relics:** the prices of relics that reduce guessing.
- **Boss boards:** how difficult they are.

The solver card, next in this milestone, also needs something to measure it against.

A headless simulator plays boards without a window, many times over, from seeds. It reports statistics, and it records any single game as a replay that reproduces it exactly. Building it before the solver gives the solver a test bench and a baseline to beat.

## What Changes

- **A new engine-free crate `crates/sim` (`mineswept-sim`)**, a library with:
  - **an agent interface:** an agent sees only what a player sees (`BoardView`) and chooses the next action. Each action is marked as deduced or guessed.
  - **a game runner:** it plays one seeded board to the end with an agent. A refused action or a runaway game ends the game as abandoned.
  - **batch statistics:** games, wins, losses and abandoned games. Also the win rate with a 95% confidence interval, actions per game, guesses per game, and the share of safe tiles uncovered when a board is lost.
  - **replays:** a small, versioned text format holding the board size, the seed, the actions and the result. Replaying one checks that it still produces the same result.
- **Two built-in agents:**
  - `random`: reveals a random hidden tile. This is the floor.
  - `rules`: flags or clears what a single number proves, and guesses at random only when nothing is proven. This is a simple baseline for the solver card to beat.
- **A `mineswept-sim` command:**
  - `run` plays N seeded boards and prints the statistics.
  - `play` plays one game and writes its replay.
  - `replay` checks a replay file.
  - Board sizes use the same `W,H,M` form as the app's `MINESWEPT_BOARD`. The same arguments always print the same output.
- **README:** a "Simulation" section with example commands.

## Capabilities

### New Capabilities
- `sim`: headless play of boards by agents. Covers what agents may see, reproducibility, batch statistics, replays, the built-in agents and the command-line interface.

### Modified Capabilities
<!-- None: board rules, the board view and CI requirements are unchanged. -->

## Impact

- **New crate:** `crates/sim` (library and binary). It depends only on `mineswept-core`, with no Bevy and no new third-party dependency. Command-line parsing is written by hand.
- **Unchanged:** `crates/core` and `crates/app`.
- **CI:** the crate is a workspace member, so `scripts/ci.sh` lints and tests it with no workflow change.
- **Out of scope:**
  - the real solver (next card)
  - runs and dungeons, which wait for v0.3
  - multi-threaded batches
  - machine-readable output such as JSON or CSV
  - recording replays from the Bevy app
