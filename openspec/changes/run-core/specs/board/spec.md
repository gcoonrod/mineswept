## ADDED Requirements

### Requirement: Surviving mine hits
A board SHALL be creatable with mine hits survived; ordinary boards SHALL remain the default. On such a board, revealing a mine SHALL report a mine-hit event, leave that tile uncovered as a detonated mine, and leave the board in progress. The board SHALL be won when every safe tile is revealed, whatever mines were hit.

#### Scenario: Survive a mine
- **WHEN** the player reveals a mine on a board that survives mine hits
- **THEN** a mine-hit event names that tile, the tile shows as detonated, and the board is still in progress

#### Scenario: Win with mines hit
- **WHEN** the player reveals the last safe tile after hitting two mines
- **THEN** the board is won

#### Scenario: Ordinary board
- **WHEN** a board is created without choosing how mine hits are handled
- **THEN** revealing a mine loses it, as before

### Requirement: Chording beside detonated mines
On a board that survives mine hits, a chord SHALL reveal its mines and safe tiles alike, reporting a mine hit for each mine. A detonated mine SHALL count as a flag for chording, and SHALL not be flaggable.

#### Scenario: Chord beside a detonated mine
- **WHEN** the player chords a tile showing 1 whose only neighbouring mine is detonated, with no flags
- **THEN** every hidden neighbour is revealed

#### Scenario: Chord into two mines
- **WHEN** the player chords a tile showing 2 whose two flags are both on safe tiles
- **THEN** both unflagged mines are revealed, each with a mine-hit event, and the board is still in progress

#### Scenario: Flag a detonated mine
- **WHEN** the player tries to flag a detonated mine
- **THEN** the action is refused and the board is unchanged

## MODIFIED Requirements

### Requirement: Losing
On an ordinary board, revealing a mine SHALL end the game as lost. The board SHALL then report the mine that was hit, every mine position, and every incorrect flag. A board that survives mine hits SHALL never be lost.

#### Scenario: Hit a mine
- **WHEN** the player reveals a tile containing a mine
- **THEN** a mine-hit event names that tile, the status becomes "lost", and the game-over details list all mines and incorrect flags

### Requirement: Player view hides the unknown
The board's player view SHALL expose each tile only as hidden, flagged, revealed with its number, or detonated. Mine positions of hidden tiles MUST NOT be readable through the player view while the game is in progress. A mine that has been revealed SHALL show as detonated.

#### Scenario: View during play
- **WHEN** a frontend reads the player view of a game in progress
- **THEN** hidden mine tiles are indistinguishable from hidden safe tiles

#### Scenario: Detonated mine in view
- **WHEN** a frontend reads the player view of a board that has survived a mine hit
- **THEN** that tile reads as detonated, and every other mine still reads as hidden or flagged
