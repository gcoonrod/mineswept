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
The simulator SHALL record any game as a replay holding a format version, the board size, the seed, whether the board is a boss board, every action in order and the result. Replaying it SHALL apply the recorded actions to a fresh board and report whether the result matches the recorded one. A replay that can't be read SHALL be reported with the line at fault. Replays recorded before boss boards existed SHALL still be read, as ordinary boards.

#### Scenario: Round trip
- **WHEN** a game is recorded and its replay is replayed
- **THEN** the replayed game ends with the recorded result

#### Scenario: Tampered replay
- **WHEN** a replay's actions are edited so the game ends differently
- **THEN** replaying it reports a mismatch between the recorded and the actual result

#### Scenario: Unreadable replay
- **WHEN** a replay has a line that isn't a valid header or action
- **THEN** it is rejected with the line number and what is wrong with it

#### Scenario: Boss round trip
- **WHEN** a boss board game, ended by a mark, is recorded and replayed
- **THEN** the replay plays the mark and ends with the recorded result

#### Scenario: Older replay
- **WHEN** a replay recorded before boss boards existed is replayed
- **THEN** it is played on an ordinary board and ends as recorded

### Requirement: Random agent
The simulator SHALL include a random agent, which reveals a uniformly chosen covered, unflagged tile and never flags. It SHALL draw its choices from a generator seeded from the game's seed.

#### Scenario: Random agent's moves
- **WHEN** the random agent plays a game
- **THEN** every action it chooses reveals a tile that was covered and unflagged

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

### Requirement: Simulated runs
The simulator SHALL play whole runs with a board agent, which plays each room's board, and a path policy, which chooses the next room once a room is cleared. Rooms without a board SHALL be left to the encounter rules, not the board agent. Agents and policies SHALL see only the player's view of the run. A run SHALL end when it is won or lost, or be abandoned when a room's actions reach the board action limit or an action is refused.

#### Scenario: Run to the end
- **WHEN** the solver agent plays a run with either path policy
- **THEN** the run ends won or lost, every room choice is reachable, and no action is refused

#### Scenario: Through encounter rooms
- **WHEN** many seeds are played with the solver agent and the random path policy
- **THEN** some runs enter encounter rooms, and none is abandoned

### Requirement: Reproducible runs
A simulated run SHALL be determined by its seed, its board agent and its path policy, with the same actions and result on every supported platform. Replaying its actions on a run with the same seed SHALL give the same events and final state.

#### Scenario: Same run twice
- **WHEN** a run is simulated twice with the same seed, board agent and path policy
- **THEN** both play the same actions and end the same way

### Requirement: Path policies
The simulator SHALL include two path policies. The random policy SHALL choose uniformly among the reachable rooms, drawing from a generator seeded from the run's seed. The cautious policy SHALL choose the reachable room with the lowest chance of being an elite, judged from every danger number seen, scouted rooms included. Ties SHALL go to the room nearest the middle column, then to the lower column.

#### Scenario: Cautious avoids a known elite
- **WHEN** the danger numbers seen prove that one reachable room is an elite and another is not
- **THEN** the cautious policy does not choose the elite

#### Scenario: Random reaches every column
- **WHEN** the random policy chooses from the start room in many runs
- **THEN** it chooses each of the three reachable rooms

#### Scenario: Reading the map pays
- **WHEN** the solver agent plays 2,000 runs from base seed 0 with each policy, in a release build
- **THEN** cautious runs enter at most three quarters as many elites per run as random runs

### Requirement: Run statistics
A batch of seeded runs SHALL report:
- the runs played;
- runs won, with a 95% confidence interval, runs lost and runs abandoned;
- for each floor, how many runs ended there;
- mean health left in won runs;
- mean mines hit, elites entered, hints used and gold earned per run;
- mean gold spent, hint charges bought, healing bought and relics gained per run;
- the seeds of the first few lost runs.

Run `i` SHALL use the `i`-th value drawn from the batch's base seed.

#### Scenario: Counts add up
- **WHEN** a batch of 300 runs is played
- **THEN** won, lost and abandoned add up to 300, and the runs ended per floor add up to the runs lost and abandoned

#### Scenario: Same batch twice
- **WHEN** the same batch is played twice
- **THEN** both reports are identical

### Requirement: Runs subcommand
The simulator's command SHALL have a `runs` subcommand. It SHALL take a board agent (default `solver`), a path policy (`random` or `cautious`, default `cautious`), a run count (default 1000), a base seed (default 0), a `--hints` switch, a `--skip-buy` list of shop items (`hint`, `heal`, `relic`, comma-separated) and a `--buy-first` shop item, and SHALL print the run statistics. Invalid arguments SHALL print what is wrong and a usage summary, and exit with status 2.

#### Scenario: Run a batch of runs
- **WHEN** `runs --agent rules --path random --runs 50 --seed 3` is run
- **THEN** it prints the run statistics for 50 runs and exits with status 0

#### Scenario: Unknown path policy
- **WHEN** `runs --path bold` is run
- **THEN** it reports the unknown path policy and exits with status 2

#### Scenario: Spending hints
- **WHEN** `runs --agent rules --hints --runs 50` is run
- **THEN** the statistics show hints used per run above 0

#### Scenario: Skipping purchases
- **WHEN** `runs --hints --skip-buy hint,heal --runs 50` is run
- **THEN** the statistics show no hint charges or healing bought

#### Scenario: Unknown shop item
- **WHEN** `runs --skip-buy sword` is run
- **THEN** it reports the unknown shop item and exits with status 2

#### Scenario: Buying first
- **WHEN** `runs --agent fallible --hints --skip-buy hint --buy-first relic --runs 50` is run
- **THEN** the statistics show no hint charges bought, and relics bought per run above 0

#### Scenario: Unknown first item
- **WHEN** `runs --buy-first sword` is run
- **THEN** it reports the unknown shop item and exits with status 2

### Requirement: Hints in simulated runs
Simulated runs SHALL have a hint option. With it, whenever the board agent's move would be a guess and the run has a hint charge, the run SHALL spend the charge and play the hint instead: reveal a safe or guessed tile, or unflag a wrong flag. Without it, no charge is spent.

#### Scenario: Hints replace guesses
- **WHEN** the rules agent plays a run with the hint option
- **THEN** its first guesses are replaced by hints until its charges run out, and the run replays to the same end

#### Scenario: No option, no hints
- **WHEN** a run is simulated without the hint option
- **THEN** it ends with all its hint charges

### Requirement: Shopping in simulated runs
In a simulated run, whenever a shop opens, the agent SHALL first, when hints are on, buy hint charges while it can afford them, then buy healing if it is hurt and can afford it, then the shop's relic if it can afford it. A run MAY be told to skip items: it SHALL never buy a skipped item. A run MAY be told to buy one item first: it SHALL buy that item before any other whenever it can. Cautious paths SHALL treat a known shop as elite chance 0. Purchases SHALL be run actions.

#### Scenario: Healing first
- **WHEN** a simulated run with 2 health and 45 gold reaches an open shop with a relic, with hints off
- **THEN** it buys healing, and leaves with 25 gold, too little for the relic

#### Scenario: Charges first
- **WHEN** a simulated run with 2 health and 50 gold reaches an open shop without a relic, with hints on
- **THEN** it buys two hint charges, then healing, and leaves with 0 gold

#### Scenario: No hints, no charges bought
- **WHEN** a simulated run reaches an open shop with hints off
- **THEN** it buys no hint charges

#### Scenario: Records replay
- **WHEN** a simulated run with purchases is replayed from its seed and actions
- **THEN** it ends as recorded

#### Scenario: Relic before charges
- **WHEN** a simulated run at full health with 65 gold reaches an open shop with a relic, with hints off
- **THEN** it buys the relic

#### Scenario: Charges before the relic
- **WHEN** a simulated run at full health with 60 gold reaches an open shop with a relic, with hints on
- **THEN** it buys two hint charges, then the relic

#### Scenario: Skipping an item
- **WHEN** a simulated run told to skip healing reaches an open shop with 2 health and 40 gold, with hints on
- **THEN** it buys two hint charges and no healing

#### Scenario: Buying an item first
- **WHEN** a simulated run told to buy the relic first reaches an open shop with a relic, at full health with 45 gold, with hints on
- **THEN** it buys the relic, then one hint charge

### Requirement: Relics in simulated runs
In a simulated run, whenever relics are offered, the agent SHALL take the first of them in a fixed preference order. Taking SHALL be a run action, so recorded runs replay exactly.

#### Scenario: Taking the preferred relic
- **WHEN** a simulated run is offered relics
- **THEN** it takes the one that comes first in the preference order

#### Scenario: Records replay
- **WHEN** a simulated run that took and bought relics is replayed from its seed and actions
- **THEN** it ends as recorded, owning the same relics

### Requirement: Fallible agent
The simulator SHALL include a fallible agent, named `fallible`, that never flags. On each turn it SHALL uncover a tile the solver has proven safe, if there is one. Otherwise it SHALL guess: it SHALL uncover a random covered, unflagged tile next to an uncovered number, or any covered, unflagged tile if none is next to one, drawing from a generator seeded from the game's seed, and mark the move as a guess.

#### Scenario: Fallible plays only proven moves
- **WHEN** the fallible agent marks an action as deduced
- **THEN** the action never uncovers a mine

#### Scenario: Between rules and solver
- **WHEN** the rules, fallible and solver agents play the same batch of 1,000 boards 9 wide, 9 high with 10 mines
- **THEN** the fallible agent wins a larger share of games than the rules agent, and a smaller share than the solver agent

#### Scenario: Selecting the fallible agent
- **WHEN** `runs` is given `--agent fallible`
- **THEN** the runs' boards are played by the fallible agent

### Requirement: Economy statistics
A batch of seeded runs SHALL also report relics bought per run, the mean floors cleared per run, shop visits per run, the share of shop visits that bought something, and the share that left wanting: the agent moved on while the shop still had an item it would have bought with more gold. Skipped items are never wanted.

#### Scenario: Floors cleared
- **WHEN** a batch's runs are all won
- **THEN** its mean floors cleared per run is the number of floors

#### Scenario: Leaving wanting
- **WHEN** a simulated run at full health with 30 gold leaves a shop whose relic it could not afford, with hints on
- **THEN** the visit counts as one that bought something (a hint charge) and as one that left wanting

#### Scenario: Skipped items are not wanted
- **WHEN** a simulated run told to skip the relic leaves a shop whose relic it could not afford, having bought what else it wanted
- **THEN** the visit does not count as leaving wanting

### Requirement: Encounters in simulated runs
In a simulated run, when an encounter is open, the simulated player SHALL choose the first of its options that it can, skipping any option that costs health unless it is at full health. So it rests if it can, that is, when below full health, and always opens treasure. Choosing SHALL be a run action, so recorded runs replay exactly. It SHALL then move on with its path policy.

#### Scenario: Resting when hurt
- **WHEN** a simulated run with 2 of 3 health enters a rest
- **THEN** it rests, and then moves on

#### Scenario: Not resting at full health
- **WHEN** a simulated run at full health enters a rest
- **THEN** it moves on without choosing

#### Scenario: Opening treasure
- **WHEN** a simulated run enters a treasure
- **THEN** it opens it, and then moves on

#### Scenario: Paying health only at full health
- **WHEN** a simulated run enters a Prospector, once at full health and once with 2 of 3 health
- **THEN** at full health it digs them out, and hurt it moves on without choosing

#### Scenario: First option it can take
- **WHEN** a simulated run with 10 gold and 2 hint charges enters a Sapper
- **THEN** it sells notes, as it cannot pay for lessons, and then moves on

### Requirement: Encounter statistics
A batch of seeded runs SHALL also report the mean encounter rooms entered, rests taken and treasure gold gained per run, the mean events entered and event options chosen per run, and the mean puzzles entered and puzzles solved per run.

#### Scenario: Encounters counted
- **WHEN** a batch of 300 runs is played
- **THEN** encounter rooms entered per run is above 0 and at most 4, rests taken per run is at most encounter rooms entered per run, and event options chosen per run is at most events entered per run, which is above 0 and at most encounter rooms entered per run

#### Scenario: Puzzles counted
- **WHEN** a batch of 300 runs is played with the solver agent
- **THEN** puzzles entered per run is above 0 and at most encounter rooms entered per run, and puzzles solved per run equals puzzles entered per run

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

### Requirement: Run setup in simulated runs
The `runs` subcommand SHALL take `--loadout` (`standard`, `scout` or `hoarder`, default `standard`), and `--relics` and `--events`: comma-separated names giving the relic and event pools, each full by default. Every run of the batch SHALL use that setup, and SHALL be reproducible from its seed, agent, path policy, options and setup. The report's header SHALL name the loadout when it isn't Standard, and any pool that isn't full. An unknown name SHALL exit with status 2.

#### Scenario: Default setup unchanged
- **WHEN** `runs --runs 50` is run with and without `--loadout standard`
- **THEN** both print identical statistics

#### Scenario: Loadout run
- **WHEN** `runs --loadout hoarder --runs 50` is run
- **THEN** the header names the Hoarder loadout, and gold spent per run is above 0

#### Scenario: Pools named
- **WHEN** `runs --relics heart,purse,satchel,charm --events herbalist,prospector,tinker --runs 50` is run
- **THEN** the header names both pools, and the batch's runs gain only those relics

#### Scenario: Unknown name
- **WHEN** `runs --loadout knight` or `runs --relics sword` is run
- **THEN** it reports the unknown name and exits with status 2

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

### Requirement: Boss boards in the simulator
`run` and `play` SHALL accept `--boss`, which plays each game on a boss board of the given size and seed. When a boss board waits for the mark, every agent SHALL play the solver's recommended mark. `--boss` with `--no-guess` SHALL be refused as an invalid argument. The batch report of a boss batch SHALL add:
- the games lost by revealing the boss mine;
- the games lost by a wrong mark;
- the boards whose boss was not findable.

#### Scenario: Solver on boss boards
- **WHEN** the solver agent plays a batch of 1,000 boss boards 16 wide, 16 high with 40 mines
- **THEN** no game is lost by a wrong mark, and every game reaches the mark or is lost on a mine

#### Scenario: Boss report lines
- **WHEN** `run` is given `--boss`
- **THEN** the report shows the losses on the boss mine, the wrong marks and the bosses not findable

#### Scenario: Not with no-guess
- **WHEN** `run` is given both `--boss` and `--no-guess`
- **THEN** it reports that they can't be combined and exits with status 2
