## ADDED Requirements

### Requirement: Shop panel
While a shop is open, the map screen SHALL show a shop panel listing each item, its price and the stock left. Clicking an item SHALL buy it. An item the player can't buy, being sold out, too dear, or healing at full health, SHALL be drawn as unavailable, and clicking it SHALL change nothing. The HUD SHALL show the gold, health and charges after each purchase.

#### Scenario: Shop after a board
- **WHEN** the player wins a shop room's board
- **THEN** the map screen shows the shop panel with 2 hint charges at 15 gold and 1 healing at 25 gold

#### Scenario: Buying
- **WHEN** the player with 35 gold clicks the hint charge item
- **THEN** the HUD shows 20 gold and one more hint charge, and the panel shows 1 hint charge left

#### Scenario: Unavailable item
- **WHEN** the player at full health looks at the healing item
- **THEN** it is drawn as unavailable, and clicking it changes nothing

#### Scenario: No shop
- **WHEN** the map screen is shown after a room that isn't a shop
- **THEN** no shop panel is shown

## MODIFIED Requirements

### Requirement: Map screen
The map screen SHALL show every room of the map, one row per floor with the first floor at the bottom. Rooms the player has neither entered nor scouted SHALL look fogged and identical, unless they are known shops. Each room entered SHALL show its kind, with elites and shops drawn distinctly, and its danger number. Each scouted room SHALL look fogged and show its danger number, 0 included. Known shops SHALL be marked as shops. The current room SHALL be marked.

#### Scenario: Fog
- **WHEN** the map screen is first shown in a run
- **THEN** only the starting room shows a kind and a danger number, the room on its scout side shows only its danger number, the shops in sight are marked, and every other room is drawn as fogged, whether or not it is an elite

#### Scenario: Entered rooms
- **WHEN** the map screen is shown after entering an elite room on the second floor and clearing it
- **THEN** that room is drawn as an elite with its danger number, and it is marked as the current room

#### Scenario: Scouted zero
- **WHEN** a scouted room has danger number 0
- **THEN** it shows "0", while a fogged room shows no number

#### Scenario: Known shop
- **WHEN** a shop is known but not entered
- **THEN** it is drawn fogged with a shop mark, and with its danger number only if it is scouted
