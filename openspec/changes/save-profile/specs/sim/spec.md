## ADDED Requirements

### Requirement: Profile from simulated runs
The `runs` subcommand SHALL take `--profile FILE`. With it, every run of the batch SHALL be summarised at ladder level 0 and recorded in one new profile, and that profile SHALL be written to FILE in the profile save format after the batch, replacing any file there. The printed statistics SHALL be the same with or without `--profile`. If FILE can't be written, the subcommand SHALL say so and exit with status 1.

#### Scenario: Profile written
- **WHEN** `runs --runs 50 --profile FILE` is run
- **THEN** FILE holds a profile with 50 runs played, whose runs won equal the runs won in the printed statistics

#### Scenario: Same statistics
- **WHEN** the same batch is run with and without `--profile`
- **THEN** both print identical statistics

#### Scenario: Unwritable profile
- **WHEN** `runs --profile` names a file in a directory that doesn't exist
- **THEN** it reports that the profile couldn't be written and exits with status 1
