# Proposal

## Why

Mineswept is a roguelite built around minesweeper: a branching dungeon descent, a fogged minesweeper-style map, shops, NPC encounters and meta-progression. Everything above it depends on one deterministic, well-tested minesweeper board, so the board is the first card on the Kanban board and the content of the v0.1.0 milestone.

## What Changes

- Create the Rust cargo workspace that all later work builds on, with an engine-free `core` crate.
- Add a minesweeper board in `core`: rectangular grid, mine placement from a seed, adjacency numbers.
- Make the first reveal always safe: no mine on the first revealed tile or its neighbours.
- Add reveal with flood fill of zero-count regions, flagging, and chording.
- Add win and loss detection and a board status.
- Expose the board through a single action-in, events-out interface (`apply(Action) -> Vec<GameEvent>`), so any frontend (Bevy, a headless simulator, tests) drives it the same way and a seed plus an action list reproduces a game exactly.

## Capabilities

### New Capabilities
- `board`: a single minesweeper board: seeded generation, safe first reveal, reveal and flood fill, flags, chording, win/loss, and the action/event interface it is played through.

### Modified Capabilities
<!-- None: this is the project's first capability. -->

## Impact

- New cargo workspace at the repository root; new crate `crates/core`.
- Dependencies: a seedable, portable RNG crate (chosen in design.md); no game-engine dependency in `core`.
- Later changes depend on this interface: `spike-bevy-board` renders it, the v0.2 solver and simulator read it, and the v0.3 run layer wraps it.

## Roadmap context

This change opens the v0.1 milestone. The roadmap agreed during exploration, for reference; each milestone is a set of Kanban cards (OpenSpec changes), released through a git-flow `release/` branch and tagged with semver:

| Version | Milestone | Scope |
|---|---|---|
| v0.1 | Playable core | board (this change), Bevy spike, minimal Bevy board view |
| v0.2 | Solver | constraint solver, no-guess generation, hint API, headless simulation CLI |
| v0.3 | The dungeon | layered DAG map, fogged minesweeper-style map with danger numbers, board rooms, HP, boss board |
| v0.4 | Economy | gold, shop, effect/hook system, first relics |
| v0.5 | Encounters | data-driven one-off NPC events and puzzle encounters, rest, treasure, elite rooms |
| v0.6 | Meta-progression | save file, persistent currency, unlocks |
| v0.7 | Content and juice | acts 2-3, biomes, modifiers, audio, animation |
| v1.0 | Release candidate | stable save format, packaging, release builds |

Deferred beyond v0.7: recurring NPCs tied to meta-progression, ascension tiers, alternative board shapes.
