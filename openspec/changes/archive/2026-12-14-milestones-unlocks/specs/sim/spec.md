## MODIFIED Requirements

### Requirement: Profile from simulated runs
The `runs` subcommand SHALL take `--profile FILE`. With it, every run of the batch SHALL be summarised from the batch's setup at ladder level 0 and recorded in one new profile, which earns milestones as recorded, and that profile SHALL be written to FILE in the profile save format after the batch, replacing any file there. The printed statistics SHALL be the same with or without `--profile`. If FILE can't be written, the subcommand SHALL say so and exit with status 1.

#### Scenario: Profile written
- **WHEN** `runs --runs 50 --profile FILE` is run
- **THEN** FILE holds a profile with 50 runs played, whose runs won equal the runs won in the printed statistics, and which holds the Win milestone when any run was won

#### Scenario: Same statistics
- **WHEN** the same batch is run with and without `--profile`
- **THEN** both print identical statistics

#### Scenario: Unwritable profile
- **WHEN** `runs --profile` names a file in a directory that doesn't exist
- **THEN** it reports that the profile could not be written and exits with status 1

## ADDED Requirements

### Requirement: Progress from a fresh profile
A `progress` subcommand SHALL play one new profile through N runs (default 200) from a base seed (default 0), with the agent (default solver) and path policy (default cautious) of `runs`. Each run SHALL use the profile's Standard setup as it stands after the runs before it, and be recorded before the next. It SHALL print, for each milestone, the number of the run that earned it, counted from 1, or that it was not earned. The same arguments SHALL always print the same output.

#### Scenario: Progress printed
- **WHEN** `progress --runs 50` is run
- **THEN** it prints one line per milestone, in the milestones' order, each with the run that earned it or "not earned"

#### Scenario: Pools grow with the profile
- **WHEN** a progress run comes after the run that earned Floor 3
- **THEN** that run's relic pool holds Spyglass

### Requirement: Progress target
With the solver and cautious paths from base seed 0, a fresh profile SHALL earn every milestone within 200 runs. An ignored release test SHALL check this.

#### Scenario: Every milestone earned
- **WHEN** the progress target check runs
- **THEN** every milestone is earned within 200 runs
