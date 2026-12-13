## ADDED Requirements

### Requirement: Encounter view
The run view SHALL say whether the current room has a board, and SHALL expose the open encounter, if any: its kind, and its options with whether each can be chosen now. In a room without a board, the view SHALL give no board.

#### Scenario: Reading an encounter
- **WHEN** a frontend reads the view of a run that just entered a rest with full health
- **THEN** it reads no board, and an open rest whose one option, resting, cannot be chosen

## MODIFIED Requirements

### Requirement: Moving on
When the current room's board is won, the room SHALL be cleared; an encounter room, which has no board, SHALL be cleared as soon as it is entered. Once the current room is cleared, the player SHALL be able to move on to a room reachable from it on the next floor, by naming its column. Moving on SHALL close any open shop, relic offer or encounter. Moving on before the room is cleared, or to a room that is not reachable, SHALL be refused. Clearing a room on the last floor SHALL win the run.

#### Scenario: Next room
- **WHEN** the player wins the first room's board and then moves on to column 3 of the second floor
- **THEN** the run reports the room cleared, then that room entered, with its kind, its danger number and its board not yet started

#### Scenario: Too early
- **WHEN** the player tries to move on while the current board is still being played
- **THEN** the action is refused and nothing changes

#### Scenario: Unreachable room
- **WHEN** the player, having cleared the room in column 2, tries to move on to column 0 or to a column outside the map
- **THEN** the action is refused with a reason and nothing changes

#### Scenario: Last room
- **WHEN** the player wins the board of a room on the last floor
- **THEN** the run reports the room cleared and the run won

#### Scenario: Into an encounter room
- **WHEN** the player moves on into an encounter room
- **THEN** the run reports that room entered, with its kind, its danger number and no board, then the room cleared

### Requirement: Gold
A run SHALL start with 0 gold. Clearing a room with a board SHALL earn 18 gold, an elite room included, on every floor including the last. Encounter rooms SHALL earn no room gold; their options may give gold. The run SHALL report each amount earned and the new total.

#### Scenario: Clearing rooms
- **WHEN** a run clears its first room, then an elite on the second floor
- **THEN** it reports 18 gold earned, then 18 more, for a total of 36

#### Scenario: A lost board earns nothing
- **WHEN** the run is lost on a board
- **THEN** its gold stays what it was before that board

#### Scenario: Encounter rooms earn no room gold
- **WHEN** the player owning Purse enters an encounter room and moves on without choosing
- **THEN** no gold is earned
