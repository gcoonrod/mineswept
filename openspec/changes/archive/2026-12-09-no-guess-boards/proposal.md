# Proposal

## Why

This card belongs to milestone **v0.2 (solver + headless sim)** and follows `solver`.

Many ordinary boards force a guess. Measured with the `solver` agent (base seed 0), the share that can be finished from the first click with proven moves only is:

| Board | No guess needed |
|---|---|
| 9×9, 10 mines | 89.9% |
| 16×16, 40 mines | 69.9% |
| 30×16, 99 mines | 15.7% |

A forced guess is a coin flip the player can't think their way out of. The roguelite needs boards where skill, not luck, decides the result: v0.3 boss boards and some rooms will want them.

The game must also keep ordinary boards, since relics that reduce guessing assume guesses exist. So this card makes no-guess boards available and measurable, and lets a developer play them. Choosing which rooms use them is left to the dungeon in v0.3.

## What Changes

- **A no-guess board generator in `mineswept-solver`.**
  - Given a board size, a base seed and the first tile revealed, it tries candidate seeds in a fixed order, starting with the base seed itself. It keeps the first one whose board the solver can win from that first reveal using only proven moves.
  - It stops after a fixed number of attempts and reports that none was found.
  - The result is an ordinary seed, so the board rules, mine placement and replay format are unchanged. A no-guess board replays like any other.
  - A helper swaps a board that hasn't started for its no-guess version at the first reveal, keeping any flags already placed.
- **A `--no-guess` option for `mineswept-sim run` and `play`.**
  - Each game's board is generated at the agent's first reveal.
  - The batch report adds how many no-guess boards were found and the mean number of attempts.
  - Replays record the board's actual seed, with a comment naming the base seed.
- **A developer setting, `MINESWEPT_NO_GUESS=1`, in developer builds only.**
  - Every board is generated at the player's first reveal.
  - The HUD shows the board's actual seed from then on.
  - A board for which none is found is played as it is, with a warning in the log.
  - Player builds are unchanged.
- **README:** the generator, the simulator option, the developer setting and the measured attempts and times.

## Capabilities

### New Capabilities
- `no-guess`: what makes a board no-guess, how one is found from a base seed and a first reveal, the attempt limit, reproducibility, and swapping a board that hasn't started at its first reveal.

### Modified Capabilities
- `sim`: adds a requirement for the `--no-guess` option. The existing requirements are unchanged.
- `dev-tools`: adds a requirement for the `MINESWEPT_NO_GUESS` setting. The existing requirements are unchanged.

## Impact

- **`crates/solver`:** a new `generate` module.
- **`crates/sim`:** the runner gains a no-guess mode, plus the CLI flag, report lines and replay comment.
- **`crates/app`:** a dependency on `mineswept-solver`, a `no_guess` setting read only by the `dev` feature, and a swap at the first reveal. The solver is engine-free; Bevy owns no new rule.
- **Unchanged:** `crates/core`, the replay format and player builds.
- **CI:** no workflow change. The new crates already build for wasm in `scripts/ci.sh`.
- **Out of scope:**
  - choosing no-guess boards per room or difficulty (v0.3)
  - a player-facing option
  - generating boards in the background to avoid a pause at the first click
  - the hint API
