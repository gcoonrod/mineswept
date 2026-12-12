## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Shopping in simulated runs
In a simulated run, whenever a shop opens, the agent SHALL first, when hints are on, buy hint charges while it can afford them, then buy healing if it is hurt and can afford it, then the shop's relic if it can afford it. A run MAY be told to skip items: it SHALL never buy a skipped item. Cautious paths SHALL treat a known shop as a room with elite chance 0. Purchases SHALL be run actions, so recorded runs replay exactly.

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

### Requirement: Runs subcommand
The simulator's command SHALL have a `runs` subcommand. It SHALL take a board agent (default `solver`), a path policy (`random` or `cautious`, default `cautious`), a run count (default 1000), a base seed (default 0), a `--hints` switch and a `--skip-buy` list of shop items (`hint`, `heal`, `relic`, comma-separated), and SHALL print the run statistics. Invalid arguments SHALL print what is wrong and a usage summary, and exit with status 2.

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
