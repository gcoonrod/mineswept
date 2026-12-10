# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/run-economy` from `develop`, and verify that `scripts/ci.sh` passes

## 2. Charges and gold in `mineswept-run`

- [x] 2.1 Add `STARTING_HINTS`, `RunAction::Hint`, `RunEvent::HintUsed`, `RunRejection::{NoHintCharges, NothingToHint}` and `RunView::hint_charges`, with rustdoc. Tests:
  - a new run has 2 charges;
  - a hint spends one;
  - with none left it is refused and changes nothing;
  - after the board is won it is refused and keeps the charges;
  - after the run ends it is refused;
  - `Run::replay` reproduces the charges.
- [x] 2.2 Add `ROOM_GOLD`, `ELITE_GOLD`, `RunEvent::GoldEarned` and `RunView::gold`, and update the event-order docs. Tests:
  - the first room gives 10;
  - an elite gives 25, with totals;
  - the last floor's gold comes before `RunWon`;
  - a lost board earns nothing;
  - replay reproduces the gold.

## 3. Game

- [x] 3.1 Add `Game::use_hint`, and make `hint_on_key` spend charges in runs:
  - showing the same hint again costs nothing;
  - with no charges, no frame is shown and the HUD says "no hints left";
  - single boards stay free and counted.

  Tests: the pure helpers in `hint.rs`, and `flow` mapping `HintUsed` and `GoldEarned` to `Stay`.
- [x] 3.2 Make the HUD's run lines show `Gold` and charges left. Update the `hud_text` tests, and the README Playing section.
- [x] 3.3 Scripted checks:
  - `MINESWEPT_SEED=0 MINESWEPT_SCRIPT="hud key:h hud key:h key:h r4,4 key:h hud"` shows the charges going down and "no hints left";
  - `solve hud` after the first room shows `Gold 10`.
  - Ran seed 0 with `hud key:h hud key:h hud r4,4 key:h hud r0,0 key:h hud solve hud`. The HUD read `Hints 2`, then `Hints 1` with "hint: safe", then still `Hints 1` after the repeated H, then `Hints 0` after the reveal, then "no hints left". The cleared room read `Gold 10   Hints 0`.

## 4. Simulator

- [x] 4.1 Add the hint option to `play_run`, and hints used and gold to `RunRecord`. Tests:
  - with the option, the rules agent's guesses become hints until the charges run out;
  - without it, the charges stay at 2;
  - records replay;
  - the same seed gives the same record.
- [x] 4.2 Add hints used and gold to `RunBatchReport` and its `Display`, and the `--hints` switch with usage. Tests: CLI parsing, the header saying `hints on`, and hints per run above 0.
- [x] 4.3 Measure in release (2,000 runs each): the rules agent with and without hints, under both path policies, and the solver with cautious paths. Record them here. Run the ignored release tests and check they still pass.

### Measurements

Release build, 2,000 runs from base seed 0. "Early" is the share of runs that ended on floors 1 to 4.

| Agent, path | Hints | Won | Early | Guesses per run | Hints used | Gold per run |
|---|---|---|---|---|---|---|
| rules, random | off | 0.1% (0.0–0.3) | 90.2% | 11.10 | 0.00 | 26.1 |
| rules, random | on | 0.0% (0.0–0.2) | 88.0% | 10.77 | 2.00 | 28.4 |
| rules, cautious | off | 0.1% (0.0–0.3) | 83.7% | 11.27 | 0.00 | 26.8 |
| rules, cautious | on | 0.1% (0.0–0.4) | 79.3% | 11.12 | 2.00 | 28.9 |
| solver, cautious | off | 50.7% (48.6–52.9) | 9.1% | 10.40 | 0.00 | 57.8 |
| solver, cautious | on | 50.7% (48.6–52.9) | 9.1% | 10.40 | 1.98 | 57.8 |

Findings:
- **Hints add nothing for the solver.** Its results are identical with hints, because a guess hint is the tile with the lowest chance of a mine, which is the same tile it picks anyway. The solver's figure therefore stands for a player with unlimited hints.
- **Two charges barely help the rules agent.** It guesses about 11 times per run; with 2 charges, its runs end a little later (early endings drop from 90.2% to 88.0%), but it still almost never wins. The rules agent is too weak to serve as the reference player for `economy-tuning`, which needs to choose one between it and the solver.

`cargo test --release -p mineswept-sim -- --ignored`: `difficulty` and `scouting_pays` both still pass.

## 5. Docs and checks

- [x] 5.1 Update the README:
  - Playing: hint charges and gold;
  - Runs: rules for gold and charges;
  - Simulated runs: `--hints` and the measured table.

  Verify that the documented commands run as written.
- [x] 5.2 Run `scripts/ci.sh`, and play a scripted run to the end that uses hints.
  - `scripts/ci.sh` passed. Seed 8, `key:h solve enter:2 key:h solve` and so on to the last floor: "Dungeon cleared!" with `Health 2/3   Gold 75   Hints 0` (five ordinary rooms and one elite).

## 6. Hosted verification

- [x] 6.1 Push `feature/run-economy` and open a pull request into `develop`. Verify that all three CI jobs pass.
  - PR #14. First push: fmt/clippy 34s, test 1m39s, web build 47s.
  - Greptile raised two P2 comments, both fixed: the README's `play_run` example lacked the `hints` argument; and the hint key's rules lacked tests, so they now live in `press_hint` and `clear_hint`, tested through a run and a single board.
  - After the fix: fmt/clippy 34s, test 1m47s, web build 46s.

## Workflow follow-up

- Implement on `feature/run-economy` from `develop`, and merge into `develop` through the pull request from task 6.1.
- Archive this change after the merge, syncing `run`, `board-view`, `run-view` and `sim`.
- The next v0.4 card is `shop-rooms`.
