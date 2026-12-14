## MODIFIED Requirements

### Requirement: Run replay
Replaying a run's seed, its setup and the actions played SHALL reproduce the same events, in the same order, and the same final state, on every supported platform. Replaying without a setup SHALL use the default setup.

#### Scenario: Replay
- **WHEN** a run is played with a list of actions and then replayed from its seed with the same list
- **THEN** both give the same events and end in the same state

#### Scenario: Replay with a setup
- **WHEN** a run created with a non-default setup is played and then replayed from its seed, that setup and the same actions
- **THEN** both give the same events and end in the same state

### Requirement: Relics
A run SHALL hold the relics it has taken, in the order taken, starting with its loadout's relic if it has one, and none otherwise. A relic SHALL be owned at most once, and kept for the rest of the run. The first set has eight relics: Heart, Purse, Satchel and Charm act on run rules; Spyglass and Compass on the map; Lantern and Detector on board setup. Each relic's effect SHALL apply from the moment it is taken.

#### Scenario: A new run has none
- **WHEN** a new run is created with the Standard loadout
- **THEN** it owns no relics

#### Scenario: Taking a relic
- **WHEN** the player takes a relic
- **THEN** the run owns it, after any relics taken before, and no offer or shop can give it again

#### Scenario: Replay
- **WHEN** a run that took relics is replayed from its seed and actions
- **THEN** it owns the same relics in the same order, and ends in the same state

## ADDED Requirements

### Requirement: Run setup
A run SHALL be created from a seed and a setup: a relic pool, an event pool and a loadout. The default setup SHALL have every relic, every event and the Standard loadout, and a run created from a seed alone SHALL be the run with the default setup, identical in its map, boards, draws and events to a run created before setups existed. The run view SHALL show the run's setup.

#### Scenario: Default setup
- **WHEN** a run is created from a seed alone, and another from the same seed and the default setup
- **THEN** both runs are equal, and every existing pinned seed gives the same map, boards and events as before

#### Scenario: Setup shown
- **WHEN** a run is created with the Scout loadout and a relic pool of four relics
- **THEN** its view shows that loadout and that pool

### Requirement: Relic pools
Elite offers, shop relic stock, event relic gains and puzzle relic rewards SHALL draw only from relics that are both in the run's relic pool and not owned. With the full pool, every draw SHALL be the same as before pools existed. Whether a shop stocks a relic SHALL still be drawn first, as before, and a shop that would stock one SHALL stock none when no pooled relic is left.

#### Scenario: Only pooled relics
- **WHEN** many runs with a relic pool of Heart, Purse, Satchel and Charm are played through their elites, shops, events and puzzles
- **THEN** no relic outside those four is ever offered, stocked or named

#### Scenario: Pool used up
- **WHEN** every relic in a run's pool is owned and the run wins an elite's board
- **THEN** the offer is empty, as when every relic is owned

#### Scenario: Full pool unchanged
- **WHEN** a seed's run is played with the full relic pool
- **THEN** its offers, shop stock and named relics are the same as with no setup

### Requirement: Loadouts
A run SHALL start as its loadout says. Standard SHALL start with 3 health, 2 hint charges, no gold and no relics. Scout SHALL start owning Compass, with no hint charges. Hoarder SHALL start with 60 gold and no hint charges. Every loadout SHALL start with full health. A loadout's starting relic SHALL be owned whatever the relic pool holds, SHALL act from the start, and SHALL never be offered, stocked or named.

#### Scenario: Scout
- **WHEN** a run is created with the Scout loadout
- **THEN** it owns Compass, has 0 hint charges, and from its first room already sees shops three floors ahead

#### Scenario: Hoarder
- **WHEN** a run is created with the Hoarder loadout
- **THEN** it has 60 gold, 0 hint charges, 3 health and a maximum health of 3

#### Scenario: Starting relic outside the pool
- **WHEN** a Scout run has a relic pool without Compass
- **THEN** it still owns Compass from the start

### Requirement: Loadout balance
Loadouts SHALL be sidegrades: with the solver agent and the cautious path policy over 2,000 runs from base seed 0, each loadout's win rate SHALL be within 5 percentage points of Standard's. Only a loadout's own values SHALL be tuned to keep it in that band.

#### Scenario: Loadouts measured
- **WHEN** the loadout balance check runs
- **THEN** Scout's and Hoarder's win rates are each within 5 points of Standard's
