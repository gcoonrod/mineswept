## MODIFIED Requirements

### Requirement: Encounter inspection
In `dump`, entered rooms SHALL be marked by encounter kind, events and puzzles apart from rests and treasures and from each other. When an encounter is open, the map SHALL be followed by its name and its options, each with its cost and gain and whether it can be chosen. In an open puzzle, the board's grid SHALL be followed by the puzzle's reward, and once answered, by whether it was solved.

#### Scenario: Dump in an event
- **WHEN** a script enters an event room and runs `dump`
- **THEN** the logged map marks the room as an event, and is followed by the event's name and its options, each with its cost and gain, and whether it can be chosen

#### Scenario: Dump in a puzzle
- **WHEN** a script enters a puzzle room and runs `dump`
- **THEN** the logged grid shows the puzzle's board, with its covered tiles marked as hidden, followed by the puzzle's reward

#### Scenario: Puzzle on the map
- **WHEN** a script answers a puzzle and runs `dump` on the map screen
- **THEN** the logged map marks the room as a puzzle, apart from events, rests and treasures

## ADDED Requirements

### Requirement: Puzzle script steps
In a puzzle, the board steps (`rX,Y`, `fX,Y`, `cX,Y` and the clicks) SHALL act on the puzzle's board, through the same run actions a player's input sends. `solve` SHALL reveal one tile the solver proves safe, which answers the puzzle.

#### Scenario: Solving a puzzle by script
- **WHEN** a script enters a puzzle room, then runs `solve` and `hud`
- **THEN** the puzzle is solved, and the logged HUD text shows its reward gained

#### Scenario: Chord refused
- **WHEN** a script runs `cX,Y` on a revealed number of an open puzzle
- **THEN** the run refuses it, the refusal is logged, and the puzzle stays open
