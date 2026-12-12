## MODIFIED Requirements

### Requirement: Run HUD
While a run is played, the HUD SHALL show the current floor and the number of floors, the health left out of the maximum, the gold, the hint charges left, the relics owned, whether the current room is an elite, and the run's seed, kept up to date as the run is played.

#### Scenario: Floor and health
- **WHEN** the player is in a room on the second floor with 2 health
- **THEN** the HUD shows floor 2 of 6 and 2 health

#### Scenario: Elite room
- **WHEN** the player enters an elite room
- **THEN** the HUD says the room is an elite

#### Scenario: Gold and charges
- **WHEN** the player clears the first room without using a hint
- **THEN** the HUD shows 18 gold and 2 hint charges

#### Scenario: Relics and maximum health
- **WHEN** the player owns Heart and Lantern with 4 health
- **THEN** the HUD shows 4 of 4 health and lists Heart and Lantern

### Requirement: Shop panel
While a shop is open, the map screen SHALL show a shop panel listing each item, its price and the stock left, a relic row naming the relic and its effect when the shop has one. Clicking an item SHALL buy it. An item the player can't buy, being sold out, too dear, or healing at full health, SHALL be drawn as unavailable, and clicking it SHALL change nothing. The HUD SHALL show the gold, health, charges and relics after each purchase.

#### Scenario: Shop after a board
- **WHEN** the player wins a shop room's board
- **THEN** the map screen shows the shop panel with 2 hint charges at 15 gold, 1 healing at 20 gold, and its relic at 30 gold if it has one

#### Scenario: Buying
- **WHEN** the player with 35 gold clicks the hint charge item
- **THEN** the HUD shows 20 gold and one more hint charge, and the panel shows 1 hint charge left

#### Scenario: Unavailable item
- **WHEN** the player at full health looks at the healing item
- **THEN** it is drawn as unavailable, and clicking it changes nothing

#### Scenario: No shop
- **WHEN** the map screen is shown after a room that isn't a shop
- **THEN** no shop panel is shown

#### Scenario: Buying a relic
- **WHEN** the player with 30 gold clicks the shop's relic
- **THEN** the HUD shows 0 gold and lists the relic, and the panel shows the relic sold
