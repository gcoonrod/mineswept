# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/run-view` from `develop`, add `mineswept-run` to `crates/app/Cargo.toml`, and verify `scripts/ci.sh` passes

## 2. A run in the `Game` resource

- [x] 2.1 Replace `Game { board }` with `Game { play: Play }` (`Run` or `Board`), with `board_view`, `run_view`, `act`, `enter` and `seed`. Replace `Settings::board` with `single_board: Option<BoardConfig>`, and make `NewGame` build a run, or a single board when one is selected. Unit tests: `act` wraps a single board's events; `enter` is refused on a single board and accepted after a solver-cleared room; and a new game builds a run by default.
- [x] 2.2 Make `EventQueue` hold `RunEvent`s and make `play_events` handle each kind as in the design: `GameWon` only ends single boards; `RoomCleared` starts the `RoomPause`; `RunWon` / `RunLost` go to `GameOver`; and `RoomEntered` spawns the room's board and returns to `Playing`. Add `AppState::Map`. Despawn board tiles when entering `Map`. Update the existing queue tests to `RunEvent`, and add a test that a pause followed by `RunWon` ends the run without showing the map.

## 3. The map screen

- [x] 3.1 Add `map_view.rs`:
  - the layout, with floor 0 at the bottom;
  - `room_look` for fogged, reachable, ordinary, elite and current rooms;
  - danger labels, and hover on reachable rooms;
  - the current-room frame;
  - `FitArea` for the map;
  - `ChooseRoom(column)`, applied in `Map` through `Game::enter`.

  Unit tests for `room_look` and the layout.
- [x] 3.2 HUD and banners: a pure `hud_text` for a room (elite included), the map and a single board; and run-won and run-lost banners. Unit tests for `hud_text`.
- [x] 3.3 Hints: count per run (reset on `NewGame` only); clear the shown hint on room entry and on leaving `Playing`; read `game.board_view()`. Extend the hint tests where they cover the logic.

## 4. Developer tools

- [x] 4.1 `MINESWEPT_BOARD` selects single boards (an invalid value warns and keeps runs); `MINESWEPT_SEED` seeds the first run; `MINESWEPT_NO_GUESS` applies to single boards only, and warns in a run. Update the module docs, and the dev tests for the new meanings.
- [x] 4.2 Script steps `enter:C`, `pick:C` and `solve`; a map `dump`; `state` covering `Map`; and the `RoomPause` counted as playback. Parser tests and map-dump text tests.
- [x] 4.3 Scripted checks with `cargo dev` (results recorded here):
  - `solve dump hud state pick:2 hud state` on a fixed seed;
  - a whole run cleared by `solve` and `enter:`, ending in the victory banner;
  - a run lost to revealed mines, ending in the loss banner;
  - `key:r` from the map;
  - a single-board script with `MINESWEPT_BOARD=9,9,10`, behaving as before.

  Results, all on desktop with `cargo dev`:
  - **Seed 7, the first script:** `dump` on the map showed `## ?? ?? ?? ##` above `## ## o1 ## ##` and `current 0,2`. The HUD read `Floor 1/6 cleared … Hints 0 … Seed 7`. `pick:2` entered the elite room the danger number had warned of: the HUD read `Floor 2/6 … Mines 15 … Elite`, then 81 hidden tiles and state `Playing`.
  - **Whole runs:** `solve enter:2` ×5, then `solve`, won seeds 7, 8 and 9 on floor 6, each ending with `Dungeon cleared!  Press R for a new run` and state `GameOver`.
  - **A lost run:** revealing all 81 tiles in order on seed 7 gave `Health 0/3`, `Out of health.  Press R for a new run` and `GameOver`. A later click changed nothing.
  - **R from the map:** started a new run with a fresh seed, floor 1, 3 health, 0 hints and state `Playing`.
  - **Hints:** a hint in the first room was still counted on floor 2 (`Hints 1`).
  - **Refusal:** `enter:0` logged `refused room in column 0: Unreachable`, and the map stayed.
  - **Single boards:** `MINESWEPT_BOARD=9,9,10` with `MINESWEPT_NO_GUESS=1` swapped the board and ended in `Board cleared!  Press R for a new board`. `MINESWEPT_NO_GUESS=1` alone warned that runs ignore it.

## 5. Docs and checks

- [x] 5.1 Update the README:
  - Playing: runs, the map screen, health, R for a new run, and hints per run;
  - Runs: the game now plays them;
  - the developer table and script steps: `MINESWEPT_BOARD`, `MINESWEPT_NO_GUESS`, `enter:`, `pick:` and `solve`.

  Verify that the documented commands run as written.
- [x] 5.2 Run `scripts/ci.sh`, and build the web version with `scripts/build-web.sh`. Verify both pass, and note the wasm size change. (Both pass. The wasm grew by 66,697 bytes, from 28,571,133 to 28,637,830, or 0.2%.)
- [x] 5.3 Ask the user to check by hand, on desktop and in the browser:
  - a room, and the HUD's floor, health and elite marker;
  - a mine hit;
  - the map screen's fog, danger numbers, highlight and hover;
  - choosing a room;
  - both end banners;
  - R from the map.

  The user checked the desktop and browser builds; both looked right.

## 6. Hosted verification

- [x] 6.1 Push `feature/run-view` and open a pull request into `develop`. Verify that all three CI jobs pass and that the warm run stays under 5 minutes. (PR #11: fmt, clippy 41s; test 1m23s; web build 47s, after the review fix. Greptile found that `solve` could loop forever on a flagged tile. Fixed: `solve` now follows the hint, unflagging first, and stops with an error if it would repeat its moves.)

## Workflow follow-up

- Implement on `feature/run-view` from `develop`, and merge into `develop` through the pull request from task 6.1.
- Archive this change after the merge, creating the `run-view` spec and syncing the `board-view` and `dev-tools` changes.
