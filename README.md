# Mineswept

A roguelite with meta-progression built on minesweeper, written in Rust with Bevy.

Descend a branching dungeon whose map is itself a fogged minesweeper board. Clear
board rooms, visit shops, meet NPCs, collect relics, and carry progress between runs.

## Status

Pre-alpha, working toward v0.1 (playable core). Planned work lives in
[`openspec/changes/`](openspec/changes/); see `board-core/proposal.md` for the roadmap.

## Workspace layout

```
Cargo.toml          workspace manifest: shared version, edition, lints
rust-toolchain.toml pinned stable toolchain
crates/
  core/             mineswept-core: board, rules, seeded RNG
```

**Engine-free rule:** game rules live in crates that never depend on a game
engine (`core` now; `run` and `meta` later). Only the frontend crate (`app`,
coming with the Bevy work) depends on Bevy. Frontends drive the rules with
actions and render the events they return.

Build and test with `cargo test --workspace`.

## Workflow

- **Planning:** [OpenSpec](https://github.com/Fission-AI/OpenSpec). Each change in
  `openspec/changes/` is one Kanban card.
- **Branching:** git-flow. Work happens on `feature/<change-name>` branches off
  `develop`; releases are cut on `release/x.y.z`, merged to `main` and tagged.
- **Versioning:** [semver](https://semver.org/), `0.x` until the save format is stable.
