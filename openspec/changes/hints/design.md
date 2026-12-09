# Design

## Context

**The solver already provides:**
- `mineswept_solver::analyse(view)`, giving each covered tile `Safe`, `Mine` or `Chance(p)`. Flags are treated as unknown tiles.
- `Analysis::recommend()`, which ignores flags: it may point at a flagged tile.

A hint must respect the player's flags. It may only point at a flag when that flag is proven wrong.

**The app:**
- Tiles are `Sprite` squares, `TILE_SIZE` 40 apart plus a 3-pixel `GAP`. Their entities are in `TileIndex`.
- Hover changes a tile's sprite colour.
- The HUD's `update_counters` rewrites one text line every frame.
- `R` is handled in `input.rs`, and scripts press keys through `ButtonInput<KeyCode>`.
- Player actions arrive as `PlayerAction` messages and new boards as `NewGame` messages; each system can read them with its own reader.

**Crates touched:**
- `crates/solver`: the hint function.
- `crates/app`: the key, the frame and the HUD line. The app only draws what the solver returns.
- `crates/core` and `crates/sim`: unchanged.

## Goals / Non-Goals

**Goals:**
- A hint the player can trust: safe and wrong-flag hints are proofs.
- A highlight that doesn't fight the hover colours.
- No new third-party dependency, and a measured web-build size change.

**Non-Goals:**
- Hint costs or limits (v0.4).
- An on-screen hint button.
- A chance overlay for every tile.
- Animated highlights.

## Decisions

### Hint API

```rust
pub enum HintKind { Safe, WrongFlag, Guess { chance: f64 } }
pub struct Hint { pub pos: Pos, pub kind: HintKind }
pub fn hint(view: BoardView<'_>) -> Option<Hint>;
```

`crates/solver/src/hint.rs` analyses the view once, then walks the tiles in row-major order with both the view and the analysis:
1. **Not started:** the centre, `Safe`. **Finished:** `None`.
2. The first `Hidden` tile that is `Knowledge::Safe`.
3. The first `Flagged` tile that is `Knowledge::Safe`, as `WrongFlag`.
4. The `Hidden` tile with the lowest `Knowledge::Chance`, ties to the first, as `Guess`. Proven mines and flagged tiles are never guesses.
5. **Defensive:** if no hidden tile has a chance, fall back to `recommend()` as a guess. This only happens for an inconsistent view.

*Alternative:* put the wrong-flag check first. Rejected: progress first. A wrong flag only blocks the player once nothing else is proven. It still surfaces before any guess, which is when it matters.

### Showing the hint

- **`crates/app/src/hint.rs` holds a `Hints` resource:** `{ shown: Option<Hint>, used: u32 }`.
- **`hint_on_key`:** on `H`, in `AppState::Playing`, with a board not finished, it computes the hint.
  - If it differs from the one shown, it stores it and adds one to `used`.
  - Pressing `H` again with nothing changed doesn't count twice.
- **`clear_on_action`:** runs after `apply_actions` and clears `shown` when any `PlayerAction` arrived, even a refused one ("until the next action").
- **`reset_on_new_board`:** runs after `start_new_game` and clears both fields.
- **The frame** is one persistent entity:
  - a square sprite `TILE_SIZE + 2 × GAP` wide, drawn just behind the tiles (`z = -0.5`), so it shows as a 3-pixel border in the gap;
  - it is moved to the hinted tile's translation, and hidden when there is no hint;
  - drawing it behind the tile leaves the hover colours untouched.

  Colours:

  | Hint | Colour |
  |---|---|
  | safe | green `(0.35, 0.8, 0.45)` |
  | wrong flag | magenta `(0.85, 0.35, 0.75)` |
  | guess | amber `(0.95, 0.75, 0.25)` |
- **HUD:** `update_counters` adds `Hints N` to the counters, and a second line with the hint text: `hint: safe`, `hint: wrong flag` or `hint: guess, 12% mine`.
  - Chances are rounded to whole percents.
  - Anything below 0.5% reads `<1%`.
  - Over 99.5% reads `>99%`. That can't happen for the safest tile, but it keeps the format total.

### Dependencies and scripts

- **Dependency:** `mineswept-solver` becomes an ordinary dependency of `mineswept-app`, and `dev = []` again. The no-guess module keeps compiling under `dev`.
- **Script step:** `key:h` joins `key:r`, pressing and then releasing `KeyCode::KeyH` the same way.

## Risks / Trade-offs

- **[A hint computed while playback is still running points at a tile the player hasn't seen change yet]** → The board is the source of truth, and a hinted tile is hidden on the board, so it's hidden on screen too. Playback can only uncover tiles, never cover them.
- **[The web build grows]** → The solver is a few hundred lines with no dependencies besides core. Task 3.2 records the wasm size before and after.
- **[A slow analysis on huge boards stalls one frame]** → The slowest analysis seen on 30,16,99 was 3.1 ms, and H is pressed by hand.
- **[Unlimited hints make the game trivial]** → True for now. Limits are the economy's job (v0.4).

## Migration Plan

None: a new key and new HUD text.
