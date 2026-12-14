# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/milestones-unlocks` (from `develop`), verify that `scripts/ci.sh` passes before any change.

## 2. Milestones and unlocks (`crates/meta`)

- [x] 2.1 Add `unlocks.rs` (design, Decision 1):
  - `Milestone` with `ALL`, `name()`, `title()`, `unlocks()` and `met()`;
  - `Unlock`;
  - the fresh content and threshold constants;
  - re-exports from `lib.rs`.

  Tests:
  - every relic, event and loadout is fresh (or Standard), or unlocked by exactly one milestone;
  - each milestone's `met` at and around its threshold;
  - "Hoard needs an ending": an abandoned run with 150 gold doesn't meet Hoard.

## 3. Summaries from a setup (`crates/meta`)

- [x] 3.1 Add `relics` and `gold` to `RunSummary`; add `Tally::with_setup` and `RunSummary::from_events_with`, keeping `Tally::new` and `from_events` on the default setup (design, Decision 2). Tests:
  - per-event unit tests for `RelicTaken`, `GoldEarned`, `GoldGained`, `GoldSpent` and `Bought`;
  - "Relics and gold at the end" (Scout);
  - "Summary matches the run": scripted runs over 20 seeds for each loadout, comparing with `run.view()` at the end;
  - existing summary tests pass with the new fields.

## 4. Profiles earn milestones (`crates/meta`)

- [x] 4.1 Add `Profile.milestones`, make `record` return newly earned milestones, and add `relic_pool`, `event_pool`, `loadouts` and `setup` with `LockedLoadout` (design, Decision 3). Tests:
  - "New profile's content";
  - "First milestone", "Earned once", "Several at once", "Puzzles across runs";
  - "Unlocked relic", "Everything unlocked";
  - "Fresh setup", "Locked loadout", "Fully unlocked setup" (equals `RunSetup::DEFAULT`);
  - the updated "First run recorded".
- [x] 4.2 Format version 2 (design, Decision 4):
  - milestone lines;
  - `UnknownMilestone` and `MilestoneOrder` errors;
  - the milestone consistency checks;
  - reading version 1 with derived milestones.

  Tests:
  - "Written profile" and "Milestones written" (exact text);
  - round trips of profiles built by recording random summaries;
  - "Unknown milestone", a repeated milestone and an out-of-order one;
  - "Milestone without its record" and "Missing milestone", and Two elites with 1 elite;
  - "Version 1 profile", and a version 1 file with a `milestone` line failing as an unknown key;
  - "Newer version" with version 3.

  Update the format's module docs.
- [x] 4.3 Verify: `cargo test -p mineswept-meta` and clippy pass.

## 5. Simulator (`crates/sim`)

- [x] 5.1 Start `RunRecord`'s tally with `Tally::with_setup(0, options.setup)`. Extend the CLI test `runs_write_a_profile` to check the profile reads back with milestones, including Win when any run won, and still matches the printed wins.
- [x] 5.2 Add `progress` and `ProgressReport`, and the `progress` subcommand with its flags and usage text (design, Decision 5). Tests:
  - "Pools grow with the profile": the run after Floor 3 is earned has Spyglass in its pool;
  - two runs of the same arguments give the same report;
  - CLI tests "Progress printed" and a bad flag exiting with status 2.
- [x] 5.3 Add the ignored release test `progression`, and run it with the other target tests (`cargo test --release -p mineswept-sim -- --ignored --nocapture`). Record here the solver's and the fallible agent's earning run for each milestone. If any milestone misses 200 runs for the solver, stop and bring the measurements and a proposed threshold to the user. The other targets must pass unchanged.

  Measured (base seed 0, cautious paths, no hints), the run that earned each milestone:

  | Milestone | Solver | Fallible |
  |---|---|---|
  | Floor 3 | 1 | 1 |
  | Floor 5 | 1 | 4 |
  | Two elites | 28 | not earned |
  | Three puzzles | 15 | 25 |
  | Three relics | 115 | not earned |
  | Hoard | 21 | 21 |
  | Win | 1 | not earned |

  The solver earns every milestone; Three relics is the slowest, at run 115. The fallible agent, which never wins without hints, earns four in 200 runs. difficulty, scouting_pays, economy and loadouts_balanced pass unchanged (Standard 51.1%, Scout 52.5%, Hoarder 52.2%).

## 6. Docs and wrap-up

- [x] 6.1 Update the README:
  - a Profile section on milestones, unlocks, fresh content and format version 2;
  - `progress` in the simulator table and a short "Progress" section with the measured runs;
  - the fresh-pool win rates (solver 54.7%, fallible 8.0%) next to the full pools.
- [x] 6.2 Run `scripts/ci.sh` and the release target tests, and record the results here.

  `scripts/ci.sh`: all checks passed. Release targets (`cargo test --release -p mineswept-sim -- --ignored --nocapture`, 141 s): difficulty, scouting_pays, economy, loadouts_balanced and progression all pass; numbers under 5.3.
- [x] 6.3 Push `feature/milestones-unlocks` and open a pull request into `develop`, with approval.

## Workflow follow-up

- Merge the pull request from `feature/milestones-unlocks` into `develop`, with approval.
- Archive the change:
  - create the new `unlocks` main spec by hand;
  - sync the profile and sim deltas;
  - check that `openspec validate --specs --strict` passes;
  - push the archive commit to `develop`, with approval.
- Next card: ascension (ladder levels in `RunSetup`, unlocked by wins, with records per level).
