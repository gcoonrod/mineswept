# hints Specification

## Purpose

Turns the solver's analysis of a player's view into a single hint: a proven-safe tile, a wrong flag, or the safest guess.

## Requirements

### Requirement: Hint order
A board in progress SHALL get exactly one hint, the first of these that exists:
- a hidden tile the solver proves safe, as a safe hint
- a flagged tile the solver proves safe, as a wrong-flag hint
- the hidden tile least likely to hold a mine, as a guess hint with that chance

Ties SHALL go to the first tile in row-major order.

#### Scenario: Safe tile first
- **WHEN** a view has a hidden tile proven safe and also a wrong flag
- **THEN** the hint is the first proven-safe hidden tile, as a safe hint

#### Scenario: Wrong flag
- **WHEN** a view has no hidden tile proven safe, but a flagged tile is proven safe
- **THEN** the hint is that flagged tile, as a wrong-flag hint

#### Scenario: Forced guess
- **WHEN** nothing in a view is proven safe
- **THEN** the hint is the hidden tile with the lowest chance of a mine, with that chance

### Requirement: Guesses avoid flags
A guess hint SHALL never point at a flagged tile, because the player has chosen to treat it as a mine.

#### Scenario: Flagged tile with the lowest chance
- **WHEN** the tile with the lowest chance of a mine is flagged
- **THEN** the guess hint points at the hidden tile with the next lowest chance

### Requirement: Hints before and after play
A board not yet started SHALL get its central tile as a safe hint, since the first reveal is always safe. A won or lost board SHALL get no hint, and neither SHALL a boss board waiting for the boss mark: the mark is the player's to find.

#### Scenario: New board
- **WHEN** a hint is asked for a board not started
- **THEN** the hint is the central tile, as a safe hint

#### Scenario: Finished board
- **WHEN** a hint is asked for a won or lost board
- **THEN** there is no hint

#### Scenario: Waiting for the mark
- **WHEN** a hint is asked for a boss board waiting for the mark
- **THEN** there is no hint

### Requirement: Hints are sound
A safe hint and a wrong-flag hint SHALL only ever point at tiles without a mine.

#### Scenario: Following hints
- **WHEN** a board is played by repeatedly following the hint (revealing a safe or guess tile, unflagging a wrong flag)
- **THEN** no safe hint ever reveals a mine
