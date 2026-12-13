# encounters Specification

## Purpose

Encounter rooms are rooms without a board: entering one clears it and opens a short list of options, of which the player may take one or move on. Rest and treasure are the first kinds; their values are tuning values.

## Requirements

### Requirement: Encounter kinds
An encounter room SHALL be one of these kinds: rest or treasure. Each kind SHALL offer a fixed list of options. Rest SHALL offer one option, resting, which heals 2 health up to the maximum. Treasure SHALL offer one option, opening it, which gives 30 gold. The heal and the gold SHALL be tuning values, so they can change without changing these rules.

#### Scenario: Rest
- **WHEN** the player with 1 of 3 health enters a rest and rests
- **THEN** the run has 3 of 3 health

#### Scenario: Rest heals up to the maximum
- **WHEN** the player with 2 of 3 health enters a rest and rests
- **THEN** the run has 3 of 3 health

#### Scenario: Treasure
- **WHEN** the player with 10 gold enters a treasure and opens it
- **THEN** the run reports 30 gold gained and has 40 gold

### Requirement: Rooms without a board
An encounter room SHALL have no board. It SHALL be cleared as soon as it is entered, and the player SHALL be able to move on from it at once. Board actions and hints SHALL be refused in it with a reason, changing nothing.

#### Scenario: Entering an encounter room
- **WHEN** the player enters an encounter room
- **THEN** the run reports the room entered, with its kind and danger number and no board, then the room cleared, and the encounter's options are open

#### Scenario: No board to play
- **WHEN** the player tries to reveal a tile or use a hint in an encounter room
- **THEN** the action is refused and nothing changes

#### Scenario: Moving straight on
- **WHEN** the player enters an encounter room and then moves on to a reachable room
- **THEN** the run enters that room

### Requirement: Choosing an option
Choosing one of the open encounter's options SHALL be a run action, so a replay reproduces it. Choosing SHALL apply the option and close the encounter; at most one option SHALL be chosen per encounter. Choosing SHALL be refused, changing nothing, when no encounter is open, the option does not exist, or the option cannot be taken, such as resting at full health. Moving on SHALL close the encounter, leaving its options behind.

#### Scenario: One choice per encounter
- **WHEN** the player opens a treasure and then tries to choose again
- **THEN** the second choice is refused because no encounter is open

#### Scenario: Resting at full health
- **WHEN** the player at full health tries to rest
- **THEN** the choice is refused as full health, and the rest stays open

#### Scenario: Leaving an encounter behind
- **WHEN** the player enters a treasure and moves on without opening it
- **THEN** the run's gold is unchanged, and no encounter is open in the next room

#### Scenario: No encounter
- **WHEN** the player tries to choose an option in a board room
- **THEN** the choice is refused and nothing changes

### Requirement: Encounters from the seed
Which rooms are encounters, and of which kind, SHALL be part of the run's map, determined by the run's seed alone. Two runs with the same seed SHALL meet the same encounters in the same rooms, however they are played.

#### Scenario: Same seed, same encounters
- **WHEN** two runs with the same seed enter the same encounter room by different paths
- **THEN** it is the same kind in both, with the same options
