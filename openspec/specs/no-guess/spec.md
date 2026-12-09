# no-guess Specification

## Purpose

Finds boards that can be won from the first reveal without a single guess, as ordinary seeds, so they play and replay like any other board.

## Requirements

### Requirement: No-guess boards
A board SHALL count as no-guess for a given first reveal when, starting from that reveal, repeatedly uncovering every tile the solver proves safe wins the board. Flags are not needed.

#### Scenario: Won by proofs alone
- **WHEN** a board found by the generator is played from the same first reveal, uncovering only tiles the solver proves safe
- **THEN** the board is won without any guess

### Requirement: Finding a no-guess board
Given a board size, a base seed and a first tile to reveal, the generator SHALL try candidate seeds in a fixed order, starting with the base seed itself, and return the first seed whose board is no-guess for that reveal, with the number of attempts it took.

#### Scenario: Base seed already fits
- **WHEN** the board from the base seed is already no-guess for the first reveal
- **THEN** the generator returns the base seed after one attempt

#### Scenario: Expert board
- **WHEN** the generator is asked for a 30 wide, 16 high board with 99 mines and a central first reveal
- **THEN** it returns a no-guess seed

### Requirement: Attempt limit
The generator SHALL give up after a fixed number of attempts and report that it found no no-guess board, with the number of attempts made. An invalid board size SHALL be reported as such.

#### Scenario: None found
- **WHEN** no candidate seed within the limit gives a no-guess board, as on a board so crowded that every board forces a guess
- **THEN** the generator reports that none was found after the limit of attempts

### Requirement: Reproducible generation
The same board size, base seed and first reveal SHALL always give the same result, on every platform the game builds for.

#### Scenario: Same request twice
- **WHEN** the generator is asked for the same board size, base seed and first reveal twice
- **THEN** both answers are identical

### Requirement: Swapping at the first reveal
For a board that has not started, the generator SHALL provide its no-guess version for a first reveal: a board of the same size with the no-guess seed and the same tiles flagged. A board that has started SHALL NOT be swapped.

#### Scenario: Flags kept
- **WHEN** a player flags two tiles and then makes the first reveal on a board that is swapped
- **THEN** the new board has the same two tiles flagged, and the first reveal is applied to it

#### Scenario: Board already started
- **WHEN** a swap is asked for a board in progress
- **THEN** it is refused and the board is unchanged
