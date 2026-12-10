# Proposal

## Why

This card belongs to milestone **v0.3 (dungeon + fogged map)**. It follows `run-core` and `dungeon-map`, which built runs, health and the fogged map in `mineswept-run`. The game still plays one board at a time, so none of it can be played yet.

This card makes the game a run. You descend floor by floor and lose health to mines. Between rooms, you read the fogged map's danger numbers to choose where to go next. It is the first time the roguelite can be played and judged by feel, and the first chance to see whether the map and its danger numbers make an interesting choice.

## What Changes

- **The game plays runs.**
  - Launching starts a run with a random seed, in the first room's 9x9 board.
  - R starts a new run at any time.
  - The single-board game stays only as a developer option (`MINESWEPT_BOARD`), for testing board sizes.
- **Rooms.** The current room's board is played exactly as boards are today.
  - A revealed mine costs 1 health: it is drawn as detonated, and the board goes on.
  - The HUD shows the floor, the health left, whether the room is an elite, and the run's seed, alongside the mine and flag counts.
- **The map screen.** Once a room's board is cleared and its last reveal has played, the game switches to the map:
  - one row per floor, with the first floor at the bottom;
  - every room you haven't entered is fogged;
  - each room you've entered shows its kind (ordinary or elite) and its danger number;
  - the rooms you can move to are highlighted, and clicking one enters it and shows its board;
  - the map fits the window like a board does.
- **End of a run:**
  - **Won** (a room on the last floor cleared): a victory banner.
  - **Lost** (health at 0): a loss banner.
  - Both offer R for a new run.
- **Hints** work in runs as on boards. The HUD counts the hints used in the run.
- **Developer tools:**
  - `MINESWEPT_SEED` seeds the first run.
  - `MINESWEPT_BOARD` switches to single boards, and `MINESWEPT_NO_GUESS` applies only there.
  - New script steps: `enter:C` (enter column C), `pick:C` (click that room on the map), and `solve` (clear the current room with the solver).
  - `dump` and `state` also cover the map screen.
- **Docs:** the README's Playing, Runs and developer sections.

## Out of scope

- **Simulated runs and tuning** the floors, the map and the elites: the `run-sim` card.
- **Showing the map during a room,** a minimap, or drawing the path taken as lines.
- **Revealing the board's remaining mines when a run is lost.** The run view never exposes hidden mines; the loss banner and the detonated tile are shown.
- **Rewards, healing, shops and boss boards** (v0.4 and later).
- **Saving or resuming a run, run history, and a title screen.**

## Capabilities

### New Capabilities

- `run-view`: playing a run on screen. It covers the run's start, health and floor in the HUD, the switch from a cleared room to the map, how the map screen is drawn and chosen from, and the run's end and restart.

### Modified Capabilities

- `board-view`:
  - launch starts a run instead of a lone board;
  - R starts a new run;
  - the end-of-game banner covers runs;
  - hints are counted per run.
- `dev-tools`:
  - `MINESWEPT_BOARD` selects single-board play, and `MINESWEPT_SEED` seeds the first run;
  - new script steps for the map and for clearing a room;
  - `dump` and `state` cover the map;
  - the no-guess setting applies to single boards only.

## Impact

- **`crates/app`:**
  - the `Game` resource holds a run, or a single board in developer mode;
  - playback queues run events;
  - a new map screen and an app state for it;
  - HUD, banner, hint, input and script changes.
- **`crates/app/Cargo.toml`:** a new dependency on `mineswept-run`. Engine-free crates stay engine-free.
- **README:** Playing, Runs and developer sections.
- **Unchanged:** `crates/core`, `crates/solver`, `crates/run` and `crates/sim`.
- **No new third-party dependencies.**
