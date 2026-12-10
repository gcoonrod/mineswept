# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/run-sim` from `develop`, add `mineswept-run` to `crates/sim/Cargo.toml`, and verify `scripts/ci.sh` passes

## 2. Elite chances

- [x] 2.1 Add `elite_chances(MapView) -> Vec<f64>` to `mineswept-run`: an exact DP over floors with the generator's layout weights, as in the design. Point `Map::generate`'s docs at it, with rustdoc on the new function and an example. Tests:
  - danger 0 at the start gives 0 for the three rooms above;
  - a proven elite gives 1;
  - the last floor gives none;
  - over many seeds and paths, the chances equal the weighted share of brute-force enumerated maps consistent with the view.

## 3. Simulated runs

- [x] 3.1 Make the rules agent count detonated neighbours as known mines. Test: on a surviving board, a 1 beside a detonated mine with one hidden neighbour reveals that neighbour as deduced. Verify that the existing sim tests and pinned results are unchanged.
- [x] 3.2 Add `PathPolicy`, `PathKind` (`random` and `cautious`), `RunRecord`, `RunOutcome` and `play_run`, with rustdoc. Tests:
  - solver runs with both policies end won or lost, with no refusals;
  - the same seed, agent and policy give the same record;
  - records replay through `Run::replay` to the same final state;
  - cautious never picks a proven elite over a proven ordinary room;
  - random reaches all three columns from the start.
- [x] 3.3 Add `run_runs` and `RunBatchReport` with `Display`. Tests: counts add up (including per-floor endings); the same batch gives identical reports; and solver runs win a larger share than rules runs on the same seeds.
- [x] 3.4 Add the `runs` subcommand and its usage. Tests: argument parsing for agent, path, runs and seed defaults; an unknown path gives status 2; and a small batch prints its report.

## 4. Tuning

- [x] 4.1 Measure the baseline in release (2,000 runs each: solver with cautious, solver with random, and rules with random), and record the tables and the batch times here.
- [x] 4.2 Retune the `FLOORS` mine counts and the elite bonus until the difficulty target holds, keeping the board sizes, health 3 and "Harder with depth". Record each attempt here. Update the run crate's tests and docs for the new counts.
- [x] 4.3 Add the ignored `difficulty` test that asserts the target. Run it with `cargo test --release -p mineswept-sim -- --ignored difficulty`, and record its output here.

### Tuning record

Release build, 2,000 runs from base seed 0. "Early" is the share of runs that ended on floors 1 to 4.

Baseline (mines 10, 12, 22, 40, 46, 99; elite bonus mines/4):

| Agent, path | Won | Early | Elites per run | Time |
|---|---|---|---|---|
| solver, cautious | 63.2% (61.1–65.3) | 2.5% | 1.48 | 9.9 s |
| solver, random | 61.0% (58.8–63.1) | 3.2% | 1.47 | 9.5 s |
| rules, random | 0.4% (0.2–0.8) | 61.2% | 0.92 | 0.7 s |
| rules, cautious | 0.4% (0.2–0.8) | 60.2% | 0.96 | 0.7 s |

Attempts (solver with cautious paths; rules with random paths):

| Mines | Elite bonus | Solver won | Rules early |
|---|---|---|---|
| 10, 13, 25, 44, 52, 99 | /4 | 47.5% (45.4–49.7) | 82.8% |
| 10, 12, 22, 40, 46, 99 | /3 | 53.4% (51.2–55.6) | 66.2% |
| 10, 12, 23, 42, 48, 99 | /3 | 48.2% (46.0–50.4) | 73.1% |
| 10, 13, 24, 42, 50, 99 | /4 | 53.0% (50.9–55.2) | 75.3% |
| 10, 12, 22, 42, 48, 99 | /3 | 49.0% (46.9–51.2) | 70.1% |
| **10, 12, 23, 41, 47, 99** | **/3** | **50.5% (48.4–52.7)** | **71.1%** |

Chosen: the last row. Elite boards now hold 13, 16, 30, 54, 62 and 132 mines. With it, solver with random paths wins 50.3% (48.1–52.5), and rules with cautious paths ends 71.3% of runs early.

Finding: cautious paths barely beat random ones (1.45 against 1.44 elites per run; mean elite chance of the room chosen 0.294 against 0.298). A room's danger number counts the three rooms reachable from it equally, and no earlier room borders the next floor, so the chances among reachable rooms are almost always tied. The chances themselves are calibrated: rooms given about 0.3 were elites 32% of the time, and rooms given 0 never were.

`cargo test --release -p mineswept-sim -- --ignored difficulty`: passed in 11.0 s (solver 50.5%, rules early 71.1%).

## 5. Docs and checks

- [x] 5.1 Update the README:
  - Simulation: the `runs` subcommand, path policies, and the measured table;
  - Runs: the new floor table and elite mines, and the danger numbers' measured value (cautious against random).

  Verify that the documented commands run as written.
- [x] 5.2 Run `scripts/ci.sh`, and verify that the game still runs a whole scripted run (`solve` and `enter:`) on the new floors.
  - `scripts/ci.sh` passed. Seed 8, `solve` then `enter:2` on every floor: "Dungeon cleared!" with health 2/3. The HUD shows Mines 23 on floor 3 (seed 8) and Mines 16 in seed 0's floor-2 elite.

## 6. Hosted verification

- [x] 6.1 Push `feature/run-sim` and open a pull request into `develop`. Verify that all three CI jobs pass and that the warm run stays under 5 minutes.
  - PR #12. First push: fmt/clippy 36s, test 1m16s, web build 52s.
  - Greptile raised two P2 comments, both fixed: lost run seeds replay through `play_run` or `MINESWEPT_SEED`, not `runs --seed`; and the generator test now checks all 15 layout frequencies.
  - After the fix: fmt/clippy 1m3s, test 1m42s, web build 44s.

## Workflow follow-up

- Implement on `feature/run-sim` from `develop`, and merge into `develop` through the pull request from task 6.1.
- Archive this change after the merge, syncing the `sim`, `dungeon-map` and `run` changes.
- With this card done, v0.3's cards are complete: cut `release/0.3.0`.
