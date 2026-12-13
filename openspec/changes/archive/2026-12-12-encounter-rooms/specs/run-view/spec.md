## ADDED Requirements

### Requirement: Encounter panel
While an encounter is open, the map screen SHALL show an encounter panel titled with the encounter's kind, with one row per option, naming it and what it does. An option that cannot be chosen, such as resting at full health, SHALL be greyed. Clicking an available row SHALL choose that option, after which the panel closes; clicking a greyed row SHALL change nothing and log the refusal. Choosing a room without choosing an option SHALL leave the encounter behind.

#### Scenario: Rest panel
- **WHEN** the player with 1 of 3 health enters a rest
- **THEN** the map screen shows a "Rest" panel with one row to rest, healing 2

#### Scenario: Choosing an option
- **WHEN** the player clicks "Open" in a treasure's panel with 10 gold
- **THEN** the HUD shows 40 gold, and the panel is gone

#### Scenario: Greyed option
- **WHEN** the player at full health enters a rest
- **THEN** the rest row is greyed, and clicking it changes nothing

#### Scenario: No encounter
- **WHEN** the map screen is shown after a room that isn't an encounter
- **THEN** no encounter panel is shown

## MODIFIED Requirements

### Requirement: Map screen
The map screen SHALL show every room of the map, one row per floor with the first floor at the bottom. Rooms the player has neither entered nor scouted SHALL look fogged and identical, unless they are known shops. Each room entered SHALL show its kind, with elites, shops, rests and treasures each drawn distinctly, and its danger number. Each scouted room SHALL look fogged and show its danger number, 0 included. Known shops SHALL be marked as shops. The current room SHALL be marked.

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
- **THEN** it is drawn as a treasure with its danger number, distinct from rests, shops, elites and ordinary rooms, and marked as the current room

### Requirement: Choosing the next room
On the map screen, the rooms reachable from the current room SHALL be highlighted, and highlighted while the pointer is over them. Clicking a reachable room SHALL enter it. A room with a board SHALL then show its board, with every tile hidden. An encounter room SHALL keep the map screen, with the room entered, the next rooms highlighted and the encounter panel open. Clicking any other room SHALL do nothing.

#### Scenario: Enter a room
- **WHEN** the player clicks a highlighted room on the map
- **THEN** that room's board is shown with every tile hidden, and the HUD shows the next floor

#### Scenario: Unreachable room
- **WHEN** the player clicks a fogged room that is not highlighted
- **THEN** the map screen stays as it is

#### Scenario: Enter an encounter room
- **WHEN** the player clicks a highlighted room that is an encounter
- **THEN** the map screen stays, showing the room entered with its kind, the encounter panel, the rooms reachable from it highlighted, and the HUD shows the next floor
