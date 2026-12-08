# Proposal

## Why

Milestone **v0.1 (playable core)** needs a board people can actually play. `core` provides the rules but has no frontend. The `spike-bevy-board` spike (findings in `docs/spikes/bevy-board.md`) proved the approach in Bevy 0.20 and recommended rebuilding its throwaway app as the real one. This is the last card before `release/0.1.0`.

## What Changes

- Add the `crates/app` binary crate (`mineswept-app`) to `develop`. It's rebuilt cleanly from the spike's view, animation, input and HUD modules rather than merged from the spike branch.
- Play one 9x9 board with 10 mines:
  - Clicks: left-click reveals a hidden tile or chords a revealed number, right-click toggles a flag, middle-click chords.
  - Playback: events play back in order. Each action's first change shows on the next frame, and a flood fill ripples outward in about a third of a second.
  - Screens: a HUD shows mines, flags and the seed. A game-over banner shows the result, and R starts a new board with a fresh random seed.
- Pin Bevy to `0.20.1` with only the `2d` and `ui` features. Keep the size-tuned `web` build profile and an opt-in `dynamic_linking` feature.
- Add developer tools behind a `dev` cargo feature, kept out of player builds:
  - scripted runs (actions, synthetic clicks, view/HUD/state dumps, screenshots)
  - frame-rate and click-latency diagnostics
  - a vsync override
  - a frame-rate cap for no-vsync runs
  - board size and seed overrides
- Builds for the web (`wasm32-unknown-unknown`) as well as desktop.

## Capabilities

### New Capabilities
- `board-view`: playing a board on screen. Covers what is drawn for each tile state, how pointer input maps to board actions, how events are played back over time, the HUD, the end-of-game banner and restarting.
- `dev-tools`: developer-only controls for running and inspecting the game. Covers scripted runs, diagnostics, vsync override, frame-rate cap, and board and seed overrides, all absent from player builds.

### Modified Capabilities
<!-- None: `board` behavior is unchanged; the spike found no core interface changes were needed. -->

## Impact

- **New crate:** `crates/app` (`mineswept-app`, binary). The workspace `Cargo.toml` gains the `web` profile; `Cargo.lock` gains Bevy 0.20.1 and its dependencies, plus `getrandom` 0.4.
- **`core` is untouched.** The app uses only `Board::new`, `Board::apply`, `Board::view` and `Board::seed`.
- **Builds:** clean builds take about 100 s, while incremental builds stay around 1 s. `cargo test -p mineswept-core` stays free of Bevy.
- **Out of scope (separate cards):**
  - CI (fmt, clippy, tests, wasm build)
  - difficulty or board-size selection for players
  - textures, art, audio
  - offscreen-rendered visual tests
  - the `release/0.1.0` cut itself
