# Proposal: puzzle-encounters

Milestone: v0.5 encounters. The last of the milestone's content cards, after encounter-rooms, encounter-tuning and choice-events. The target tests are re-checked here and again before the v0.5.0 release.

## Why

Every encounter so far is a trade decided on the map. None of them asks for the skill the game is built on: reading numbers. A puzzle encounter is a small, partly solved board with one question, "which tile is safe?", that logic can answer. It rewards the player for minesweeper skill outside the rush of a full board. encounter-rooms left room for it: a puzzle is a board plus a goal, and the run already knows how to hold an optional board.

## What Changes

- **A fourth encounter kind, the puzzle (`encounters`, `dungeon-map`):**
  - An encounter room can now be a rest, a treasure, an event or a puzzle. Kind weights start at 1 : 1 : 2 : 1, so about a fifth of encounters are puzzles.
  - Encounter columns and the draws before them don't change: existing seeds keep their elites, scout sides, shops and encounter rooms. Only the kinds of some encounter rooms change.
- **What a puzzle is (`encounters`):**
  - A small board, 6 × 6 with 8 mines, with every safe tile revealed except three. Every mine stays covered, and the mine count is shown.
  - The clues and the mine count prove at least one of the three hidden safe tiles safe. A puzzle is generated from the run's seed and the room, and the solver checks that a candidate has a proven safe tile before it is used.
  - The player answers by revealing one covered tile. If it is safe, the puzzle is solved and pays its reward. If it is a mine, the puzzle is failed: no reward, and **no health lost**.
  - The player may flag tiles before answering. Chords and hints are refused in a puzzle.
  - A puzzle must be answered before the player moves on. A wrong answer costs nothing, so this only asks for one click.
  - Each puzzle shows its reward before it is answered: 40 gold, 2 hint charges, or a relic named when the room is entered (40 gold if every relic is owned). The reward is drawn from the seed and the room. All values are tuning values and these are starting points.
- **The run crate depends on the solver.** Until now only its tests used it. The solver stays engine-free, so game rules still live only in engine-free crates.
- **App (`run-view`):**
  - Entering a puzzle shows its board on the board screen, with the HUD naming the goal and the reward.
  - The answer's tile is revealed, as a number or a mine. Then, as after any cleared board, the game pauses briefly and shows the map.
  - Entered puzzle rooms get their own colour on the map.
- **Dev scripts (`dev-tools`):** `dump` marks entered puzzles on the map, and after the board shows the open puzzle's reward. `rX,Y`, `fX,Y`, clicks and `solve` work on a puzzle's board as on any board; `solve` plays one proven safe reveal, the answer.
- **Simulator (`sim`):**
  - The board agent plays a puzzle like any board: its first reveal is the answer. Puzzle moves aren't counted as board guesses or mine hits, and hints aren't used in a puzzle.
  - The report adds puzzles entered and puzzles solved per run, and the gold and hint charges they paid.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `encounters`: the puzzle kind; rooms without a board become all encounter kinds but puzzles; new requirements for puzzle boards, answering, rewards and generation.
- `dungeon-map`: encounter-room weights become 1, 1, 2, 1, with puzzles; puzzles don't move the map.
- `run`: the encounter view exposes an open puzzle and its board.
- `run-view`: the puzzle on the board screen, its HUD line, and its colour on the map.
- `dev-tools`: `dump` in a puzzle.
- `sim`: playing puzzles in simulated runs, and puzzle statistics.

## Impact

- `crates/run`:
  - `Cargo.toml` gains `mineswept-solver` as a dependency;
  - a new `puzzles` module (generation and rewards);
  - `map.rs` gains `Encounter::Puzzle` and a fourth weight column;
  - `lib.rs` gains the puzzle state, its routing of board actions, new events and rejections, and `RunView::puzzle`;
  - `relics.rs` gains a draw for the puzzle's relic;
  - the tests, with re-recorded pins.
- `crates/app`: `view.rs` (boards spawn as the view shows them), `map_view.rs` (puzzle colour), `hud.rs` (puzzle line), `anim.rs` (flow checks), `hint.rs` (no hint in a puzzle) and `dev/script.rs` (dump).
- `crates/sim/src/runs.rs`: puzzle play, counting and statistics; the balance checks in its tests.
- `README.md`: the map legend, the puzzle rules, the simulator's report and a re-measured runs table.
- Replays: seeds keep their maps except for some encounter kinds, so recorded runs that entered those rooms will no longer replay. As with choice-events, pinned values are re-recorded.
- Out of scope: hand-made puzzles, puzzles with a penalty, more than one question per puzzle, and re-tuning the floors. The targets need only keep holding.
