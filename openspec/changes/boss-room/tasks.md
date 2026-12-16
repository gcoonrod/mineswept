## 1. Core (`crates/core`)

- [x] 1.1 Add `Board::boss_at(pos) -> Option<bool>` on the owner side (design, Decision 3): `None` off the board or before the first reveal, `Some(false)` on an ordinary board. Unit tests cover all three cases and a boss board's boss tile. Verify `cargo test -p mineswept-core`.

## 2. The boss room in the run (`crates/run`)

- [x] 2.1 The boss floor (Decision 1):
  - `BOSS_FLOOR`, `RUN_FLOORS`, `RoomKind::Boss`;
  - `Map::kind` and `Map::reachable` for the boss room;
  - the map view shows the boss room as the boss, with no danger number;
  - `Run::floor_count()` gives 7.

  Tests: "Every path reaches the boss", "Boss room" (nothing reachable), "Map size", "Seven floors", and fog "New run" with the boss shown. The existing map pins pass unchanged ("Maps unchanged", every level).
- [x] 2.2 The boss board (Decision 2):
  - `BOSS_BOARD` at 16 × 16 × 40 to start;
  - `room_config` and `room_board` for the boss;
  - entering the boss room by `Enter(2)` from any column of floor 6, any other column refused.

  Tests: "Entering the boss room", "Into the boss room from an edge", "Same boss every time", "Ordinary mines cost health".
- [x] 2.3 Winning and losing on the boss (Decision 2):
  - a lost board ends the run;
  - the boss room's clear wins the run, with no gold, shop or offer;
  - floor 6 no longer wins, and its elites offer relics.

  Tests: "The right mark", "A wrong mark", "Revealing the boss", "Charm and the boss", "Last room" (the run goes on), "The boss earns no gold". Update every run test pinned to a floor-6 win, each with a comment saying why.
- [x] 2.4 Hints and relics on the boss board: no hint while waiting (`NothingToHint`); Detector skips the boss. Tests: "No hint while waiting", "Detector skips the boss", "Ordinary boards unchanged" (Detector's picks on ordinary rooms, pinned before the change). Update the run crate docs (the module overview: the boss floor, winning). Verify `cargo test -p mineswept-run` and clippy.

## 3. Profile (`crates/meta`)

- [x] 3.1 A best floor may be 1 to `RUN_FLOORS`. Tests: "Won run" (floor 7 reached), "Best floor of the boss" (7 is read), "Best floor beyond the boss" (8 fails). The existing version 1 and version 2 fixtures still read. Verify `cargo test -p mineswept-meta`.

## 4. Simulator (`crates/sim`)

- [x] 4.1 Simulated runs play the solver's mark when the boss board waits, whichever agent plays, and spend no hint charge on it (Decision 5). Tests: "Through the boss room" (random agent, none abandoned), "Run to the end", and the existing run tests.
- [x] 4.2 The boss's ending in the run record, and the report lines: runs reaching the boss, and how they ended; floor 7 in the per-floor ends; `floors_cleared` with `RUN_FLOORS`. Tests: "Boss lines add up", and "Counts add up" with floor 7.
- [x] 4.3 Tune (Decision 4):
  - `BOSS_BOARD` first, until the solver's cautious-path win rate over 2,000 runs from base seed 0 is in 45–55% and at least 80% of the runs reaching the boss beat it;
  - the floor table's mine counts only if no boss size gets there, and if so, bring the numbers to the user first.

  Add the release test "The boss is beatable", and "The solver never marks wrong" (no wrong marks over the same runs). Record each candidate and the chosen value here.

  Measured (`runs --agent solver --path cautious --runs 2000`, release, base seed 0):

  | Boss board | Win rate (95% CI) | Reached the boss | Beaten | Lost on the boss | Wrong marks | Lost to health |
  |---|---|---|---|---|---|---|
  | none (before) | 51.1% (49.0–53.3) | – | – | – | – | – |
  | **16×16×40** | **49.5% (47.3–51.6)** | 1,023 | 989 (96.7%) | 2 | 0 | 32 |

  The starting value meets both targets, so it stays, and the floor table is untouched. The two boss targets are asserted in the `difficulty` release test.
- [x] 4.4 Re-run every release target of `mineswept-sim` and `mineswept-run`: difficulty (both players), economy, loadout balance, ladder, progress target. Record the new numbers here. If any target leaves its band, stop and bring it to the user before retuning anything else.

  All 7 release targets pass (`cargo test --release -p mineswept-sim -p mineswept-run -p mineswept-meta -- --ignored`, 2 min 48 s); nothing needed retuning. With the boss:
  - **difficulty:** solver, cautious 49.5% (47.3–51.6); rules, random 0.0%, with 87.7% of its runs ended on floors 1 to 4;
  - **boss:** 1,023 cautious solver runs reach it, 96.7% beat it, 0 wrong marks;
  - **scouting pays:** solver, random paths 23.4% (21.5–25.3);
  - **economy:** fallible, cautious, hints on: 7.4%, 7.2% and 6.5% on base seeds 0, 1 and 2;
  - **loadouts:** Standard 49.5%, Scout 50.6%, Hoarder 50.4%;
  - **ladder:** levels 0 to 5 win 49.5%, 48.3%, 33.5%, 20.0%, 20.0%, 7.8%;
  - **progress:** from a new profile, the solver wins 104 of 200 runs, the fallible agent 0.

## 5. App (`crates/app`)

- [x] 5.1 Map: draw the boss room above the middle of the last row, as the boss, always visible, highlighted when reachable, and entered by a click. The map still fits the window. Verify with a test of the map layout and a screenshot from a dev script of a run on floor 6, checked by eye.
- [x] 5.2 HUD and input:
  - "floor N of 7";
  - while the board waits, the prompt to mark the boss;
  - a click with either button on a covered tile sends the mark, and a click on a revealed tile does nothing.

  Tests: "Floor and health" (floor 2 of 7), "Waiting for the mark", "Marking a tile", "Revealed tiles ignore clicks".
- [x] 5.3 Recommendation callers (hint glow, auto-play, dev scripts) handle `rec.mark`. Run end: banners for "Run won" (the mark) and "Lost to the boss". Check a lost boss board's playback with a dev script and a screenshot (design, Risks). Verify `cargo test -p mineswept-app` and the dev build.

## 6. Docs and wrap-up

- [x] 6.1 Update the README:
  - the run: the boss floor, the boss room's rules, and winning;
  - the map screen;
  - the new win rates and per-floor ends, and the boss lines in the runs report;
  - the economy and loadout tables if they changed.
- [x] 6.2 Run `scripts/ci.sh` and the release target tests, and record the results here.

  `scripts/ci.sh`: all checks passed. The release targets pass as recorded in 4.4; `difficulty` was run again after the final refactor of `play_run` and gave the same numbers.

  Visual check (seed 4, dev scripts, screenshots checked by eye):
  - the map shows the boss room above the middle, highlighted from floor 6;
  - while the board waits, the HUD asks for the mark, and a left click on a revealed tile changes nothing;
  - a right click on a wrong covered tile loses with 2 of 3 health left ("The boss won.") and plays back every mine;
  - `solve` marks the boss and wins ("The boss is beaten: dungeon cleared!").

  Follow-up for boss-view: in the playback, neither the boss nor a wrong mark looks different from the other mines.
- [ ] 6.3 Ask the user to play a run to the boss in the app (desktop and web), and record what they report.

## Workflow follow-up

- Push `feature/boss-room` and open a pull request into `develop`, with approval.
- Merge it into `develop` after review, with approval.
- Archive the change:
  - create the new `boss-room` main spec by hand;
  - sync the run, dungeon-map, profile, sim and run-view deltas;
  - check that `openspec validate --specs --strict` passes;
  - push the archive commit to `develop`, with approval.
- Next card: boss-view (the boss board's own look, the mark's confirmation and the victory moment).
