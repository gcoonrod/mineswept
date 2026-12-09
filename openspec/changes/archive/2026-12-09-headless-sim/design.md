# Design

## Context

`mineswept-core` already provides everything a simulator needs, and has no engine dependency:
- `Board::new(config, seed)` creates a board.
- `Board::apply(Action) -> Result<Vec<GameEvent>, Rejection>` plays a move.
- `Board::view() -> BoardView` exposes only what a player may see.
- `GameRng` is a value-stable generator.

The first reveal places the mines and is always safe. A game is reproducible from its config, its seed and its action list, which is the property the replay format relies on.

The app's dev tools already parse board sizes as `W,H,M` (`MINESWEPT_BOARD`). The simulator uses the same form.

**Crates touched:**
- `crates/sim`: new, library and binary.
- `crates/core` and `crates/app`: unchanged.

No game rule moves, and nothing involves Bevy.

## Goals / Non-Goals

**Goals:**
- Agents that, by construction, can't see hidden mines.
- Bit-for-bit reproducible games, batches and reports.
- A baseline agent the solver card can be compared with.
- Fast enough for real batches: 10,000 games on a 9×9 board with 10 mines in a few seconds in a release build.

**Non-Goals:**
- A real solver: constraint solving and probabilities are the next card.
- Multi-threading.
- JSON or CSV output.
- Runs and dungeons.
- Recording replays from the app.

## Decisions

### Crate layout

`crates/sim` holds both a library and a binary. The library is what tests and the solver card use; `main.rs` is only argument parsing and printing.

```
crates/sim/src/
  lib.rs       re-exports
  agent.rs     Agent trait, Move, agent seeding
  agents.rs    RandomAgent, RulesAgent, AgentKind (name <-> agent)
  game.rs      play(): runner, Outcome, GameRecord
  batch.rs     run_batch(), BatchReport, Wilson interval
  replay.rs    GameRecord <-> text
  main.rs      CLI: run / play / replay
```

Dependencies: `mineswept-core` only.

*Alternative:* add `run` and agents to core. Rejected: core is the rules, and the simulator is a client of them, just as the app is.

### Agent interface

```rust
pub struct Move { pub action: Action, pub guess: bool }

pub trait Agent {
    fn next_move(&mut self, view: &BoardView<'_>) -> Move;
}
```

- **What an agent sees:** `BoardView` exposes no mine positions while a board is in play, so an agent can't cheat. The runner never calls an agent once the board is finished.
- **Randomness:** agents are built with a `GameRng` seeded from `seed ^ AGENT_SALT`. `AGENT_SALT` is a fixed constant, so the agent's stream is independent of the board's mine placement stream, which comes from `GameRng::new(seed)`.
- **The first move:** the first reveal of a board can't hit a mine, so it is marked deduced, not guessed. Guesses then measure only real risk.

### Runner and outcomes

`play(config, seed, &mut agent) -> GameRecord` loops: view, then `next_move`, then `apply`.

- **Records:** each `GameRecord` holds the config, the seed, every `Move` played and the outcome.
- **Outcomes:** `Outcome` is `Won`, `Lost` or `Abandoned(reason)`.
- **Refused actions:** a refused action ends the game as `Abandoned(Refused { action, rejection })`. The refused action is kept as the last entry of the record, so a replay reproduces the refusal.
- **Action limit:** the limit is 4 × tile count. Reaching it ends the game as `Abandoned(ActionLimit)`. A correct agent never comes close, because each tile is revealed at most once and flagged at most once.

### Built-in agents

- **`random`:** reveals a uniformly chosen covered, unflagged tile. It never flags. Every move after the first is a guess.
- **`rules`:** each turn, it scans the uncovered numbers in row-major order. For the first number `n` with hidden neighbours `H` and flagged neighbours `F`:
  - if `F == n` and `H` isn't empty, it reveals the first tile of `H` (deduced)
  - if `F + |H| == n` and `H` isn't empty, it flags the first tile of `H` (deduced)

  If no number allows either, it reveals a uniformly chosen covered, unflagged tile (a guess).

  It plays one action per turn rather than a chord, so every action in a record is a single, simple step. Its flags are only ever placed by a proof, so `F` counts only real mines. That is why its deductions are sound.

`AgentKind` maps the names `random` and `rules` to agents. The solver card adds its own name there.

### Batch statistics

`run_batch(kind, config, games, base_seed)`:
- **Seeds:** game `i` uses the `i`-th output of `GameRng::new(base_seed)`. The batch is reproducible, and every game's seed is reported, so it can be replayed.
- **Report:** `BatchReport` carries the counts, the mean actions and guesses per game, and the mean share of safe tiles uncovered in lost games. It also keeps the seeds of the first five losses, which the CLI prints to make interesting games easy to replay.
- **Confidence interval:** the win rate uses the Wilson score interval at 95% (z = 1.96). It stays inside 0 to 100% and behaves well near those extremes, unlike the normal approximation.

### Replay format

A line-based text file: diffable, editable by hand, and needing no serialisation dependency.

```
mineswept-replay 1
board 9,9,10
seed 1234567890
agent rules
reveal 4,4
flag 0,1
reveal 2,0
result won
```

- **Header:** the version line comes first. The `board`, `seed` and `agent` lines follow, in that order.
- **Actions:** `reveal X,Y`, `flag X,Y` (toggle) and `chord X,Y`, one per line. Guess markers aren't stored, since a replay reproduces the board, not the agent's reasoning.
- **Result line:** `result won|lost|abandoned` comes last.
- **Lenient parsing:** blank lines and `#` comments are allowed.
- **Errors:** an error names the line number and the problem, for example `line 6: expected "reveal X,Y", "flag X,Y" or "chord X,Y"`.
- **Replaying:** apply the actions to a fresh `Board::new(config, seed)`.
  - If an action is refused, the result is `abandoned`.
  - Otherwise the result is the board's final status. A board still in play counts as `abandoned`, the action-limit case.
  - A mismatch with the recorded result is reported with both values.

The `agent` line is informational: replaying doesn't need the agent.

### Command line

The parser is written by hand. Three subcommands and a few `--key value` flags don't justify a dependency's compile time in every CI job.

```
mineswept-sim run    [--agent rules|random] [--board W,H,M] [--games N] [--seed S]
mineswept-sim play   [--agent rules|random] [--board W,H,M] --seed S [--out FILE]
mineswept-sim replay FILE
```

- **Defaults:**
  - `--agent rules`
  - `--board 9,9,10`
  - `--games 1000`
  - `--seed 0` for `run`
- **`play`:** writes the replay to `--out`, or to stdout, and prints a one-line summary to stderr.
- **Exit codes:**
  - 0: success
  - 1: replay mismatch, or a replay or output file that can't be read or written
  - 2: invalid arguments, with the error and a usage summary

Sample `run` output:

```
agent rules, board 9,9,10, 1000 games, base seed 0
won        812  81.2%  (95% CI 78.7% to 83.5%)
lost       188
abandoned    0
actions per game      34.1
guesses per game       1.3
uncovered at loss     41.0%
first losses (game seeds): 123, 456, 789, 1011, 1213
```

## Risks / Trade-offs

- [The simple rules agent is weak, so its win rate understates how winnable boards are] → It's labelled as a baseline. The solver card exists to measure the real figure.
- [The 1,000-game agent comparison in the tests is slow in the unoptimised `ci` profile] → A 9×9 game takes at most about 80 actions, each scanning 81 tiles: well under a second per batch even unoptimised. If CI shows otherwise, the count drops.
- [The replay format will need more as runs arrive (relics, run seeds)] → The version line allows format 2 later. Format 1 stays readable.
- [Hand-written argument parsing can drift from the usage text] → Integration tests run the real binary for every subcommand and every error exit.

## Migration Plan

Nothing existing changes.

**Branch:** implement on `feature/headless-sim` from `develop`, and merge into `develop` by pull request once CI passes.
