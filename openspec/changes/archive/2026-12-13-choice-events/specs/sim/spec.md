## MODIFIED Requirements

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
A batch of seeded runs SHALL also report the mean encounter rooms entered, rests taken and treasure gold gained per run, and the mean events entered and event options chosen per run.

#### Scenario: Encounters counted
- **WHEN** a batch of 300 runs is played
- **THEN** encounter rooms entered per run is above 0 and at most 4, rests taken per run is at most encounter rooms entered per run, and event options chosen per run is at most events entered per run, which is above 0 and at most encounter rooms entered per run
