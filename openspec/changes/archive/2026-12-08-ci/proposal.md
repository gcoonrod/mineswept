# Proposal

## Why

This is the first card of milestone **v0.2 (solver + headless sim)**. It carries over from v0.1, where the Bevy spike recommended it as a separate card.

Today every check is run by hand: formatting, lints in both the player and developer builds, tests, and the web build. Until now they've been run by me during each apply. v0.2 adds a solver and a headless simulator whose value lies in large automated test runs, so the project needs one command that runs every check, and a server that runs it on every push. The first push to GitHub should arrive with CI already in place.

## What Changes

- **`scripts/ci.sh`:** one command that runs every check in order and stops at the first failure, naming it.
  - formatting
  - lints with warnings as errors, for the player build and the developer build
  - all tests
  - a compile check of the game for the web target
  - with `ci.sh web`, the full size-tuned web build (`scripts/build-web.sh`)
- **A GitHub Actions workflow** that runs the script on pushes to `develop`, `main` and `release/*` and on pull requests into `develop` and `main`. It has two jobs:
  - `check`: the quick checks
  - `web`: the full web build, uploaded as a downloadable artifact
- **Locked dependencies:** every CI build uses `Cargo.lock` as committed (`--locked`), so a stale lockfile fails CI instead of being silently updated.
- **Toolchain:** `rust-toolchain.toml` gains the `wasm32-unknown-unknown` target, so local and CI toolchains install it automatically.
- **README:** a "Continuous integration" section: what runs, how to run it locally, where web builds appear.

The workflow can only run once a GitHub remote exists. Until then the script is the local equivalent, and the final verification step waits on that remote.

## Capabilities

### New Capabilities
- `ci`: automated project checks. Covers the local check command, which checks it runs and in what order, when the hosted workflow runs, how failures are reported, and the downloadable web build.

### Modified Capabilities
<!-- None: game behavior (board, board-view, dev-tools) is unchanged. -->

## Impact

- **New files:** `scripts/ci.sh`, `.github/workflows/ci.yml`.
- **Changed files:** `rust-toolchain.toml` (wasm target) and `README.md`.
- **No crate is touched:** `crates/core` and `crates/app` are unchanged, and no Rust dependency is added.
- **The workflow uses third-party actions,** pinned to full commit SHAs:
  - checkout
  - Rust build caching
  - a prebuilt `wasm-bindgen-cli` installer
  - artifact upload
- **Cost:**
  - GitHub-hosted Linux runners; free for public repositories, metered minutes for private ones.
  - Each run takes about 5 to 10 minutes from a cold cache.
- **Out of scope (later cards):**
  - macOS and Windows runners
  - automated visual tests (these need offscreen rendering)
  - deploying the web build to a site
  - release automation (tagging, changelogs, binaries)
  - branch protection, which is a repository setting rather than repository content
