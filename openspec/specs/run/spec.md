# run Specification

## Purpose

A run is a seeded descent through rooms, played as one game: a path across a fogged dungeon map, one board room per floor, growing harder with depth, with health that mines take away. A run is won by clearing its last room and lost when its health runs out. Like a single board, a run is reproducible from its seed and the actions played.

## Requirements

### Requirement: Run structure
A run SHALL be a path across its map, visiting one room on each floor, in order. Each floor's ordinary board SHALL be at least as large and as dense in mines as the floor before it. The run SHALL start in the middle room of the first floor, with every board not yet started.

#### Scenario: New run
- **WHEN** a run is created from a seed
- **THEN** it is in progress, in column 2 of the first floor, with full health and that room's board not yet started

#### Scenario: Harder with depth
- **WHEN** the floors' ordinary boards are listed
- **THEN** no floor's board has fewer tiles or a lower share of mines than the floor before it

### Requirement: Room boards from the seed
Each room's board SHALL be determined by the run's seed and the room's map position alone. Two runs with the same seed SHALL have the same board in the same room, whatever path led there and whatever actions were played.

#### Scenario: Same seed, same boards
- **WHEN** two runs are created with the same seed, played differently through their first room, and both move to the same room on the second floor
- **THEN** that room has the same board in both, with the same mines once started

#### Scenario: Board independent of path
- **WHEN** two runs with the same seed reach the same room on the third floor by different paths
- **THEN** that room has the same board in both

#### Scenario: Different seeds
- **WHEN** two runs are created with different seeds
- **THEN** their first rooms' boards are seeded differently

### Requirement: Playing a room
Board actions in a run SHALL be applied to the current room's board, and SHALL produce that board's events. Run boards SHALL survive mine hits.

#### Scenario: Reveal in a run
- **WHEN** the player reveals a tile in the current room
- **THEN** the run reports the board's events for that reveal

#### Scenario: Refused board action
- **WHEN** a board action is refused by the board, such as revealing a flagged tile
- **THEN** the run refuses it with the board's reason, and nothing changes

### Requirement: Health
A run SHALL start with 3 health. Each mine revealed SHALL cost 1 health, including each mine revealed by a chord, and the run SHALL report the health left. When health reaches 0, the run SHALL be lost.

#### Scenario: Mine costs health
- **WHEN** the player reveals a mine with 3 health left
- **THEN** the run reports the mine hit and 2 health left, and the board goes on

#### Scenario: Last health
- **WHEN** the player reveals a mine with 1 health left
- **THEN** the run reports 0 health left and is lost

#### Scenario: Two mines in one chord
- **WHEN** a chord reveals two mines with 3 health left
- **THEN** the run reports two mine hits and 1 health left

### Requirement: Moving on
When the current room's board is won, the room SHALL be cleared, and the player SHALL be able to move on to a room reachable from it on the next floor, by naming its column. Moving on before the room is cleared, or to a room that is not reachable, SHALL be refused. Clearing a room on the last floor SHALL win the run.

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
- **WHEN** the player wins the board of a room on the last floor
- **THEN** the run reports the room cleared and the run won

### Requirement: Finished runs accept no actions
A run that is won or lost SHALL refuse every action, with a reason, and SHALL not change.

#### Scenario: After a lost run
- **WHEN** the player acts after the run is lost
- **THEN** the action is refused and the run is unchanged

### Requirement: Run view
A run SHALL expose a view with its health, gold and hint charges, the current room's map position and the number of floors, the run's status, the player's view of the map, the current room's board as the player sees it, and, while a shop is open, its stock and prices. The view MUST NOT reveal hidden mines, or the kinds and danger numbers of rooms not entered, except as the fog allows.

#### Scenario: Reading the run
- **WHEN** a frontend reads the view of a run on its second floor with 2 health
- **THEN** it reads floor 2 of the total, the current column, 2 health, the gold earned and the charges left, the fogged map, and the second room's board as the player sees it

#### Scenario: Reading a shop
- **WHEN** a frontend reads the view of a run whose shop room's board was just won
- **THEN** it reads the shop's stock, 2 hint charges and 1 healing, with their prices

### Requirement: Run replay
Replaying a run's seed and the actions played SHALL reproduce the same events, in the same order, and the same final state, on every supported platform.

#### Scenario: Replay
- **WHEN** a run is played with a list of actions and then replayed from its seed with the same list
- **THEN** both give the same events and end in the same state

### Requirement: Difficulty target
The floor table and the elite boards SHALL be tuned so that, in a release build, the simulator's solver agent with the cautious path policy wins between 45% and 55% of 2,000 runs from base seed 0, and the rules agent with the random path policy ends more than half of its runs before the fifth floor. Health SHALL stay at 3, and each floor's board size SHALL stay as it was before tuning.

#### Scenario: Strong player
- **WHEN** the solver agent with cautious paths plays 2,000 runs from base seed 0
- **THEN** it wins between 45% and 55% of them

#### Scenario: Weaker player
- **WHEN** the rules agent with random paths plays 2,000 runs from base seed 0
- **THEN** more than half of them end on floors 1 to 4

### Requirement: Hint charges
A run SHALL start with 2 hint charges. Using a hint SHALL be a run action that spends one charge, so a replay reproduces every charge spent. It SHALL be refused, spending nothing, when no charges are left or the current room's board is already won. The hint shown is computed from the player's view of the board, outside the run.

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
A run SHALL start with 0 gold. Clearing an ordinary room SHALL earn 10 gold, and clearing an elite room 25, the last floor included. The run SHALL report each amount earned and the new total.

#### Scenario: Clearing rooms
- **WHEN** a run clears its first room, then an elite on the second floor
- **THEN** it reports 10 gold earned, then 25 more, for a total of 35

#### Scenario: A lost board earns nothing
- **WHEN** the run is lost on a board
- **THEN** its gold stays what it was before that board

### Requirement: Shops
When a shop room's board is won, its shop SHALL open, after the room's gold is earned. A new shop SHALL stock 2 hint charges at 15 gold each and 1 healing at 25 gold, which restores 1 health. A purchase SHALL spend the price, apply the item, and remove it from the stock. Buying SHALL be refused, changing nothing, when the current room is not a shop, its board is not won, the item is sold out, the gold is short, or healing is bought at full health.

#### Scenario: Shop opens
- **WHEN** the player wins the board of a shop room
- **THEN** the room's gold is earned, and then the shop opens with 2 hint charges and 1 healing

#### Scenario: Buying a hint charge
- **WHEN** the player buys a hint charge in an open shop with 30 gold and 1 charge
- **THEN** the run has 15 gold and 2 charges, and the shop has 1 hint charge left

#### Scenario: Buying healing
- **WHEN** the player buys healing in an open shop with 2 health and 25 gold
- **THEN** the run has 3 health and 0 gold, and the shop's healing is sold out

#### Scenario: Refusals
- **WHEN** the player tries to buy in a room that isn't a shop, during a shop room's board, a sold-out item, an item that costs more than their gold, or healing at full health
- **THEN** the run refuses it with the reason, and nothing changes

#### Scenario: Leaving the shop
- **WHEN** the player enters the next room after a shop
- **THEN** that shop can no longer be bought from, and the next shop opens with a full stock

#### Scenario: Replay
- **WHEN** a run with purchases is replayed from its seed and actions
- **THEN** it ends in the same state, with the same gold, health, charges and stocks
