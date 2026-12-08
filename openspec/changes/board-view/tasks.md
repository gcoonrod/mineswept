# Tasks

Scripted checks below need the GPU, so outside the agent sandbox. `S` stands for `cargo dev` (the alias from 1.3) with the given environment.

## 1. Setup

- [x] 1.1 Branch `feature/board-view` from `develop`; verify `cargo test -p mineswept-core` passes on it
- [x] 1.2 Create `crates/app/Cargo.toml` (`mineswept-app`, workspace version and lints): `mineswept-core`, `bevy = { version = "0.20.1", default-features = false, features = ["2d", "ui"] }`, `getrandom = "0.4"` (plus `wasm_js` for `wasm32` targets), features `dev = []` and `dynamic_linking = ["bevy/dynamic_linking"]`, and a placeholder `main.rs`; verify `cargo build -p mineswept-app` succeeds
- [x] 1.3 Add the `web` profile (`opt-level = "s"`, fat LTO, 1 codegen unit, `panic = "abort"`, `strip = false`) to the workspace `Cargo.toml`, and a `.cargo/config.toml` alias `dev = "run -p mineswept-app --features dev"`; verify `cargo dev` opens a window and `cargo metadata` lists the `web` profile

## 2. App wiring and configuration

- [x] 2.1 Write `config.rs` with the default 9x9/10 board config and `fresh_seed()` (getrandom, warning plus fixed fallback on failure), with unit tests that the default config is valid and two fresh seeds differ; verify `cargo test -p mineswept-app` passes
- [x] 2.2 Write `main.rs` wiring: window, `AppState` (Playing/GameOver), `Game`, `Outcome`, `ClickLatency`, `PlayerAction` and `NewGame` messages, the start-new-game and apply-actions systems, and `dev::plugin` under `#[cfg(feature = "dev")]`; verify `cargo build -p mineswept-app` and `cargo build -p mineswept-app --features dev` both succeed

## 3. Board view and input

- [x] 3.1 Port `view.rs` from the spike: tile sprites with number labels, `TileIndex`, `Shown`, colours per tile state and number, and hover observers that highlight only hidden unflagged tiles; verify `cargo clippy -p mineswept-app -- -D warnings` passes
- [x] 3.2 Write `input.rs` with a pure `click_action(button, tile_view, pos) -> Action` (left: reveal hidden / chord revealed; right: flag; middle: chord), the tile click observer using it, and the R restart key; add unit tests for every mapping in the "Pointer input" requirement; verify `cargo test -p mineswept-app` passes

## 4. Event playback

- [x] 4.1 Port `EventQueue` into `anim.rs` with the pacing as plain methods (`push_batch`, `due(delta)`, `clear`), including first-event-on-next-frame; add unit tests: a single event is due on the first step, 50 events all play within 0.35 s of simulated steps with no gap over 0.03 s, and a batch pushed during playback plays after the queued events; verify `cargo test -p mineswept-app` passes
- [x] 4.2 Port the playback system, `TileWriter` and the `Pop` tween, applying `due` events to tiles, marking mines and wrong flags on loss (keeping correct flags), and switching to `GameOver` when `GameWon`/`GameLost` is played; verify `cargo clippy -p mineswept-app -- -D warnings` passes

## 5. HUD and banner

- [x] 5.1 Port `hud.rs`: counters (mines, flags placed, seed) and the win/loss banner, spawned on entering `GameOver` and despawned on leaving it; verify `cargo clippy -p mineswept-app -- -D warnings` passes
- [x] 5.2 Add a README "Playing" section (run command, controls: left/right/middle click, R) and update the workspace layout to list `crates/app`; verify the README lists every crate directory and the documented run command works

## 6. Developer tools

- [x] 6.1 Write `dev/mod.rs` with `MINESWEPT_SEED`, `MINESWEPT_BOARD` (validated, warning and default on failure) and `MINESWEPT_PRESENT` overrides, with unit tests for board parsing (valid, malformed, invalid like `1,1,5`) and present-mode parsing; verify `cargo test -p mineswept-app --features dev` passes
- [x] 6.2 Port `dev/script.rs` with a pure parser (all step kinds from the "Script steps" and "Inspection steps" requirements; unknown or malformed steps return an error naming the step) and the runner (steps run when playback is idle, synthetic clicks through pointer input, `AppExit::error()` on a parse error, exit after the last step); add parser unit tests; verify `cargo test -p mineswept-app --features dev` passes
- [x] 6.3 Port `dev/diag.rs` (`MINESWEPT_DIAG`: frame-rate/frame-time logging, focus changes, click-to-first-change latency using `ClickLatency`); verify `S MINESWEPT_DIAG=1 MINESWEPT_SCRIPT="L4,4"` logs fps lines and one latency line of 1 frame
- [x] 6.4 Write `dev/limiter.rs`: a native-only sleep-based cap in `Last`, active only when the present mode doesn't wait for vsync, at `MINESWEPT_FPS_CAP` (default 120); verify `S MINESWEPT_DIAG=1 MINESWEPT_PRESENT=novsync MINESWEPT_SCRIPT="L4,4 L4,4 L4,4"` logs fps at or below about 120, and at or below about 60 with `MINESWEPT_FPS_CAP=60`
- [x] 6.5 Add a README "Developer tools" section listing `cargo dev`, every `MINESWEPT_*` variable and every script step; verify each listed variable and step exists in `dev/`

## 7. Web build

- [x] 7.1 Write `scripts/build-web.sh` (web-profile wasm build, `wasm-bindgen --target web --remove-name-section --remove-producers-section` into `target/web/`, plus `index.html`) and a README "Web build" section (required `wasm-bindgen-cli` version, how to serve `target/web`); verify the script succeeds and `target/web/` contains `index.html`, the JS glue and a `.wasm` of about 30 MB or less

## 8. Integration checks

- [x] 8.1 Run `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo test --workspace --all-features`; verify all succeed
- [x] 8.2 Scripted play checks with `MINESWEPT_SEED=42`: `S MINESWEPT_SCRIPT="dump L4,4 dump R0,0 hud R0,0 hud state"` shows 81 hidden tiles, then an opened region around (4,4), flag counts 1 then 0, and state Playing; verify against the "Starting board", "Pointer input", "Event playback order" and "HUD" scenarios
- [x] 8.3 Scripted end-of-game checks: `S MINESWEPT_SEED=42 MINESWEPT_SCRIPT="L4,4 L0,2 dump hud state key:r dump state"` ((0,2) is a mine on seed 42) and `S MINESWEPT_BOARD=3,3,8 MINESWEPT_SCRIPT="L1,1 hud state"`; verify the loss and win banners, `GameOver`, and a fresh all-hidden board in `Playing` after `key:r`
- [x] 8.4 Player-build check: `MINESWEPT_SEED=42 MINESWEPT_SCRIPT="dump" cargo run -p mineswept-app` stays open with a board whose seed (shown in the HUD) is not 42; verify by closing the window manually, since no script runs
- [x] 8.5 Manual pass by the user on a real display: colours per state and number, hover highlight, the flood-fill ripple, flag and chord clicks, the banners, R restart; then the web build in a browser; verify the user confirms both

## Workflow follow-up

- Implement on `feature/board-view` from `develop`; merge into `develop` with a pull request, or locally with `--no-ff` while there is no remote.
- Archive this change after the merge, syncing the `board-view` and `dev-tools` specs.
- Then cut `release/0.1.0` from `develop`: set the version to `0.1.0`, merge to `main`, tag `v0.1.0`, and merge back to `develop`.
