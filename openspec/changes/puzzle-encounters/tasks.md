# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/puzzle-encounters` (from `develop`), verify that `scripts/ci.sh` passes before any change.

## 2. Puzzle generation (`crates/run`)

- [x] 2.1 Move `mineswept-solver` from `[dev-dependencies]` to `[dependencies]` in `crates/run/Cargo.toml`. Verify with `cargo tree -p mineswept-run` that the solver depends only on `core`, so there is no cycle.
- [x] 2.2 Add `puzzles.rs` (design, Decision 3), with:
  - the tuning constants `PUZZLE_CONFIG`, `PUZZLE_HIDDEN`, `PUZZLE_ATTEMPTS`, `PUZZLE_GOLD` and `PUZZLE_HINTS`;
  - `Draw::Puzzle` with its own salt in `relics.rs`;
  - the reward draw first, with a relic reward named by `event_relic` and falling back to gold;
  - the candidate loop: reveal the centre, choose hidden tiles with no 0 next to them, reveal the rest, and accept a candidate on an exact analysis that proves a hidden tile safe.

  Tests: "Puzzle board" (6 × 6, 8 mines, 11 covered, no flags), "A safe tile is proven" over 10,000 seeds × floors 2–5, recording the largest attempt count in this task, "Same seed, same puzzle", "Relic reward" and "No relic left".

  Result: over 40,000 puzzles (10,000 seeds × floors 2–5), every one has an exact proof of a safe hidden tile, and the most candidates any needed was 4 of the 200 allowed. The sweep takes about 9 s in a debug build.
- [x] 2.3 Verify: `cargo test -p mineswept-run` and clippy pass.

## 3. Puzzles in runs (`crates/run`)

- [x] 3.1 In `map.rs`, add `Encounter::Puzzle`. Set `ENCOUNTER_KINDS = 4` and weights `[1, 1, 2, 1]` on floors 2–5, map kind index 3 to `Puzzle`, and make `has_board()` true for it (design, Decision 4). Update the pinned-map test: columns, elites, scout sides and shops stay the same, while kinds and events get new expectations. Tests: "All kinds", "Both kinds", "Pinned map with puzzles", and the existing elite-chance and "Tables don't move the map" tests unchanged.
- [x] 3.2 In `lib.rs`, add the `puzzle` field, built in `enter`. Add:
  - `PuzzleOpened`, after a `RoomEntered` that carries the puzzle's board;
  - `RunView::board()` falling back to the puzzle's board, and `RunView::puzzle()`;
  - `cleared()` counting an answered puzzle as cleared (design, Decision 1).

  Tests: "Entering a puzzle", "Puzzle has no options", "Reading a puzzle", "Answer before moving on", and "Entering an encounter room" unchanged for the other kinds.
- [x] 3.3 Route `RunAction::Board` to the open puzzle:
  - flags pass through;
  - a reveal answers, emitting `PuzzleAnswered`, then the reward's gain through a `gain` helper shared with `choose`, then `RoomCleared`;
  - chords are refused with `PuzzleChord`, later actions with `PuzzleAnswered`, and `Hint` with `NoHintsInPuzzles` (design, Decision 2).

  Tests: "Solving a puzzle", "Failing a puzzle" (no health lost, Charm not spent), "Flags before answering", "No chords or hints", "One answer", "Reading an answered puzzle", and a replay of a run through a puzzle.
- [x] 3.4 Verify: `cargo test -p mineswept-run`, clippy and the replay tests pass.

## 4. Simulator (`crates/sim`)

- [x] 4.1 In `runs.rs`, play puzzles through the board branch:
  - no hints while a puzzle is open;
  - the action limit from the puzzle's board;
  - puzzle moves not counted as guesses, and puzzle mines not counted as mine hits.

  Count `puzzles`, `puzzles_solved`, `puzzle_gold` and `puzzle_hints` in `RunRecord`, add the gold and hint columns to the balance checks, and add "puzzles per run" and "puzzles solved per run" to the report. Tests: "Solver solves every puzzle", "No hint in a puzzle", "Failed puzzle is no mine hit" (with the `random` agent), "Puzzles counted", and "Encounters counted" unchanged.
- [x] 4.2 Verify: `cargo test -p mineswept-sim` and clippy pass. Then run `cargo test --release -p mineswept-sim -- --ignored --nocapture`, and record here:
  - the solver's win rate;
  - the share of `rules` runs that end before floor 5;
  - each seed's per-purchase lines;
  - puzzles per run.

  If a target fails, stop and ask before tuning anything.

  All three passed in 141 s, with no tuning:
  - **Solver, cautious:** 51.1% won (95% CI 49.0% to 53.3%), up from 50.5%.
  - **Rules, random:** 87.7% of runs ended on floors 1 to 4.
  - **Puzzles in the sample report** (solver, cautious): 0.16 puzzles entered and 0.16 solved per run.

  | Base seed | Hint each | Heal each | Relic each | Scouting | Wanting |
  |---|---|---|---|---|---|
  | 0 | +0.117 | +0.066 | +0.093 | +26.7 | 66.3% |
  | 1 | +0.109 | +0.060 | +0.082 | +30.6 | 64.8% |
  | 2 | +0.122 | +0.059 | +0.102 | +29.7 | 65.3% |

## 5. App (`crates/app`)

- [x] 5.1 In `map_view.rs`, give entered puzzles their own colour, distinct from every other kind. Test: "Entered puzzle", with the existing map colour test extended to puzzles.
- [x] 5.2 In `hud.rs`, show the puzzle line while it is open (goal and reward, naming a relic), and "solved" or "failed" once answered. Tests: "Puzzle on the board screen" for the HUD text, and the solved and failed lines.
- [x] 5.3 Check that the hint key shows nothing and spends nothing in a puzzle, and that the flow tests in `anim.rs` cover a puzzle's `RoomEntered` (board screen) and its `RoomCleared` (pause, then map). Test: "No hint in a puzzle".
- [x] 5.4 In `dev/script.rs`, mark entered puzzles `p` in the map dump, follow the board dump with the puzzle's reward and answer, and make `solve` stop after the puzzle's one reveal. Tests: "Dump in a puzzle", "Puzzle on the map", "Solving a puzzle by script" and "Chord refused".
- [x] 5.5 Verify: `cargo test -p mineswept-app --features dev` and clippy pass.

## 6. Docs and wrap-up

- [x] 6.1 Update the README:
  - the encounter kinds and weights;
  - the puzzle rules and rewards;
  - the map legend and the dump letter `p`;
  - the simulator's handling of puzzles and the new report lines;
  - the re-measured runs table and sample report;
  - that `run` now depends on the solver.
- [x] 6.2 Run `scripts/ci.sh`. Then play a scripted run (`MINESWEPT_SCRIPT`) on a seed with an early puzzle: enter it, `dump`, `hud`, `solve`, `hud`, and take a screenshot of the puzzle screen. Record the seed and the results here.

  `scripts/ci.sh`: all checks passed. Seed 6 (a puzzle in column 1 of floor 2), `solve enter:1 state dump hud shot:… f0,0 c2,2 key:h hud solve hud dump`:
  - **Found and fixed:** the first run showed the puzzle with all 36 tiles hidden. `spawn_board` drew every new board hidden and only events revealed tiles. It now draws each tile as the view shows it, with a test (`tiles_spawn_as_the_board_shows_them`).
  - **On entering:** the dump shows the board with 11 covered tiles and `puzzle: Puzzle: reveal a safe tile for 2 hint charges`, and the HUD shows the same line under Floor 2/6, Mines 8, Hints 2.
  - **Before answering:** the flag counts (Flags 1), and the chord and the hint key are refused, with the hint charges still 2.
  - **After `solve`:** the map is shown with Hints 4 and Health 3/3, and the dump marks the room `p1`.
  - **Screenshot:** this time it rendered. It shows the board with its numbers and the HUD's puzzle line.
- [x] 6.3 Push `feature/puzzle-encounters` and open a pull request into `develop`, with approval.

## Workflow follow-up

- Merge the pull request from `feature/puzzle-encounters` into `develop`, with approval.
- Archive the change: sync the encounters, dungeon-map, run, run-view, dev-tools and sim deltas, check that `openspec validate --specs --strict` passes, and push the archive commit to `develop`, with approval.
- Next: re-check the targets on `develop` and cut the v0.5.0 release branch.
