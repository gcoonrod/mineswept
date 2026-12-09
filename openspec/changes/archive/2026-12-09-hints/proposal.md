# Proposal

## Why

This card belongs to milestone **v0.2 (solver + headless sim)**. It is the milestone's last card, after `solver` and `no-guess-boards`.

A player who is stuck has no way to learn whether a move is proven or a guess is forced. The solver already knows. A hint turns that knowledge into something a player can use:
- a tile proven safe;
- a flag the numbers prove wrong;
- or, when a guess is forced, the safest tile and its chance of holding a mine.

This first version is unlimited. Hints will likely become a limited resource, such as relics or items, in the v0.4 economy. That card will add the cost; this one makes hints exist and look right.

## What Changes

- **A hint function in `mineswept-solver`.** From a player's view it returns at most one hint, in this order:
  1. **Safe:** a hidden tile proven safe.
  2. **Wrong flag:** a flagged tile proven safe, which the player must unflag before revealing it.
  3. **Guess:** when nothing is proven, the hidden, unflagged tile least likely to hold a mine, with its chance.

  It also covers two edge cases:
  - a board not started gets its central tile, as safe;
  - a finished board gets no hint.
- **The game gains an H key, in every build, the web build included:**
  - It highlights the hinted tile with a coloured frame: one colour for safe, one for a wrong flag, one for a guess.
  - The HUD shows the hint in words, such as `hint: safe`, `hint: wrong flag` or `hint: guess, 12% mine`, and how many hints the current board has used.
  - The hint stays until the next action or a new board.
  - It does nothing on a finished board.
- **A `key:h` script step** for developer runs.
- **README:** the H key, and the hint order.

## Capabilities

### New Capabilities
- `hints`: what hint a view of a board gets, and in what order.

### Modified Capabilities
- `board-view`: adds a requirement for the hint key, the highlight and the HUD text. The existing requirements are unchanged.
- `dev-tools`: the `Script steps` requirement gains `key:h`.

## Impact

- **`crates/solver`:** a new `hint` module.
- **`crates/app`:**
  - `mineswept-solver` becomes an ordinary dependency, still needed by the `dev` feature;
  - a `hint` module (key, highlight frame, HUD line);
  - the `key:h` script step.

  Bevy stays a view: the hint comes from the solver, and the app only draws it.
- **Web build:** it now includes the solver, an engine-free crate of a few hundred lines with no new third-party dependency. The task measures the size before and after.
- **Unchanged:** `crates/core`, `crates/sim`, and the board rules.
- **Out of scope:**
  - limiting or pricing hints (v0.4);
  - a hint button on screen;
  - showing every tile's mine chance at once;
  - hints in the simulator.
