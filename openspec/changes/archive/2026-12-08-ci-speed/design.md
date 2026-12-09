# Design

## Context

The `ci` card's hosted runs take 20 to 25 minutes. The proposal breaks the time down. Local measurements on the developer's Mac, starting from an empty target directory:

| Build | Time |
|---|---|
| test build, dependencies at opt-level 2 (current) | 90s |
| test build, dependencies unoptimised, no debuginfo | 27s (45s limited to 4 jobs) |
| fat-LTO web build, after touching only the app crate | 2m 27s |
| web build without LTO, 16 codegen units, from empty | 48s (2m 09s limited to 4 jobs) |
| web build without LTO, after touching only the app crate | 2s |

| Web module | Size | Gzipped |
|---|---|---|
| fat LTO (`web` profile) | 28.5 MB | 7.1 MB |
| no LTO, 16 codegen units | 43.2 MB | 8.9 MB |

Thin LTO took 20s per incremental build and produced a module about as large as no LTO, so it isn't used.

**Crates touched:** none. `crates/core` and `crates/app` are unchanged. No game rule or Bevy code moves.

**Files touched:**
- `Cargo.toml`
- `scripts/ci.sh`
- `scripts/build-web.sh`
- `.github/workflows/ci.yml`
- `README.md`

## Goals / Non-Goals

**Goals:**
- A hosted run finishes in under 5 minutes when the dependency cache is warm.
- A cold-cache run, after a lockfile or toolchain change, is as short as practical.
- `scripts/ci.sh` still runs every check locally with one command.

**Non-Goals:**
- Paid larger runners, sccache, mold, and similar tooling.
- Building the fully size-tuned web module in CI. Release automation can do that on tags later.
- Pinning the toolchain.

## Decisions

### A `ci` profile with unoptimised dependencies

```toml
[profile.ci]
inherits = "dev"
debug = false

[profile.ci.package."*"]
opt-level = 0
```

- **Profile choice:** `ci.sh` passes `--profile ci` to clippy and tests. Tests don't need optimised dependencies. Bevy's ECS runs fine unoptimised for the app's few unit tests, and the core crate has no dependency on Bevy.
- **No debuginfo:** this shrinks the cache and shortens linking.
- **Shared artifacts:** clippy and tests use the same profile, so build scripts and proc-macros compile once when both run in one place, such as the local default mode.
- **Local play is untouched:** `cargo run` and `cargo dev` keep the dev profile with opt-level 2.

*Alternative:* lower opt-level in the dev profile itself. Rejected: Bevy is sluggish unoptimised, and local play is the main use of that profile.

### Three parallel hosted jobs

| Job | `ci.sh` mode | Dependency build |
|---|---|---|
| `lint` | `lint`: fmt, clippy (player), clippy (dev) | check-only, native |
| `test` | `test`: tests with the dev feature | full, native, `ci` profile |
| `web` | `web`: preview web build | full, wasm, `web-preview` profile |

- **Why three:** each kind of dependency build is a separate set of artifacts, so running them one after another in a single job adds their times together. In parallel, the run takes as long as the slowest job.
- **Caches:** `Swatinem/rust-cache` keys its cache by job, so each job caches only its own artifacts.

`ci.sh` with no argument still runs fmt, both clippy runs, tests and the wasm compile check. That's the local one-command check. The hosted run skips the separate wasm check, because the `web` job compiles the same crate for the same target.

### A `web-preview` profile for CI web builds

```toml
[profile.web-preview]
inherits = "web"
lto = false
codegen-units = 16
```

- **The build script:** `scripts/build-web.sh [profile]` builds with `web` by default, so the full build is unchanged. `ci.sh web` passes `web-preview`.
- **The output:** a playable module, about 25% larger gzipped. CI artifacts are for trying a branch, not for shipping.

### Cache saving

- **Which runs save:** `save-if` becomes push or `workflow_dispatch`. Manual runs can then warm the cache, for example on a feature branch while measuring. Pull request runs still only restore.
- **Where PR runs restore from:** the cache saved by `develop`, through rust-cache's restore keys.
- **The web job's key is `web-preview`:**
  - The first hosted run restored `develop`'s `web` cache as an exact match. It held only artifacts from the `web` profile.
  - rust-cache never overwrites an existing entry, and its key ignores profile changes in `Cargo.toml`, so the `web-preview` artifacts were never saved.
  - Naming the key after the profile fixes this. A future profile change renames the key the same way.

## Risks / Trade-offs

- [The fat-LTO profile isn't exercised in CI, so a failure that only appears with LTO slips through] → This is rare. The full build stays the default of `build-web.sh`, which is run by hand before a release.
- [Cold-cache runs may still exceed 5 minutes on the 4-core runners] → These are exempt by the spec. They only happen when `Cargo.lock` or the stable toolchain changes. The first run on `develop` afterwards warms the cache again.
- [Three cache entries use more of the 10 GB cache quota] → Without debuginfo and without the opt-level 2 test artifacts, each entry is smaller than the old `check` entry.
- [Tests run against unoptimised dependencies, unlike local play] → The tests check behaviour, not speed.

## Migration Plan

- **Branch:** implement on `feature/ci-speed` from `develop`.
- **Measuring:** run the workflow manually on the branch twice, first cold, then warm, and record the times.
- **Merging:** open a pull request into `develop`. Its run restores `develop`'s cache, but the new job names start cold until the merge's run on `develop` saves them.
- **Required checks:** the old `check` job name is gone. If required status checks are added to the branch ruleset later, they use `lint`, `test` and `web`.
