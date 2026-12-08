# Proposal

## Why

The frontend will be Bevy, and ECS is new to the team. Before the v0.1 Bevy board view and every later screen (map, shop, encounters) are built, a short, time-boxed spike should show how the engine-free `core` board fits into Bevy and surface any friction in its action/event interface while that interface is still cheap to change.

## What Changes

- Build a throwaway Bevy app that renders a `core` board, reveals tiles on left click, toggles flags on right click, chords on middle click, and plays flood fill as a visible sequence of events.
- Answer a fixed list of questions (below) and record the answers in `docs/spikes/bevy-board.md`.
- Time-box: 3 working sessions. Stop at the time-box even if questions remain open, and record them as open.
- The spike code is **not** merged into `develop`; only the notes document is. The spike branch is kept for reference.

Questions the spike must answer:
1. Does "whole `Board` in one Bevy resource, tile entities as a view synced from `GameEvent`s" feel natural, or does it fight the ECS?
2. Mouse-to-tile mapping: Bevy's built-in picking, or direct coordinate math?
3. Sequenced animation: how should an event queue drive timed tile reveals (plain timers vs. a tweening crate)?
4. Screen flow: does Bevy's state machine cover Playing / GameOver / Restart cleanly, as a model for the later run states?
5. HUD text and buttons: bevy_ui or bevy_egui for this game's UI-heavy screens?
6. Iteration speed: clean and incremental build times, with and without dynamic linking.
7. Web: can the spike build for WASM and run in a browser with reasonable size?
8. Which Bevy version to pin for v0.1 and why.
9. Anything about `core`'s interface (event shapes, view API, ordering) that should change; each item becomes a follow-up card or an amendment to `board-core`.

## Capabilities

### New Capabilities
<!-- None. The spike produces knowledge, not durable behavior; its code is not merged. -->

### Modified Capabilities
<!-- None. Interface problems found here are raised as changes to `board` through board-core or a follow-up change. -->

## Impact

- Depends on the `board-core` change: the spike starts once `Board::apply` and `Board::view` work (board-core task groups 1-5), using `feature/board-core` or `develop`.
- Adds Bevy as a dependency on the spike branch only (`feature/spike-bevy-board`).
- Produces `docs/spikes/bevy-board.md`, merged to `develop` through its own small pull request.
- Its findings decide the scope of the next card, the v0.1 Bevy board view, which is created after the spike.
