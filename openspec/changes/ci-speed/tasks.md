# Tasks

## 1. Build profiles

- [x] 1.1 Add `[profile.ci]` (inherits `dev`, `debug = false`, dependencies at `opt-level = 0`) and `[profile.web-preview]` (inherits `web`, `lto = false`, `codegen-units = 16`) to `Cargo.toml`; verify `cargo test --profile ci --workspace --features mineswept-app/dev` passes and reports an unoptimised profile, and `cargo run` still builds dependencies optimised

## 2. Scripts

- [x] 2.1 Make `scripts/build-web.sh` take an optional profile argument, defaulting to `web`, and read the module from that profile's output directory; verify `scripts/build-web.sh` still produces the 28 MB size-tuned module and `scripts/build-web.sh web-preview` produces a playable one
- [x] 2.2 Add `lint` and `test` modes to `scripts/ci.sh`, have clippy and tests use `--profile ci`, keep the default mode running every quick check including the wasm check, and make `web` mode build `web-preview`; verify each mode exits 0, an unknown mode exits 2, and an unformatted line still fails `lint` at `fmt`
- [x] 2.3 Run `shellcheck scripts/ci.sh scripts/build-web.sh`; verify no findings

## 3. Workflow

- [x] 3.1 Replace the `check` job with parallel `lint` and `test` jobs (Linux libraries, Rust cache, `scripts/ci.sh lint` or `test`), and let push and manual runs save the cache; verify `actionlint` reports no findings

## 4. Documentation

- [x] 4.1 Update the README "Continuous integration" and "Web build" sections: the modes, the three jobs, the `ci` and `web-preview` profiles, and `build-web.sh [profile]`; verify every command listed runs as documented

## 5. Hosted verification

- [x] 5.1 Push `feature/ci-speed` and run the workflow manually on it twice; verify the second, warm run finishes every job within 5 minutes, and record the cold and warm times in this task
  - Cold, when the dependencies are built from scratch (run 48189116547): lint 2:17, test 3:17, web 6:59.
  - Warm (run 48192285261): lint 0:23, test 0:34, web 0:42. The whole run took 42s; before this change it took 23 minutes.
  - The first warm attempt rebuilt the web job anyway. Its cache key `web` already held `develop`'s `web`-profile artifacts, so the key was renamed to `web-preview` (see design).
- [x] 5.2 Open a pull request from `feature/ci-speed` into `develop`; verify all three jobs pass and the `mineswept-web` artifact is produced

## Workflow follow-up

- Implement on `feature/ci-speed` from `develop`, and merge into `develop` through the pull request from task 5.2.
- Archive this change after the merge, syncing the `ci` spec.
