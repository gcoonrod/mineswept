## MODIFIED Requirements

### Requirement: Encounter rooms
Each of floors 2 to 5 SHALL have exactly one encounter room, in a column that holds neither an elite nor the shop, drawn uniformly among that floor's other columns. Floors 1 and 6 SHALL have no encounter room. Each encounter room's kind SHALL be drawn with weights 1, 1 and 2 for rest, treasure and event. Its kind SHALL stay hidden until it is entered, and danger numbers SHALL count only elites, never encounters.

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
- **THEN** about a quarter are rests, a quarter treasures and half events

#### Scenario: Hidden until entered
- **WHEN** an encounter room is scouted, or in shop sight, but not entered
- **THEN** the player's view shows no kind for it, only its danger number if it is scouted

## ADDED Requirements

### Requirement: Events don't move the map
Which event each event room holds SHALL be part of the map, determined by the run's seed alone. Adding events SHALL NOT move any seed's elites, scout sides, shops or encounter columns; only the kinds of some encounter rooms change.

#### Scenario: Pinned map with events
- **WHEN** the map of a fixed seed is generated
- **THEN** its elites, scout sides, shops and encounter columns are those recorded before events were added, and its encounter kinds and events are those recorded for it
