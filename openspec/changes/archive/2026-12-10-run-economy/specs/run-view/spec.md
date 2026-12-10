# Spec Delta

## MODIFIED Requirements

### Requirement: Run HUD
While a run is played, the HUD SHALL show the current floor and the number of floors, the health left, the gold, the hint charges left, whether the current room is an elite, and the run's seed, kept up to date as the run is played.

#### Scenario: Floor and health
- **WHEN** the player is in a room on the second floor with 2 health
- **THEN** the HUD shows floor 2 of 6 and 2 health

#### Scenario: Elite room
- **WHEN** the player enters an elite room
- **THEN** the HUD says the room is an elite

#### Scenario: Gold and charges
- **WHEN** the player clears the first room without using a hint
- **THEN** the HUD shows 10 gold and 2 hint charges

### Requirement: New run
Pressing R SHALL start a new run with a new random seed at any time, on a board or on the map screen. Any queued playback, map screen and banner SHALL be discarded, and the HUD SHALL show the new run's gold and hint charges.

#### Scenario: Restart from the map
- **WHEN** the player presses R on the map screen
- **THEN** a new run's first board is shown, with floor 1, full health, 0 gold and 2 hint charges

#### Scenario: Restart mid-room
- **WHEN** the player presses R on a deeper floor during play
- **THEN** a new run's first board is shown and no events from the old run play
