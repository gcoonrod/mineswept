## MODIFIED Requirements

### Requirement: Adjacency numbers
Every revealed safe tile SHALL show the number of mines among its up to 8 neighbours. On a boss board the boss mine counts 2 (see boss-board).

#### Scenario: Number shown on reveal
- **WHEN** a safe tile with exactly 3 neighbouring mines is revealed
- **THEN** the tile shows 3

#### Scenario: Edge tile
- **WHEN** a safe corner tile is revealed
- **THEN** its number counts only its 3 in-bounds neighbours

### Requirement: Winning
The game SHALL be won as soon as every safe tile is revealed, whether or not mines are flagged. A boss board instead waits for the boss mark when every safe tile is revealed, and is won by a right mark (see boss-board).

#### Scenario: Last safe tile
- **WHEN** the player reveals the last hidden safe tile of an ordinary board
- **THEN** the status becomes "won" and a game-won event is emitted

### Requirement: Action and event interface
All play SHALL go through one operation that takes an action (reveal, toggle flag, chord, or on a boss board the boss mark) and returns either the ordered list of events it caused or a rejection reason. A rejected action MUST NOT change the board.

#### Scenario: Ordered events
- **WHEN** an action reveals several tiles and wins the game
- **THEN** the returned events list the tile reveals in reveal order followed by the game-won event

#### Scenario: Rejection is side-effect free
- **WHEN** any action is rejected
- **THEN** a rejection reason is returned and the board state is identical to before
