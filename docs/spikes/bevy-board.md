# Spike: the core board in Bevy

- **Change:** `spike-bevy-board` (OpenSpec), roadmap milestone v0.1
- **Date:** 2026-12-08
- **Bevy:** 0.20.1, Rust 1.100.1, macOS (Apple M5 Pro, Metal)
- **Code:** branch `feature/spike-bevy-board`, crate `crates/app`. Not merged: kept for reference.

## Summary

The architecture planned in `board-core`'s design works in Bevy without friction:

- The whole `core::Board` sits in one resource.
- Input becomes messages that are applied to the board.
- The returned `GameEvent`s are queued and played back as animation.
- Tile entities are purely a view.

The spike app has no game rules of its own. No change to `core` is needed for v0.1.

The main costs are Bevy's API churn and WASM bundle size. A secondary finding is that automated visual checks need offscreen rendering.

## Answers

### 1. Board in one resource, entities as a view: natural or fighting the ECS?

Natural. The app has these parts:

- a `Game { board }` resource
- a `PlayerAction(Action)` message
- one system that applies actions and pushes events into a queue
- one system that plays the queue onto tile entities

Every rule decision stays in `core`.

Two details worth keeping:

- **A custom `SystemParam`** (`TileWriter`: the tile index, the tile and label queries, and `Commands`) keeps event playback readable. It also avoids the borrow clash that comes from a closure capturing a mutable query.
- **The view lags the board by design.** While events are queued, the board is already ahead of what's on screen. Anything that should match what the player sees has to follow played events, not the board. That covers the game-over state, the banner, and eventually sounds. The spike's HUD reads counts straight from the board, so they briefly run ahead during a flood fill. That's acceptable for counters but would be wrong for, say, a "you lost" sound.

### 2. Mouse to tile: built-in picking or coordinate math?

Built-in picking. Each tile entity gets an observer for `PointerClick`, which carries the `button` directly. `PointerOver` and `PointerOut` give hover highlighting for free. No coordinate math was needed.

- **Picking mode:** plain colored sprites need `SpritePickingMode::BoundingBox`. The default is an alpha threshold, which suits textured sprites.
- **0.20 API change:** pointer events were flattened. `Pointer<Click>` is now `PointerClick`, and the pointer data lives in `.pointer`.
- **Synthetic clicks:** sending `PointerInput` messages (move, press, release at a tile's screen position) drives the real picking path. The scripted test harness used this to click tiles, so picking itself was tested and not bypassed.

### 3. Sequenced animation: plain timers or a tweening crate?

Plain timers are enough for v0.1.

- **`EventQueue` resource:** paces each action's batch to about 350 ms, with at most 30 ms per event. A 50-tile flood fill played in 352 ms. Flood-fill reveals arrive from `core` in breadth-first order, so a simple queue already ripples outward from the click.
- **`Pop` component:** a short scale "pop" driven by a `Timer`, with a hand-written ease-out.
- **Game-over timing:** the switch to `GameOver` happens when the final `GameLost`/`GameWon` event is *played*, not when it's applied, so the banner appears after the animation.

Revisit at v0.7 (content and juice). Before adding a crate, check Bevy's own `EasingCurve` and `EaseFunction` in `bevy_curve`, since they're already in the dependency tree.

### 4. Screen flow: does Bevy's state machine cover Playing / GameOver / Restart?

Yes.

- **Setup and gating:** `init_state::<AppState>()`, `OnEnter(AppState::GameOver)`, and `run_if(in_state(AppState::Playing))` to stop new actions once the game is over.
- **`DespawnOnExit(AppState::GameOver)`:** removes the banner automatically on restart.
- **Restart:** a `NewGame { seed }` message handled by one system, which replaces the board, despawns the tiles, clears the queue and sets `Playing`. This avoids needing a Playing-to-Playing re-entry.

For v0.3's run flow (Map | Board | Shop | Encounter | Rest | Resolve), plan to use Bevy's sub-states or computed states under a `Run` state, rather than one flat enum.

**Pitfall found:** keyboard "just pressed" is cleared at the start of each frame. A system that presses a key programmatically during `Update` must run *before* the system that reads it.

### 5. HUD text and buttons: `bevy_ui` or `bevy_egui`?

Use `bevy_ui` for game UI.

- **What was built:** the counters and the game-over banner, as absolutely positioned `Node`s with `Text`, `TextFont` (`FontSize::Px`) and `TextColor`. Straightforward. Tiles use `Text2d` children for their numbers.
- **Not tested here:** buttons, layout-heavy screens and focus handling, which shops and encounter dialogs will need. Bevy's `ui` feature includes `bevy_ui_widgets`.
- **Recommendation:** try `bevy_ui` plus its widgets first, and keep `bevy_egui` for debug and dev tools only.

**Partly open:** the button-heavy screens arrive at v0.4/v0.5. Give the first shop card a small UI spike task.

### 6. Iteration speed

Measured on an Apple M5 Pro (18 cores) with the `2d` + `ui` feature set, dev profile, and dependencies at `opt-level = 2`:

| Build | Static linking | `dynamic_linking` |
|---|---|---|
| Clean (all dependencies) | 102.3 s | 101.4 s |
| Incremental, app source edited | 1.0 s | 0.8 s |
| Incremental, `core` source edited | 1.1 s | 0.9 s |

Incremental builds are already about a second, so dynamic linking buys little at this size. Keep the `dynamic_linking` cargo feature available, and revisit if the app crate grows. The edits were simulated by touching a file, which forces the crate to rebuild just as a real edit does.

`core`'s own test loop has no Bevy in it, so it stays near-instant: `cargo test -p mineswept-core` runs in well under a second once built.

The first-ever build before the feature trim (all default Bevy features) compiled dependencies in about 125 s.

### 7. Web: does it build for WASM, and how big is it?

It builds for `wasm32-unknown-unknown` with one code change. It also runs in a browser: the 28.5 MB bundle served locally worked as expected, including clicks.

**Required change:** `SystemTime::now()` panics on `wasm32-unknown-unknown`, so new-game seeds now come from `getrandom::u64()`, with its `wasm_js` feature enabled only for wasm targets. It already came in through Bevy.

Bundle size (the `.wasm` from `wasm-bindgen --target web`; the JS glue is about 110 KB):

| Build | Raw | gzip -9 |
|---|---|---|
| `--release`, default Bevy features | 128 MB | 17.7 MB |
| size profile (`opt-level = "s"`, fat LTO, 1 codegen unit, `panic = "abort"`) | 36 MB | 8.9 MB |
| plus `default-features = false, features = ["2d", "ui"]` | 55 MB* | 8.9 MB |
| plus `wasm-bindgen --remove-name-section --remove-producers-section` | **28.5 MB** | **6.7 MB** |

\* `strip = true` was dropped at this step because `wasm-bindgen` needs the `target_features` section, so names were kept until the last row.

**Next steps for web:**
- Run `wasm-opt -Oz` (binaryen) on the output. It isn't installed here, and it typically saves a further 15–30%.
- Serve with brotli.
- Keep the `web` cargo profile.

### 8. Which Bevy version to pin

**Bevy 0.20.1**, with `default-features = false, features = ["2d", "ui"]`. Its minimum Rust version is 1.97.1, so our stable toolchain is fine.

- Treat an upgrade as its own card, at a milestone boundary, as already planned.
- The churn is real. Since the versions I knew, Bevy has:
  - flattened pointer events
  - renamed buffered events to messages (`Message`, `MessageWriter`, `add_message`)
  - made font sizes an enum (`FontSize::Px`, `FontSize::Vh`)
  - moved sprites onto the mesh pipeline
- Check the pinned version's own examples (they ship in the crate source) before writing Bevy code.

### 9. Changes to `core`'s interface

None are required. Two optional ideas, not to be scheduled until a card needs them:

- `TileRevealed { depth }` (flood-fill distance from the click). This would allow wave-synchronized animation, where each ring reveals together, instead of a per-tile stream. Breadth-first order is enough today.
- A count of revealed safe tiles in `BoardView`, for progress UI. The app can count it today.

What worked well as is:
- `BoardView` is `Copy` and borrowed, so reading it from observers and systems is cheap.
- `#[non_exhaustive]` on `GameEvent` forces a wildcard arm in the view, which is the intended behavior.
- Rejections with `Display` made logging trivial.

## Performance: the 30 fps "lag"

Native builds felt laggy during the spike, and release builds were no better. Measurements (`MINESWEPT_DIAG=1`):

- **Frame rate:** a steady 30 fps (33.3 ms frames), with no spikes.
- **Click latency:** 1 frame from click to first visible change.
- **Ruled out:** focus handling. Forcing `WinitSettings::continuous()` changed nothing.
- **Vsync off:** with `PresentMode::AutoNoVsync`, the app runs at about 1,200 fps, and the lag was gone in hands-on testing.

**Cause:** the development Mac is used over macOS Screen Sharing. That session presents frames at about 30 Hz, so vsync locks the app to 30 fps and frames queue behind it. The app itself is far from its limits.

**Decisions:**
- **Players:** keep `AutoVsync` as the default. Real displays run at 60 Hz or more.
- **Developing over Screen Sharing:** use `MINESWEPT_PRESENT=novsync`.
- **Later:** add a frame limiter, so that no-vsync runs don't spin the GPU at over 1,000 fps.

**Bug found:** the event queue delayed even the first event of a batch by one interval (up to 30 ms for a single flag). It was hidden at 30 fps. It now shows the first event on the next frame and paces only the rest. A click now shows its first change in 1 frame (under 1 ms uncapped), and a 50-tile flood fill still plays in about 345 ms.

**Spike diagnostics worth keeping**, behind a dev feature:
- `MINESWEPT_DIAG=1`: frame rate and frame time each second, window focus changes, and click-to-visible latency
- `MINESWEPT_PRESENT=novsync|fifo|immediate|mailbox`: overrides vsync
- `MINESWEPT_CONTINUOUS=1`: forces Bevy's continuous update mode

## Other findings

- **Automated visual checks need offscreen rendering.** A window opened from a non-interactive session (this agent's shell; CI would be similar) saves solid-black screenshots, even from a bare Bevy app with a red clear color. On-screen pixels can't be checked that way. For visual regression tests, render to an `Image` target instead (see Bevy's `headless_renderer` example).
- **A scripted input harness pays off.** `MINESWEPT_SCRIPT` drives the app through the same paths as a player:
  - actions, or synthetic clicks through picking
  - the restart key
  - dumps of the view grid, HUD text and state

  It verified picking, playback, flags, chords, win, loss and restart without anyone at the mouse. Keep it in the real app behind a dev feature.
- **The agent's sandbox** blocks GPU access and crates.io, so running the app and fetching crates needed sandbox exceptions.

## Recommended scope for the next card (v0.1 Bevy board view)

1. Rebuild `crates/app` from the spike's modules, cleaned up:
   - `view` (tile entities and the index)
   - `anim` (event queue, pacing and pop)
   - `input` (picking observers and the restart key)
   - `hud`
2. Keep the scripted harness and the diagnostics switches (`MINESWEPT_DIAG`, `MINESWEPT_PRESENT`) behind a `dev` cargo feature, and add a frame limiter.
3. Pin `bevy = { version = "0.20.1", default-features = false, features = ["2d", "ui"] }`, and keep the `web` profile and the `dynamic_linking` feature.
4. Seed from `getrandom`.
5. Add a CI card separately: fmt, clippy, tests, and a wasm build.
