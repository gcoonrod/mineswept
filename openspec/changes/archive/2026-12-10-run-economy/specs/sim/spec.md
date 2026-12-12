# Spec Delta

## ADDED Requirements

### Requirement: Hints in simulated runs
Simulated runs SHALL have a hint option. With it, whenever the board agent's move would be a guess and the run has a hint charge, the run SHALL spend the charge and play the hint instead: reveal a safe or guessed tile, or unflag a wrong flag. Without it, no charge is spent.

#### Scenario: Hints replace guesses
- **WHEN** the rules agent plays a run with the hint option
- **THEN** its first guesses are replaced by hints until its charges run out, and the run replays to the same end

#### Scenario: No option, no hints
- **WHEN** a run is simulated without the hint option
- **THEN** it ends with all its hint charges

## MODIFIED Requirements

### Requirement: Run statistics
A batch of seeded runs SHALL report:
- the runs played;
- runs won, with a 95% confidence interval, runs lost and runs abandoned;
- for each floor, how many runs ended there;
- mean health left in won runs;
- mean mines hit, elites entered, hints used and gold earned per run;
- the seeds of the first few lost runs.

Run `i` SHALL use the `i`-th value drawn from the batch's base seed.

#### Scenario: Counts add up
- **WHEN** a batch of 300 runs is played
- **THEN** won, lost and abandoned add up to 300, and the runs ended per floor add up to the runs lost and abandoned

#### Scenario: Same batch twice
- **WHEN** the same batch is played twice
- **THEN** both reports are identical

### Requirement: Runs subcommand
The simulator's command SHALL have a `runs` subcommand. It SHALL take a board agent (default `solver`), a path policy (`random` or `cautious`, default `cautious`), a run count (default 1000), a base seed (default 0) and a `--hints` switch, and SHALL print the run statistics. Invalid arguments SHALL print what is wrong and a usage summary, and exit with status 2.

#### Scenario: Run a batch of runs
- **WHEN** `runs --agent rules --path random --runs 50 --seed 3` is run
- **THEN** it prints the run statistics for 50 runs and exits with status 0

#### Scenario: Unknown path policy
- **WHEN** `runs --path bold` is run
- **THEN** it reports the unknown path policy and exits with status 2

#### Scenario: Spending hints
- **WHEN** `runs --agent rules --hints --runs 50` is run
- **THEN** the statistics show hints used per run above 0
