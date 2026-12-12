## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Shops
When a shop room's board is won, its shop SHALL open, after the room's gold is earned. A new shop SHALL stock 2 hint charges at 15 gold each, 1 healing at 20 gold, which restores 1 health, and sometimes a relic (see Shop relic stock). A purchase SHALL spend the price, apply the item, and remove it from the stock. Buying SHALL be refused, changing nothing, when the room is not a shop, its board is not won, the item is sold out, the gold is short, or healing is bought at full health.

#### Scenario: Shop opens
- **WHEN** the player wins the board of a shop room
- **THEN** the room's gold is earned, and then the shop opens with 2 hint charges, 1 healing and, if drawn, one relic

#### Scenario: Buying a hint charge
- **WHEN** the player buys a hint charge in an open shop with 30 gold and 1 charge
- **THEN** the run has 15 gold and 2 charges, and the shop has 1 hint charge left

#### Scenario: Buying healing
- **WHEN** the player buys healing in an open shop with 2 health and 20 gold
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

### Requirement: Economy targets
Prices, stock, gold, hint charges and relics SHALL be tuned so that, in a release build, on 2,000 runs from each of base seeds 0, 1 and 2, and with the difficulty target still met: each shop item pays for the fallible agent, the solver's cautious paths beat its random ones, and gold forces the fallible agent to choose. Each scenario SHALL hold for each base seed. The scenarios give the measures.

#### Scenario: Every purchase can pay
- **WHEN** the fallible agent with cautious paths and hints plays the runs, once buying everything and once skipping hint charges, healing or the relic
- **THEN** buying everything clears more floors per run than each run that skips an item, and divided by that item's purchases per run, the gain is at least 0.05 floors per purchase

#### Scenario: Scouting still pays
- **WHEN** the solver agent plays the runs with cautious paths, and again with random paths
- **THEN** its cautious win rate is at least 20 points above its random one

#### Scenario: Gold is a real choice
- **WHEN** the fallible agent with cautious paths and hints plays the runs
- **THEN** at least 60% of its shop visits buy something, and at least 50% leave wanting

#### Scenario: Every base seed
- **WHEN** the economy targets are checked
- **THEN** they are measured separately on base seeds 0, 1 and 2, and a target missed on any one of them is a failure

## REMOVED Requirements

### Requirement: Shop relics
**Reason**: Replaced by "Shop relic stock". Shops now stock a relic with the same chance on every floor, so its "Deeper shops have relics more often" scenario no longer holds.
**Migration**: Everything else carries over unchanged to "Shop relic stock": the price, the draw among relics not owned, and the draw from the seed and the room.
