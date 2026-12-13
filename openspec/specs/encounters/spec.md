# encounters Specification

## Purpose

Encounter rooms are rooms without a board: entering one clears it and opens a short list of options, of which the player may take one or move on. Rest and treasure are the first kinds; their values are tuning values.

## Requirements

### Requirement: Encounter kinds
An encounter room SHALL be one of these kinds: rest, treasure or event. Each kind SHALL offer a fixed list of options. Rest SHALL offer one option, resting, which heals 2 health up to the maximum. Treasure SHALL offer one option, opening it, which gives 30 gold. An event SHALL offer its own options: see Choice events. The heal and the gold SHALL be tuning values, so they can change without changing these rules.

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
Choosing one of the open encounter's options SHALL be a run action, so a replay reproduces it. Choosing SHALL apply the option and close the encounter; at most one option SHALL be chosen per encounter. Choosing SHALL be refused, changing nothing, when no encounter is open, the option does not exist, or the option cannot be taken: see Option costs and gains. Moving on SHALL close the encounter, leaving its options behind.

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

### Requirement: Option costs and gains
Every encounter option SHALL be a cost and a gain. A cost SHALL be nothing, gold, health or one hint charge; a gain SHALL be gold, healing up to the maximum, hint charges or a relic. Choosing SHALL pay the cost, then apply the gain. An option SHALL be refused, changing nothing, when the run lacks the gold or the hint charge, when its health cost would take the last health, or when its gain would be empty: healing at full health, or no relic left to gain.

#### Scenario: Paying gold
- **WHEN** the player with 30 gold and 2 hint charges chooses an option costing 20 gold for 2 hint charges
- **THEN** the run reports 20 gold spent and 2 hint charges gained, and has 10 gold and 4 hint charges

#### Scenario: Paying health
- **WHEN** the player with 3 of 3 health and 10 gold chooses an option costing 1 health for 45 gold
- **THEN** the run reports 1 health lost and 45 gold gained, and has 2 of 3 health and 55 gold

#### Scenario: Not the last health
- **WHEN** the player with 1 health tries to choose an option costing 1 health
- **THEN** the choice is refused as too hurt, and the encounter stays open

#### Scenario: Not enough gold
- **WHEN** the player with 10 gold tries to choose an option costing 20 gold
- **THEN** the choice is refused as not enough gold, and nothing changes

#### Scenario: No hint charge to give
- **WHEN** the player with no hint charges tries to choose an option costing a hint charge
- **THEN** the choice is refused as no hint charges, and nothing changes

### Requirement: Choice events
An event SHALL be one of a fixed list, each with a name, a line saying who or what it is, and one or two options. The list SHALL start as Shrine (1 health for a relic), Sapper (20 gold for 2 hint charges, or 1 hint charge for 20 gold), Prospector (1 health for 45 gold), Herbalist (15 gold for 2 health, or 1 hint charge for 1 health), Tinker (30 gold for a relic) and Idol (1 health for 2 hint charges). Costs and gains SHALL be tuning values.

#### Scenario: Sapper
- **WHEN** the player enters a Sapper
- **THEN** its options are, in order, 20 gold for 2 hint charges, and 1 hint charge for 20 gold

#### Scenario: Herbalist at full health
- **WHEN** the player at full health enters a Herbalist
- **THEN** both its options are refused as full health

#### Scenario: Walking away
- **WHEN** the player enters a Prospector and moves on without choosing
- **THEN** the run's health and gold are unchanged

### Requirement: One-off events
Each event SHALL appear at most once in a run. Which event each event room holds SHALL be part of the run's map, determined by the run's seed alone, and changing the encounter tuning tables SHALL NOT change which event another floor's event room holds.

#### Scenario: No repeats
- **WHEN** the maps of many seeds are generated
- **THEN** no map holds the same event in two rooms

#### Scenario: Every event appears
- **WHEN** the events of many seeds' maps are counted
- **THEN** each event in the list appears, about equally often

#### Scenario: Tables don't move events
- **WHEN** a map is generated with the encounter chance of one floor set to 0
- **THEN** every other floor's event room holds the same event as with the default tables

### Requirement: Relics from events
An option that gains a relic SHALL name it as soon as the event opens, so the player knows what they would get. The relic SHALL be drawn from the run's seed and the room, among the relics not owned, without moving any other draw. Choosing the option SHALL take that relic, with its effect applying at once.

#### Scenario: Shrine relic
- **WHEN** the player with 3 of 3 health enters a Shrine and offers blood
- **THEN** the run reports 1 health lost and the named relic taken, and owns it

#### Scenario: Same seed, same relic
- **WHEN** two runs with the same seed and the same relics owned enter the same Shrine
- **THEN** both name the same relic

#### Scenario: Every relic owned
- **WHEN** a run that owns every relic enters a Shrine
- **THEN** its option names no relic and is refused
