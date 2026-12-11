## ADDED Requirements

### Requirement: Mine query for the board's owner
The board SHALL let the code that owns it, such as a run, ask whether a tile holds a mine. Before mines are placed, by the first reveal, the answer SHALL be that it is not known yet. The player's view MUST NOT offer this query, so frontends and agents still cannot see hidden mines.

#### Scenario: Before the first reveal
- **WHEN** the owner asks about any tile of a board not yet revealed
- **THEN** the answer is that mines are not placed yet

#### Scenario: After the first reveal
- **WHEN** the owner asks about every tile after the first reveal
- **THEN** exactly the board's mine count of tiles hold mines, and the first revealed tile is not one of them

#### Scenario: The view is unchanged
- **WHEN** a frontend reads the board through its view
- **THEN** it can still learn about mines only from what is revealed
