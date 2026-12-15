# board Specification

## Purpose

Defines a single minesweeper board: how it is generated from a seed, how the player acts on it, and the events it reports, so every frontend and tool plays the same deterministic game.

## Requirements

### Requirement: Board configuration
The system SHALL create a board from a width, a height, a mine count and a seed. Width and height MUST each be at least 2, and the mine count MUST be at least 1 and less than the number of tiles. An invalid configuration MUST be rejected with an error and no board.

#### Scenario: Valid configuration
- **WHEN** a board is created with width 9, height 9, 10 mines and any seed
- **THEN** a board of 81 hidden tiles is returned with status "not started"

#### Scenario: Too many mines
- **WHEN** a board is created with width 3, height 3 and 9 mines
- **THEN** creation fails with an invalid-configuration error

#### Scenario: Too small
- **WHEN** a board is created with width 1
- **THEN** creation fails with an invalid-configuration error

### Requirement: Safe first reveal
Mines SHALL be placed when the first reveal happens, never on the revealed tile. When enough tiles remain, no mine SHALL be placed on its neighbours either, so the first reveal opens a region.

#### Scenario: First reveal opens a region
- **WHEN** the first action on a 9x9 board with 10 mines reveals tile (4,4)
- **THEN** tile (4,4) and its 8 neighbours contain no mine and (4,4) shows 0

#### Scenario: Crowded board still safe
- **WHEN** the first action on a 3x3 board with 8 mines reveals tile (0,0)
- **THEN** tile (0,0) contains no mine and the game is won

### Requirement: Deterministic generation
Mine placement SHALL depend only on the configuration, the seed and the first revealed tile, and SHALL be identical across runs and supported platforms.

#### Scenario: Same seed, same board
- **WHEN** two boards with the same configuration and seed are first revealed at the same tile
- **THEN** both have mines on exactly the same tiles

#### Scenario: Different seed, different board
- **WHEN** two 16x16 boards with 40 mines and different seeds are first revealed at the same tile
- **THEN** their mine layouts differ

### Requirement: Adjacency numbers
Every revealed safe tile SHALL show the number of mines among its up to 8 neighbours. On a boss board the boss mine counts 2 (see boss-board).

#### Scenario: Number shown on reveal
- **WHEN** a safe tile with exactly 3 neighbouring mines is revealed
- **THEN** the tile shows 3

#### Scenario: Edge tile
- **WHEN** a safe corner tile is revealed
- **THEN** its number counts only its 3 in-bounds neighbours

### Requirement: Reveal
Revealing a hidden, unflagged tile SHALL uncover it. Revealing a tile that is already revealed, flagged or out of bounds SHALL be rejected without changing the board.

#### Scenario: Reveal a hidden tile
- **WHEN** the player reveals a hidden safe tile showing 2
- **THEN** the tile becomes revealed and a tile-revealed event with value 2 is emitted

#### Scenario: Reveal a flagged tile
- **WHEN** the player reveals a flagged tile
- **THEN** the action is rejected and the board is unchanged

### Requirement: Flood fill
Revealing a tile that shows 0 SHALL also reveal all its hidden, unflagged neighbours, repeating for every newly revealed tile that shows 0.

#### Scenario: Zero opens a region
- **WHEN** the player reveals a tile showing 0
- **THEN** the connected region of 0 tiles and its bordering number tiles are revealed, and one tile-revealed event is emitted per tile

#### Scenario: Flags stop the fill
- **WHEN** a flood fill reaches a flagged tile
- **THEN** the flagged tile stays hidden and flagged

### Requirement: Flags
The player SHALL be able to toggle a flag on a hidden tile. Flagging a revealed tile SHALL be rejected. The board SHALL report the number of flags placed.

#### Scenario: Place and remove a flag
- **WHEN** the player toggles a flag on a hidden tile twice
- **THEN** the tile is flagged after the first toggle and unflagged after the second, with an event for each

#### Scenario: Flag a revealed tile
- **WHEN** the player toggles a flag on a revealed tile
- **THEN** the action is rejected and the board is unchanged

### Requirement: Chording
Chording a revealed number tile SHALL reveal all its hidden, unflagged neighbours when the number of flagged neighbours equals its number. Otherwise the chord SHALL be rejected without changing the board.

#### Scenario: Correct chord
- **WHEN** the player chords a tile showing 1 that has exactly 1 flagged neighbour, and that flag is on the mine
- **THEN** every other hidden neighbour is revealed, with flood fill as usual

#### Scenario: Wrong flag
- **WHEN** the player chords a tile showing 1 whose single flag is on a safe tile
- **THEN** the unflagged mine is revealed and the game is lost

#### Scenario: Flag count mismatch
- **WHEN** the player chords a tile showing 2 that has 1 flagged neighbour
- **THEN** the action is rejected and the board is unchanged

### Requirement: Losing
On an ordinary board, revealing a mine SHALL end the game as lost. The board SHALL then report the mine that was hit, every mine position, and every incorrect flag. A board that survives mine hits SHALL never be lost.

#### Scenario: Hit a mine
- **WHEN** the player reveals a tile containing a mine
- **THEN** a mine-hit event names that tile, the status becomes "lost", and the game-over details list all mines and incorrect flags

### Requirement: Winning
The game SHALL be won as soon as every safe tile is revealed, whether or not mines are flagged. A boss board instead waits for the boss mark when every safe tile is revealed, and is won by a right mark (see boss-board).

#### Scenario: Last safe tile
- **WHEN** the player reveals the last hidden safe tile of an ordinary board
- **THEN** the status becomes "won" and a game-won event is emitted

### Requirement: Finished games accept no actions
After the game is won or lost, every action SHALL be rejected without changing the board.

#### Scenario: Act after losing
- **WHEN** the player reveals a tile on a lost board
- **THEN** the action is rejected and the board is unchanged

### Requirement: Action and event interface
All play SHALL go through one operation that takes an action (reveal, toggle flag, chord, or on a boss board the boss mark) and returns either the ordered list of events it caused or a rejection reason. A rejected action MUST NOT change the board.

#### Scenario: Ordered events
- **WHEN** an action reveals several tiles and wins the game
- **THEN** the returned events list the tile reveals in reveal order followed by the game-won event

#### Scenario: Rejection is side-effect free
- **WHEN** any action is rejected
- **THEN** a rejection reason is returned and the board state is identical to before

### Requirement: Replay
Replaying the same configuration, seed and action list SHALL produce the same events and the same final board.

#### Scenario: Replay a recorded game
- **WHEN** a recorded game's configuration, seed and actions are applied to a new board
- **THEN** every returned event and the final status match the recording

### Requirement: Player view hides the unknown
The board's player view SHALL expose each tile only as hidden, flagged, revealed with its number, or detonated. Mine positions of hidden tiles MUST NOT be readable through the player view while the game is in progress. A mine that has been revealed SHALL show as detonated.

#### Scenario: View during play
- **WHEN** a frontend reads the player view of a game in progress
- **THEN** hidden mine tiles are indistinguishable from hidden safe tiles

#### Scenario: Detonated mine in view
- **WHEN** a frontend reads the player view of a board that has survived a mine hit
- **THEN** that tile reads as detonated, and every other mine still reads as hidden or flagged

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
