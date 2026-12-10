# Spec Delta

## MODIFIED Requirements

### Requirement: Map screen
The map screen SHALL show every room of the map, one row per floor with the first floor at the bottom. Rooms the player has neither entered nor scouted SHALL look fogged and identical. Each room entered SHALL show its kind, with elites drawn distinctly, and its danger number. Each scouted room SHALL look fogged and show its danger number, 0 included, drawn so it cannot be taken for an entered room. The current room SHALL be marked.

#### Scenario: Fog
- **WHEN** the map screen is first shown in a run
- **THEN** only the starting room shows a kind and a danger number, the room on its scout side shows only its danger number, and every other room is drawn as fogged, whether or not it is an elite

#### Scenario: Entered rooms
- **WHEN** the map screen is shown after entering an elite room on the second floor and clearing it
- **THEN** that room is drawn as an elite with its danger number, and it is marked as the current room

#### Scenario: Scouted zero
- **WHEN** a scouted room has danger number 0
- **THEN** it shows "0", while a fogged room shows no number
