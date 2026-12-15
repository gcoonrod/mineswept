## MODIFIED Requirements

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
