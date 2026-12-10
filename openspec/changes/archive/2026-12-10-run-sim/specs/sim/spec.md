# Spec Delta

## MODIFIED Requirements

### Requirement: Rules agent
The simulator SHALL include a rules agent. On each turn it SHALL play a move that a single uncovered number proves, if there is one:
- flag hidden neighbours that must all be mines
- uncover hidden neighbours that must all be safe

Flagged and detonated neighbours SHALL both count as known mines. Only when nothing is proven SHALL it uncover a random covered, unflagged tile, marked as a guess. It SHALL draw that choice from a generator seeded from the game's seed.

#### Scenario: Rules agent plays only proven moves
- **WHEN** the rules agent marks an action as deduced
- **THEN** the action never uncovers a mine and never flags a safe tile

#### Scenario: Rules agent beats random
- **WHEN** both agents play the same batch of 1,000 boards 9 wide, 9 high with 10 mines
- **THEN** the rules agent wins a larger share of games than the random agent

#### Scenario: Next to a detonated mine
- **WHEN** a revealed 1 has a detonated mine and one hidden tile among its neighbours, on a board that survives mine hits
- **THEN** the rules agent reveals the hidden tile as deduced, and does not flag it

## ADDED Requirements

### Requirement: Simulated runs
The simulator SHALL play whole runs with a board agent, which plays each room's board, and a path policy, which chooses the next room once a room is cleared. Agents and policies SHALL see only the player's view of the run. A run SHALL end when it is won or lost, or be abandoned when a room's actions reach the board action limit or an action is refused.

#### Scenario: Run to the end
- **WHEN** the solver agent plays a run with either path policy
- **THEN** the run ends won or lost, every room choice is reachable, and no action is refused

### Requirement: Reproducible runs
A simulated run SHALL be determined by its seed, its board agent and its path policy, with the same actions and result on every supported platform. Replaying its actions on a run with the same seed SHALL give the same events and final state.

#### Scenario: Same run twice
- **WHEN** a run is simulated twice with the same seed, board agent and path policy
- **THEN** both play the same actions and end the same way

### Requirement: Path policies
The simulator SHALL include two path policies. The random policy SHALL choose uniformly among the reachable rooms, drawing from a generator seeded from the run's seed. The cautious policy SHALL choose the reachable room with the lowest chance of being an elite. Ties SHALL go to the room nearest the middle column, then to the lower column.

#### Scenario: Cautious avoids a known elite
- **WHEN** the danger numbers seen prove that one reachable room is an elite and another is not
- **THEN** the cautious policy does not choose the elite

#### Scenario: Random reaches every column
- **WHEN** the random policy chooses from the start room in many runs
- **THEN** it chooses each of the three reachable rooms

### Requirement: Run statistics
A batch of seeded runs SHALL report:
- the runs played;
- runs won, with a 95% confidence interval, runs lost and runs abandoned;
- for each floor, how many runs ended there;
- mean health left in won runs;
- mean mines hit and elites entered per run;
- the seeds of the first few lost runs.

Run `i` SHALL use the `i`-th value drawn from the batch's base seed.

#### Scenario: Counts add up
- **WHEN** a batch of 300 runs is played
- **THEN** won, lost and abandoned add up to 300, and the runs ended per floor add up to the runs lost and abandoned

#### Scenario: Same batch twice
- **WHEN** the same batch is played twice
- **THEN** both reports are identical

### Requirement: Runs subcommand
The simulator's command SHALL have a `runs` subcommand. It SHALL take a board agent (default `solver`), a path policy (`random` or `cautious`, default `cautious`), a run count (default 1000) and a base seed (default 0), and SHALL print the run statistics. Invalid arguments SHALL print what is wrong and a usage summary, and exit with status 2.

#### Scenario: Run a batch of runs
- **WHEN** `runs --agent rules --path random --runs 50 --seed 3` is run
- **THEN** it prints the run statistics for 50 runs and exits with status 0

#### Scenario: Unknown path policy
- **WHEN** `runs --path bold` is run
- **THEN** it reports the unknown path policy and exits with status 2
