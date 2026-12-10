# Spec Delta

## MODIFIED Requirements

### Requirement: Run structure
A run SHALL be a path across its map, visiting one room on each floor, in order. Each floor's ordinary board SHALL be at least as large and as dense in mines as the floor before it. The run SHALL start in the middle room of the first floor, with every board not yet started.

#### Scenario: New run
- **WHEN** a run is created from a seed
- **THEN** it is in progress, in column 2 of the first floor, with full health and that room's board not yet started

#### Scenario: Harder with depth
- **WHEN** the floors' ordinary boards are listed
- **THEN** no floor's board has fewer tiles or a lower share of mines than the floor before it

### Requirement: Room boards from the seed
Each room's board SHALL be determined by the run's seed and the room's map position alone. Two runs with the same seed SHALL have the same board in the same room, whatever path led there and whatever actions were played.

#### Scenario: Same seed, same boards
- **WHEN** two runs are created with the same seed, played differently through their first room, and both move to the same room on the second floor
- **THEN** that room has the same board in both, with the same mines once started

#### Scenario: Board independent of path
- **WHEN** two runs with the same seed reach the same room on the third floor by different paths
- **THEN** that room has the same board in both

#### Scenario: Different seeds
- **WHEN** two runs are created with different seeds
- **THEN** their first rooms' boards are seeded differently

### Requirement: Moving on
When the current room's board is won, the room SHALL be cleared, and the player SHALL be able to move on to a room reachable from it on the next floor, by naming its column. Moving on before the room is cleared, or to a room that is not reachable, SHALL be refused. Clearing a room on the last floor SHALL win the run.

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

### Requirement: Run view
A run SHALL expose a view with its health, the current room's map position and the number of floors, the run's status, the player's view of the map, and the current room's board as the player sees it. The view MUST NOT reveal hidden mines, or the kinds and danger numbers of rooms not entered.

#### Scenario: Reading the run
- **WHEN** a frontend reads the view of a run on its second floor with 2 health
- **THEN** it reads floor 2 of the total, the current column, 2 health, the fogged map, and the second room's board as the player sees it
