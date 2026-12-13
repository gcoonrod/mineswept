## ADDED Requirements

### Requirement: Puzzle view
In a puzzle room, the run view SHALL give the puzzle's board as the current board, and SHALL expose the open puzzle: its reward, the relic a relic reward names, and, once answered, whether it was solved. No encounter SHALL be open in a puzzle room.

#### Scenario: Reading a puzzle
- **WHEN** a frontend reads the view of a run that just entered a puzzle
- **THEN** it reads a board in progress with covered tiles, a puzzle with its reward and no answer yet, and no open encounter

#### Scenario: Reading an answered puzzle
- **WHEN** a frontend reads the view after the puzzle is solved
- **THEN** the puzzle is shown as solved, the answered tile is revealed on its board, and the room is cleared
