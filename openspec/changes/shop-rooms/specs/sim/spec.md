## ADDED Requirements

### Requirement: Shopping in simulated runs
In a simulated run, whenever a shop opens, the agent SHALL buy healing if it is hurt and can afford it, and then, when hints are on, buy hint charges while it can afford them. Cautious paths SHALL treat a known shop as a room with elite chance 0. Purchases SHALL be run actions, so recorded runs replay exactly.

#### Scenario: Healing first
- **WHEN** a simulated run with 2 health and 40 gold reaches an open shop with hints on
- **THEN** it buys healing, then one hint charge, and leaves with 0 gold

#### Scenario: No hints, no charges bought
- **WHEN** a simulated run reaches an open shop with hints off
- **THEN** it buys no hint charges

#### Scenario: Records replay
- **WHEN** a simulated run with purchases is replayed from its seed and actions
- **THEN** it ends as recorded

## MODIFIED Requirements

### Requirement: Run statistics
A batch of seeded runs SHALL report:
- the runs played;
- runs won, with a 95% confidence interval, runs lost and runs abandoned;
- for each floor, how many runs ended there;
- mean health left in won runs;
- mean mines hit, elites entered, hints used and gold earned per run;
- mean gold spent, hint charges bought and healing bought per run;
- the seeds of the first few lost runs.

Run `i` SHALL use the `i`-th value drawn from the batch's base seed.

#### Scenario: Counts add up
- **WHEN** a batch of 300 runs is played
- **THEN** won, lost and abandoned add up to 300, and the runs ended per floor add up to the runs lost and abandoned

#### Scenario: Same batch twice
- **WHEN** the same batch is played twice
- **THEN** both reports are identical
