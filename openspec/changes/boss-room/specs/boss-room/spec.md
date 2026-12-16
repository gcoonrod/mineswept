## ADDED Requirements

### Requirement: The boss floor
Every run SHALL end with a boss floor after the map's last floor: a single room, the boss room, in the middle column. From any room on the map's last floor, the boss room SHALL be the only room reachable, whatever that room's column. The boss floor SHALL change nothing drawn for the map: every seed's elites, scout sides, shops and encounters SHALL stay as they were before the boss floor existed.

#### Scenario: Every path reaches the boss
- **WHEN** the rooms reachable from each room on the map's last floor are listed
- **THEN** each list holds only the boss room

#### Scenario: Maps unchanged
- **WHEN** the maps of many seeds are generated, at every ladder level
- **THEN** their elites, scout sides, shops and encounters match those recorded before the boss floor existed

### Requirement: The boss room's board
The boss room SHALL hold a boss board, with the boss board rules, surviving ordinary mine hits as every run board does. Its size SHALL be one tuning value, the same at every ladder level, and its seed SHALL come from the run's seed and the room, as for every room.

#### Scenario: Entering the boss room
- **WHEN** the player clears a room on the map's last floor and moves on to the boss room
- **THEN** the run reports the boss room entered, with its kind and its board not yet started, and that board is a boss board

#### Scenario: Same boss every time
- **WHEN** two runs of the same seed reach the boss room by different paths and make the same first reveal
- **THEN** they have the same mines and the same boss mine

#### Scenario: Ordinary mines cost health
- **WHEN** the player reveals an ordinary mine on the boss board with more than 1 health left
- **THEN** the run loses 1 health and the board goes on

### Requirement: Beating the boss
Marking the boss mine while the boss board waits for the mark SHALL win the run. Revealing the boss mine, or marking any other tile, SHALL lose the run, whatever health is left. Health reaching 0 on the boss board SHALL lose the run, as on any board. The boss room SHALL earn no gold and SHALL open no shop or relic offer.

#### Scenario: The right mark
- **WHEN** the player clears the boss board and marks the boss mine
- **THEN** the run reports the board's events, the room cleared and the run won, and earns no gold

#### Scenario: A wrong mark
- **WHEN** the player clears the boss board and marks a covered tile that is not the boss
- **THEN** the run reports the board's events and the run lost, with its health unchanged

#### Scenario: Revealing the boss
- **WHEN** the player reveals the boss mine with 3 health left
- **THEN** the run reports the board's events and the run lost

#### Scenario: Charm and the boss
- **WHEN** the player owning Charm, unused on the boss board, reveals the boss mine
- **THEN** the run is lost: Charm only absorbs ordinary mines

### Requirement: Hints and relics on the boss board
Hints SHALL work on the boss board as on any board, and SHALL be refused, spending nothing, while the board waits for the mark. Lantern SHALL act as on any board. Detector SHALL flag one hidden ordinary mine, never the boss mine.

#### Scenario: No hint while waiting
- **WHEN** a hint is used while the boss board waits for the mark
- **THEN** the run refuses it and keeps its charges

#### Scenario: Detector skips the boss
- **WHEN** runs of many seeds owning Detector make the boss board's first reveal
- **THEN** Detector flags an ordinary mine in every one, never the boss mine

### Requirement: Boss room tuning
The boss room's board size SHALL be tuned, with the run's difficulty target, so that in a release build the simulator's solver agent with the cautious path policy beats the boss in at least 80% of the runs that reach it, over 2,000 runs from base seed 0.

#### Scenario: The boss is beatable
- **WHEN** the solver agent with cautious paths plays 2,000 runs from base seed 0
- **THEN** at least 80% of the runs that reach the boss room beat it
