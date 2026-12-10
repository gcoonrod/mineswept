# Proposal

## Why

This card belongs to milestone **v0.3 (dungeon + fogged map)**. It is the milestone's first game card, after `fit-board-to-window`.

Mineswept is meant to be a roguelite: a run is a descent through rooms, most of them boards, getting harder with depth. Today there is only a single board. Before a map, a run view or bosses can exist, there needs to be a run: a seeded sequence of rooms that is won or lost as a whole, and that can be replayed from its seed and its actions like a single board can.

A run also needs a rule for mistakes. Today a mine ends the board. In a run that would turn one forced guess into the end of everything. Instead, a mine costs health, and the board goes on.

## What Changes

- **A new engine-free crate, `crates/run` (`mineswept-run`),** depending only on `mineswept-core`. It holds a run:
  - **Rooms:** a fixed list of board rooms, one per floor, getting larger and denser with depth. Clearing the last one wins the run.
  - **Health:** a run starts with 3 health. Each mine revealed costs 1. At 0 the run is lost.
  - **Boards:** each room's board comes from the run's seed and the room's position alone, so later cards (the map) can draw more randomness without changing which boards a seed gives.
  - **Actions in, events out:** board actions, plus moving on to the next room once a board is cleared. Events cover the board's own events, lost health, rooms entered and cleared, and the run won or lost. Actions are refused, with a reason, when they don't apply.
  - **Replay:** the same seed and the same actions always give the same run, event for event.
- **Boards that survive mine hits (`mineswept-core`).** A board option where a revealed mine is shown as detonated and the board goes on, instead of being lost. The board is still won by revealing every safe tile. Ordinary boards are unchanged, and remain the default.
- **The solver knows detonated mines (`mineswept-solver`).** On a board that survives mine hits, a detonated tile is a known mine: it counts against its neighbours' numbers and against the mine total, and is never recommended or hinted.
- **Docs:** the run in the README, with its floor table and health rule.

## Out of scope

- **The map,** branching paths and room choice: the `dungeon-map` card.
- **Playing a run in the game:** the `run-view` card. The app keeps its single board.
- **Simulating runs** and tuning the floor table: the `run-sim` card.
- **Boss boards,** rewards, healing, shops and other room types (v0.4 and later).
- **No-guess boards in runs.** Health absorbs forced guesses; no-guess boards may come later as a room type or relic.
- **A saved run or a run record file.** Runs are replayable through the API; a file format comes with the run view or the run simulator.

## Capabilities

### New Capabilities

- `run`: a seeded run of board rooms with health, its actions and events, and replay.

### Modified Capabilities

- `board`: boards that survive mine hits (detonated mines, chording next to them, winning with them on the board).
- `solver`: detonated mines are known mines.

## Impact

- **New crate:** `crates/run`.
- **`crates/core`:** a new board option and its view of detonated mines. Existing boards, events and replays are unchanged.
- **`crates/solver`:** reads detonated tiles as known mines.
- **Unchanged:** `crates/app` and `crates/sim` build as they are and don't use runs yet.
- **No new third-party dependencies.**
