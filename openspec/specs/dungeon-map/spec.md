# dungeon-map Specification

## Purpose

The dungeon map is the fogged board a run is played across: a grid of rooms, one row per floor, with hidden elite rooms and danger numbers that let the player reason about which way to go.

## Requirements

### Requirement: Map layout
Every run SHALL have a map: a grid with one row per floor and 5 rooms in each row. A room's map position SHALL be its floor and its column. Every room SHALL be either ordinary or elite.

#### Scenario: Map size
- **WHEN** the map of a new run is read
- **THEN** it has one row for each floor of the run and 5 columns

### Requirement: Reachable rooms
From a room, the player SHALL be able to move only to the rooms on the next floor that touch it: the same column and the columns directly to its left and right, where they exist. No room SHALL be reachable from a room on the last floor.

#### Scenario: Middle column
- **WHEN** the rooms reachable from the room in column 2 of the first floor are listed
- **THEN** they are columns 1, 2 and 3 of the second floor

#### Scenario: Edge column
- **WHEN** the rooms reachable from the room in column 0 of a floor are listed
- **THEN** they are columns 0 and 1 of the next floor

#### Scenario: Last floor
- **WHEN** the rooms reachable from a room on the last floor are listed
- **THEN** there are none

### Requirement: Elite rooms
The first floor SHALL have no elite rooms. Every later floor SHALL have 1 or 2 elite rooms. An elite room's board SHALL have the same size as the floor's ordinary board and strictly more mines.

#### Scenario: Elites per floor
- **WHEN** the maps of many seeds are read
- **THEN** none has an elite on the first floor, and every later floor of every map has 1 or 2 elites, with both counts occurring

#### Scenario: Elite boards are harder
- **WHEN** the boards of an ordinary and an elite room on the same floor are compared
- **THEN** they have the same width and height, and the elite board has more mines

### Requirement: Danger numbers
Each room SHALL have a danger number: the number of elite rooms among its neighbouring rooms on the map, counting up to 8 neighbours, horizontally, vertically and diagonally, on its own floor and the floors on either side.

#### Scenario: Counting neighbours
- **WHEN** a room's danger number is compared with the kinds of its neighbouring rooms
- **THEN** it equals the number of those neighbours that are elites

#### Scenario: Corner room
- **WHEN** the danger number of a room in a corner of the map is read
- **THEN** it counts only its 3 neighbours

### Requirement: Fog
What the player may see of the map SHALL include every room's position, the current room, and the rooms reachable from it. For each room the player has entered, it SHALL also include the room's kind and danger number. It MUST NOT reveal the kind or danger number of a room the player has not entered.

#### Scenario: New run
- **WHEN** the player's view of a new run's map is read
- **THEN** only the starting room shows a kind and a danger number, and every other room is fogged

#### Scenario: Entering a room
- **WHEN** the player enters a fogged room
- **THEN** that room's kind and danger number become visible, and the rooms that stayed unentered stay fogged

### Requirement: Map from the seed
A run's map, including which rooms are elites, SHALL be determined by the run's seed alone, the same on every supported platform. Two runs with the same seed SHALL have the same map, however they are played.

#### Scenario: Same seed, same map
- **WHEN** two runs are created with the same seed and take different paths
- **THEN** their maps have elites in the same rooms

#### Scenario: Pinned map
- **WHEN** the map of a fixed seed is generated
- **THEN** its elites are in the rooms recorded for that seed
