## MODIFIED Requirements

### Requirement: Encounter statistics
A batch of seeded runs SHALL also report the mean encounter rooms entered, rests taken and treasure gold gained per run, the mean events entered and event options chosen per run, and the mean puzzles entered and puzzles solved per run.

#### Scenario: Encounters counted
- **WHEN** a batch of 300 runs is played
- **THEN** encounter rooms entered per run is above 0 and at most 4, rests taken per run is at most encounter rooms entered per run, and event options chosen per run is at most events entered per run, which is above 0 and at most encounter rooms entered per run

#### Scenario: Puzzles counted
- **WHEN** a batch of 300 runs is played with the solver agent
- **THEN** puzzles entered per run is above 0 and at most encounter rooms entered per run, and puzzles solved per run equals puzzles entered per run

## ADDED Requirements

### Requirement: Puzzles in simulated runs
In a simulated run, the board agent SHALL play an open puzzle as it plays any board, seeing only the player's view; its first reveal answers the puzzle. Hints SHALL NOT be used in a puzzle, even with hints on. A puzzle's moves SHALL NOT count as board guesses, and a mine revealed in a puzzle SHALL NOT count as a mine hit. A run's gold and hint charges gained from puzzles SHALL be recorded, so its gold and hint charges can be accounted for.

#### Scenario: Solver solves every puzzle
- **WHEN** a simulated run with the solver agent enters a puzzle
- **THEN** it reveals a tile the solver proves safe, the puzzle is solved, and it moves on

#### Scenario: No hint in a puzzle
- **WHEN** a simulated run with hints on and hint charges left enters a puzzle
- **THEN** it spends no hint charge there

#### Scenario: Failed puzzle is no mine hit
- **WHEN** a simulated run reveals a mine in a puzzle
- **THEN** its mine hits and its health are unchanged, and the puzzle is counted as entered but not solved
