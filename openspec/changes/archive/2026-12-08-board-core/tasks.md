# Tasks

## 1. Workspace setup

- [x] 1.1 Create the root `Cargo.toml` as a workspace with shared lints and profiles, plus `rust-toolchain.toml` pinned to stable; verify `cargo metadata` succeeds
- [x] 1.2 Create `crates/core` as a library crate (version `0.1.0-dev`, `unsafe_code = "forbid"`), with no Bevy dependency; verify `cargo build -p mineswept-core` succeeds
- [x] 1.3 Add a short README section describing the workspace layout and the engine-free rule for `core`; verify the README lists every crate directory that exists

## 2. Types and configuration

- [x] 2.1 Define `Pos`, `BoardConfig`, tile storage and `BoardStatus`; implement config validation and verify unit tests for the "Valid configuration", "Too many mines" and "Too small" scenarios pass
- [x] 2.2 Define `Action`, `GameEvent` (`#[non_exhaustive]`) and `Rejection`, with rustdoc on each variant; verify `cargo doc -p mineswept-core` builds without warnings

## 3. Deterministic randomness

- [x] 3.1 Add the ChaCha8 generator dependency and wrap it in `GameRng` with in-crate bounded-integer and partial Fisher-Yates helpers using only raw `u64` output; verify unit tests show identical sequences for identical seeds
- [x] 3.2 Implement lazy mine placement at first reveal with the safe-zone and crowded-board fallback; verify the "First reveal opens a region" and "Crowded board still safe" scenario tests pass
- [x] 3.3 Add golden generation tests (fixed config, seed and first click to expected mine layout) and the "Same seed" / "Different seed" scenarios; verify they pass

## 4. Rules

- [x] 4.1 Implement adjacency numbers; verify the "Number shown on reveal" and "Edge tile" scenario tests pass
- [x] 4.2 Implement `apply(Reveal)` with full validation before mutation; verify the "Reveal a hidden tile" and "Reveal a flagged tile" scenario tests pass
- [x] 4.3 Implement breadth-first flood fill emitting one event per revealed tile in reveal order; verify the "Zero opens a region" and "Flags stop the fill" scenario tests pass
- [x] 4.4 Implement `apply(ToggleFlag)` and the flag counter; verify the "Place and remove a flag" and "Flag a revealed tile" scenario tests pass
- [x] 4.5 Implement `apply(Chord)`; verify the "Correct chord", "Wrong flag" and "Flag count mismatch" scenario tests pass
- [x] 4.6 Implement loss (mine-hit event, game-over details with all mines and wrong flags) and win detection; verify the "Hit a mine" and "Last safe tile" scenario tests pass
- [x] 4.7 Reject every action on a finished board; verify the "Act after losing" scenario test passes

## 5. Player view and interface guarantees

- [x] 5.1 Implement `view()` exposing only hidden / flagged / revealed(n) during play and game-over details after; verify the "View during play" scenario test passes
- [x] 5.2 Add proptest property tests: first reveal never hits a mine, revealed numbers match neighbour counts, rejected actions leave the board identical, replaying seed plus actions reproduces all events and the final status; verify `cargo test -p mineswept-core` passes
- [x] 5.3 Add rustdoc examples to `Board::new`, `Board::apply` and `Board::view` showing a short game; verify `cargo test --doc -p mineswept-core` passes

## 6. Integration check

- [x] 6.1 Run `cargo fmt --check`, `cargo clippy --workspace -- -D warnings` and `cargo test --workspace`; verify all three succeed with no warnings

## Workflow follow-up

- Implement on `feature/board-core` from `develop`; open a pull request into `develop`.
- Archive this change once the pull request is merged.
- When `board-core` and the v0.1 Bevy board view are both on `develop`, cut `release/0.1.0`, then merge to `main` and tag `v0.1.0`.
