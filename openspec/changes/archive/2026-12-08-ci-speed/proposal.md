# Proposal

## Why

This card belongs to milestone **v0.2 (solver + headless sim)** and follows the `ci` card.

A CI run takes 20 to 25 minutes, which is far too slow for a project this small. The first hosted runs show where the time goes:

| Step | Time on the runner |
|---|---|
| `clippy (player)` | 3m 33s |
| `test` | 14m 30s |
| `wasm check` | 4m 19s |
| `web` job (fat LTO, in parallel) | 5m 47s |

- **`test`:** `Cargo.toml` builds every dependency at `opt-level = 2` in the dev profile, which keeps the game smooth during local play. Tests inherit that setting, so CI compiles Bevy, wgpu and naga with optimisations on.
- **Repeated builds:** the `check` job compiles the dependencies three times in a row, once each for clippy, the tests and the wasm target.
- **`web`:** fat LTO with one codegen unit runs again from scratch on every build, cache or no cache. Even when only the app crate changes, it takes 2m 27s on a fast laptop and longer on a runner.

v0.2's solver and simulator cards will push many small changes through CI, so a slow run would hold up every one of them. The target is under 5 minutes per run.

## What Changes

- **A `ci` build profile** for clippy and tests: dependencies unoptimised and no debuginfo. Local play keeps the optimised dev profile.
- **The hosted check is split into parallel jobs** that each build the dependencies only once:
  - `lint`: formatting and both clippy runs
  - `test`: all tests
  - `web`: the web build
- **New `scripts/ci.sh` modes** `lint` and `test`, run by the hosted jobs. The default mode still runs every quick check locally, including the wasm compile check.
- **A `web-preview` build profile** for CI web builds: optimised for size, but with no LTO and 16 codegen units. Each build compiles quickly and is still playable. `scripts/build-web.sh` takes the profile as an argument and defaults to the full size-tuned `web` profile.
- **The hosted run no longer runs a separate wasm compile check,** because the `web` job builds the same crate for the same target.
- **Manual runs save the build cache,** as pushes already do, so the cache can be warmed on demand.
- **README:** the CI section describes the new modes, jobs and profiles.

## Capabilities

### New Capabilities
<!-- None. -->

### Modified Capabilities
- `ci`:
  - The web mode now runs a fast preview build instead of the full size-tuned one.
  - A new requirement bounds how long a hosted run with a warm cache may take.

## Impact

- **Changed files:**
  - `Cargo.toml` (two new profiles)
  - `scripts/ci.sh`
  - `scripts/build-web.sh`
  - `.github/workflows/ci.yml`
  - `README.md`
- **No crate is touched:** `crates/core` and `crates/app` are unchanged, and no dependency is added.
- **Cost:** three jobs instead of two, but each is much shorter, so total runner minutes go down.
- **Trade-off:** CI no longer builds the fully size-tuned web module. That build is the default for `scripts/build-web.sh` and is still run by hand. A later release-automation card can build it on tags.
- **Out of scope:**
  - larger paid runners
  - shared compiler caches such as sccache
  - pinning the Rust toolchain to a fixed version, which would make cold-cache runs rarer
