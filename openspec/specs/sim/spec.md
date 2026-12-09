# sim Specification

## Purpose

Plays boards without a window, driven by agents, so the game's difficulty can be measured over many seeded games and any single game can be saved and reproduced exactly.

## Requirements

### Requirement: Agents see only the player's view
An agent SHALL choose each action from what a player could see of the board: covered, flagged and uncovered tiles, the numbers shown, the board size, the mine count and the number of flags placed. It SHALL NOT be given the positions of hidden mines. Each action an agent chooses SHALL be marked as either deduced or guessed.

#### Scenario: Hidden mines stay hidden
- **WHEN** an agent chooses an action on a board in progress
- **THEN** every covered tile it can inspect reads as covered or flagged, whether or not it holds a mine

### Requirement: Reproducible games
A game SHALL be fully determined by its board size, its seed and its agent. Playing the same board size and seed with the same agent SHALL produce the same actions and the same result, on every platform.

#### Scenario: Same seed twice
- **WHEN** the same agent plays the same board size and seed twice
- **THEN** both games have identical action lists and the same result

### Requirement: Game outcome
A game SHALL end as won, lost or abandoned. A game is abandoned when its agent chooses an action the board refuses, or when it reaches an action limit of four actions per tile without finishing. An abandoned game SHALL be reported with its reason.

#### Scenario: Refused action
- **WHEN** an agent chooses an action the board refuses
- **THEN** the game ends as abandoned, naming the refused action and the reason for refusal

#### Scenario: Runaway agent
- **WHEN** an agent keeps playing actions that never finish the board
- **THEN** the game ends as abandoned once it reaches the action limit

### Requirement: Batch statistics
The simulator SHALL play a batch of games from one base seed. Each game gets a seed derived from the base seed and its index in the batch. The simulator SHALL report:
- the number of games, wins, losses and abandoned games
- the win rate with a 95% confidence interval
- the mean number of actions per game
- the mean number of guesses per game
- for lost games, the mean share of safe tiles uncovered before the loss

#### Scenario: Batch of games
- **WHEN** a batch of 1,000 games is played with one agent, board size and base seed
- **THEN** the report counts 1,000 games, its wins, losses and abandoned games add up to 1,000, and its win rate lies inside its confidence interval

#### Scenario: Same batch twice
- **WHEN** the same batch is played twice with the same arguments
- **THEN** both reports are identical

### Requirement: Replays
The simulator SHALL record any game as a replay holding a format version, the board size, the seed, every action in order and the result. Replaying it SHALL apply the recorded actions to a fresh board and report whether the result matches the recorded one. A replay that can't be read SHALL be reported with the line at fault.

#### Scenario: Round trip
- **WHEN** a game is recorded and its replay is replayed
- **THEN** the replayed game ends with the recorded result

#### Scenario: Tampered replay
- **WHEN** a replay's actions are edited so the game ends differently
- **THEN** replaying it reports a mismatch between the recorded and the actual result

#### Scenario: Unreadable replay
- **WHEN** a replay has a line that isn't a valid header or action
- **THEN** it is rejected with the line number and what is wrong with it

### Requirement: Random agent
The simulator SHALL include a random agent, which reveals a uniformly chosen covered, unflagged tile and never flags. It SHALL draw its choices from a generator seeded from the game's seed.

#### Scenario: Random agent's moves
- **WHEN** the random agent plays a game
- **THEN** every action it chooses reveals a tile that was covered and unflagged

### Requirement: Rules agent
The simulator SHALL include a rules agent. On each turn it SHALL play a move that a single uncovered number proves, if there is one:
- flag hidden neighbours that must all be mines
- uncover hidden neighbours that must all be safe

Only when nothing is proven SHALL it uncover a random covered, unflagged tile, marked as a guess. It SHALL draw that choice from a generator seeded from the game's seed.

#### Scenario: Rules agent plays only proven moves
- **WHEN** the rules agent marks an action as deduced
- **THEN** the action never uncovers a mine and never flags a safe tile

#### Scenario: Rules agent beats random
- **WHEN** both agents play the same batch of 1,000 boards 9 wide, 9 high with 10 mines
- **THEN** the rules agent wins a larger share of games than the random agent

### Requirement: Command-line interface
The simulator SHALL provide a command with three subcommands:
- `run` plays a batch and prints its statistics
- `play` plays one game and writes its replay
- `replay` checks a replay file

Board sizes SHALL be given as `W,H,M`, like the app's board setting, and default to 9,9,10. Invalid arguments SHALL print what is wrong and a usage summary, and exit with status 2. A replay mismatch or an unreadable replay SHALL exit with status 1.

#### Scenario: Run a batch
- **WHEN** `run` is given an agent, a board size, a game count and a seed
- **THEN** it prints the batch statistics and exits with status 0

#### Scenario: Invalid board size
- **WHEN** `run` is given a board size with as many mines as tiles
- **THEN** it reports the invalid board size and exits with status 2

#### Scenario: Replay mismatch exit
- **WHEN** `replay` is given a replay whose result doesn't match
- **THEN** it reports the mismatch and exits with status 1

### Requirement: Solver agent
The simulator SHALL include a solver agent, named `solver`, that never flags. On each turn it SHALL uncover a tile the solver has proven safe, if there is one, and otherwise play the solver's recommended move, marked as a guess exactly when the solver marks it as one. Its games SHALL be reproducible like every other agent's.

#### Scenario: Solver plays only proven moves
- **WHEN** the solver agent marks an action as deduced
- **THEN** the action never uncovers a mine

#### Scenario: Solver beats rules
- **WHEN** the solver and rules agents play the same batch of 1,000 boards 9 wide, 9 high with 10 mines
- **THEN** the solver agent wins a larger share of games than the rules agent

#### Scenario: Selecting the solver
- **WHEN** `run` is given `--agent solver`
- **THEN** the batch is played by the solver agent

### Requirement: No-guess option
`run` and `play` SHALL accept `--no-guess`. Each game's board SHALL then be swapped for its no-guess version at the agent's first reveal, using the game's seed as the base seed. When none is found, the game SHALL be played on the original board. The batch report SHALL add the number of no-guess boards found and not found, and the mean number of attempts. A replay SHALL record the board's actual seed.

#### Scenario: Solver on no-guess boards
- **WHEN** the solver agent plays a batch of 1,000 no-guess boards 9 wide, 9 high with 10 mines
- **THEN** every board found is won without a guess

#### Scenario: Replaying a no-guess game
- **WHEN** a game played with `--no-guess` is replayed
- **THEN** the replay ends as recorded

#### Scenario: Report lines
- **WHEN** `run` is given `--no-guess`
- **THEN** the report shows how many no-guess boards were found and not found, and the mean number of attempts
