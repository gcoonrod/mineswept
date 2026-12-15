# boss-board Specification

## Purpose

Boss boards: one mine is the boss, counting 2 in the numbers around it. Revealing it always loses, and a cleared board waits for one boss mark, which wins or loses the board.

## Requirements

### Requirement: Boss boards
A board SHALL be creatable as a boss board, from the same configuration and seed as an ordinary board, with mine hits lost or survived. Ordinary boards SHALL remain the default and SHALL play exactly as before.

#### Scenario: Same mines as the ordinary board
- **WHEN** a boss board and an ordinary board are created with the same configuration and seed, and revealed at the same first tile
- **THEN** they hold mines on exactly the same tiles

#### Scenario: Ordinary boards unchanged
- **WHEN** an ordinary board is played from a recorded seed and actions
- **THEN** its events and final board match the recording made before boss boards existed

### Requirement: The boss mine
On a boss board, the first reveal SHALL place the mines as on an ordinary board, then make exactly one of them the boss mine. The choice SHALL depend only on the configuration, the seed and the first revealed tile, and SHALL be identical across runs and supported platforms. The boss mine SHALL count as one mine in the board's mine count.

#### Scenario: One boss
- **WHEN** a boss board's first tile is revealed
- **THEN** exactly one of its mines is the boss mine, and the mine count is unchanged

#### Scenario: Same boss every time
- **WHEN** the same boss board is created and first revealed twice, on any supported platform
- **THEN** the boss mine is on the same tile both times

### Requirement: Findable bosses
A mine SHALL count as findable when at least one of its neighbours is safe, and no other mine has exactly the same safe neighbours. The boss mine SHALL be drawn from the findable mines when there is one. When none is, it SHALL be drawn from every mine, and the board SHALL report that its boss is not findable.

#### Scenario: Findable on a roomy board
- **WHEN** boss boards 16 wide, 16 high with 40 mines are created from 1,000 seeds
- **THEN** every one of them has a findable boss

#### Scenario: Numbers point to one mine at the end
- **WHEN** every safe tile of a boss board with a findable boss is revealed
- **THEN** exactly one covered tile is touched by every number that exceeds its count of covered neighbours, and by no other number, and it is the boss mine

#### Scenario: Nothing findable
- **WHEN** a boss board is so crowded that every mine has the same safe neighbours as another
- **THEN** the boss is drawn from every mine and the board reports that its boss is not findable

### Requirement: Heavy numbers
On a boss board, every revealed safe tile SHALL show the number of mines among its neighbours, with the boss mine counting 2. A number SHALL therefore be from 0 to 9.

#### Scenario: Beside the boss
- **WHEN** a safe tile has the boss mine and one other mine among its neighbours
- **THEN** it shows 3

#### Scenario: Away from the boss
- **WHEN** a safe tile has no boss mine among its neighbours and 2 other mines
- **THEN** it shows 2

### Requirement: Revealing the boss mine
Revealing the boss mine SHALL lose a boss board, whether the board loses or survives ordinary mine hits. The board SHALL report the boss mine as the mine that was hit.

#### Scenario: Boss on a board that survives hits
- **WHEN** the player reveals the boss mine on a boss board that survives mine hits
- **THEN** a mine-hit event and a game-lost event are emitted, and the board is lost

#### Scenario: Ordinary mine on a board that survives hits
- **WHEN** the player reveals an ordinary mine on a boss board that survives mine hits
- **THEN** it is detonated as on any such board, and play goes on

### Requirement: Waiting for the mark
On a boss board, revealing the last safe tile SHALL NOT win the board. The board SHALL instead wait for the mark, and emit an event saying so. While it waits:
- the mark action SHALL be accepted;
- revealing, flagging and chording SHALL be rejected without changing the board.

#### Scenario: Last safe tile
- **WHEN** the player reveals the last hidden safe tile of a boss board
- **THEN** the board waits for the mark, a waiting event is emitted, and no game-won event

#### Scenario: Flag while waiting
- **WHEN** the player toggles a flag while the board waits for the mark
- **THEN** the action is rejected and the board is unchanged

### Requirement: The boss mark
The player SHALL have one boss mark, placed with a mark action on a covered tile, flagged or not. Marking the boss mine SHALL win the board. Marking any other tile SHALL lose it. The mark action SHALL be rejected without changing the board:
- before the board waits for the mark;
- on a revealed or detonated tile;
- on an ordinary board.

#### Scenario: Right mark
- **WHEN** the player marks the boss mine while the board waits
- **THEN** a mark event naming the tile as right is emitted, then a game-won event, and the board is won

#### Scenario: Wrong mark
- **WHEN** the player marks an ordinary mine while the board waits
- **THEN** a mark event naming the tile as wrong is emitted, then a game-lost event, and the board is lost

#### Scenario: Too early
- **WHEN** the player marks a tile while safe tiles are still hidden
- **THEN** the action is rejected and the board is unchanged

### Requirement: Boss in the player view
The player view of a boss board SHALL say that it is a boss board, and whether it waits for the mark. It SHALL NOT reveal which mine is the boss until the board is won or lost. It SHALL then report the boss mine's position with the other details of a finished board.

#### Scenario: Hidden while playing
- **WHEN** a boss board is in progress
- **THEN** its view shows the numbers and covers, and nothing else that depends on where the boss is

#### Scenario: Shown at the end
- **WHEN** a boss board is lost by a wrong mark
- **THEN** its finished details give the boss mine's position, the marked tile and every mine

### Requirement: Boss boards replay
Replaying the same configuration, seed, boss setting and action list SHALL produce the same events and the same final board, marks included.

#### Scenario: Replay a boss game
- **WHEN** a recorded boss board game's configuration, seed and actions are applied to a new boss board
- **THEN** every returned event and the final status match the recording
