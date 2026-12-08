# Design

## Context

`develop` has the workspace and `crates/core` (`mineswept-core`, the `board` capability), and no frontend. The spike app on `feature/spike-bevy-board` (`crates/app`, about 900 lines) already does most of what the specs ask. Its findings in `docs/spikes/bevy-board.md` fix the main technical choices:

- one `Board` resource
- `PlayerAction` messages
- an event queue played onto view entities
- sprite picking with per-tile observers
- states and `DespawnOnExit` for screen flow
- `bevy_ui` for the HUD
- Bevy 0.20.1 with only the `2d` and `ui` features

This design covers what changes between the spike and a codebase we keep.

**Crates touched:**
- `crates/app`: new.
- Workspace `Cargo.toml`: adds the `web` profile. Members are already `crates/*`.
- `Cargo.lock`.
- `crates/core` is not touched, and no game rule moves into `crates/app`.

## Goals / Non-Goals

**Goals:**
- Port the spike into modules with clear jobs, so v0.3's map screen and run states can be added beside the board view, not inside it.
- Keep every developer-only path out of player builds at compile time, not just behind runtime checks.
- Make the parts that hold logic testable without a GPU.

**Non-Goals:**
- Run states, other screens, art, audio, settings menus.
- Automated pixel tests, which need offscreen rendering; noted for a later card.
- CI, which is its own card.
- Making the HUD follow animation timing. Counts read from the board can run up to about 350 ms ahead of playback, which the spike judged acceptable for counters.

## Decisions

### Rebuild, don't merge, the spike

The `crates/app` files are copied from `feature/spike-bevy-board` (`git show feature/spike-bevy-board:crates/app/src/<file>`), then restructured and cleaned up on `feature/board-view`. The spike branch stays unmerged, so its history (diagnostic dead ends, timing experiments) never lands on `develop`.

*Alternative:* merge the spike branch and refactor. Rejected because it brings throwaway history and the spike's `MINESWEPT_*` reads that player builds must not have.

### Module layout

```
crates/app/src/
  main.rs        app wiring: plugins, AppState, Game, Outcome, messages, start/apply systems
  config.rs      default board config, seed source (getrandom)
  view.rs        tile entities, TileIndex, colours, spawn_board, hover observers
  anim.rs        EventQueue (pure pacing logic + playback system), TileWriter, Pop tween
  input.rs       click_action() pure mapping, tile click observer, restart key
  hud.rs         counters, end-of-game banner
  dev/           compiled only with the `dev` feature
    mod.rs       plugin wiring + env overrides (seed, board, present mode)
    script.rs    step parser (pure) + runner system
    diag.rs      frame diagnostics, focus log, click latency
    limiter.rs   frame-rate cap
```

Game rules stay in `core`. The app calls only `Board::new`, `apply`, `view` and `seed`. The left-click choice between reveal and chord is input mapping based on what the view shows, not a rule.

### `dev` cargo feature

`crates/app` gets `[features] dev = []`, not on by default. `main.rs` adds `dev::plugin` under `#[cfg(feature = "dev")]`, and every `MINESWEPT_*` read lives in `dev/`, so a player build contains none of them. That satisfies "player build ignores tools" by construction.

A repository alias in `.cargo/config.toml` (`dev = "run -p mineswept-app --features dev"`) makes `cargo dev` the everyday command.

Two hooks into the main code are needed for latency diagnostics: the click observer and the playback system. They're exposed as a tiny always-present `ClickLatency` resource. Writing it costs nothing, and only `dev/diag.rs` reads it. This avoids `cfg` scattered through `input.rs` and `anim.rs`.

### Overrides and errors

- **`MINESWEPT_BOARD`:** parsed to a `BoardConfig` and checked with `BoardConfig::validate`. On a parse or validation failure, a warning is logged and the default 9x9/10 board is used.
- **`MINESWEPT_SEED`:** applies to the first board only. Restarts always use a fresh seed.
- **Script parsing:** the whole script is parsed at startup. An unknown or malformed step logs an error naming it and exits with `AppExit::error()`, replacing the spike's panic.

### Seeds

`config::fresh_seed()` uses `getrandom::u64()`, with the `wasm_js` feature enabled only for `wasm32` targets. `SystemTime::now()` panics on `wasm32-unknown-unknown`, as the spike found. If `getrandom` fails, which is not expected on supported platforms, a warning is logged and a fixed fallback seed is used, so the game still starts.

### Event playback

The spike's `EventQueue` is kept with its fix: when a batch arrives while the queue is idle, `elapsed` starts at one interval, so the first event plays on the next frame. The pacing is `interval = min(0.35 s / queued, 0.03 s)`.

The pacing math (`push_batch` and a `due(delta)` step that returns the events to play this frame) moves into plain methods, unit-testable without Bevy. The playback system just applies `due` events through `TileWriter`.

The end-of-game state switch happens when `GameWon` or `GameLost` is played, as in the spike.

### Frame-rate cap

`dev/limiter.rs` adds a system in the `Last` schedule. When the chosen present mode does not wait for vsync, it sleeps for whatever remains of `1 / MINESWEPT_FPS_CAP` (default 120) since the previous frame's end. It's native-only (`cfg(not(target_arch = "wasm32"))`): browsers pace frames themselves.

*Alternatives:*
- `UpdateMode::reactive(wait)`: rejected because it wakes on every input event, so it doesn't cap during mouse movement.
- A frame-pacing crate: rejected as an extra dependency whose Bevy 0.20 support is unverified.

### Testing approach

Pure logic is unit-tested in `crates/app`:
- `EventQueue` pacing (first event due immediately, 50 events finish within the batch time, queuing behind playback)
- `click_action` mapping
- script step parsing (every step kind, unknown steps)
- `MINESWEPT_BOARD` parsing and fallback

Behaviour that needs rendering is checked with scripted runs (`cargo dev` plus `MINESWEPT_SCRIPT`), using `dump`, `hud` and `state` output. Each such check is written as an exact command in `tasks.md`.

These runs need a GPU, so they can't run in the sandbox without an exception. The visual pass (colours, hover, ripple) is a manual check by the user.

### Web build

`scripts/build-web.sh` runs:
1. `cargo build --profile web --target wasm32-unknown-unknown -p mineswept-app`
2. `wasm-bindgen --target web --remove-name-section --remove-producers-section` into `target/web/`
3. it then writes an `index.html` into the same folder.

The README documents the script, the required `wasm-bindgen-cli` version (matching `Cargo.lock`) and how to serve the output.

### Version

`crates/app` uses the workspace version (`0.1.0-dev`). The `release/0.1.0` branch sets `0.1.0`.

## Risks / Trade-offs

- [Bevy API churn on upgrade] → Bevy stays pinned at `0.20.1`, and upgrades are separate cards at milestone boundaries. Keeping logic in pure functions limits what an upgrade touches.
- [Rendering checks need a GPU and can't run in CI or the agent sandbox] → Checks are scripted runs with exact commands plus one manual visual pass. Offscreen-rendered tests are a later card.
- [HUD counters can run ahead of animation by up to ~350 ms] → Accepted for v0.1. Revisit if a later screen (score, sounds) needs played-state counts.
- [Sleep-based cap overshoots by the OS sleep granularity] → That's fine for a developer-only cap whose job is to avoid spinning at over 1,000 fps.
- [Web bundle ~6.7 MB gzipped] → Acceptable for v0.1. `wasm-opt` and brotli are follow-ups for release packaging.

## Migration Plan

Not applicable: nothing on `develop` is replaced.

**Git-flow:** implement on `feature/board-view` from `develop` and merge back to `develop` (locally with `--no-ff` while there's no remote). After that, `release/0.1.0` can be cut.
