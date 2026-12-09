# Design

## Context

- **Mine placement.** `Board::new(config, seed)` places no mines. The first `Reveal` places them from the seed, avoiding the revealed tile and, when there's room, its neighbours. Mine placement therefore depends on the seed and the first tile, and nothing else.
- **Flags.** They can be placed before the first reveal.
- **What the solver offers.** `mineswept_solver::analyse(view)` gives exact proofs. When an analysis isn't exact (never seen in play), its proofs are still sound but may be incomplete.
- **Seed rate.** Measured with the `solver` agent, the share of seeds whose board needs no guess is 89.9% on 9,9,10, 69.9% on 16,16,40 and 15.7% on 30,16,99. A solver-played expert game takes about 1.9 ms in a release build.
- **The simulator** asks an agent for its first move on a board that hasn't started. `GameRecord.seed` is what replays use.
- **The app** creates each board at `NewGame` and applies `PlayerAction`s in `apply_actions`. The HUD reads `game.board.seed()` every frame, and developer settings are read in `dev::DevPlugin::from_env`.

**Crates touched:**
- `crates/solver`: the generator.
- `crates/sim`: the option.
- `crates/app`: the developer setting, behind the `dev` feature.
- `crates/core`: unchanged. No rule moves into Bevy.

## Goals / Non-Goals

**Goals:**
- No-guess boards as ordinary seeds, so core, replays and the HUD need no new concept.
- A guarantee the simulator can check: the solver wins every board found without a guess.
- Fast enough not to notice at a first click:
  - a mean under 50 ms on 30,16,99 in a release build;
  - the worst case measured and recorded.

**Non-Goals:**
- Choosing which boards are no-guess in the game (v0.3).
- Generating ahead of time or on another thread.
- Changing mine placement, for example by moving mines locally to remove a forced guess. Seed search keeps core untouched; local repair is a possible later card if seed search proves too slow on some size.

## Decisions

### Seed search, not a new placement rule

The generator never places mines itself. It tries seeds and asks the real board to place them.

*Alternative:* let core accept a mine layout, and have the generator build one. Rejected:
- it would add a second way to create boards, which replays would have to record;
- core can't depend on the solver, so the check would still live outside it.

### Candidate seeds

- **Attempt 1** is the base seed itself, so a board that already needs no guess keeps its seed.
- **Attempts 2 and later** are the successive `next_u64()` values of `GameRng::new(base_seed ^ NO_GUESS_SALT)`, with `NO_GUESS_SALT = 0x0BE5_7F1E_1D5E_ED00`. The salt keeps them independent of the batch seeds the simulator derives from the same base.
- **The limit is `MAX_ATTEMPTS = 1_000`.** On 30,16,99, at a 15.7% rate, the chance of failing 1,000 times is about 10⁻⁷⁴. A limit is still needed for crowded boards where no seed works.

### The check

```rust
pub fn is_no_guess(config: BoardConfig, seed: u64, first: Pos) -> Result<bool, GenerateError>;
```

1. Create the board and reveal `first`.
2. Then, until the board is won: analyse it, and uncover every hidden tile proven safe, skipping any a flood fill has already uncovered.
3. If an analysis proves nothing, the board is not no-guess.

There is one analysis per round, not per tile. Proven-safe tiles stay safe as more is uncovered, so the order doesn't matter and any player who uses proofs alone can win. Most failing seeds fail early, at the first point that forces a guess, which makes failed attempts cheap.

### API

```rust
pub const MAX_ATTEMPTS: u32 = 1_000;

pub struct NoGuess { pub seed: u64, pub attempts: u32 }

pub enum GenerateError {
    InvalidBoard(ConfigError),
    OffBoard(Pos),
    NotFound { attempts: u32 },
}

pub fn find_no_guess(config: BoardConfig, base_seed: u64, first: Pos)
    -> Result<NoGuess, GenerateError>;

pub enum SwapError { Started, Generate(GenerateError) }

/// For a board not started: a board of the same size with the no-guess seed
/// and the same flags. `first` is not applied.
pub fn no_guess_board(board: &Board, first: Pos) -> Result<(Board, NoGuess), SwapError>;
```

- **`no_guess_board`** reapplies `ToggleFlag` for every flagged tile of the old board.
- **Where it lives:** `crates/solver/src/generate.rs`, re-exported from the crate root. Generation is a client of the solver, and keeping it in the same crate avoids a new crate for about 150 lines.

### Simulator

- **`game.rs` gains `Boards { Ordinary, NoGuess }`.**
  - `play()` keeps its signature and plays `Ordinary`.
  - The new `play_boards(config, seed, agent, boards)` does the work.
  - In `NoGuess` mode, when the board hasn't started and the agent's move is a `Reveal(pos)`, the runner swaps the board with `no_guess_board` before applying the move.
- **`GameRecord`:**
  - `seed` is the board's actual seed, which is what replays need;
  - a new `no_guess: Option<NoGuessResult>` holds the base seed and either `Found { attempts }` or `NotFound { attempts }`.
- **`run_batch`** gains a `Boards` argument. The report adds one line in `NoGuess` mode:

  ```
  no-guess boards    998 found, 2 not found, 1.2 attempts per board
  ```

  Attempts are averaged over every game, including those not found.
- **The CLI** gains a valueless `--no-guess` flag on `run` and `play`.
- **Replays:** the format is unchanged. `record_text(record, agent)` writes the replay with a comment after the version line, `# no-guess board from base seed S after N attempts`, which the parser already ignores. `Replay` itself is unchanged, so parsing round-trips exactly. A `play --no-guess` replay therefore replays with plain `replay`.

### App

- **The solver stays out of player builds.** `mineswept-solver` is an optional dependency enabled by the `dev` feature (`dev = ["dep:mineswept-solver"]`), so player and web builds don't grow.
- **The setting.** `dev::DevPlugin::from_env` reads `MINESWEPT_NO_GUESS` into the plugin itself, and only then adds the swap system, so `Settings` and player builds are untouched:
  - `1` turns it on;
  - `0` or empty leaves it off;
  - anything else gives a warning.
- **The swap.** The dev plugin adds a system, `swap_for_no_guess` (`dev/no_guess.rs`), ordered after `start_new_game` and before `apply_actions`. As a child module of the crate root it can name both for the ordering. The system peeks at this frame's `PlayerAction`s with its own reader. If the board hasn't started and the first one is a `Reveal(pos)` of a hidden tile, it replaces `Game.board` with `no_guess_board`'s result:
  - it logs `no-guess board: seed S after N attempts`;
  - when none is found, it warns and keeps the board.
- **No respawn or HUD change.** The swapped board shows the same flags and nothing uncovered, so tile entities need no respawn. The HUD reads the seed every frame, so it shows the new seed right away.

## Risks / Trade-offs

- **[A pause at the first click on large boards]** → Measured in task 2.2: a mean of about 6 attempts on 30,16,99, roughly 12 ms. This is a developer setting for now; background generation is a non-goal.
- **[The solver's search budget makes `is_no_guess` say "no" for a board that really is no-guess]** → The answer stays safe: a board found is always no-guess, and the generator just tries another seed. The budget has never run out in play.
- **[The board seed differs from the seed the player or simulator started from]** → The base seed is logged and written as a replay comment, and the attempts are in the report.
- **[The salt couples to `GameRng`'s algorithm]** → `GameRng` is value-stable by design, and a test pins the first few candidate seeds.

## Migration Plan

None: new options only. Ordinary boards, existing seeds and replays are unchanged.
