# Design

## Context

Today every check is run by hand: formatting, clippy in two feature sets, tests, and the web build. They've been run during each apply, on macOS, through the agent. There's no git remote, so the hosted half of this card can't run until one exists.

**Crates touched:** none. `crates/core` and `crates/app` are unchanged, and no game rule or Bevy code moves.

**Files touched:**
- `scripts/ci.sh` (new)
- `.github/workflows/ci.yml` (new)
- `rust-toolchain.toml`
- `README.md`

## Goals / Non-Goals

**Goals:**
- One local command equal to what CI runs, so failures can be reproduced.
- A fast `check` job (a few minutes when the cache is warm), plus a separate, slower web build that can't hold up the check results.
- Fail on a stale `Cargo.lock`; never update dependencies in CI.

**Non-Goals:**
- macOS and Windows runners. Desktop builds are checked natively on the developer's Mac; adding other platforms is its own card.
- Visual or rendering tests, which need offscreen rendering (a later card).
- Deploying the web build, release automation, and branch protection.

## Decisions

### `scripts/ci.sh` is the single source of truth

It's a Bash script with `set -euo pipefail`. Each check is a named step: the script prints `==> <name>` before running it and `FAILED: <name>` before exiting non-zero.

**Default mode, in this order (cheapest first):**
1. `fmt`: `cargo fmt --all --check`
2. `clippy (player)`: `cargo clippy --locked --workspace --all-targets -- -D warnings`
3. `clippy (dev)`: the same with `--features mineswept-app/dev`
4. `test`: `cargo test --locked --workspace --features mineswept-app/dev`, which runs core tests, doctests, and app tests including the dev-only parsers
5. `wasm check`: `cargo check --locked --target wasm32-unknown-unknown -p mineswept-app`

**`ci.sh web`:** runs `scripts/build-web.sh`, then checks that `target/web/` holds `index.html`, `mineswept.js` and `mineswept_bg.wasm`.

The script never uses `--all-features`, because that would include `dynamic_linking`. Building `bevy_dylib` is slow and isn't a configuration we ship.

`build-web.sh` gains `--locked` so the web build obeys the lockfile rule too.

*Alternative:* a cargo `xtask`. It's more portable, but adds a crate and a compile step for five commands. Bash runs on macOS and the Linux runners, which is every place this runs.

### Toolchain via `rust-toolchain.toml`

Adding `targets = ["wasm32-unknown-unknown"]` means rustup installs the wasm target wherever the file is honoured: locally, and on GitHub's runners, which have rustup preinstalled. The workflow then needs no toolchain action. The first `cargo` call installs the pinned toolchain, components and target.

### Workflow shape

`.github/workflows/ci.yml`:

- **Triggers:**
  - `push` to `develop`, `main` and `release/**`
  - `pull_request` into `develop` and `main`
  - `workflow_dispatch`, for manual runs
- **`concurrency`:** group `ci-${{ github.ref }}`, with `cancel-in-progress: true`.
- **`permissions`:** `contents: read`.
- **`env`:** `CARGO_TERM_COLOR: always`, plus `CARGO_INCREMENTAL: 0`, since incremental artifacts only bloat the cache.
- **Job `check`** on `ubuntu-latest`:
  1. checkout
  2. install the Linux system libraries
  3. Rust cache
  4. `scripts/ci.sh`
- **Job `web`** on `ubuntu-latest`, run in parallel:
  1. checkout
  2. Rust cache, with a separate key so it holds the `web` profile artifacts
  3. install the prebuilt `wasm-bindgen-cli`, at the version read from `Cargo.lock` in an earlier step
  4. `scripts/ci.sh web`
  5. upload `target/web/` as artifact `mineswept-web`, kept for 14 days

  It needs no system libraries, because the wasm build links none.

The two jobs are independent. The quick check reports in a few minutes even though the fat-LTO web build takes longer.

### Linux system libraries

From Bevy 0.20.1's `docs/linux_dependencies.md`, narrowed by `cargo tree --target x86_64-unknown-linux-gnu` for our feature set:
- `libudev-dev`: gamepad support links udev at build time.
- `libwayland-dev` and `libxkbcommon-dev`: Wayland support.
- `libx11-dev`: X11; harmless if it's only loaded at runtime.

`libasound2-dev` isn't needed, because audio is disabled. The packages are installed with `apt-get install --no-install-recommends`. If the first hosted run shows any of them is unneeded, or one is missing, the list is corrected in this card.

### Third-party actions pinned by SHA

Actions used:
- `actions/checkout`
- `Swatinem/rust-cache`
- `taiki-e/install-action`, for prebuilt `wasm-bindgen`
- `actions/upload-artifact`

Each is pinned to the full commit SHA of its latest release at implementation time, with the tag in a trailing comment. A moved tag then can't change what CI runs. The SHAs are looked up with `git ls-remote` at apply time rather than written into this design.

### Workflow linting

The workflow is linted locally with `actionlint` (installed with Homebrew), which also runs `shellcheck` on inline scripts if that's installed. `ci.sh` and `build-web.sh` are checked with `shellcheck` directly.

## Risks / Trade-offs

- [The workflow can't be exercised until a GitHub remote exists] → The script is verified locally now. Workflow syntax is verified with actionlint. The first hosted run is the last task, done when the user adds the remote.
- [Linux-only CI misses macOS and Windows-specific breakage] → Development happens on macOS, so it's checked by hand. Windows waits for its own card.
- [Cold-cache runs take about 5 to 10 minutes; the web job with fat LTO is the slowest] → It runs in parallel and never blocks the check job. The cache cuts warm runs substantially.
- [Metered minutes if the repository is private] → Concurrency cancellation and the path-independent cache keep usage down. Path filters were rejected: docs-only changes are rare, and skipping checks invites mistakes.
- [actionlint and shellcheck are new local tools] → They're only needed to change the workflow, not to build or play the game. The README names them.

## Migration Plan

Not applicable: nothing existing is replaced.

**Git-flow:** implement on `feature/ci` from `develop`, then merge into `develop` with `--no-ff` locally, or through a pull request once the remote exists. That pull request would itself be the first hosted run.
