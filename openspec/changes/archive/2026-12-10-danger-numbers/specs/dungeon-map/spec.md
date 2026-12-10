# Spec Delta

## ADDED Requirements

### Requirement: Scouted rooms
Each room SHALL have a scout side, left or right, determined by the run's seed. A room in the leftmost column SHALL scout right, and a room in the rightmost column SHALL scout left. When the player enters a room, the neighbouring room on its scout side, on the same floor, SHALL become scouted: its danger number becomes visible, and its kind stays hidden.

#### Scenario: Entering scouts a neighbour
- **WHEN** the player enters a room whose scout side is left
- **THEN** the room to its left on the same floor shows its danger number, and its kind stays hidden

#### Scenario: Edge rooms
- **WHEN** a room in column 0 is entered
- **THEN** the room in column 1 on the same floor is scouted

#### Scenario: Both sides drawn
- **WHEN** the scout sides of the middle columns are read over many seeds
- **THEN** both left and right occur

## MODIFIED Requirements

### Requirement: Fog
What the player may see of the map SHALL include every room's position, the current room, and the rooms reachable from it. For each room the player has entered, it SHALL also include the room's kind and danger number. For each scouted room the player has not entered, it SHALL include the danger number but not the kind. It MUST NOT reveal the kind of a room the player has not entered, or the danger number of a room that is neither entered nor scouted.

#### Scenario: New run
- **WHEN** the player's view of a new run's map is read
- **THEN** only the starting room shows a kind and a danger number, the room on its scout side shows only a danger number, and every other room is fogged

#### Scenario: Entering a room
- **WHEN** the player enters a fogged room
- **THEN** that room's kind and danger number become visible, the room on its scout side shows its danger number, and the other rooms that stayed unentered stay fogged

### Requirement: Map from the seed
A run's map, including which rooms are elites and every room's scout side, SHALL be determined by the run's seed alone, the same on every supported platform. Two runs with the same seed SHALL have the same map, however they are played. Adding scout sides SHALL NOT move any seed's elites.

#### Scenario: Same seed, same map
- **WHEN** two runs are created with the same seed and take different paths
- **THEN** their maps have elites in the same rooms and the same scout sides

#### Scenario: Pinned map
- **WHEN** the map of a fixed seed is generated
- **THEN** its elites are in the rooms recorded for that seed before scout sides were added, and its scout sides are those recorded for it
