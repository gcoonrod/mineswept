## ADDED Requirements

### Requirement: Ladder level in simulated runs
The `runs` subcommand SHALL take `--level`, the ladder level from 0 to 5, default 0, and every run of the batch SHALL be played at it. The report's header SHALL name the level when it isn't 0. A level that isn't a number from 0 to 5 SHALL exit with status 2. `--profile` with a level above 0 SHALL exit with status 2, writing nothing, since a new profile hasn't opened that level.

#### Scenario: Level run
- **WHEN** `runs --level 4 --runs 50` is run
- **THEN** the header names level 4, and it wins fewer runs than the same batch at level 0

#### Scenario: Level 0 unchanged
- **WHEN** `runs --runs 50` is run with and without `--level 0`
- **THEN** both print identical statistics

#### Scenario: Level above the ladder
- **WHEN** `runs --level 6` is run
- **THEN** it reports the bad level and exits with status 2

#### Scenario: Profile at a locked level
- **WHEN** `runs --level 1 --profile FILE` is run
- **THEN** it reports that a new profile hasn't opened level 1, writes nothing, and exits with status 2
