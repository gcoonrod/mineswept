# dungeon-map Specification

## Purpose

The dungeon map is the fogged board a run is played across: a grid of rooms, one row per floor, with hidden elite rooms and danger numbers that let the player reason about which way to go.

## Requirements

### Requirement: Map layout
Every run SHALL have a map: a grid with one row per floor and 5 rooms in each row. A room's map position SHALL be its floor and its column. Every room SHALL be ordinary, elite, a shop or an encounter.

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
The first floor SHALL have no elite rooms. Every later floor SHALL have 1 or 2 elite rooms, with even odds, at ladder levels 0 and 1, and 2 or 3, with even odds, at level 2 and above; the maps of level 0 and 1 runs SHALL be the maps of before levels existed. An elite room's board SHALL have the same size as the floor's ordinary board and strictly more mines.

#### Scenario: Elites per floor
- **WHEN** the maps of many seeds are read
- **THEN** none has an elite on the first floor, and every later floor of every map has 1 or 2 elites, with both counts occurring

#### Scenario: Elite boards are harder
- **WHEN** the boards of an ordinary and an elite room on the same floor are compared
- **THEN** they have the same width and height, and the elite board has more mines

#### Scenario: More elites up the ladder
- **WHEN** the maps of many seeds are read at level 2
- **THEN** every floor after the first has 2 or 3 elites, with both counts occurring, and still has a shop column free where it has a shop

### Requirement: Danger numbers
Each room SHALL have a danger number: the number of elite rooms among its neighbouring rooms on the map, counting up to 8 neighbours, horizontally, vertically and diagonally, on its own floor and the floors on either side.

#### Scenario: Counting neighbours
- **WHEN** a room's danger number is compared with the kinds of its neighbouring rooms
- **THEN** it equals the number of those neighbours that are elites

#### Scenario: Corner room
- **WHEN** the danger number of a room in a corner of the map is read
- **THEN** it counts only its 3 neighbours

### Requirement: Fog
What the player may see of the map SHALL include every room's position, the current room, the rooms reachable from it, and the known shops. For each room entered, it SHALL include the room's kind and danger number. For each scouted room not entered, it SHALL include the danger number. It MUST NOT reveal the kind of a room not entered, except that a known shop is a shop, or the danger number of a room neither entered nor scouted.

#### Scenario: New run
- **WHEN** the player's view of a new run's map is read
- **THEN** only the starting room shows a kind and a danger number, the room on its scout side shows only a danger number, the shops in sight are marked as shops, and every other room is fogged

#### Scenario: Entering a room
- **WHEN** the player enters a fogged room
- **THEN** that room's kind and danger number become visible, the room on its scout side shows its danger number, the shops newly in sight become known, and the other rooms that stayed unentered stay fogged

### Requirement: Map from the seed
A run's map, including which rooms are elites, every room's scout side, every shop and every encounter room with its kind, SHALL be determined by the run's seed alone, the same on every supported platform. Two runs with the same seed SHALL have the same map, however they are played. Adding scout sides, shops and encounters SHALL NOT move any seed's elites; adding shops and encounters SHALL NOT change any seed's scout sides; and adding encounters SHALL NOT move any seed's shops.

#### Scenario: Same seed, same map
- **WHEN** two runs are created with the same seed and take different paths
- **THEN** their maps have elites in the same rooms, the same scout sides, the same shops and the same encounters

#### Scenario: Pinned map
- **WHEN** the map of a fixed seed is generated
- **THEN** its elites, scout sides and shops are those recorded for that seed before encounters were added, and its encounters are those recorded for it

### Requirement: Elite chances
From what the player may see of a run's map, the game SHALL be able to give, for each room on the floor after the current one, the chance that it is an elite. The chance SHALL be exact, given the rules maps are generated by at the run's ladder level and every danger number, room kind and known shop the player has seen, including which rooms in sight are not shops and which rooms entered are or are not encounters, whatever relics the run owns. It MUST NOT use anything the player cannot see.

#### Scenario: Nothing known
- **WHEN** the chances are asked for at the start of a run whose starting room has danger 0
- **THEN** the three rooms above it each have chance 0

#### Scenario: Proven elite
- **WHEN** the danger numbers seen allow only maps where a given room on the next floor is an elite
- **THEN** that room has chance 1

#### Scenario: Matches counting
- **WHEN** the chances are compared with the share of generated maps that agree with everything the player has seen, known shops and rooms known not to be shops included, over many small cases
- **THEN** they match

#### Scenario: Last floor
- **WHEN** the chances are asked for on the last floor
- **THEN** there are none

#### Scenario: Known shop
- **WHEN** a room on the next floor is a known shop
- **THEN** its chance is 0

#### Scenario: With map relics
- **WHEN** the chances are compared with counting, as above, for runs owning Spyglass and Compass
- **THEN** they match

#### Scenario: With encounter rooms
- **WHEN** the chances are compared with counting, as above, for paths that enter encounter rooms and paths that enter ordinary rooms on floors with encounters
- **THEN** they match

#### Scenario: Up the ladder
- **WHEN** the chances are compared with counting, as above, for runs at level 2
- **THEN** they match

### Requirement: Scouted rooms
Each room SHALL have a scout side, left or right, determined by the run's seed. A room in the leftmost column SHALL scout right, and a room in the rightmost column SHALL scout left. When the player enters a room, the neighbouring room on its scout side, on the same floor, SHALL become scouted: its danger number becomes visible, and its kind stays hidden. While the run owns Spyglass, every room entered SHALL scout both its neighbours on its floor.

#### Scenario: Entering scouts a neighbour
- **WHEN** the player enters a room whose scout side is left
- **THEN** the room to its left on the same floor shows its danger number, and its kind stays hidden

#### Scenario: Edge rooms
- **WHEN** a room in column 0 is entered
- **THEN** the room in column 1 on the same floor is scouted

#### Scenario: Both sides drawn
- **WHEN** the scout sides of the middle columns are read over many seeds
- **THEN** both left and right occur

#### Scenario: Spyglass
- **WHEN** the player takes Spyglass after entering rooms in columns 2 and 3
- **THEN** the rooms on both sides of each room entered show their danger numbers, and their kinds stay hidden

### Requirement: Shop rooms
Each of floors 2 to 5 SHALL have exactly one shop room, in a column that holds no elite, drawn uniformly among that floor's non-elite columns. Floors 1 and 6 SHALL have no shop. A shop room SHALL have the floor's ordinary board, and danger numbers SHALL count only elites, never shops.

#### Scenario: One shop per middle floor
- **WHEN** the maps of many seeds are generated
- **THEN** each has exactly one shop on each of floors 2 to 5, none on floors 1 and 6, and no shop is an elite

#### Scenario: Shop board
- **WHEN** the player enters a shop room
- **THEN** its board has the floor's ordinary size and mine count

#### Scenario: Uniform columns
- **WHEN** shop columns are counted over many seeds, for floors with a given set of elite columns
- **THEN** each non-elite column holds the shop about equally often

### Requirement: Shop sight
What the player may see of the map SHALL include, as known shops, the shop rooms within two floors above, three while the run owns Compass, and at most two columns either side of, any room the player has entered. A shop once known SHALL stay known. A known shop SHALL show that it is a shop, and SHALL NOT show its danger number until it is entered or scouted. Rooms in sight that show no shop are thereby known not to be shops.

#### Scenario: Start of a run
- **WHEN** the player's view of a new run's map is read, the starting room being in column 2 of floor 1
- **THEN** the shops of floors 2 and 3 are known, wherever they are in those floors, and no other shop is

#### Scenario: Out of sight
- **WHEN** the player has gone from the starting room to column 1, then columns 0 and 1 on floors 3 and 4, and floor 5's shop is in column 4
- **THEN** that shop is not known, while column 3 of floor 5 is in sight

#### Scenario: Known shops stay known
- **WHEN** the player moves away from a known shop's columns
- **THEN** the shop is still known

#### Scenario: Compass
- **WHEN** the player owning Compass is in a room on floor 1, column 2
- **THEN** the shops of floors 2, 3 and 4 are known

### Requirement: Encounter rooms
Each of floors 2 to 5 SHALL have exactly one encounter room, in a column that holds neither an elite nor the shop, drawn uniformly among that floor's other columns. Floors 1 and 6 SHALL have no encounter room. Each encounter room's kind SHALL be drawn with weights 1, 1, 2 and 1 for rest, treasure, event and puzzle. Its kind SHALL stay hidden until it is entered, and danger numbers SHALL count only elites, never encounters.

#### Scenario: One encounter per middle floor
- **WHEN** the maps of many seeds are generated
- **THEN** each has exactly one encounter room on each of floors 2 to 5, none on floors 1 and 6, and no encounter room is an elite or a shop

#### Scenario: Uniform columns
- **WHEN** encounter columns are counted over many seeds, for floors with a given set of elite and shop columns
- **THEN** each of the other columns holds the encounter about equally often

#### Scenario: Both kinds
- **WHEN** the encounter kinds of many seeds are counted
- **THEN** there are about as many rests as treasures

#### Scenario: All kinds
- **WHEN** the encounter kinds of many seeds are counted
- **THEN** about a fifth are rests, a fifth treasures, two fifths events and a fifth puzzles

#### Scenario: Hidden until entered
- **WHEN** an encounter room is scouted, or in shop sight, but not entered
- **THEN** the player's view shows no kind for it, only its danger number if it is scouted

### Requirement: Encounter tuning tables
Whether each floor has an encounter room, and the weights of each encounter kind, SHALL be tuning tables, by floor. The map SHALL make the same number of draws for encounters whatever those tables hold, so that changing them never moves a seed's elites, scout sides, shops, or any other floor's encounter.

#### Scenario: Tables don't move the map
- **WHEN** a map is generated with the encounter chance of one floor set to 0
- **THEN** its elites, scout sides and shops, and the encounters of every other floor, are the same as with the default tables

### Requirement: Events don't move the map
Which event each event room holds SHALL be part of the map, determined by the run's seed alone. Adding events SHALL NOT move any seed's elites, scout sides, shops or encounter columns; only the kinds of some encounter rooms change.

#### Scenario: Pinned map with events
- **WHEN** the map of a fixed seed is generated
- **THEN** its elites, scout sides, shops and encounter columns are those recorded before events were added, and its encounter kinds and events are those recorded for it

### Requirement: Puzzles don't move the map
Adding puzzles SHALL NOT move any seed's elites, scout sides, shops or encounter columns; only the kinds of some encounter rooms, and so which floors hold which events, change.

#### Scenario: Pinned map with puzzles
- **WHEN** the map of a fixed seed is generated
- **THEN** its elites, scout sides, shops and encounter columns are those recorded before puzzles were added, and its encounter kinds and events are those recorded for it
