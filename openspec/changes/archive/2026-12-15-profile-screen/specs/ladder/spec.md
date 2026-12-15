## ADDED Requirements

### Requirement: Ladder words
Each ladder level SHALL have a short line for players saying what it adds: level 0 "No modifiers", 1 "Shop prices +25%", 2 "One more elite on every floor after the first", 3 "10% more mines on floors 4 to 6", 4 "No starting hint charges", 5 "Maximum health 1 lower". The lines SHALL live in the engine-free `run` crate, beside the rules they describe.

#### Scenario: Level words
- **WHEN** the words for level 4 are asked for
- **THEN** they are "No starting hint charges"
