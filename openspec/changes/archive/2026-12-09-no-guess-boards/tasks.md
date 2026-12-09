# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/no-guess-boards` from `develop`; verify `scripts/ci.sh` passes before any change

## 2. Generator

- [x] 2.1 Write `crates/solver/src/generate.rs`: `is_no_guess`, `find_no_guess` (base seed first, then the salted `GameRng` sequence, `MAX_ATTEMPTS = 1_000`), `no_guess_board` (same size, new seed, flags reapplied), `NoGuess`, `GenerateError` and `SwapError`, re-exported with rustdoc examples; with tests:
  - over 300 seeded 9,9,10 and 100 seeded 16,16,40 requests, every board found is won from the first reveal by uncovering proven-safe tiles only (checked by an independent loop over `analyse`)
  - a base seed already no-guess comes back after one attempt
  - a 4,4,14 board revealed at a corner is never no-guess, so the generator reports `NotFound` after `MAX_ATTEMPTS`
  - the same request twice gives the same answer, and the first three candidate seeds for base seed 0 are pinned
  - `no_guess_board` keeps flags, refuses a board in progress, and reports invalid sizes and off-board first tiles
- [x] 2.2 Measure in a release build, for 1,000 base seeds each with a central first reveal on 9,9,10, 16,16,40 and 30,16,99: attempts (mean and largest), time per board (mean and largest), and boards not found. Verify the 30,16,99 mean is under 50 ms, and record the figures in this task.
  - Release build on the developer's Mac, base seeds 0 to 999, central first reveal:

    | Board | Attempts, mean / largest | Time per board, mean / largest | Not found |
    |---|---|---|---|
    | 9,9,10 | 1.10 / 4 | 0.05 ms / 0.2 ms | 0 |
    | 16,16,40 | 1.44 / 6 | 0.37 ms / 1.6 ms | 0 |
    | 30,16,99 | 6.44 / 40 | 7.68 ms / 53.0 ms | 0 |

## 3. Simulator

- [x] 3.1 Add `Boards`, `play_boards`, `GameRecord::no_guess`, `run_batch`'s `Boards` argument and the report line, and the replay comment; with tests:
  - the solver agent wins every no-guess board found in a batch of 1,000 on 9,9,10, with zero guesses
  - ordinary batches and their reports are unchanged
  - a no-guess game's replay round-trips and carries the base-seed comment
  - the same no-guess batch twice gives equal reports
- [x] 3.2 Add `--no-guess` to `run` and `play`, and to the usage text; with CLI tests:
  - `run --no-guess` prints the no-guess line
  - `play --no-guess` then `replay` exits 0
  - `--no-guess` given a value is a usage error

## 4. App

- [x] 4.1 Make `mineswept-solver` an optional dependency enabled by `dev`; add the no-guess setting (kept in the dev plugin rather than `Settings`, so player builds are untouched), reading `MINESWEPT_NO_GUESS` (`1` on; `0` or empty off; anything else warns), and the `swap_for_no_guess` system ordered between `start_new_game` and `apply_actions`; with unit tests for the setting's parsing. Verify that `cargo tree -p mineswept-app -e normal` without `dev` doesn't list `mineswept-solver`.
- [x] 4.2 Verify with a scripted developer run, using `MINESWEPT_NO_GUESS=1`, `MINESWEPT_SEED`, a first reveal and `hud`/`dump` steps: the log shows the swap, the HUD shows the new seed, and flags placed before the first reveal survive. Also verify that a run without the setting is unchanged.
  - `MINESWEPT_NO_GUESS=1 MINESWEPT_SEED=1 MINESWEPT_BOARD=30,16,99 MINESWEPT_SCRIPT="f0,0 f29,15 hud r15,8 hud dump" cargo dev`: the HUD read `Flags 2   Seed 1`, then the log showed `no-guess board: seed 7477537540719976718 after 4 attempts (base seed 1)`, the HUD read `Flags 2   Seed 7477537540719976718`, and the dump showed both flags. With `MINESWEPT_NO_GUESS=0` the seed stayed 1.
  - Found on the way, not part of this change: on a 30-wide board in the default 460-pixel window, scripted right-clicks at (0,0) and (29,15) don't land on a tile, since the board is wider than the window.

## 5. Docs and hosted verification

- [x] 5.1 Update the README: the generator, `--no-guess` in the Simulation section with measured attempts, and `MINESWEPT_NO_GUESS` in the developer tools list; verify every command shown runs as documented
- [x] 5.2 Push `feature/no-guess-boards` and open a pull request into `develop`; verify all three CI jobs pass and the warm run stays under 5 minutes (PR #6: fmt, clippy 33s; test 56s; web build 52s)

## Workflow follow-up

- Implement on `feature/no-guess-boards` from `develop`, and merge into `develop` through the pull request from task 5.2.
- Archive this change after the merge, syncing the new `no-guess` spec and the requirements added to `sim` and `dev-tools`.
