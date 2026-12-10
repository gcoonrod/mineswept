# Spec Delta

## MODIFIED Requirements

### Requirement: Inspection steps
Scripts SHALL support inspection steps. `dump` logs what is drawn as a text grid: the tiles of the board, or the rooms of the map on the map screen, with scouted rooms marked apart from entered and fogged ones. `hud` logs the HUD and banner text. `state` logs whether a board is being played, the map is shown, or the game is over. `shot:PATH` saves a screenshot to PATH and waits until it is written.

#### Scenario: Dump reflects the screen
- **WHEN** a script flags tile (0,0) and then runs `dump`
- **THEN** the logged grid shows a flag at (0,0) and hidden markers on untouched tiles

#### Scenario: Dump on the map
- **WHEN** a script runs `solve` and then `dump`
- **THEN** the logged grid shows the map, with the starting room's kind and danger number, the scouted room's danger number, the reachable rooms marked, and every other room fogged

#### Scenario: HUD text
- **WHEN** a script places a flag and then runs `hud`
- **THEN** the logged HUD text shows one flag placed
