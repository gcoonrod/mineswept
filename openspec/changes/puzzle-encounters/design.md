# Design: puzzle-encounters

## Context

See proposal.md for why.

**Crates touched:**
- `run`: rules, map, generation;
- `app`: the map colour, the HUD line, the hint key and the dev dump;
- `sim`: playing puzzles, and statistics.

`core` and `solver` are unchanged. `run` gains `solver` as a dependency; both are engine-free, so no game rule moves into Bevy. The app only reads `RunView` and sends `RunAction`s.

**The current state that shapes the approach:**
- **Boards in runs.**
  - `Run.board: Option<Board>` holds the current room's board, `None` in an encounter room.
  - `RunView::board()` is what both the app (`game.rs`, `view.rs`) and the simulator's agents draw and play from.
  - `RunAction::Board(Action)` plays it through `play_board`, where a mine hit costs health (`MineHits::Survive`) and a won board pays room gold and clears the room.
- **The app's flow** (`anim.rs`):
  - `RoomEntered { board: Some(_) }` means "show the board screen";
  - `RoomCleared` after a board means "pause, then show the map".
  - `spawn_board` spawns one tile per position of the `BoardView` it's given, all drawn hidden; tiles change only as events play.
- **Building a puzzle.**
  - `core::Board` places its mines at the first reveal, avoiding that tile. Revealing a 0 floods its neighbours.
  - `solver::analyse(view)` gives `Knowledge::Safe` for proven safe tiles and says whether the analysis was exact. On a 6 × 6 board it is exact and fast.
- **Map draws.** The kind draw is `rng.below(total_weight)`, one draw whatever the weights. Raising the total from 4 to 5 makes `below` able to reject, with odds of about 2⁻⁶²: in practice the draw count is unchanged.
- **Relic draws.** `relics::event_relic` names a relic from the seed and the room, among those not owned. A puzzle room is never an event room, so the same draw can serve both.

## Goals / Non-Goals

**Goals:**

- The puzzle board reuses everything that already draws and plays boards: `RunView::board()`, `RunAction::Board`, `spawn_board`, the input mapping and the agents. New code goes where puzzles differ: answering, rewards and generation.
- Puzzles are a pure function of the seed, the room and the relics owned, like every other room.
- The guarantee that a safe tile is provable is checked once, at generation, by exact analysis.

**Non-Goals:**

- Tuning the puzzle's difficulty beyond its starting values.
- A puzzle that is shown before it is entered, or that can be left unanswered.

## Decisions

### 1. The puzzle is its own state, and its board is the view's board

```rust
pub struct Puzzle {                // in run/src/puzzles.rs
    board: Board,                  // MineHits::Survive, already revealed
    reward: Gain,                  // Gold(PUZZLE_GOLD) | HintCharges(PUZZLE_HINTS) | Relic
    relic: Option<Relic>,          // named on entry for a relic reward
    answer: Option<(Pos, bool)>,   // the tile, and whether it was safe
}
// Run gains: puzzle: Option<Puzzle>   (Run.board stays None in a puzzle room)
```

- `RunView::board()` returns `self.board`, or else the open puzzle's board, so frontends and agents draw and play it with no special case.
- `RunView::puzzle()` returns a `PuzzleView` with the reward, the relic and the answer.
- `Run::cleared()` becomes "the board is won, or there is no board and any puzzle has an answer". `Enter` already checks it, so an unanswered puzzle refuses moving on with `RoomNotCleared`.

The alternative was to put the puzzle's board in `Run.board`. Every board path (mine hits cost health, room gold, Lantern and Detector, won means cleared) would then need a puzzle check, and missing one would be a silent bug. A separate field means only the two read paths (`board()` and `cleared()`) and `RunAction::Board`'s routing have to know.

`Encounter::Puzzle` has no options and opens no encounter (`Run.encounter` stays `None`). So `Choose` is refused with `NoEncounter`, and the encounter panel never shows.

### 2. `RunAction::Board` routes to the open puzzle

When a puzzle is open, `apply(RunAction::Board(action))` calls `answer_puzzle(action)` instead of `play_board`:

- **`ToggleFlag(pos)`:** applied to the puzzle's board; its events are wrapped as `RunEvent::Board`.
- **`Reveal(pos)`:** the answer.
  - The board applies it: `TileRevealed` (with any flood), or `MineHit`, which `Survive` allows.
  - The board's events are wrapped as `RunEvent::Board`, **without** `push_board_events`, so a mine costs no health and Charm isn't spent.
  - Then `PuzzleAnswered { pos, solved }`. If solved, the reward's gain event follows: `GoldGained`, `HintChargesChanged` or `RelicTaken`, sharing `choose`'s gain code (moved into `fn gain(&mut self, gain, relic)`). Then `RoomCleared`.
  - A tile already revealed is refused by the board (`RunRejection::Board(..)`), as anywhere.
- **`Chord(pos)`:** refused with a new `RunRejection::PuzzleChord`.
- **After the answer:** every board action is refused with a new `RunRejection::PuzzleAnswered`.
- **`RunAction::Hint`:** refused in a puzzle with a new `RunRejection::NoHintsInPuzzles`. A hint would give the answer away for a charge.

`RunEvent::RoomEntered { board: Some((config, seed)) }` carries the puzzle board's config and its candidate seed, so the app's flow takes it to the board screen unchanged. A new `PuzzleOpened { reward, relic }` follows it. Frontends never rebuild a board from `(config, seed)` (they read `RunView::board()`), and the dump reads the view.

The alternative was a separate `RunAction::Answer(Pos)`. That would need new input handling in the app, the script and the agents, all to do what a reveal already does.

### 3. Generation: try seeded candidates, keep the first with a proven safe tile

```text
puzzle(run_seed, room):
  rng = draw_rng(run_seed, room, Draw::Puzzle)
  reward = [Gold, Hints, Relic][rng.below(3)]          // first draw
  for attempt in 0..PUZZLE_ATTEMPTS:                    // 200
      seed  = rng.next_u64()
      board = Board::with_mine_hits(PUZZLE_CONFIG, seed, Survive)
      board.reveal(centre)                              // places the mines
      candidates = covered safe tiles with no 0-valued neighbour (and not 0-valued themselves)
      if candidates.len() < PUZZLE_HIDDEN: continue
      hidden = PUZZLE_HIDDEN of candidates, by rng.partial_shuffle
      reveal every other covered safe tile, row-major   // can't flood into `hidden`
      a = solver::analyse(board.view())
      if a.is_exact() && hidden.any(|p| a.tile(p) == Some(Safe)): return
  return the last candidate                             // see Risks
```

- **Why no 0 neighbours.** A hidden tile next to a revealed 0 would be flooded open. Excluding 0-valued hidden tiles also stops the answer from flooding the other hidden tiles.
- **Why exact analysis.** "Proven safe" under exact analysis is a fact about the clues, not about the solver's code. A later solver change can't turn an accepted puzzle into a rejected one, so it can't move a seed's puzzles. An inexact analysis is never accepted.
- **Why the mine count is shown.** It is, as on every board. With 8 mines and 3 hidden safe tiles, the solver may use it, and so may the player.
- **Tuning values:** `PUZZLE_CONFIG = 6 × 6, 8 mines`, `PUZZLE_HIDDEN = 3`, `PUZZLE_ATTEMPTS = 200`, `PUZZLE_GOLD = 40` and `PUZZLE_HINTS = 2`, all in `puzzles.rs`.
- **The reward.** A relic reward names `relics::event_relic(seed, room, owned)`. When that is `None`, the reward becomes `Gold(PUZZLE_GOLD)`. The reward is drawn first, so tuning the generator never changes a seed's rewards.

Generation runs in `enter`, once per puzzle room, so its cost is a few analyses of a 6 × 6 board.

The alternative was hand-made puzzles, which need no solver dependency but give little variety. The user chose generated puzzles.

### 4. Map: a fourth kind, weight 1

`Encounter::Puzzle` joins `Encounter`, `ENCOUNTER_KINDS` becomes 4, and `ENCOUNTER_WEIGHTS` floors 2–5 become `[1, 1, 2, 1]`. The kind index maps 3 → `Puzzle`. The event shuffle still runs once after the encounter loop. Columns and the earlier draws are unchanged, so the pinned map keeps its columns and gets new kinds.

`RoomKind::has_board()` keeps its meaning, "has a room board", and stays false for `Encounter(Puzzle)`: tests, the simulator's encounter count and `room_config` all rely on it, and the puzzle's board is not a room board. The simulator rebuilds its agent on a `PuzzleOpened` instead.

### 5. App: almost nothing new

- **`map_view.rs`:** a `PUZZLE` colour for the puzzle tile. Like the other encounters it is told apart by colour; it is olive green, apart from the shop's teal and the event's brick red.
- **`hud.rs`:** while `RunView::puzzle()` is open, the room line reads `Puzzle: reveal a safe tile for <reward>`. Once answered it reads `Puzzle solved` or `Puzzle failed`.
- **`hint.rs`:** the hint key sends `RunAction::Hint` first. When that is refused it shows nothing; this card checks that path and covers it with a test.
- **`view.rs`:** `spawn_board` draws each tile as the view shows it (`tile_look`), so a puzzle's revealed tiles show at once. A new room's board is all hidden, so nothing changes for it. (Found while playing the scripted run: the first version showed a puzzle as all hidden.)
- **`input.rs`:** unchanged. A left click on a revealed number sends a chord, which is refused harmlessly.
- **`anim.rs`:** unchanged code. Its tests gain a puzzle `RoomEntered` (enter the board screen) and a `RoomCleared` after it (pause, then the map).
- **`dev/script.rs`:** the map dump marks puzzles `p`. The board dump is followed by `puzzle: <reward>`, and once answered by `puzzle: solved` or `puzzle: failed`. `solve` keeps calling the solver's move while `board()` is in progress and not answered, so in a puzzle it makes exactly one proven safe reveal.

### 6. Simulator: the agent plays it, the record tells it apart

- **Playing.**
  - In `play_run`, a puzzle room takes the board branch, because its board is in progress. The agent's next move is played as `RunAction::Board`.
  - The hint branch is skipped when `view.puzzle()` is open.
  - The action limit uses the puzzle board's config.
  - An agent that chords is already a panic in the `rules` agent; puzzles never ask for one.
- **Counting.**
  - `RunRecord` gains `puzzles`, `puzzles_solved`, `puzzle_gold` and `puzzle_hints`, counted from `PuzzleOpened` and `PuzzleAnswered` and the gain that follows.
  - While a puzzle is open, `MineHit` events and move guesses are not counted as board mine hits or guesses.
  - The gold and hint balance checks in the simulator's tests add the puzzle columns.
- **The report** adds "puzzles per run" and "puzzles solved per run".

## Risks / Trade-offs

- **[A room with no puzzle within 200 attempts]** The generator would then fall back to its last candidate. That candidate may have no proven safe tile, though an answer is still judged by the truth. Mitigation: a test generates the puzzles of every encounter floor for 10,000 seeds and checks that all of them find a proven candidate, recording the largest attempt count. If that count is anywhere near the limit, the limit or the board shape changes before this card lands.
- **[Puzzles are easy for the solver]** The solver agent always solves them, so for the simulator a puzzle is a free reward, a little better than treasure. Its share is 1 in 5 of encounter rooms, so the economy shift is small. The three target tests are re-run; if one fails, stop and ask, as on earlier cards.
- **[Players can guess]** With 8 mines and 3 hidden safe tiles, a blind pick is safe 3 times in 11. That is fine with no penalty: the puzzle rewards reading, and guessing pays less than a third as often.
- **[A wrong answer looks like a mine hit]** The app draws the mine as it would on any board. The HUD's "Puzzle failed" line and the unchanged health say it cost nothing.
- **[Replays]** Some seeds' encounter kinds change, as on choice-events. Pinned values are re-recorded, and the commit says why.
- **[`run` now depends on `solver`]** The solver's dependency tree is `core` only, so there's no cycle and the build cost is small. The solver is no longer test-only for `run`, so its dev-dependency becomes a dependency.

## Open Questions

- The puzzle tile's colour, and the HUD wording, settled while implementing.
- Whether 40 gold and 2 hint charges are the right rewards. encounter-tuning's measures can settle this before v0.5.0; this card only needs the targets to hold.
