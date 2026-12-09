# Spec Delta

## ADDED Requirements

### Requirement: No-guess option
`run` and `play` SHALL accept `--no-guess`. Each game's board SHALL then be swapped for its no-guess version at the agent's first reveal, using the game's seed as the base seed. When none is found, the game SHALL be played on the original board. The batch report SHALL add the number of no-guess boards found and not found, and the mean number of attempts. A replay SHALL record the board's actual seed.

#### Scenario: Solver on no-guess boards
- **WHEN** the solver agent plays a batch of 1,000 no-guess boards 9 wide, 9 high with 10 mines
- **THEN** every board found is won without a guess

#### Scenario: Replaying a no-guess game
- **WHEN** a game played with `--no-guess` is replayed
- **THEN** the replay ends as recorded

#### Scenario: Report lines
- **WHEN** `run` is given `--no-guess`
- **THEN** the report shows how many no-guess boards were found and not found, and the mean number of attempts
