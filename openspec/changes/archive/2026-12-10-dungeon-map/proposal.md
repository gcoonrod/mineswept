# Proposal

## Why

This card belongs to milestone **v0.3 (dungeon + fogged map)**. It follows `run-core`, which made a run a fixed line of board rooms, one per floor.

A run should be a descent with choices: which way to go, and what risk to take. The game's premise is that the dungeon map is itself a minesweeper-style board: fogged, with danger numbers to reason from. This card gives the run that map, so the choice of the next room is a small minesweeper puzzle of its own.

## What Changes

- **A dungeon map for every run (`mineswept-run`).** The map is a grid with one row per floor and 5 rooms in each row. The run still visits one room per floor, so the `FLOORS` difficulty table still applies.
  - **Start:** the run starts in the middle room of the first floor.
  - **Moving on:** once a room is cleared, the player moves to one of the rooms touching it on the next floor. That is up to 3 rooms: diagonally left, straight ahead and diagonally right.
  - **Clearing the last floor** wins the run.
- **Elite rooms.** Some rooms are elites: the floor's board size, with more mines.
  - The first floor has none, and every later floor has 1 or 2.
  - In this milestone an elite is just a harder board. Rewards for taking one come with the economy (v0.4).
- **Danger numbers and fog.** A room's kind (ordinary or elite) is hidden until the player enters it.
  - Every room the player has entered shows its danger number: how many of its up to 8 neighbouring rooms are elites, like a minesweeper number.
  - Numbers from earlier floors overlap, so the player can deduce, or bet on, where the elites are.
- **The map from the seed.** The map, and each room's board, come from the run's seed alone. Two runs with the same seed have the same map and the same board in the same room, whatever path they take, and replays stay exact.
- **BREAKING (run API):** moving on names a room.
  - `RunAction::NextRoom` becomes an action that chooses a column on the next floor.
  - Room events and the run view identify rooms by their map position, and the view exposes the fogged map.
  - Nothing outside `crates/run` uses runs yet.
- **Docs:** the README's Runs section gains the map, elites and danger numbers.

## Out of scope

- **Playing a run, and its map, in the game:** the `run-view` card.
- **Simulating runs,** path-choosing agents, and tuning floors and elite density: the `run-sim` card.
- **A map solver,** deducing elites from danger numbers for hints or agents. This may come with `run-sim`.
- **Boss boards,** room types other than ordinary and elite boards, and rewards (v0.4 and later).
- **A saved run or a run record file.**

## Capabilities

### New Capabilities

- `dungeon-map`: the fogged map of a run. It covers the map's layout, elite rooms, danger numbers, which rooms can be reached from where, what the player may see of the map, and the map's generation from the seed.

### Modified Capabilities

- `run`: a run follows a path across its map instead of a fixed line of rooms.
  - Rooms are identified by map position, and room boards come from the seed and that position.
  - Moving on names a reachable room on the next floor.
  - The run view includes the map.

## Impact

- **`crates/run`:** a new map module, and changes to the run's actions, events, rejections, view, room seeds and tests. Pinned room seeds are pinned again.
- **README:** the Runs section.
- **Unchanged:** `crates/core`, `crates/solver`, `crates/sim` and `crates/app`.
- **No new third-party dependencies.**
