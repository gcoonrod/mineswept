# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/solver` from `develop`; create `crates/solver` (`mineswept-solver`, library, workspace lints, depends only on `mineswept-core`) with module stubs and the public types (`analyse`, `Analysis`, `Knowledge`, `Recommendation`); verify `scripts/ci.sh` passes and `cargo tree -p mineswept-solver` shows no dependency besides `mineswept-core` and its own

## 2. Analysis

- [x] 2.1 Write the brute-force reference (`brute.rs`, test-only) and the view reader (`constraints.rs`: covered tiles with flags ignored, number constraints, frontier and interior); with tests:
  - a wrong flag is read as a covered tile
  - a won or lost board gives an empty analysis
  - the brute force agrees with the real board on a few hand-checked views
- [x] 2.2 Write the search (groups by union-find in a fixed order, breadth-first tile order, pruned backtracking, per-`k` counts) and the combination through the mine count (boolean feasibility for proofs; scaled `f64` weights for chances); with tests:
  - proofs and chances match the brute force, within `1e-9`, on views from at least 500 seeded 5×5 boards with 5 mines (and some 4×4 with 3), played part-way
  - the hand-built 1-2-1, 1-1-against-a-wall, mine-count-only and no-numbers-on-frontier cases
  - analysing the same view twice gives identical results, and a few chances are pinned to exact bit patterns
- [x] 2.3 Write the search budget and the sound fallback (single-number and subset rules for unsolved groups; solved groups prove without the mine-count coupling; local chance estimates); with tests:
  - with a tiny budget, a large view finishes, is marked not exact, and every reported proof is correct against the real board
  - over 200 seeded 30,16,99 games, any analysis that isn't exact still reports only correct proofs

  Measure the share of non-exact analyses on 9,9,10, 16,16,40 and 30,16,99, tune the starting budget, and record both in this task.
  - Release build, analysing every move of solver-played games (base seed 0), with `SEARCH_BUDGET = 1,000,000`:
    - 9,9,10, 10,000 games: 161,156 analyses, none not exact, slowest 0.1 ms
    - 16,16,40, 10,000 games: 784,438 analyses, none not exact, slowest 0.4 ms
    - 30,16,99, 1,000 games: 193,101 analyses, none not exact, slowest 3.1 ms
  - The budget is kept at 1,000,000: it is never reached in play and bounds the worst case. The fallback is exercised by tests with a budget of 500, where about two thirds of 30,16,99 analyses are not exact and every proof is still correct.
- [x] 2.4 Write `recommend()`: the centre on a board not started; the first proven-safe tile; otherwise the lowest chance, row-major on ties, as a guess; `None` once finished; with a test for each case. Add rustdoc examples for `analyse` and `recommend`.

## 3. Simulator agent

- [x] 3.1 Add `SolverAgent` (a queue of proven-safe tiles, re-analysing only when it's empty, `recommend()` as a guess, never flags) and `AgentKind::Solver` named `solver`; with tests:
  - the same seed gives identical records
  - over 1,000 seeded 9,9,10 games, no deduced move uncovers a mine
  - `solver` wins a larger share than `rules` over the same 1,000 boards
  - `run --agent solver` works in the CLI integration tests, and existing `random`/`rules` replays still check
- [x] 3.2 Time `cargo run --release -p mineswept-sim -- run --agent solver` for 10,000 games on 9,9,10 (within 10 s), 16,16,40, and 1,000 games on 30,16,99 (within 60 s). Record the times, win rates with intervals, and guesses per game next to the `rules` figures in this task.
  - Release build on the developer's Mac, base seed 0:

    | Board, games | `solver` | `rules` |
    |---|---|---|
    | 9,9,10, 10,000 | 95.8% (95% CI 95.4% to 96.2%), 0.1 guesses, 0.36 s | 80.3% (79.5% to 81.1%), 0.8 guesses, 0.16 s |
    | 16,16,40, 10,000 | 86.3% (85.6% to 87.0%), 0.5 guesses, 2.84 s | 48.6% (47.6% to 49.6%), 2.0 guesses, 1.49 s |
    | 30,16,99, 1,000 | 51.0% (47.9% to 54.1%), 2.6 guesses, 1.92 s | 2.2% (1.5% to 3.3%), 4.2 guesses, 0.26 s |

    No game was abandoned.
- [x] 3.3 Update the README: the `solver` agent in the Simulation section with the measured win rates, and `crates/solver` in the workspace layout and engine-free list; verify every command shown runs as documented

## 4. Hosted verification

- [x] 4.1 Push `feature/solver` and open a pull request into `develop`; verify all three CI jobs pass and the warm run stays under 5 minutes (PR #5: fmt, clippy 49s; test 1m59s; web build 1m5s)

## Workflow follow-up

- Implement on `feature/solver` from `develop`, and merge into `develop` through the pull request from task 4.1.
- Archive this change after the merge, syncing the new `solver` spec and the `sim` spec's added requirement.
