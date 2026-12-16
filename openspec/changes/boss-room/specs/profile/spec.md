## MODIFIED Requirements

### Requirement: Run summaries
A run SHALL be summarised from its events and the ladder level it was played at. A summary SHALL hold:
- the level;
- how the run ended: won after `RunWon`, lost after `RunLost`, and abandoned when the events hold neither;
- the deepest floor reached, counted from 1, where the start room's floor is floor 1;
- the number of elite rooms whose boards were won;
- the number of puzzles answered with a safe tile.

The same events and level SHALL always give the same summary.

#### Scenario: Won run
- **WHEN** a run's events end with `RunWon` after beating the boss on floor 7
- **THEN** its summary says won, with floor 7 reached

#### Scenario: Lost run
- **WHEN** a run's events end with `RunLost` while on floor 3
- **THEN** its summary says lost, with floor 3 reached

#### Scenario: Abandoned run
- **WHEN** a run's events hold neither `RunWon` nor `RunLost`
- **THEN** its summary says abandoned, with the deepest floor whose room was entered

#### Scenario: Elites and puzzles counted
- **WHEN** a run won 2 elite boards, solved 1 puzzle and failed another
- **THEN** its summary counts 2 elites cleared and 1 puzzle solved

### Requirement: Damaged and newer profiles
Reading SHALL fail with a newer-version error, apart from every other error, when the version is above 2, so that a newer build's file is not overwritten. Reading SHALL fail, naming what disagrees, when the records disagree: more wins than runs, totals that differ from the sums over levels, a level's best floor outside 1 to the number of floors, the boss floor included (1 to 7), a level above 5, or runs at a level above 0 with no won run at the level below it.

#### Scenario: Newer version
- **WHEN** text starting `mineswept-profile 3` is read
- **THEN** reading fails with a newer-version error naming version 3

#### Scenario: Records disagree
- **WHEN** a saved profile has `runs 5` and a single level line with `runs 4`
- **THEN** reading fails, saying the totals differ from the levels

#### Scenario: Level no win opened
- **WHEN** a saved profile has runs at level 2 and no won run at level 1
- **THEN** reading fails, saying a level was played before it was opened

#### Scenario: Level above the ladder
- **WHEN** a saved profile has a line for level 6
- **THEN** reading fails, naming the line and saying the level is above the ladder

#### Scenario: Best floor of the boss
- **WHEN** a saved profile has a level line with best floor 7
- **THEN** it is read

#### Scenario: Best floor beyond the boss
- **WHEN** a saved profile has a level line with best floor 8
- **THEN** reading fails, saying the best floor is out of range
