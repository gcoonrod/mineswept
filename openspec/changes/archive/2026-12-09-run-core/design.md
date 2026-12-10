# Design

## Context

**`mineswept-core` today:**
- `Board::apply(Action) -> Result<Vec<GameEvent>, Rejection>` with `Board::view()`.
- A revealed mine calls `lose()`: `MineHit`, then `GameLost`, and status `Lost`. `TileView::Detonated` already exists for the mine that lost the game.
- Chords stop once the board is finished, and count only flagged neighbours.
- `GameRng` (ChaCha8, value-stable) is the only source of randomness.

**`mineswept-solver` today:** `Snapshot::from_view` maps `Detonated` to `Cell::Covered`. A detonated tile only exists on a lost board, which the solver never analyses.

**Crates touched:**
- `crates/core`: an option for surviving mine hits.
- `crates/solver`: detonated mines as known mines.
- `crates/run`: new, depending on `mineswept-core` only. `mineswept-solver` is a dev-dependency, used to play whole runs in tests.
- `crates/app` and `crates/sim` don't change. No game rule moves into Bevy.

## Goals / Non-Goals

**Goals:**
- A complete, replayable run that a later view and simulator can drive.
- Mines cost health instead of ending the board.
- Room boards that don't depend on how earlier rooms were played, or on how much randomness later cards draw.

**Non-Goals:**
- The map, room choice, or room types other than boards.
- A run file format.
- Tuning: the floor table is a first guess, for `run-sim` to measure.

## Decisions

### Surviving mine hits in core

```rust
pub enum MineHits { Lose, Survive }            // Default: Lose
impl Board {
    pub fn with_mine_hits(config: BoardConfig, seed: u64, mine_hits: MineHits) -> Result<Self, ConfigError>;
    pub const fn mine_hits(&self) -> MineHits;
}
impl BoardView<'_> { pub const fn mines_hit(&self) -> u32; }
```

- **`Board::new` keeps `Lose`,** so every existing board, test, replay and pinned value is unchanged.
- **With `Survive`, `uncover` on a mine:** marks it `Revealed` (the view shows `Detonated`), adds one to `mines_hit`, and pushes `MineHit { pos }`. There's no `GameLost`, and the status stays `InProgress`.
- **Chords:**
  - they count flagged and detonated neighbours together;
  - they no longer stop after a mine on a surviving board;
  - ordinary boards still stop, because the board is finished.
- **Flagging a detonated tile** is already refused as `AlreadyRevealed`.
- **Winning is unchanged:** `revealed_safe == tiles - mines`. Mines hit never count as safe tiles.
- **Docs:** `GameEvent::MineHit`'s doc changes from "always followed by `GameLost`" to "followed by `GameLost` on an ordinary board".

*Alternative:* lives counted inside the board. Rejected: health belongs to the run, and other room types will spend it too. The board only needs to not end.

### Detonated mines in the solver

- **`Cell::Mine`:** a new cell kind, a known mine.
- **The problem builder:**
  - excludes `Mine` cells from the variables;
  - subtracts known mines from each neighbouring number's target;
  - subtracts them from the board's mine total.
- **Analysis:** a `Mine` cell gets no `Knowledge` entry (`None`), like a revealed number. So `recommend()` and `hint()` never point at it.
- **Test notation:** `Snapshot::parse` takes `*` for a detonated tile, and `brute.rs` counts layouts with those tiles fixed as mines.

### The run

```rust
pub const STARTING_HEALTH: u8 = 3;
pub const FLOORS: [BoardConfig; 6];

pub enum RunAction { Board(Action), NextRoom }
pub enum RunEvent {
    Board(GameEvent),
    HealthLost { health: u8 },            // health left
    RoomCleared { room: usize },
    RoomEntered { room: usize, config: BoardConfig, seed: u64 },
    RunWon,
    RunLost,
}
pub enum RunRejection { Board(Rejection), RoomNotCleared, RunOver }
pub enum RunStatus { InProgress, Won, Lost }

impl Run {
    pub fn new(seed: u64) -> Self;
    pub fn apply(&mut self, action: RunAction) -> Result<Vec<RunEvent>, RunRejection>;
    pub fn view(&self) -> RunView<'_>;   // health, room, room count, status, board view
    pub fn replay(seed: u64, actions: &[RunAction]) -> Result<(Self, Vec<RunEvent>), (usize, RunRejection)>;
}
pub fn room_seed(run_seed: u64, room: usize) -> u64;
```

**Floors:** density and size never go down.

| Floor | Board | Mines | Density |
|---|---|---|---|
| 1 | 9×9 | 10 | 12.3% |
| 2 | 9×9 | 12 | 14.8% |
| 3 | 12×12 | 22 | 15.3% |
| 4 | 16×16 | 40 | 15.6% |
| 5 | 16×16 | 46 | 18.0% |
| 6 | 30×16 | 99 | 20.6% |

**Event order for one action:**
- each of the board's events, in order, as `RunEvent::Board`;
- right after each `MineHit`, `HealthLost` with the health left, while health is above 0;
- then, if the board was just won: `RoomCleared`, and `RunWon` if it was the last room;
- then, if health is 0: `RunLost`.

If one chord both wins the board and takes the last health, the run is lost: `RunLost` replaces `RoomCleared` and `RunWon`.

**`NextRoom`:**
- refused with `RoomNotCleared` unless the current board is won;
- otherwise it enters the next room: `RoomEntered` with its config and board seed.

`Run::new` starts in room 0 without events; its view gives everything a frontend needs.

**Room seeds:**
```
room_seed(seed, room) = GameRng::new(seed ^ ROOM_SALT.wrapping_mul(room as u64 + 1)).next_u64()
```
- **A fixed `ROOM_SALT`:** a room's seed depends only on the run seed and the room's index.
- **The map can't shift it:** the later map draws from its own stream, so it can't move a room's board.
- **Pinned in tests:** a few values are pinned so an accidental change shows.

*Alternative:* one `GameRng` stream per run, drawn as rooms are entered. Rejected: any new draw (the map, rewards) would shift every later board.

## Risks / Trade-offs

- **[The floor table is a guess]** → `run-sim` measures win rates per floor and tunes it. Until then a run is short and easy to change.
- **[A board option in core grows the board's surface]** → It's one enum and a counter, behind a constructor. `Board::new` and all existing behaviour are unchanged, and the existing tests pin that.
- **[Frontends that assume `MineHit` ends the board]** → Only boards created with `Survive` behave differently, and nothing creates them until `run-view`, which handles them.

## Migration Plan

None: new options and a new crate. Existing boards and replays are unchanged.
