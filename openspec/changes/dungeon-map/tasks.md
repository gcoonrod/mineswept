# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/dungeon-map` from `develop`, and verify `scripts/ci.sh` passes before any change

## 2. The map

- [x] 2.1 Add the `map` module to `mineswept-run`: `MAP_WIDTH`, `FLOOR_COUNT`, `MapPos`, `RoomKind`, `Map::generate`, `Map::kind`, `Map::danger` and `Map::reachable`, generated from `run_seed ^ MAP_SALT` as in the design, with rustdoc on every public item. Verify with tests:
  - the map size;
  - reachable rooms from the middle, from both edges and from the last floor;
  - across 1,000 seeds, no elites on floor 0, and 1 or 2 on every later floor, with both counts occurring;
  - danger numbers match a brute-force neighbour count on every room of many maps, corners included;
  - the same seed gives the same map;
  - a pinned elite layout for seed 0.
- [x] 2.2 Add `elite_config(floor)` (same size, `mines + max(1, mines / 4)` mines). Verify with tests that every elite config is valid, matches its floor's size, has more mines than the ordinary board, and matches the design's table.

## 3. Runs across the map

- [x] 3.1 Move `Run` onto the map: `map` and `path` replace `room`; the run starts at `(0, 2)`; `room_seed` takes a `MapPos`; room configs follow the room's kind. Verify with tests:
  - a new run's state;
  - room seeds pinned again;
  - the same board in the same room whatever path led there, including the third floor reached by two paths;
  - an elite room gets the elite config.
- [x] 3.2 Replace `NextRoom` with `Enter(column)`, add `RunRejection::Unreachable`, carry `MapPos` in `RoomCleared`, and carry `MapPos`, kind and danger in `RoomEntered`. Update the rustdoc and the crate example. Verify with tests:
  - entering before the room is cleared is refused;
  - entering an unreachable column, or one off the map, is refused and changes nothing;
  - entering a reachable room reports the kind and danger number the map holds;
  - clearing a room on the last floor wins, and `Enter` afterwards is `RunOver`.
- [x] 3.3 Add `MapView` and `MapTile` to the run view, rename `room()` / `room_count()` to `floor()` / `floor_count()`, and add `position()`. Verify with tests:
  - a new run shows only the start room, with the map's kind and danger number for it;
  - after entering a room, the rooms entered are visible and every other room is fogged;
  - `reachable()` matches `Map::reachable` for the current room.
- [x] 3.4 Move the remaining run-core tests to the map. Solver-played and random replays choose seeded random reachable columns. Verify `cargo test -p mineswept-run` passes, and that the solver replays still reach the last floor.

  The 150 solver-played runs now take 10.6 s in the `ci` profile, up from 4.5 s, because elite boards are denser. That's still small next to the test job, so the count stays at 150.
- [x] 3.5 Update the README's Runs section: the map, the start room, moving on, elites with their table, danger numbers and fog. Verify that `cargo test --doc -p mineswept-run` passes and that the README matches the constants.

## 4. Hosted verification

- [x] 4.1 Push `feature/dungeon-map` and open a pull request into `develop`. Verify that all three CI jobs pass and that the warm run stays under 5 minutes. (PR #10: fmt, clippy 27s; test 1m33s; web build 46s.)

## Workflow follow-up

- Implement on `feature/dungeon-map` from `develop`, and merge into `develop` through the pull request from task 4.1.
- Archive this change after the merge, creating the `dungeon-map` spec and syncing the `run` changes.
