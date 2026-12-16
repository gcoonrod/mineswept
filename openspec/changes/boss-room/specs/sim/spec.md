## ADDED Requirements

### Requirement: The boss in simulated runs
When a simulated run's boss board waits for the mark, the simulator SHALL play the solver's recommended mark, whichever board agent plays.

#### Scenario: Through the boss room
- **WHEN** the random agent plays runs of many seeds until some reach the boss board's mark
- **THEN** each of those runs plays the solver's recommended mark, and none is abandoned

#### Scenario: The solver never marks wrong
- **WHEN** the solver agent plays 2,000 runs from base seed 0, in a release build
- **THEN** none is lost by a wrong mark

### Requirement: Boss statistics
A batch of seeded runs SHALL also report the runs that reached the boss room, and of those, how many beat the boss, and how many were lost by revealing the boss, by a wrong mark, or to health. The runs ended on each floor SHALL count the boss floor as floor 7.

#### Scenario: Boss lines add up
- **WHEN** a batch of 300 runs is played with the solver agent
- **THEN** the runs that reached the boss room equal those that beat the boss plus those lost or abandoned there, and the runs that beat the boss equal the runs won
