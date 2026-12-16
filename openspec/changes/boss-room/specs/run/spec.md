## MODIFIED Requirements

### Requirement: Run structure
A run SHALL be a path across its map, visiting one room on each floor, in order, and then the boss room on the boss floor. Each floor's ordinary board SHALL be at least as large and as dense in mines as the floor before it; the boss room's board is not a floor's ordinary board, and is tuned on its own. The run SHALL start in the middle room of the first floor, with every board not yet started.

#### Scenario: New run
- **WHEN** a run is created from a seed
- **THEN** it is in progress, in column 2 of the first floor, with full health and that room's board not yet started

#### Scenario: Harder with depth
- **WHEN** the floors' ordinary boards are listed
- **THEN** no floor's board has fewer tiles or a lower share of mines than the floor before it

#### Scenario: Seven floors
- **WHEN** a run's view gives the number of floors
- **THEN** it is 7: the map's six and the boss floor

### Requirement: Moving on
A room SHALL be cleared when its board is won, or, without a board, as soon as it is entered. Once it is cleared, the player SHALL be able to move on to a room reachable from it, by naming its column, which closes any open shop, relic offer or encounter. Moving on before the room is cleared, or to a room not reachable, SHALL be refused. Only beating the boss SHALL win the run: clearing a room on the map's last floor SHALL NOT.

#### Scenario: Next room
- **WHEN** the player wins the first room's board and then moves on to column 3 of the second floor
- **THEN** the run reports the room cleared, then that room entered, with its kind, its danger number and its board not yet started

#### Scenario: Too early
- **WHEN** the player tries to move on while the current board is still being played
- **THEN** the action is refused and nothing changes

#### Scenario: Unreachable room
- **WHEN** the player, having cleared the room in column 2, tries to move on to column 0 or to a column outside the map
- **THEN** the action is refused with a reason and nothing changes

#### Scenario: Last room
- **WHEN** the player wins the board of a room on the map's last floor
- **THEN** the run reports the room cleared and its gold, the run goes on, and the boss room is the only room it can move on to

#### Scenario: Into the boss room from an edge
- **WHEN** the player, having cleared the room in column 0 of the map's last floor, moves on to column 2
- **THEN** the run reports the boss room entered

#### Scenario: Into an encounter room
- **WHEN** the player moves on into an encounter room
- **THEN** the run reports that room entered, with its kind, its danger number and no board, then the room cleared

### Requirement: Hint charges
A run SHALL start with the hint charges its loadout gives, 2 for Standard, and none at ladder level 4 and above. Using a hint SHALL be a run action that spends one charge, so a replay reproduces every charge spent. It SHALL be refused, spending nothing, when no charges are left, when the current room's board is already won, or when it waits for the boss mark. The hint shown is computed from the player's view of the board, outside the run.

#### Scenario: Spending a charge
- **WHEN** a hint is used on the first board of a new run
- **THEN** the run reports 1 charge left

#### Scenario: No charges left
- **WHEN** a hint is used with no charges left
- **THEN** the run refuses it and nothing changes

#### Scenario: Board already won
- **WHEN** a hint is used after the current room's board is won
- **THEN** the run refuses it and keeps its charges

### Requirement: Gold
A run SHALL start with 0 gold. Clearing a room with a board SHALL earn 18 gold, an elite room included, on every floor of the map including the last. The boss room SHALL earn no gold. Encounter rooms SHALL earn no room gold; their options may give gold. The run SHALL report each amount earned and the new total.

#### Scenario: Clearing rooms
- **WHEN** a run clears its first room, then an elite on the second floor
- **THEN** it reports 18 gold earned, then 18 more, for a total of 36

#### Scenario: A lost board earns nothing
- **WHEN** the run is lost on a board
- **THEN** its gold stays what it was before that board

#### Scenario: Encounter rooms earn no room gold
- **WHEN** the player owning Purse enters an encounter room and moves on without choosing
- **THEN** no gold is earned

#### Scenario: The boss earns no gold
- **WHEN** the player owning Purse beats the boss
- **THEN** no gold is earned, and the run is won

### Requirement: Board-setup relics
After a board's first reveal, if the board is still in play, Lantern SHALL reveal one more hidden safe tile, a tile with no mines around it when any is hidden, and Detector SHALL then flag one hidden mine, never a boss mine. Each tile SHALL be chosen from the run's seed and the room. The run SHALL report each relic used, followed by the board's events for its reveal or flag.

#### Scenario: Lantern
- **WHEN** the player owning Lantern makes a board's first reveal, and the board still has a hidden tile with no mines around it
- **THEN** after the reveal's events, Lantern is reported used and such a tile is revealed, with its flood fill

#### Scenario: Detector
- **WHEN** the player owning Detector makes a board's first reveal and the board is still in play
- **THEN** after the reveal's events, Detector is reported used and one hidden mine is flagged

#### Scenario: Only on the first reveal
- **WHEN** the player owning Lantern and Detector makes a board's second reveal
- **THEN** neither relic acts

#### Scenario: Same seed, same tiles
- **WHEN** two runs of the same seed with the same relics make the same first reveal in the same room
- **THEN** Lantern and Detector choose the same tiles

#### Scenario: Ordinary boards unchanged
- **WHEN** runs of many seeds owning Detector make the first reveal of an ordinary room
- **THEN** Detector flags the same mine as before boss rooms existed

### Requirement: Difficulty target
In a release build, over 2,000 runs from base seed 0, the solver agent with cautious paths SHALL win between 45% and 55%, the boss included, and the rules agent with random paths SHALL end more than half its runs before the fifth floor. Health SHALL stay at 3 and each floor's board size as it is. The boss room's board SHALL be tuned first; the floor table's mine counts only if the boss alone can't keep the run in the band.

#### Scenario: Strong player
- **WHEN** the solver agent with cautious paths plays 2,000 runs from base seed 0
- **THEN** it wins between 45% and 55% of them

#### Scenario: Weaker player
- **WHEN** the rules agent with random paths plays 2,000 runs from base seed 0
- **THEN** more than half of them end on floors 1 to 4
