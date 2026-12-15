# ladder Specification

## Purpose

Levels of difficulty above the game as it is: what each ladder level adds, how levels stack, which levels a profile has opened, and how much harder each level plays.

## Requirements

### Requirement: Ladder levels
A run SHALL be played at a ladder level from 0 to 5, given by its setup. Level 0 SHALL add nothing. Each level above 0 SHALL add one modifier, and a run SHALL have the modifiers of its level and of every level below it:

| Level | Adds |
|---|---|
| 1 | shop prices 25% higher, rounded up |
| 2 | one more elite room on every floor after the first |
| 3 | 10% more mines, rounded up, on the ordinary boards of floors 4 to 6 |
| 4 | no starting hint charges |
| 5 | maximum health 1 lower |

#### Scenario: Level 0 unchanged
- **WHEN** a run is created from a seed at level 0
- **THEN** it is identical to the run created from that seed and the same setup before levels existed

#### Scenario: Levels stack
- **WHEN** a Standard run is created at level 5
- **THEN** it starts with 2 health and maximum health 2, no hint charges, every floor after the first has 2 or 3 elites, floor 4's ordinary board has 57 mines, and a hint charge costs 19 gold

### Requirement: Ladder health and hints
At level 4 and above, every loadout SHALL start with no hint charges. At level 5, the maximum health SHALL be 2, and 3 with Heart, and a run SHALL start at its maximum.

#### Scenario: Level 4 hints
- **WHEN** a Standard run is created at level 4
- **THEN** it has 0 hint charges, and at level 3 it has 2

#### Scenario: Level 5 health
- **WHEN** a run at level 5 takes Heart
- **THEN** its maximum health is 3, and healing restores it to 3

### Requirement: Ladder maps and boards
At level 2 and above, every floor after the first SHALL have 2 or 3 elite rooms instead of 1 or 2. At level 3 and above, the ordinary boards of floors 4, 5 and 6 SHALL have 57, 63 and 119 mines instead of 51, 57 and 108, and their elite boards SHALL be derived from them as at level 0.

#### Scenario: Level 3 elite board
- **WHEN** a run at level 3 enters an elite room on floor 4
- **THEN** its board is 16 by 16 with 85 mines

### Requirement: Ladder prices
At level 1 and above, a hint charge SHALL cost 19 gold, healing 25 and a relic 38 instead of 15, 20 and 30. The run view SHALL give each shop item's price at the run's level, and a purchase SHALL spend that price.

#### Scenario: Level 1 prices
- **WHEN** a run at level 1 opens a shop
- **THEN** the run view gives prices of 19 for a hint charge, 25 for healing and 38 for a relic, and buying a hint charge spends 19 gold

#### Scenario: Level 0 prices
- **WHEN** a run at level 0 opens a shop
- **THEN** the run view gives prices of 15, 20 and 30

### Requirement: Levels unlocked
Level 0 SHALL always be open. A profile SHALL open level N + 1, up to 5, once it records a won run at level N. The highest level open SHALL follow from the profile's records alone.

#### Scenario: New profile
- **WHEN** a new profile is asked for its highest open level
- **THEN** it is 0

#### Scenario: Win opens the next level
- **WHEN** a profile records a won run at level 0, then a won run at level 1
- **THEN** its highest open level is 1 after the first and 2 after the second

#### Scenario: Losses open nothing
- **WHEN** a profile records lost and abandoned runs at level 0
- **THEN** its highest open level stays 0

#### Scenario: Top of the ladder
- **WHEN** a profile records a won run at level 5
- **THEN** its highest open level stays 5

### Requirement: Ladder difficulty
With the solver agent and the cautious path policy over 2,000 runs from base seed 0 at each level, no level's win rate SHALL be above the level below it's, levels 1, 2, 3 and 5 SHALL each win less often than the level below, and level 5 SHALL win at least 5% of runs. Level 4 is exempt from winning less: the solver never spends hint charges, so it can't measure their loss. An ignored release test SHALL check this.

#### Scenario: Ladder measured
- **WHEN** the ladder difficulty check runs
- **THEN** the win rates never rise from one level to the next, fall at levels 1, 2, 3 and 5, and level 5 wins at least 5% of runs

### Requirement: Ladder words
Each ladder level SHALL have a short line for players saying what it adds: level 0 "No modifiers", 1 "Shop prices +25%", 2 "One more elite on every floor after the first", 3 "10% more mines on floors 4 to 6", 4 "No starting hint charges", 5 "Maximum health 1 lower". The lines SHALL live in the engine-free `run` crate, beside the rules they describe.

#### Scenario: Level words
- **WHEN** the words for level 4 are asked for
- **THEN** they are "No starting hint charges"
