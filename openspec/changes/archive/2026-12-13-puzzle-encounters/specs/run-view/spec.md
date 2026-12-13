## ADDED Requirements

### Requirement: Puzzle rooms on the map
An entered puzzle room SHALL be drawn as a puzzle, with its danger number, distinct from every other room kind: ordinary rooms, elites, shops, rests, treasures and events.

#### Scenario: Entered puzzle
- **WHEN** the player answers a puzzle and the map screen is shown
- **THEN** the puzzle room is drawn as a puzzle with its danger number, distinct from every other kind, and marked as the current room

### Requirement: Puzzle screen
Entering a puzzle SHALL show its board on the board screen, with the revealed tiles already shown. While the puzzle is open, the HUD SHALL say the room is a puzzle, its goal, to reveal a safe tile, and its reward, naming a relic reward's relic. The player's reveal SHALL answer it, and the HUD SHALL then say whether it was solved. Then, as for any cleared board, the game SHALL pause briefly and show the map screen. A wrong answer SHALL NOT change the health shown.

#### Scenario: Puzzle on the board screen
- **WHEN** the player enters a puzzle that pays 2 hint charges
- **THEN** the board screen shows its board with 11 covered tiles, and the HUD says it is a puzzle, to reveal a safe tile, for 2 hint charges

#### Scenario: Solved
- **WHEN** the player left-clicks a covered safe tile of a puzzle that pays 40 gold
- **THEN** the tile is revealed, the HUD shows the puzzle solved and 40 gold more, and after a pause the map screen is shown

#### Scenario: Failed
- **WHEN** the player left-clicks a covered mine in a puzzle
- **THEN** the mine is shown, the HUD shows the puzzle failed with the health unchanged, and after a pause the map screen is shown

#### Scenario: No hint in a puzzle
- **WHEN** the player presses the hint key in a puzzle
- **THEN** no hint is shown, and the hint charges are unchanged
