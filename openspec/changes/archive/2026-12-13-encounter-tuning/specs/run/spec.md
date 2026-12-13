## MODIFIED Requirements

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
