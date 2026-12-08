# Mineswept

A roguelite with meta-progression built on minesweeper, written in Rust with Bevy.

Descend a branching dungeon whose map is itself a fogged minesweeper board. Clear
board rooms, visit shops, meet NPCs, collect relics, and carry progress between runs.

## Status

v0.1 (playable core): one playable board, on desktop and in the browser. The
roadmap is in [`openspec/config.yaml`](openspec/config.yaml); planned work lives
in [`openspec/changes/`](openspec/changes/) and finished work in
[`openspec/specs/`](openspec/specs/).

## Workspace layout

```
Cargo.toml          workspace manifest: shared version, edition, lints, web profile
rust-toolchain.toml pinned stable toolchain
.cargo/config.toml  the `cargo dev` alias
crates/
  core/             mineswept-core: board, rules, seeded RNG
  app/              mineswept-app: the game, rendered with Bevy
scripts/
  build-web.sh      browser build into target/web/
```

**Engine-free rule:** game rules live in crates that never depend on a game
engine (`core` now; `run` and `meta` later). Only the frontend crate (`app`)
depends on Bevy. Frontends drive the rules with actions and render the events
they return.

Build and test with `cargo test --workspace`. A clean build of `app` takes
about two minutes; incremental builds take about a second. On Linux and macOS,
`--features dynamic_linking` speeds up incremental builds a little more.

## Playing

```
cargo run -p mineswept-app            # add --release for a faster game
```

A 9x9 board with 10 mines and a random seed.

| Input | Action |
|---|---|
| Left click | Reveal a hidden tile; on a revealed number, chord |
| Right click | Flag or unflag a hidden tile |
| Middle click | Chord: reveal around a number whose flags are all placed |
| R | New board with a new seed, at any time |

## Developer tools

`cargo dev` runs the game with the `dev` feature, which adds the tools below.
Player builds (without the feature) contain none of them and ignore these
variables.

| Variable | Effect |
|---|---|
| `MINESWEPT_SEED=N` | Seed of the first board |
| `MINESWEPT_BOARD=W,H,M` | Every board is W by H with M mines; invalid values warn and use 9,9,10 |
| `MINESWEPT_PRESENT=vsync\|novsync\|fifo\|immediate\|mailbox` | How frames are presented (default `vsync`) |
| `MINESWEPT_FPS_CAP=N` | Frame-rate cap when vsync is off (default 120) |
| `MINESWEPT_DIAG=1` | Logs fps and frame time, focus changes, click-to-screen latency |
| `MINESWEPT_SCRIPT="..."` | Runs the steps below, then exits (exit code 1 on a bad step) |

Script steps are separated by spaces and each runs once animation is idle:

| Step | Effect |
|---|---|
| `rX,Y` `fX,Y` `cX,Y` | Send a reveal, flag toggle or chord on tile (X,Y) directly |
| `LX,Y` `RX,Y` `MX,Y` | Click tile (X,Y) with the left, right or middle button, through normal pointer handling |
| `key:r` | Press the restart key |
| `dump` | Log the tiles as drawn: `#` hidden, `F` flag, `.` empty, digits, `*` mine, `X` wrong flag |
| `hud` | Log the HUD and banner text |
| `state` | Log whether the game is playing or over |
| `shot:PATH` | Save a screenshot to PATH and wait until it is written |

For example:

```
MINESWEPT_SEED=42 MINESWEPT_SCRIPT="L4,4 dump R0,0 hud state" cargo dev
```

Scripted runs need a GPU and a window. Over Screen Sharing, vsync follows the
screen-sharing frame rate (about 30 fps); use `MINESWEPT_PRESENT=novsync` there.

## Web build

```
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130   # must match wasm-bindgen in Cargo.lock
./scripts/build-web.sh
python3 -m http.server --directory target/web 8000  # then open http://localhost:8000
```

The script checks the `wasm-bindgen-cli` version, builds with the size-tuned
`web` profile and writes `index.html`, the JS glue and the `.wasm` (about
27 MB, 7 MB gzipped) into `target/web/`.

## Workflow

- **Planning:** [OpenSpec](https://github.com/Fission-AI/OpenSpec). Each change in
  `openspec/changes/` is one Kanban card.
- **Branching:** git-flow. Work happens on `feature/<change-name>` branches off
  `develop`; releases are cut on `release/x.y.z`, merged to `main` and tagged.
- **Versioning:** [semver](https://semver.org/), `0.x` until the save format is stable.
