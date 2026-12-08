# Mineswept

A roguelite with meta-progression built on minesweeper, written in Rust with Bevy.

Descend a branching dungeon whose map is itself a fogged minesweeper board. Clear
board rooms, visit shops, meet NPCs, collect relics, and carry progress between runs.

## Status

Pre-alpha, working toward v0.1 (playable core). Planned work lives in
[`openspec/changes/`](openspec/changes/); see `board-core/proposal.md` for the roadmap.

## Workflow

- **Planning:** [OpenSpec](https://github.com/Fission-AI/OpenSpec). Each change in
  `openspec/changes/` is one Kanban card.
- **Branching:** git-flow. Work happens on `feature/<change-name>` branches off
  `develop`; releases are cut on `release/x.y.z`, merged to `main` and tagged.
- **Versioning:** [semver](https://semver.org/), `0.x` until the save format is stable.
