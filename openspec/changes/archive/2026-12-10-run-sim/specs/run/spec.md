# Spec Delta

## ADDED Requirements

### Requirement: Difficulty target
The floor table and the elite boards SHALL be tuned so that, in a release build, the simulator's solver agent with the cautious path policy wins between 45% and 55% of 2,000 runs from base seed 0, and the rules agent with the random path policy ends more than half of its runs before the fifth floor. Health SHALL stay at 3, and each floor's board size SHALL stay as it was before tuning.

#### Scenario: Strong player
- **WHEN** the solver agent with cautious paths plays 2,000 runs from base seed 0
- **THEN** it wins between 45% and 55% of them

#### Scenario: Weaker player
- **WHEN** the rules agent with random paths plays 2,000 runs from base seed 0
- **THEN** more than half of them end on floors 1 to 4
