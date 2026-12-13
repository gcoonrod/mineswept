## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Puzzles don't move the map
Adding puzzles SHALL NOT move any seed's elites, scout sides, shops or encounter columns; only the kinds of some encounter rooms, and so which floors hold which events, change.

#### Scenario: Pinned map with puzzles
- **WHEN** the map of a fixed seed is generated
- **THEN** its elites, scout sides, shops and encounter columns are those recorded before puzzles were added, and its encounter kinds and events are those recorded for it
