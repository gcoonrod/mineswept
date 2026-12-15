# unlocks Specification

## Purpose

What a new profile may play with, and how milestones earned by recording runs unlock the rest of the relics, events and loadouts for good.

## Requirements

### Requirement: Fresh content
A new profile SHALL have the relics Heart, Purse, Satchel and Charm, the events Herbalist, Prospector and Tinker, and the Standard loadout. Every other relic, event and loadout SHALL be locked until a milestone unlocks it.

#### Scenario: New profile's content
- **WHEN** a profile is created
- **THEN** its relic pool is Heart, Purse, Satchel and Charm, its event pool is Herbalist, Prospector and Tinker, and its only loadout is Standard

### Requirement: Milestones
There SHALL be these seven milestones, each met as follows:

| Milestone | Met by |
|---|---|
| Floor 3 | a run reaching floor 3 |
| Floor 5 | a run reaching floor 5 |
| Two elites | a run clearing 2 elite boards |
| Three puzzles | the profile's puzzles solved, over all runs, reaching 3 |
| Three relics | a run ending with 3 relics owned |
| Hoard | a won or lost run ending with 100 gold or more |
| Win | a won run |

#### Scenario: Hoard needs an ending
- **WHEN** an abandoned run ending with 150 gold is recorded
- **THEN** Hoard is not earned

#### Scenario: Puzzles across runs
- **WHEN** a profile with 2 puzzles solved records a run solving 1 more
- **THEN** it earns Three puzzles

### Requirement: Earning milestones
A profile SHALL earn a milestone once, when a run meeting it is recorded, and keep it for good, at any ladder level and with any loadout. Recording a run SHALL report the milestones it newly earned, in the order of the milestones.

#### Scenario: First milestone
- **WHEN** a new profile records a lost run that reached floor 3
- **THEN** it earns Floor 3, and recording reports Floor 3 as newly earned

#### Scenario: Earned once
- **WHEN** a profile that has Floor 3 records another run reaching floor 4
- **THEN** recording reports no newly earned milestone

#### Scenario: Several at once
- **WHEN** a new profile records a won run that cleared 2 elites and ended with 3 relics and 120 gold
- **THEN** recording reports Floor 3, Floor 5, Two elites, Three relics, Hoard and Win, in that order

### Requirement: Unlocks
Each milestone SHALL unlock, for good, exactly this content:

| Milestone | Unlocks |
|---|---|
| Floor 3 | Spyglass |
| Floor 5 | Compass and the Scout loadout |
| Two elites | Detector |
| Three puzzles | Sapper |
| Three relics | Shrine |
| Hoard | Idol and the Hoarder loadout |
| Win | Lantern |

Every relic, event and loadout SHALL be either fresh content or unlocked by exactly one milestone.

#### Scenario: Unlocked relic
- **WHEN** a profile earns Floor 3
- **THEN** its relic pool holds Spyglass as well as the fresh relics

#### Scenario: Everything unlocked
- **WHEN** a profile has earned every milestone
- **THEN** its pools hold every relic and every event, and every loadout is unlocked

### Requirement: Setups from a profile
A profile SHALL give the run setup for a loadout it has unlocked at a ladder level it has opened (see the ladder capability): its unlocked relic and event pools with that loadout and level. It SHALL refuse a loadout it hasn't unlocked, or a level it hasn't opened, naming which. A loadout's starting relic SHALL be owned whether or not the profile's relic pool holds it.

#### Scenario: Fresh setup
- **WHEN** a new profile is asked for the Standard setup at level 0
- **THEN** the setup has the fresh relic and event pools, the Standard loadout and level 0

#### Scenario: Locked loadout
- **WHEN** a profile without Floor 5 is asked for the Scout setup at level 0
- **THEN** it refuses, naming the loadout as locked

#### Scenario: Fully unlocked setup
- **WHEN** a profile with every milestone is asked for the Standard setup at level 0
- **THEN** the setup is the default setup

#### Scenario: Locked level
- **WHEN** a profile that has never won is asked for the Standard setup at level 1
- **THEN** it refuses, naming level 1 as locked
