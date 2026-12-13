## MODIFIED Requirements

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
