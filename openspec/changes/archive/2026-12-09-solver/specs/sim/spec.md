# Spec Delta

## ADDED Requirements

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
