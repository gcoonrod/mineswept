## ADDED Requirements

### Requirement: Relics in simulated runs
In a simulated run, whenever relics are offered, the agent SHALL take the first of them in a fixed preference order. Taking SHALL be a run action, so recorded runs replay exactly.

#### Scenario: Taking the preferred relic
- **WHEN** a simulated run is offered relics
- **THEN** it takes the one that comes first in the preference order

#### Scenario: Records replay
- **WHEN** a simulated run that took and bought relics is replayed from its seed and actions
- **THEN** it ends as recorded, owning the same relics

## MODIFIED Requirements

### Requirement: Shopping in simulated runs
In a simulated run, whenever a shop opens, the agent SHALL buy healing if it is hurt and can afford it, then the shop's relic if it can afford it, and then, when hints are on, buy hint charges while it can afford them. Cautious paths SHALL treat a known shop as a room with elite chance 0. Purchases SHALL be run actions, so recorded runs replay exactly.

#### Scenario: Healing first
- **WHEN** a simulated run with 2 health and 40 gold reaches an open shop without a relic, with hints on
- **THEN** it buys healing, then one hint charge, and leaves with 0 gold

#### Scenario: No hints, no charges bought
- **WHEN** a simulated run reaches an open shop with hints off
- **THEN** it buys no hint charges

#### Scenario: Records replay
- **WHEN** a simulated run with purchases is replayed from its seed and actions
- **THEN** it ends as recorded

#### Scenario: Relic before charges
- **WHEN** a simulated run at full health with 65 gold reaches an open shop with a relic, with hints on
- **THEN** it buys the relic, then one hint charge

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
