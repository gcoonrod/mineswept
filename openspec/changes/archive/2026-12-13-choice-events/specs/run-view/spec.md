## MODIFIED Requirements

### Requirement: Map screen
The map screen SHALL show every room of the map, one row per floor with the first floor at the bottom. Rooms the player has neither entered nor scouted SHALL look fogged and identical, unless they are known shops. Each room entered SHALL show its kind, with elites, shops, rests, treasures and events each drawn distinctly, and its danger number. Each scouted room SHALL look fogged and show its danger number, 0 included. Known shops SHALL be marked as shops. The current room SHALL be marked.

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

#### Scenario: Entered encounter
- **WHEN** the player enters a treasure room
- **THEN** it is drawn as a treasure with its danger number, distinct from rests, events, shops, elites and ordinary rooms, and marked as the current room

#### Scenario: Entered event
- **WHEN** the player enters an event room
- **THEN** it is drawn as an event with its danger number, distinct from rests, treasures, shops, elites and ordinary rooms

## ADDED Requirements

### Requirement: Event panel
For an open event, the encounter panel SHALL be titled with the event's name, with the line saying who or what it is. Each option row SHALL name the option, its cost and its gain, and name a relic gain's relic with its effect. Options that cannot be chosen SHALL be greyed, as for every encounter.

#### Scenario: Event panel
- **WHEN** the player with 10 gold and 2 hint charges enters a Sapper
- **THEN** the panel is titled "Sapper" with its line, and shows two rows: buying lessons for 20 gold, greyed, and selling notes for 1 hint charge, gaining 20 gold

#### Scenario: Relic named
- **WHEN** the player at full health enters a Shrine
- **THEN** its row shows the cost of 1 health and names the relic to be gained, with its effect
