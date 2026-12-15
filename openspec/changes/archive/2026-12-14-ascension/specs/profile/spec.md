## MODIFIED Requirements

### Requirement: Damaged and newer profiles
Reading SHALL fail with a newer-version error, apart from every other error, when the version is above 2, so that a newer build's file is not overwritten. Reading SHALL fail, naming what disagrees, when the records disagree: more wins than runs, totals that differ from the sums over levels, a level's best floor outside 1 to the number of floors, a level above 5, or runs at a level above 0 with no won run at the level below it.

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
