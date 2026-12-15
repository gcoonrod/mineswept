## MODIFIED Requirements

### Requirement: Replays
The simulator SHALL record any game as a replay holding a format version, the board size, the seed, whether the board is a boss board, every action in order and the result. Replaying it SHALL apply the recorded actions to a fresh board and report whether the result matches the recorded one. A replay that can't be read SHALL be reported with the line at fault. Replays recorded before boss boards existed SHALL still be read, as ordinary boards.

#### Scenario: Round trip
- **WHEN** a game is recorded and its replay is replayed
- **THEN** the replayed game ends with the recorded result

#### Scenario: Tampered replay
- **WHEN** a replay's actions are edited so the game ends differently
- **THEN** replaying it reports a mismatch between the recorded and the actual result

#### Scenario: Unreadable replay
- **WHEN** a replay has a line that isn't a valid header or action
- **THEN** it is rejected with the line number and what is wrong with it

#### Scenario: Boss round trip
- **WHEN** a boss board game, ended by a mark, is recorded and replayed
- **THEN** the replay plays the mark and ends with the recorded result

#### Scenario: Older replay
- **WHEN** a replay recorded before boss boards existed is replayed
- **THEN** it is played on an ordinary board and ends as recorded

## ADDED Requirements

### Requirement: Boss boards in the simulator
`run` and `play` SHALL accept `--boss`, which plays each game on a boss board of the given size and seed. When a boss board waits for the mark, every agent SHALL play the solver's recommended mark. `--boss` with `--no-guess` SHALL be refused as an invalid argument. The batch report of a boss batch SHALL add:
- the games lost by revealing the boss mine;
- the games lost by a wrong mark;
- the boards whose boss was not findable.

#### Scenario: Solver on boss boards
- **WHEN** the solver agent plays a batch of 1,000 boss boards 16 wide, 16 high with 40 mines
- **THEN** no game is lost by a wrong mark, and every game reaches the mark or is lost on a mine

#### Scenario: Boss report lines
- **WHEN** `run` is given `--boss`
- **THEN** the report shows the losses on the boss mine, the wrong marks and the bosses not findable

#### Scenario: Not with no-guess
- **WHEN** `run` is given both `--boss` and `--no-guess`
- **THEN** it reports that they can't be combined and exits with status 2
