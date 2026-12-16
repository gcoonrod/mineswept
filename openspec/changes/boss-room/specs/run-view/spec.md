## MODIFIED Requirements

### Requirement: Run HUD
While a run is played, the HUD SHALL show the current floor and the number of floors, the health left out of the maximum, the gold, the hint charges left, the relics owned, whether the current room is an elite, the run's ladder level when it isn't 0, and the run's seed, kept up to date as the run is played.

#### Scenario: Floor and health
- **WHEN** the player is in a room on the second floor with 2 health
- **THEN** the HUD shows floor 2 of 7 and 2 health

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

### Requirement: Choosing the next room
On the map screen, the rooms reachable from the current room SHALL be highlighted, and highlighted while the pointer is over them. Clicking a reachable room SHALL enter it. A room with a board SHALL then show its board, with every tile hidden. An encounter room SHALL keep the map screen, with the room entered, the next rooms highlighted and the encounter panel open. Clicking any other room SHALL do nothing.

#### Scenario: Enter a room
- **WHEN** the player clicks a highlighted room on the map
- **THEN** that room's board is shown with every tile hidden, and the HUD shows the next floor

#### Scenario: Unreachable room
- **WHEN** the player clicks a fogged room that is not highlighted
- **THEN** the map screen stays as it is

#### Scenario: Enter an encounter room
- **WHEN** the player clicks a highlighted room that is an encounter
- **THEN** the map screen stays, showing the room entered with its kind, the encounter panel, the rooms reachable from it highlighted, and the HUD shows the next floor

#### Scenario: Into the boss room
- **WHEN** the player has cleared a room in column 0 of the last row
- **THEN** the boss room is highlighted, and clicking it shows the boss board with every tile hidden and the HUD at floor 7 of 7

### Requirement: End of a run
When the events that end a run have finished playing, the game SHALL show a banner: a victory banner when the boss was beaten, or a loss banner when health reached 0, the boss mine was revealed, or the mark was wrong. The banner SHALL name each milestone the run earned with what it unlocks, and the ladder level it opened, if any, and SHALL offer to continue with R. No further board or map actions SHALL be accepted until the player continues.

#### Scenario: Run won
- **WHEN** the player marks the boss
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

#### Scenario: Lost to the boss
- **WHEN** the player reveals the boss mine, or marks a tile that is not the boss
- **THEN** a loss banner offering to continue is shown, whatever health is left

## ADDED Requirements

### Requirement: Boss room on the map
The map screen SHALL draw the boss room alone above the middle of the last row, as the boss from the start of the run, distinct from every other kind of room.

#### Scenario: The boss room
- **WHEN** the map screen is first shown in a run
- **THEN** the boss room is drawn above the middle of the last row, as the boss, distinct from every other kind of room

### Requirement: Marking the boss
While the boss board waits for the mark, the HUD SHALL say so and ask the player to mark the boss, and clicking a covered tile, with either button, SHALL mark it. The boss board SHALL otherwise be drawn and played as any board, and its numbers SHALL be shown up to 9.

#### Scenario: Waiting for the mark
- **WHEN** the player reveals the boss board's last safe tile
- **THEN** the HUD asks for the boss mark

#### Scenario: Marking a tile
- **WHEN** the board waits for the mark and the player clicks a covered tile
- **THEN** that tile is marked as the boss, and the run is won or lost

#### Scenario: Revealed tiles ignore clicks
- **WHEN** the board waits for the mark and the player clicks a revealed tile
- **THEN** nothing changes
