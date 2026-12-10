# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/run-core` from `develop`, and verify `scripts/ci.sh` passes before any change

## 2. Boards that survive mine hits

- [x] 2.1 Add `MineHits`, `Board::with_mine_hits`, `Board::mine_hits` and `BoardView::mines_hit` to `mineswept-core`. Detonate mines without ending the board, and count detonated neighbours as flags for chords. Update the `MineHit` docs, with a rustdoc example. Tests:
  - surviving a reveal;
  - a chord into two mines;
  - a chord beside a detonated mine with no flags;
  - flagging a detonated tile is refused;
  - winning after mine hits;
  - ordinary boards still lose, and the existing pinned layouts and replays are unchanged.
- [x] 2.2 Read detonated tiles as known mines in `mineswept-solver` (`Cell::Mine`, numbers and the mine total reduced, no knowledge entry), with `*` in the test notation. Tests:
  - a 1 beside a detonated mine proves its other neighbour safe;
  - brute-force agreement on small views with detonated tiles;
  - `recommend()` and `hint()` never point at a detonated tile;
  - soundness over 1,000 surviving 9×9 boards played by proven moves and recommended guesses.

## 3. The run

- [x] 3.1 Create `crates/run` (`mineswept-run`) with `Run`, `RunAction`, `RunEvent`, `RunRejection`, `RunStatus`, `RunView`, `FLOORS`, `STARTING_HEALTH`, `room_seed` and `Run::replay`. Add crate docs with an example. Tests:
  - a new run's state;
  - the floor table never gets easier;
  - pinned room seeds, and the same boards for the same seed however earlier rooms were played;
  - reveals and refused board actions;
  - health loss, including two mines in one chord, and the last health;
  - `NextRoom` refused before a room is cleared, and entering the next room after;
  - winning the last room;
  - refusals after the run ends;
  - the view;
  - replay giving identical events and final states, for 150 whole runs played by the solver (a dev-dependency) and 1,000 runs played by random reveals, flags and chords.

  Changed from 1,000 solver-played runs. Those took 40 s in an unoptimised test build; the split takes 6 s. It still reaches the last room, and the random runs add mine hits and lost runs. In the 1,000-run trial, the solver won 838 runs with 3 health, so the floor table is easy; `run-sim` will tune it.
- [x] 3.2 Update the README: a Runs section with the floor table and the health rule, `run/` in the workspace layout, and `run` in the list of engine-free crates. Verify the documented examples build and run.

## 4. Hosted verification

- [x] 4.1 Push `feature/run-core` and open a pull request into `develop`; verify all three CI jobs pass and the warm run stays under 5 minutes (PR #9: fmt, clippy 32s; test 1m17s; web build 51s.)

## Workflow follow-up

- Implement on `feature/run-core` from `develop`, and merge into `develop` through the pull request from task 4.1.
- Archive this change after the merge, creating the `run` spec and syncing the `board` and `solver` changes.
