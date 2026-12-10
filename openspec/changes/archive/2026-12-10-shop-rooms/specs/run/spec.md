## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Run view
A run SHALL expose a view with its health, gold and hint charges, the current room's map position and the number of floors, the run's status, the player's view of the map, the current room's board as the player sees it, and, while a shop is open, its stock and prices. The view MUST NOT reveal hidden mines, or the kinds and danger numbers of rooms not entered, except as the fog allows.

#### Scenario: Reading the run
- **WHEN** a frontend reads the view of a run on its second floor with 2 health
- **THEN** it reads floor 2 of the total, the current column, 2 health, the gold earned and the charges left, the fogged map, and the second room's board as the player sees it

#### Scenario: Reading a shop
- **WHEN** a frontend reads the view of a run whose shop room's board was just won
- **THEN** it reads the shop's stock, 2 hint charges and 1 healing, with their prices
