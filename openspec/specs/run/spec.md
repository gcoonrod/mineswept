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
A run SHALL start at its maximum health: 3, lowered by the ladder at level 5; Heart raises both by 1. Each mine revealed SHALL cost 1 health, including each mine revealed by a chord, unless Charm absorbs it, and the run SHALL report the health left. Healing SHALL never go above the maximum. When health reaches 0, the run SHALL be lost.

#### Scenario: Mine costs health
- **WHEN** the player reveals a mine with 3 health left
- **THEN** the run reports the mine hit and 2 health left, and the board goes on

#### Scenario: Last health
- **WHEN** the player reveals a mine with 1 health left
- **THEN** the run reports 0 health left and is lost

#### Scenario: Two mines in one chord
- **WHEN** a chord reveals two mines with 3 health left
- **THEN** the run reports two mine hits and 1 health left

#### Scenario: Maximum
- **WHEN** the player owning Heart has 4 health
- **THEN** healing is refused as full health

### Requirement: Moving on
When the current room's board is won, the room SHALL be cleared; an encounter room, which has no board, SHALL be cleared as soon as it is entered. Once the current room is cleared, the player SHALL be able to move on to a room reachable from it on the next floor, by naming its column. Moving on SHALL close any open shop, relic offer or encounter. Moving on before the room is cleared, or to a room that is not reachable, SHALL be refused. Clearing a room on the last floor SHALL win the run.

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

#### Scenario: Into an encounter room
- **WHEN** the player moves on into an encounter room
- **THEN** the run reports that room entered, with its kind, its danger number and no board, then the room cleared

### Requirement: Finished runs accept no actions
A run that is won or lost SHALL refuse every action, with a reason, and SHALL not change.

#### Scenario: After a lost run
- **WHEN** the player acts after the run is lost
- **THEN** the action is refused and the run is unchanged

### Requirement: Run view
A run SHALL expose a view with its health and maximum health, gold, hint charges and relics owned, the current room's map position and the number of floors, the run's status, the player's view of the map, the current room's board as the player sees it, an open shop's stock and prices, and an open relic offer. The view MUST NOT reveal hidden mines, or the kinds and danger numbers of rooms not entered, except as the fog allows.

#### Scenario: Reading the run
- **WHEN** a frontend reads the view of a run on its second floor with 2 health
- **THEN** it reads floor 2 of the total, the current column, 2 health, the gold earned and the charges left, the fogged map, and the second room's board as the player sees it

#### Scenario: Reading a shop
- **WHEN** a frontend reads the view of a run whose shop room's board was just won
- **THEN** it reads the shop's stock, 2 hint charges, 1 healing and any relic, with their prices

#### Scenario: Reading an offer
- **WHEN** a frontend reads the view of a run whose elite room's board was just won
- **THEN** it reads the relics offered, and the relics owned

### Requirement: Run replay
Replaying a run's seed, its setup and the actions played SHALL reproduce the same events, in the same order, and the same final state, on every supported platform. Replaying without a setup SHALL use the default setup.

#### Scenario: Replay
- **WHEN** a run is played with a list of actions and then replayed from its seed with the same list
- **THEN** both give the same events and end in the same state

#### Scenario: Replay with a setup
- **WHEN** a run created with a non-default setup is played and then replayed from its seed, that setup and the same actions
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
A run SHALL start with the hint charges its loadout gives, 2 for Standard, and none at ladder level 4 and above. Using a hint SHALL be a run action that spends one charge, so a replay reproduces every charge spent. It SHALL be refused, spending nothing, when no charges are left or the current room's board is already won. The hint shown is computed from the player's view of the board, outside the run.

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
A run SHALL start with 0 gold. Clearing a room with a board SHALL earn 18 gold, an elite room included, on every floor including the last. Encounter rooms SHALL earn no room gold; their options may give gold. The run SHALL report each amount earned and the new total.

#### Scenario: Clearing rooms
- **WHEN** a run clears its first room, then an elite on the second floor
- **THEN** it reports 18 gold earned, then 18 more, for a total of 36

#### Scenario: A lost board earns nothing
- **WHEN** the run is lost on a board
- **THEN** its gold stays what it was before that board

#### Scenario: Encounter rooms earn no room gold
- **WHEN** the player owning Purse enters an encounter room and moves on without choosing
- **THEN** no gold is earned

### Requirement: Shops
When a shop room's board is won, its shop SHALL open, after the room's gold is earned. A new shop SHALL stock 2 hint charges at 15 gold each, 1 healing at 20 gold, which restores the run to its maximum health, and sometimes a relic (see Shop relic stock). A purchase SHALL spend the price, apply the item and remove it from the stock. Buying SHALL be refused, changing nothing, in the cases of the Refusals scenario.

#### Scenario: Shop opens
- **WHEN** the player wins the board of a shop room
- **THEN** the room's gold is earned, and then the shop opens with 2 hint charges, 1 healing and, if drawn, one relic

#### Scenario: Buying a hint charge
- **WHEN** the player buys a hint charge in an open shop with 30 gold and 1 charge
- **THEN** the run has 15 gold and 2 charges, and the shop has 1 hint charge left

#### Scenario: Buying healing
- **WHEN** the player buys healing in an open shop with 1 of 3 health and 20 gold
- **THEN** the run has 3 health and 0 gold, and the shop's healing is sold out

#### Scenario: Healing with Heart
- **WHEN** the player owning Heart buys healing with 2 of 4 health
- **THEN** the run has 4 health

#### Scenario: Refusals
- **WHEN** the player tries to buy in a room that isn't a shop, during a shop room's board, a sold-out item, an item that costs more than their gold, or healing at full health
- **THEN** the run refuses it with the reason, and nothing changes

#### Scenario: Leaving the shop
- **WHEN** the player enters the next room after a shop
- **THEN** that shop can no longer be bought from, and the next shop opens with a full stock

#### Scenario: Replay
- **WHEN** a run with purchases is replayed from its seed and actions
- **THEN** it ends in the same state, with the same gold, health, charges and stocks

### Requirement: Relics
A run SHALL hold the relics it has taken, in the order taken, starting with its loadout's relic if it has one, and none otherwise. A relic SHALL be owned at most once, and kept for the rest of the run. The first set has eight relics: Heart, Purse, Satchel and Charm act on run rules; Spyglass and Compass on the map; Lantern and Detector on board setup. Each relic's effect SHALL apply from the moment it is taken.

#### Scenario: A new run has none
- **WHEN** a new run is created with the Standard loadout
- **THEN** it owns no relics

#### Scenario: Taking a relic
- **WHEN** the player takes a relic
- **THEN** the run owns it, after any relics taken before, and no offer or shop can give it again

#### Scenario: Replay
- **WHEN** a run that took relics is replayed from its seed and actions
- **THEN** it owns the same relics in the same order, and ends in the same state

### Requirement: Elite relic offers
When an elite room's board is won and the run goes on, the run SHALL offer up to 3 relics not owned, drawn from the run's seed and the room, after the room's gold is earned. While the offer is open, the player MAY take one offered relic, which closes the offer. Entering the next room SHALL close it. Taking SHALL be refused, changing nothing, with no offer open or for a relic not offered.

#### Scenario: Offer after an elite
- **WHEN** the player wins an elite room's board with no relics
- **THEN** the room's gold is earned, and then 3 different relics are offered

#### Scenario: Same seed, same offer
- **WHEN** two runs of the same seed win the same elite room with the same relics owned
- **THEN** they are offered the same relics

#### Scenario: Taking one
- **WHEN** the player takes one of the offered relics
- **THEN** the run owns it, and the offer is closed

#### Scenario: Refusals
- **WHEN** the player tries to take a relic with no offer open, or one that wasn't offered
- **THEN** the run refuses it with the reason, and nothing changes

#### Scenario: Moving on without one
- **WHEN** the player enters the next room without taking a relic
- **THEN** the offer is closed and no relic is gained

#### Scenario: Few left
- **WHEN** an elite is won with only 2 relics not owned
- **THEN** those 2 are offered, and with none left, no offer is made

### Requirement: Run-rule relics
Heart SHALL raise the maximum and current health by 1 when taken. Purse SHALL add 5 gold to each room's gold. Satchel SHALL add 2 hint charges when taken. Charm SHALL make the first mine revealed on each board cost no health, and the run SHALL report that Charm was used.

#### Scenario: Heart
- **WHEN** the player with 2 of 3 health takes Heart
- **THEN** the run has 3 of 4 health

#### Scenario: Purse
- **WHEN** the player owning Purse clears an ordinary room, then an elite
- **THEN** they earn 15 gold, then 30

#### Scenario: Satchel
- **WHEN** the player with 1 hint charge takes Satchel
- **THEN** they have 3 charges

#### Scenario: Charm
- **WHEN** the player owning Charm reveals two mines on one board, then one on the next
- **THEN** the first costs no health and Charm is reported used, the second costs 1, and the third costs none

### Requirement: Board-setup relics
After a board's first reveal, if the board is still in play, Lantern SHALL reveal one more hidden safe tile, a tile with no mines around it when any is hidden, and Detector SHALL then flag one hidden mine. Each tile SHALL be chosen from the run's seed and the room. The run SHALL report each relic used, followed by the board's events for its reveal or flag.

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

### Requirement: Economy targets
Prices, stock, gold, hint charges and relics SHALL be tuned so that, in a release build, on 2,000 runs from each of base seeds 0, 1 and 2, and with the difficulty target still met: each shop item pays for the fallible agent, the solver's cautious paths beat its random ones, and gold forces the fallible agent to choose. Each scenario SHALL hold for each base seed. The scenarios give the measures.

#### Scenario: Every purchase can pay
- **WHEN** the fallible agent with cautious paths and hints plays the runs once buying an item first whenever it can, and once never buying it, with neither set buying hint charges unless the item is hint charges
- **THEN** buying first clears more floors per run, and divided by that item's purchases per run when bought first, the gain is at least 0.05 floors per purchase for hint charges and the relic, and at least 0.04 for healing

#### Scenario: Scouting still pays
- **WHEN** the solver agent plays the runs with cautious paths, and again with random paths
- **THEN** its cautious win rate is at least 20 points above its random one

#### Scenario: Gold is a real choice
- **WHEN** the fallible agent with cautious paths and hints plays the runs
- **THEN** at least 60% of its shop visits buy something, and at least 50% leave wanting

#### Scenario: Every base seed
- **WHEN** the economy targets are checked
- **THEN** they are measured separately on base seeds 0, 1 and 2, and a target missed on any one of them is a failure

### Requirement: Shop relic stock
A new shop SHALL stock one relic, at 30 gold, with a chance of 50% on each of floors 2 to 5, chosen among the relics not owned; with none left, it stocks none. Whether a shop has a relic, and which, SHALL be drawn from the run's seed and the room, and SHALL NOT depend on where elites are. Buying it SHALL give the relic.

#### Scenario: Buying a relic
- **WHEN** the player with 40 gold buys the relic in a shop that has one
- **THEN** the run has 10 gold and owns the relic, and the shop's relic is sold out

#### Scenario: Relics as often on every floor
- **WHEN** the shops of many seeds are opened with no relics owned
- **THEN** about 50% of the shops on each of floors 2 to 5 stock a relic

#### Scenario: Same seed, same shop
- **WHEN** two runs of the same seed open the same shop with the same relics owned
- **THEN** both shops stock the same relic, or both none

### Requirement: Encounter view
The run view SHALL say whether the current room has a board, and SHALL expose the open encounter, if any: its kind, and its options with whether each can be chosen now. In a room without a board, the view SHALL give no board.

#### Scenario: Reading an encounter
- **WHEN** a frontend reads the view of a run that just entered a rest with full health
- **THEN** it reads no board, and an open rest whose one option, resting, cannot be chosen

### Requirement: Puzzle view
In a puzzle room, the run view SHALL give the puzzle's board as the current board, and SHALL expose the open puzzle: its reward, the relic a relic reward names, and, once answered, whether it was solved. No encounter SHALL be open in a puzzle room.

#### Scenario: Reading a puzzle
- **WHEN** a frontend reads the view of a run that just entered a puzzle
- **THEN** it reads a board in progress with covered tiles, a puzzle with its reward and no answer yet, and no open encounter

#### Scenario: Reading an answered puzzle
- **WHEN** a frontend reads the view after the puzzle is solved
- **THEN** the puzzle is shown as solved, the answered tile is revealed on its board, and the room is cleared

### Requirement: Run setup
A run SHALL be created from a seed and a setup: a relic pool, an event pool, a loadout and a ladder level (see the ladder capability). The default setup SHALL have every relic, every event, the Standard loadout and level 0, and a run created from a seed alone SHALL be the run with the default setup, identical in its map, boards, draws and events to a run created before setups existed. The run view SHALL show the run's setup.

#### Scenario: Default setup
- **WHEN** a run is created from a seed alone, and another from the same seed and the default setup
- **THEN** both runs are equal, and every existing pinned seed gives the same map, boards and events as before

#### Scenario: Setup shown
- **WHEN** a run is created with the Scout loadout and a relic pool of four relics
- **THEN** its view shows that loadout and that pool

#### Scenario: Level shown
- **WHEN** a run is created at level 2
- **THEN** its view shows level 2

### Requirement: Relic pools
Elite offers, shop relic stock, event relic gains and puzzle relic rewards SHALL draw only from relics that are both in the run's relic pool and not owned. With the full pool, every draw SHALL be the same as before pools existed. Whether a shop stocks a relic SHALL still be drawn first, as before, and a shop that would stock one SHALL stock none when no pooled relic is left.

#### Scenario: Only pooled relics
- **WHEN** many runs with a relic pool of Heart, Purse, Satchel and Charm are played through their elites, shops, events and puzzles
- **THEN** no relic outside those four is ever offered, stocked or named

#### Scenario: Pool used up
- **WHEN** every relic in a run's pool is owned and the run wins an elite's board
- **THEN** the offer is empty, as when every relic is owned

#### Scenario: Full pool unchanged
- **WHEN** a seed's run is played with the full relic pool
- **THEN** its offers, shop stock and named relics are the same as with no setup

### Requirement: Loadouts
A run SHALL start as its loadout says. Standard SHALL start with 3 health, 2 hint charges, no gold and no relics. Scout SHALL start owning Compass, with no hint charges. Hoarder SHALL start with 60 gold and no hint charges. Every loadout SHALL start with full health. A loadout's starting relic SHALL be owned whatever the relic pool holds, SHALL act from the start, and SHALL never be offered, stocked or named.

#### Scenario: Scout
- **WHEN** a run is created with the Scout loadout
- **THEN** it owns Compass, has 0 hint charges, and from its first room already sees shops three floors ahead

#### Scenario: Hoarder
- **WHEN** a run is created with the Hoarder loadout
- **THEN** it has 60 gold, 0 hint charges, 3 health and a maximum health of 3

#### Scenario: Starting relic outside the pool
- **WHEN** a Scout run has a relic pool without Compass
- **THEN** it still owns Compass from the start

### Requirement: Loadout balance
Loadouts SHALL be sidegrades: with the solver agent and the cautious path policy over 2,000 runs from base seed 0, each loadout's win rate SHALL be within 5 percentage points of Standard's. Only a loadout's own values SHALL be tuned to keep it in that band.

#### Scenario: Loadouts measured
- **WHEN** the loadout balance check runs
- **THEN** Scout's and Hoarder's win rates are each within 5 points of Standard's
