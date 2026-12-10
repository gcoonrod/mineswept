# Spec Delta

## MODIFIED Requirements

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
