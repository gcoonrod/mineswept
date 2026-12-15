## MODIFIED Requirements

### Requirement: Starting a run
A run SHALL start only from the profile screen (see the profile-screen capability), with a new random seed, showing its first room's board with every tile hidden, full health and floor 1.

#### Scenario: Launch
- **WHEN** the game starts and the player clicks Start with Standard at level 0
- **THEN** the first room's 9x9 board is shown with every tile hidden, and the HUD shows floor 1 of 6 and 3 health

#### Scenario: Fresh seed each run
- **WHEN** two runs are started
- **THEN** they use different seeds

### Requirement: Run HUD
While a run is played, the HUD SHALL show the current floor and the number of floors, the health left out of the maximum, the gold, the hint charges left, the relics owned, whether the current room is an elite, the run's ladder level when it isn't 0, and the run's seed, kept up to date as the run is played.

#### Scenario: Floor and health
- **WHEN** the player is in a room on the second floor with 2 health
- **THEN** the HUD shows floor 2 of 6 and 2 health

#### Scenario: Elite room
- **WHEN** the player enters an elite room
- **THEN** the HUD says the room is an elite

#### Scenario: Gold and charges
- **WHEN** the player clears the first room without using a hint
- **THEN** the HUD shows 18 gold and 2 hint charges

#### Scenario: Relics and maximum health
- **WHEN** the player owns Heart and Lantern with 4 health
- **THEN** the HUD shows 4 of 4 health and lists Heart and Lantern

#### Scenario: Ladder level
- **WHEN** the player plays a run at level 2
- **THEN** the HUD shows level 2, and a run at level 0 shows no level

### Requirement: End of a run
When the events that end a run have finished playing, the game SHALL show a banner: a victory banner when a room on the last floor was cleared, or a loss banner when health reached 0. The banner SHALL name each milestone the run earned with what it unlocks, and the ladder level it opened, if any, and SHALL offer to continue with R. No further board or map actions SHALL be accepted until the player continues.

#### Scenario: Run won
- **WHEN** the player clears a room on the last floor
- **THEN** a victory banner offering to continue is shown

#### Scenario: Run lost
- **WHEN** the player reveals a mine with 1 health left
- **THEN** the mine is drawn as detonated, the HUD shows 0 health, and a loss banner offering to continue is shown

#### Scenario: New milestone
- **WHEN** a fresh profile's run is lost on floor 3
- **THEN** the banner names "Reach floor 3" and Spyglass

#### Scenario: Level opened
- **WHEN** a profile's first won run at level 0 ends
- **THEN** the banner says level 1 is open

#### Scenario: Clicks after the end
- **WHEN** the player clicks a tile after a run-end banner appears
- **THEN** nothing changes

### Requirement: New run
Pressing R SHALL leave the run at any time, on a board, on the map screen or at the end banner, and show the profile screen, where the next run is started. Any queued playback, map screen and banner SHALL be discarded.

#### Scenario: Restart from the map
- **WHEN** the player presses R on the map screen
- **THEN** the profile screen is shown, and no board or map

#### Scenario: Restart mid-room
- **WHEN** the player presses R on a deeper floor during play
- **THEN** the profile screen is shown and no events from the old run play
