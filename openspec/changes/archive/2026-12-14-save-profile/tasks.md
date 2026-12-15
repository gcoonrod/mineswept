# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/save-profile` (from `develop`), verify that `scripts/ci.sh` passes before any change.

## 2. The `meta` crate and run summaries

- [x] 2.1 Create `crates/meta` (`mineswept-meta`): the workspace version, edition, lints and `publish = false`, with `mineswept-run` as its only dependency, and crate docs saying what it holds and that it has no Bevy. Verify with `cargo tree -p mineswept-meta` that it reaches only `run`, `core` and `solver`, and that `scripts/ci.sh` still passes, including the wasm check.
- [x] 2.2 Add `Ending`, `RunSummary` and `Tally` (design, Decision 2). `Tally::new(level)` starts at floor 1, and `observe(&RunEvent)` handles `RoomEntered`, `RoomCleared` after an elite, `PuzzleAnswered`, `RunWon` and `RunLost`. Add `RunSummary::from_events` too. Tests use events from real seeded runs played with `mineswept-run` where they can:
  - "Won run";
  - "Lost run";
  - "Abandoned run" (a fresh run's events, and one stopped part-way);
  - "Elites and puzzles counted", including a failed puzzle;
  - the same events give the same summary.

## 3. Profile records and the save format

- [x] 3.1 Add `Profile` and `LevelRecord` with `record(&RunSummary)` (design, Decision 3). Tests: "First run recorded", "Best floor only rises", "Abandoned run recorded", and a new profile having no levels.
- [x] 3.2 Add `FORMAT_VERSION = 1`, `Profile::to_text`, `Profile::from_text` and `ProfileError` with the line number and kind (design, Decision 4). Tests:
  - "Written profile", checking the exact text;
  - "New profile written";
  - "Round trip" over profiles built from 1,000 simulated-style summaries at levels 0–3;
  - "Newer version";
  - "Unknown key";
  - "Records disagree";
  - "Comments ignored";
  - one test per remaining error kind: no header, a bad number, a missing total, a repeated total, levels out of order, wins above runs, and a best floor of 0 or 7.

  Result: 25 tests in `mineswept-meta`, including `real_runs`, which plays 20 real seeded runs carelessly and checks each summary against the finished run's view. One error kind was added during the work: `Malformed`, for a line with the wrong word count or the wrong words between its numbers. A level line with 0 runs is also refused, since the writer never writes one.
- [x] 3.3 Verify: `cargo test -p mineswept-meta` and `cargo clippy -p mineswept-meta --all-targets -- -D warnings` pass, and every public item has docs.

## 4. Simulator profiles (`crates/sim`)

- [x] 4.1 Add `mineswept-meta` to `crates/sim`. Give `RunRecord` a `summary`, fed every event in `play_run`. Give the runs report a `profile` recorded in seed order (design, Decision 5). Tests:
  - a 300-run batch's profile has 300 runs, with wins equal to the report's wins;
  - its level 0 record has the same counts;
  - its elites and puzzles totals match the report's per-run means times 300.
- [x] 4.2 Add `--profile FILE` to `runs`, written after the batch, and update the usage text. Tests or a scripted check for:
  - "Profile written": `runs --runs 50 --profile FILE`, then the file read back with `Profile::from_text`;
  - "Same statistics": identical output with and without `--profile`;
  - "Unwritable profile": exit status 1 and a message.

  Record the command and the profile it wrote here.

  Result: tests `runs_write_a_profile` and `unwritable_profile_exits_1` in `crates/sim/tests/cli.rs`, plus `profile_recorded` and `summaries_match_runs` in `runs.rs`. `mineswept-sim runs --runs 1000 --profile FILE` printed 510 runs won (51.0%) and wrote:

  ```text
  mineswept-profile 1
  runs 1000
  wins 510
  elites 124
  puzzles 146
  level 0 runs 1000 wins 510 best 6
  ```
- [x] 4.3 Verify the target tests are untouched: `cargo test --release -p mineswept-sim -- --ignored` passes with the same win rate as before (51.1% for the solver on base seed 0).

  Result: the 3 target tests pass in 139 s, and the solver still wins 1,023 of 2,000 runs (51.1%, CI 49.0–53.3%).

## 5. Docs and wrap-up

- [x] 5.1 Update the README:
  - `meta/` in the workspace layout;
  - a short section on the profile and its save format, with an example file;
  - `runs --profile` in the simulator's usage.
- [x] 5.2 Run `scripts/ci.sh` and record the result here.

  Result: all checks passed, including both clippy runs, the tests and the wasm check. The first run failed clippy's `too_many_lines` on `play_run`, so the tally now lives in `RunRecord` and is fed by `RunRecord::count`.
- [x] 5.3 Push `feature/save-profile` and open a pull request into `develop`, with approval.

## Workflow follow-up

- Merge the pull request from `feature/save-profile` into `develop`, with approval.
- Archive the change: sync the new `profile` spec and the `sim` delta, check that `openspec validate --specs --strict` passes, and push the archive commit to `develop`, with approval.
- Next card: run-setup (`Run::new(seed, setup)`, with replays recording the setup).
