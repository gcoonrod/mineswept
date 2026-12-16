## MODIFIED Requirements

### Requirement: Map layout
Every run SHALL have a map: a grid with one row per floor and 5 rooms in each row, followed by the boss floor, which holds one room, the boss room, in the middle column. A room's map position SHALL be its floor and its column. Every room of the grid SHALL be ordinary, elite, a shop or an encounter; the boss room SHALL be of its own kind, the boss.

#### Scenario: Map size
- **WHEN** the map of a new run is read
- **THEN** it has 6 rows of 5 columns, then the boss floor with its one room in column 2

### Requirement: Reachable rooms
From a room, the player SHALL be able to move only to the rooms on the next floor that touch it: the same column and the columns directly to its left and right, where they exist. From a room on the grid's last floor, the only reachable room SHALL be the boss room, whatever the room's column. No room SHALL be reachable from the boss room.

#### Scenario: Middle column
- **WHEN** the rooms reachable from the room in column 2 of the first floor are listed
- **THEN** they are columns 1, 2 and 3 of the second floor

#### Scenario: Edge column
- **WHEN** the rooms reachable from the room in column 0 of a floor below the grid's last are listed
- **THEN** they are columns 0 and 1 of the next floor

#### Scenario: Last floor
- **WHEN** the rooms reachable from any room on the grid's last floor are listed
- **THEN** there is one: the boss room

#### Scenario: Boss room
- **WHEN** the rooms reachable from the boss room are listed
- **THEN** there are none

### Requirement: Fog
What the player may see of the map SHALL include every room's position, the current room, the rooms reachable from it, the known shops, and the boss room as the boss, with no danger number. It SHALL include each entered room's kind and danger number, and each scouted room's danger number. It MUST NOT reveal the kind of an unentered room of the grid, except a known shop's, or the danger number of a room neither entered nor scouted.

#### Scenario: New run
- **WHEN** the player's view of a new run's map is read
- **THEN** only the starting room shows a kind and a danger number, the room on its scout side shows only a danger number, the shops in sight are marked as shops, the boss room is shown as the boss, and every other room is fogged

#### Scenario: Entering a room
- **WHEN** the player enters a fogged room
- **THEN** that room's kind and danger number become visible, the room on its scout side shows its danger number, the shops newly in sight become known, and the other rooms that stayed unentered stay fogged
