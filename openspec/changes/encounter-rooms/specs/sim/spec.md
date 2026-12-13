## ADDED Requirements

### Requirement: Encounters in simulated runs
In a simulated run, when an encounter is open, the simulated player SHALL rest if it can, that is, when below full health, and SHALL always open treasure. Choosing SHALL be a run action, so recorded runs replay exactly. It SHALL then move on with its path policy.

#### Scenario: Resting when hurt
- **WHEN** a simulated run with 2 of 3 health enters a rest
- **THEN** it rests, and then moves on

#### Scenario: Not resting at full health
- **WHEN** a simulated run at full health enters a rest
- **THEN** it moves on without choosing

#### Scenario: Opening treasure
- **WHEN** a simulated run enters a treasure
- **THEN** it opens it, and then moves on

### Requirement: Encounter statistics
A batch of seeded runs SHALL also report the mean encounter rooms entered, rests taken and treasure gold gained per run.

#### Scenario: Encounters counted
- **WHEN** a batch of 300 runs is played
- **THEN** encounter rooms entered per run is above 0 and at most 4, and rests taken per run is at most encounter rooms entered per run

## MODIFIED Requirements

### Requirement: Simulated runs
The simulator SHALL play whole runs with a board agent, which plays each room's board, and a path policy, which chooses the next room once a room is cleared. Rooms without a board SHALL be left to the encounter rules, not the board agent. Agents and policies SHALL see only the player's view of the run. A run SHALL end when it is won or lost, or be abandoned when a room's actions reach the board action limit or an action is refused.

#### Scenario: Run to the end
- **WHEN** the solver agent plays a run with either path policy
- **THEN** the run ends won or lost, every room choice is reachable, and no action is refused

#### Scenario: Through encounter rooms
- **WHEN** many seeds are played with the solver agent and the random path policy
- **THEN** some runs enter encounter rooms, and none is abandoned
