# Design

## Context

**`mineswept-run` today** (from `run-core`):
- `Run { seed, room, board, health, status }`.
- `RunAction { Board(Action), NextRoom }` and `RunRejection { Board, RoomNotCleared, RunOver }`.
- `RunEvent::RoomEntered { room: usize, config, seed }` and `RoomCleared { room: usize }`.
- `RunView` exposes `room()`, `room_count()`, `health()`, `status()` and `board()`.
- `FLOORS: [BoardConfig; 6]` holds one board per floor.
- `room_seed(run_seed, room)` mixes `ROOM_SALT` and the room index into a `GameRng`.
- `GameRng` (ChaCha8, value-stable) offers `next_u64`, `below` and `partial_shuffle`.

Nothing outside `crates/run` uses runs: the app and the simulator still play single boards.

**Crates touched:**
- `crates/run` only, plus the README.
- `crates/core`, `crates/solver`, `crates/sim` and `crates/app` don't change.
- The map is a game rule, so it lives in the engine-free run crate; Bevy will only draw it (`run-view`).

## Goals / Non-Goals

**Goals:**
- A map that a view can draw and a simulator can choose paths on, from `RunView` alone.
- The map and every room's board depend only on the run's seed and the room's position.
- The player's view never leaks fogged information.

**Non-Goals:**
- Deducing elites from danger numbers (a map solver).
- Tuning: the width, the elite counts and the elite mine bonus are first guesses, for `run-sim` to measure.

## Decisions

### Map types: a new `map` module in `crates/run`

```rust
pub const MAP_WIDTH: usize = 5;
pub const FLOOR_COUNT: usize = FLOORS.len();

pub struct MapPos { pub floor: usize, pub column: usize }
pub enum RoomKind { Ordinary, Elite }

pub struct Map { elites: [[bool; MAP_WIDTH]; FLOOR_COUNT] }
impl Map {
    pub fn generate(run_seed: u64) -> Self;
    pub fn kind(&self, pos: MapPos) -> RoomKind;
    pub fn danger(&self, pos: MapPos) -> u8;                 // elites among the up to 8 neighbours
    pub fn reachable(pos: MapPos) -> impl Iterator<Item = MapPos>;  // next floor, column -1..=+1
}
```

- **`Map` is public and pure,** so tests and `run-sim` can reason about it.
- **The run never hands the full `Map` to a frontend.** Frontends read the fogged `MapView` (below).
- **A fixed array, not a `Vec`:** the size is a constant, and `Run` stays `Clone + Eq` cheaply.

*Alternative:* a general graph of nodes and edges. Rejected: the user chose a grid of floors, and a grid makes danger numbers a plain neighbour count, like a board.

### Generation

- **A separate generator:** `GameRng::new(run_seed ^ MAP_SALT)`, with its own salt, so the map never shares a stream with room boards.
- **Floor 0 draws nothing.**
- **Each later floor, in order:**
  - draws its elite count, `1 + below(2)`;
  - then `partial_shuffle`s the columns `[0, 1, 2, 3, 4]` by that count;
  - the first `count` columns become elites.
- **Fixed draw order:** a later change that draws more from the map's generator (boss rooms, other kinds) must draw after this sequence, or change `MAP_SALT`, so existing maps stay as they are.

*Alternative:* a fixed elite density per tile (a Bernoulli draw per room). Rejected: it allows floors with 0 or 4 elites, and the spec promises 1 or 2.

### Room boards

- **`room_seed(run_seed, pos: MapPos)`** keeps its formula, with the room index `floor * MAP_WIDTH + column`. A board depends on its position, never on the path taken.
- **Room configs:**
  - an ordinary room uses `FLOORS[floor]`;
  - an elite uses `elite_config(floor)`: the same size, with `mines + max(1, mines / 4)` mines.

| Floor | Ordinary | Elite |
|---|---|---|
| 1 | 9×9/12 | 9×9/15 |
| 2 | 12×12/22 | 12×12/27 |
| 3 | 16×16/40 | 16×16/50 |
| 4 | 16×16/46 | 16×16/57 |
| 5 | 30×16/99 | 30×16/123 |

  Every elite board leaves room for the safe first reveal (a test validates each config).
- **Floor 0's configs:** the formula also applies to floor 0, but floor 0 never has elites.
- **The kind decides the config; the position decides the seed.**
- **The start room `(0, 2)` now has room index 2,** so the room seeds pinned by `run-core` change. No saved runs exist, so the seeds are pinned again and the change is noted in the commit.

### Actions, events, rejections

```rust
pub enum RunAction { Board(Action), Enter(usize) }    // column on the next floor
pub enum RunRejection { Board(Rejection), RoomNotCleared, Unreachable, RunOver }
RunEvent::RoomCleared { room: MapPos }
RunEvent::RoomEntered { room: MapPos, kind: RoomKind, danger: u8, config: BoardConfig, seed: u64 }
```

- **`Enter(column)` checks, in order:**
  1. the run is in progress (`RunOver`);
  2. the room is cleared (`RoomNotCleared`);
  3. `column` is reachable (`Unreachable`, which covers both a column off the map and one too far away).
- **Last floor:** clearing a room on the last floor wins the run, so `Enter` after that is `RunOver`; an unreachable next floor never comes up.
- **Event order is unchanged** from `run-core`. `RoomEntered` carries the newly visible kind and danger number, so a frontend can animate the reveal from events alone.

*Alternative:* `Enter(MapPos)`. Rejected: the floor is always the next one, so naming it would only add an error case.

### The run's state and view

- **`Run` gains** `map: Map` and `path: Vec<MapPos>`, the rooms entered, in order; the last is the current room. `room: usize` goes.
- **Floor count:** `path` has at most `FLOOR_COUNT` entries.
- **`RunView` changes:**
  - `room()` / `room_count()` become `floor()` / `floor_count()`;
  - it adds `position() -> MapPos` and `map() -> MapView`.
- **`MapView` methods:**
  - `width()`, `floors()` and `current()`;
  - `tile(pos) -> MapTile`, where `MapTile` is `Fogged` or `Entered { kind, danger }`;
  - `reachable()`: the rooms `Enter` would accept once the room is cleared.
- **`MapView` borrows the run** and answers `tile` from `path`, so fogged kinds can't leak through it.

### Tests and docs

- **Map tests** (in `crates/run/src/tests.rs` or a `map` test module):
  - size and reachability, including the edges and the last floor;
  - across 1,000 seeds: no elites on floor 0, 1 or 2 on every later floor, and both counts occurring;
  - danger equals a brute-force neighbour count, including the corners;
  - a pinned elite layout for seed 0.
- **Run tests:**
  - the existing tests move from `NextRoom` to `Enter`;
  - new cases for `Unreachable`, fog before and after entering, elite configs, and the same room by two paths;
  - room seeds are pinned again;
  - solver and random replays choose random reachable columns.
- **README:** the Runs section describes the map, elites and danger numbers, and the elite table.

## Risks / Trade-offs

- **[Elites are pure downside until rewards exist (v0.4)]** → Players will route around them where they can. That's acceptable for v0.3: the danger numbers are already worth reading to avoid elites. `run-sim` measures how often a path can avoid them.
- **[Edge rooms can force an elite]** A room at column 0 or 4 has only 2 rooms ahead, and both can be elites. → This is allowed and documented. Elites are harder, not fatal.
- **[Thin information]** With one entered room per floor, danger numbers often can't settle which room ahead is an elite. → That's intended to start with: deduction plus a bet. Scouting relics or rooms can add information later.
- **[Elite floors break "harder with depth"]** A floor 4 elite (57/256, 22%) is denser than the floor 5 ordinary board (99/480, 21%). → The requirement covers ordinary boards. A dip after an elite is fine.
- **[Breaking the run API]** → No caller exists outside `crates/run`, so the run-core tests are the only migration.
