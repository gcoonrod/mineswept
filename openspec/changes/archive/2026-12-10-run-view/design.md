# Design

## Context

**`crates/app` today** plays one `mineswept-core` board:
- **State:** `Game { board: Board }` is the only source of truth.
- **Input and messages:**
  - clicks become `PlayerAction(Action)`;
  - `apply_actions` applies them, and pushes the board's `GameEvent`s onto `anim::EventQueue`;
  - `play_events` writes the played events onto tile entities;
  - `GameWon` / `GameLost` set `Outcome` and switch `AppState` from `Playing` to `GameOver`.
- **Restart:** `NewGame { seed }` (R, and at startup) rebuilds the board and the tiles. `view::spawn_board` sets `FitArea`, and `camera::fit_camera` fits it.
- **HUD and hints:** `hud.rs` reads the board directly. `hint.rs` frames the solver's hint and counts hints per board.
- **Developer tools:**
  - `Settings { board, first_seed, present_mode }`;
  - `dev/` reads `MINESWEPT_*`;
  - `script.rs` holds the script steps, and its `Inspect` reads tiles, UI text and state;
  - `no_guess.rs` swaps `Game.board`.

**`mineswept-run` gives us:**
- `Run::new(seed)`, `apply(RunAction)` and `RunView`, which exposes `health`, `floor`, `floor_count`, `position`, `status`, `board` and `map()`;
- `MapView`, which exposes `tile` (`Fogged` / `Entered { kind, danger }`), `current` and `reachable`;
- `RunEvent`, which wraps board events and adds `HealthLost`, `RoomCleared`, `RoomEntered`, `RunWon` and `RunLost`;
- the run's board is reached only through its view.

**Crates touched:**
- `crates/app` only, which gains a `mineswept-run` dependency.
- No rule moves into Bevy: the run decides health, clearing, reachability and fog, and the app only shows its view and plays its events.

## Goals / Non-Goals

**Goals:**
- A whole run, playable on desktop and the web, from launch to victory or defeat.
- One path for board playback, whether a board is a room or a single board.
- Developer scripts that can play a run end to end, since screenshots from this environment come out black.

**Non-Goals:**
- Showing the map during a room.
- Map transitions beyond a short pause.
- Revealing mines when a run is lost.

## Decisions

### `Game` holds a run, or a single board

```rust
enum Play { Run(Run), Board(Board) }
#[derive(Resource)] struct Game { play: Play }
impl Game {
    fn board_view(&self) -> BoardView<'_>;          // the current board, either way
    fn run_view(&self) -> Option<RunView<'_>>;
    fn act(&mut self, action: Action) -> Result<Vec<RunEvent>, String>;  // a single board's events are wrapped in RunEvent::Board
    fn enter(&mut self, column: usize) -> Result<Vec<RunEvent>, String>; // Err for single boards
    fn seed(&self) -> u64;
}
```

- **`Settings` gains `single_board: Option<BoardConfig>`,** which is `None` in player builds. It replaces `Settings::board`.
- **`MINESWEPT_BOARD` sets it.** An invalid value warns and keeps runs.
- **`NewGame { seed }` builds** `Play::Run(Run::new(seed))`, or a single board when `single_board` is set.

*Alternative:* two apps, or a second resource for runs. Rejected: every system that reads the board (view, input, hints, HUD, script) would need two paths. With `Play`, only the places that differ branch on it: entering rooms, the HUD and the end banners.

### Playback queues run events

- **`EventQueue` holds `RunEvent`s.** Pacing is unchanged, since it counts events whatever they are.
- **`play_events` handles:**
  - `RunEvent::Board(e)`: drawn as before. On a single board, `GameWon` and `GameLost` still end the game. In a run, a won board is followed by `RoomCleared`, so `GameWon` draws nothing.
  - `HealthLost`: nothing to draw, because the HUD reads health from the run (below).
  - `RoomCleared`: starts the `RoomPause` timer (0.6 s), which switches `AppState` to `Map` when it ends.
  - `RunWon` / `RunLost`: set `Outcome`, cancel any pause, and switch to `GameOver`. `RunWon` comes right after `RoomCleared` in the same batch, so the pause never fires.
  - `RoomEntered`: despawns the map, spawns the room's board (`view::spawn_board`, which also sets `FitArea`), and switches to `Playing`.
- **Unknown events** are skipped, since `RunEvent` is `#[non_exhaustive]`.
- **Idle:** `EventQueue::is_idle` and the new `RoomPause` together make "playback idle" for scripts.

*Alternative:* switch to the map as soon as the room is won. Rejected: the final flood fill would be cut off. The pause lets the last reveal be seen, which is the point of the board-view playback rules.

### App states

`AppState { Playing, Map, GameOver }`:
- `Playing` accepts board actions (`apply_actions`) and hints.
- `Map` accepts room choices.
- `GameOver` accepts neither.
- R works in every state.

**Tiles on the map screen:** board tiles are despawned when entering `Map` (`OnEnter(Map)`), since the cleared board is never shown again. The map's entities use `DespawnOnExit(AppState::Map)`.

### The map screen: `map_view.rs`

- **Layout:**
  - one square per room, `ROOM_SIZE = 72` with `ROOM_GAP = 12`;
  - floor 0 at the bottom and column 0 on the left, centred on the origin;
  - `FitArea` is set to the map's rectangle, so `camera.rs` fits it unchanged.
- **Look:** decided by a pure function, `room_look(tile, is_current, is_reachable) -> RoomLook { colour, label }`.

| Room | Colour | Label |
|---|---|---|
| Fogged, not reachable | dark grey-blue | none |
| Fogged, reachable | brighter blue (lighter still under the pointer) | `?` |
| Entered, ordinary | light | danger number, in the board's number colours, or none for 0 |
| Entered, elite | red-violet | danger number, in white |
| Current room | its look, with a gold frame behind it (like the hint frame) | as above |

- **Choosing:** reachable rooms carry a `MapRoom { pos }` component, `Pickable`, and an observer that sends `ChooseRoom(column)`. `apply_room_choice` (run in `Map`) calls `Game::enter` and queues the events.
- **Refusals:** a refused choice is logged at debug level, like a refused board action. It can come only from a script, because only reachable rooms are clickable.

*Alternative:* draw the map with `bevy_ui`. Rejected: world-space sprites reuse `FitArea`, picking and `TILE_SIZE`-style layout, and the board-view zoom rules already apply to them.

### HUD and banners

- **The HUD's first line comes from a pure `hud_text(...)`**, so it can be unit tested.
  - In a room: `Floor 2/6   Health 2/3   Mines 12   Flags 3   Hints 1   Seed N`, with `   Elite` added in an elite room.
  - On the map: `Floor 1/6 cleared   Health 3/3   Hints 0   Seed N`, and a second line, `Choose a room on floor 2`.
  - On a single board: the line as it is today.
  - The hint line follows as today.
- **Health is read from the run,** like the counters today. It can run ahead of playback by at most one action's batch, about 350 ms, which is the same trade-off v0.1 accepted for counts.
- **Banners:**
  - run won: `Dungeon cleared!  Press R for a new run`;
  - run lost: `Out of health.  Press R for a new run`;
  - single boards keep today's texts.

### Hints

- **Reset only on a new run or board:** `Hints::used` resets on `NewGame`.
- **Cleared by an action or a room change:** `shown` clears on any `PlayerAction`, on `RoomEntered`, and when leaving `Playing`.
- **Reading the board:** `hint_on_key` reads `game.board_view()`.
- **Timing:** it already runs only in `Playing`, so the map screen ignores H.

### Developer tools

- **`MINESWEPT_BOARD` selects single boards.** `MINESWEPT_NO_GUESS` is honoured only then, and in a run it warns once and is ignored. `no_guess.rs` swaps the board inside `Play::Board`.
- **Script steps:**
  - `enter:C` sends `ChooseRoom(C)` directly.
  - `pick:C` moves the pointer to the `MapRoom` at the next floor and column C, then presses and releases, like `LX,Y`. If no such room is on screen, the script stops with an error.
  - `solve` becomes `Op::Solve`. Each time playback is idle, it sends the next solver moves: every proven-safe hidden tile, else the recommended guess. It stays at the front of the queue until the board is won, or the state is no longer `Playing`.
- **`dump` on the map screen** logs one line per floor, top floor first, 2 characters per room:
  - `##` fogged;
  - `??` fogged and reachable;
  - `o3` or `e1` for an entered ordinary or elite room and its danger number;
  - and a final line, `current F,C`.
- **`state`** logs `Playing`, `Map` or `GameOver`.

### Tests and checks

- **Unit tests** (no window):
  - `room_look` for every case;
  - the map layout: floor 0 at the bottom, and no overlap;
  - `hud_text` for a room, an elite room, the map and a single board;
  - `Game::act` / `Game::enter` on both kinds of play;
  - the script parser for `enter:`, `pick:` and `solve`, and the map `dump` text;
  - the existing `EventQueue` tests, using `RunEvent`.
- **Scripted checks** (developer build, run locally and recorded in tasks.md):
  - `solve dump hud state pick:2 hud state` with a fixed seed;
  - a script that solves every room to the end of a run (`solve enter:N` repeated) and logs the victory banner;
  - a script that reveals mines until the loss banner shows;
  - `key:r` from the map screen.
- **By hand:** the user checks the look of the map, desktop and web, since screenshots taken here come out black.

## Risks / Trade-offs

- **[The HUD can show health before the mine is drawn]** It runs ahead of playback by at most one batch (about 350 ms). → This is accepted, as for the v0.1 counters. Per-event HUD state can come with juice (v0.7).
- **[Single boards are now a developer-only path]** They could rot. → `MINESWEPT_BOARD` scripts stay in the scripted checks, and the `sim` crate still covers boards headlessly.
- **[`solve` makes scripts slow on late boards]** The solver is slow in unoptimised builds. → Scripted runs use `cargo dev`, and the end-to-end check is run once rather than in CI.
- **[Run loss shows no remaining mines]** The run's view hides them by design. → Exposing them takes a run-level "finished board" view, which is a later card if wanted.
