# run Specification

## Purpose

A run is a seeded descent through rooms, played as one game: a list of board rooms that grow harder with depth, with health that mines take away. A run is won by clearing its last room and lost when its health runs out. Like a single board, a run is reproducible from its seed and the actions played.

## Requirements

### Requirement: Run structure
A run SHALL consist of a fixed sequence of board rooms, one per floor. Each room's board SHALL be at least as large and as dense in mines as the room before it. The run SHALL start in the first room, with every board not yet started.

#### Scenario: New run
- **WHEN** a run is created from a seed
- **THEN** it is in progress, in the first room, with full health and that room's board not yet started

#### Scenario: Harder with depth
- **WHEN** the rooms of a run are listed
- **THEN** no room's board has fewer tiles or a lower share of mines than the room before it

### Requirement: Room boards from the seed
Each room's board SHALL be determined by the run's seed and the room's position in the run alone. Two runs with the same seed SHALL have the same boards, room for room, whatever actions are played.

#### Scenario: Same seed, same boards
- **WHEN** two runs are created with the same seed, and played differently through their first room
- **THEN** their second rooms have the same board, with the same mines once started

#### Scenario: Different seeds
- **WHEN** two runs are created with different seeds
- **THEN** their first rooms' boards are seeded differently

### Requirement: Playing a room
Board actions in a run SHALL be applied to the current room's board, and SHALL produce that board's events. Run boards SHALL survive mine hits.

#### Scenario: Reveal in a run
- **WHEN** the player reveals a tile in the current room
- **THEN** the run reports the board's events for that reveal

#### Scenario: Refused board action
- **WHEN** a board action is refused by the board, such as revealing a flagged tile
- **THEN** the run refuses it with the board's reason, and nothing changes

### Requirement: Health
A run SHALL start with 3 health. Each mine revealed SHALL cost 1 health, including each mine revealed by a chord, and the run SHALL report the health left. When health reaches 0, the run SHALL be lost.

#### Scenario: Mine costs health
- **WHEN** the player reveals a mine with 3 health left
- **THEN** the run reports the mine hit and 2 health left, and the board goes on

#### Scenario: Last health
- **WHEN** the player reveals a mine with 1 health left
- **THEN** the run reports 0 health left and is lost

#### Scenario: Two mines in one chord
- **WHEN** a chord reveals two mines with 3 health left
- **THEN** the run reports two mine hits and 1 health left

### Requirement: Moving on
When the current room's board is won, the room SHALL be cleared, and the player SHALL be able to move on to the next room. Moving on before the room is cleared SHALL be refused. Clearing the last room SHALL win the run.

#### Scenario: Next room
- **WHEN** the player wins the first room's board and then moves on
- **THEN** the run reports the room cleared, then the second room entered, with its board not yet started

#### Scenario: Too early
- **WHEN** the player tries to move on while the current board is still being played
- **THEN** the action is refused and nothing changes

#### Scenario: Last room
- **WHEN** the player wins the last room's board
- **THEN** the run reports the room cleared and the run won

### Requirement: Finished runs accept no actions
A run that is won or lost SHALL refuse every action, with a reason, and SHALL not change.

#### Scenario: After a lost run
- **WHEN** the player acts after the run is lost
- **THEN** the action is refused and the run is unchanged

### Requirement: Run view
A run SHALL expose a view with its health, the current room's position and the number of rooms, the run's status, and the current room's board as the player sees it. The view MUST NOT reveal hidden mines.

#### Scenario: Reading the run
- **WHEN** a frontend reads the view of a run in its second room with 2 health
- **THEN** it reads room 2 of the total, 2 health, and the second board's player view

### Requirement: Run replay
Replaying a run's seed and the actions played SHALL reproduce the same events, in the same order, and the same final state, on every supported platform.

#### Scenario: Replay
- **WHEN** a run is played with a list of actions and then replayed from its seed with the same list
- **THEN** both give the same events and end in the same state
