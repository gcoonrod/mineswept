# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/ci` from `develop`; verify `cargo test --workspace` passes on it
- [x] 1.2 Add `targets = ["wasm32-unknown-unknown"]` to `rust-toolchain.toml`; verify `rustup show` lists the wasm target as installed for the pinned toolchain

## 2. Local check command

- [x] 2.1 Write `scripts/ci.sh` with named steps in order (`fmt`, `clippy (player)`, `clippy (dev)`, `test`, `wasm check`), `--locked` on every cargo build, `==> name` before each step and `FAILED: name` plus a non-zero exit on failure; verify `scripts/ci.sh` exits 0 on the current tree
- [x] 2.2 Add the `web` mode to `ci.sh` (runs `scripts/build-web.sh`, then checks that `index.html`, `mineswept.js` and `mineswept_bg.wasm` exist in `target/web/`) and add `--locked` to the build in `build-web.sh`; verify `scripts/ci.sh web` exits 0 and `target/web/` holds all three files
- [x] 2.3 Check the failure paths, restoring the tree after each: an unformatted line fails at `fmt` and runs no later step; an unused variable in `crates/app/src/dev/script.rs` fails at `clippy (dev)` but passes `clippy (player)`; a `#[cfg(target_arch = "wasm32")] compile_error!` line in `crates/app/src/main.rs` fails at `wasm check`; a dependency added to a manifest without updating `Cargo.lock` fails; verify each fails at the stated step with a non-zero exit
- [x] 2.4 Run `shellcheck scripts/ci.sh scripts/build-web.sh` (install with `brew install shellcheck`); verify no findings

## 3. Hosted workflow

- [x] 3.1 Look up the latest release commit SHA of `actions/checkout`, `Swatinem/rust-cache`, `taiki-e/install-action` and `actions/upload-artifact` with `git ls-remote --tags`; verify each SHA matches its release tag
- [x] 3.2 Write `.github/workflows/ci.yml`:
  - triggers: push to `develop`, `main` and `release/**`; pull requests into `develop` and `main`; manual dispatch
  - concurrency cancellation, read-only permissions, `CARGO_TERM_COLOR` and `CARGO_INCREMENTAL=0`
  - job `check`: Linux libraries `libudev-dev libwayland-dev libxkbcommon-dev libx11-dev`, Rust cache, `scripts/ci.sh`
  - job `web`: Rust cache under its own key, `wasm-bindgen-cli` at the version read from `Cargo.lock`, `scripts/ci.sh web`, upload `target/web` as `mineswept-web` kept 14 days
  - every action pinned by SHA with a tag comment

  Verify `actionlint` (install with `brew install actionlint`) reports no findings.

## 4. Documentation

- [x] 4.1 Add a README "Continuous integration" section: what each check does, `scripts/ci.sh` and `scripts/ci.sh web`, the hosted triggers, where to download web builds, and the tools needed to change the workflow (actionlint, shellcheck); verify every command it lists runs as documented

## 5. Hosted verification (needs a GitHub remote)

- [ ] 5.1 The user creates the GitHub repository, adds it as `origin` and pushes `main`, `develop`, the `v0.1.0` tag and `feature/ci`, then opens a pull request from `feature/ci` into `develop`; verify both jobs pass on it, the `mineswept-web` artifact downloads and plays when served locally, and the Linux library list is corrected here if the run shows one missing or unneeded
- [ ] 5.2 Push a commit with an unformatted line to the pull request, then revert it; verify the `check` job fails at `fmt`, the earlier run is cancelled if it was still running, and the revert passes

## Workflow follow-up

- Implement on `feature/ci` from `develop`. Merge into `develop` through the pull request from task 5.1 once both jobs pass; if the remote isn't ready yet, merge locally with `--no-ff` and run group 5 on the next pull request.
- Archive this change after the merge, syncing the `ci` spec.
