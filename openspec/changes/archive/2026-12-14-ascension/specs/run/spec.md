## MODIFIED Requirements

### Requirement: Run setup
A run SHALL be created from a seed and a setup: a relic pool, an event pool, a loadout and a ladder level (see the ladder capability). The default setup SHALL have every relic, every event, the Standard loadout and level 0, and a run created from a seed alone SHALL be the run with the default setup, identical in its map, boards, draws and events to a run created before setups existed. The run view SHALL show the run's setup.

#### Scenario: Default setup
- **WHEN** a run is created from a seed alone, and another from the same seed and the default setup
- **THEN** both runs are equal, and every existing pinned seed gives the same map, boards and events as before

#### Scenario: Setup shown
- **WHEN** a run is created with the Scout loadout and a relic pool of four relics
- **THEN** its view shows that loadout and that pool

#### Scenario: Level shown
- **WHEN** a run is created at level 2
- **THEN** its view shows level 2

### Requirement: Health
A run SHALL start at its maximum health: 3, lowered by the ladder at level 5; Heart raises both by 1. Each mine revealed SHALL cost 1 health, including each mine revealed by a chord, unless Charm absorbs it, and the run SHALL report the health left. Healing SHALL never go above the maximum. When health reaches 0, the run SHALL be lost.

#### Scenario: Mine costs health
- **WHEN** the player reveals a mine with 3 health left
- **THEN** the run reports the mine hit and 2 health left, and the board goes on

#### Scenario: Last health
- **WHEN** the player reveals a mine with 1 health left
- **THEN** the run reports 0 health left and is lost

#### Scenario: Two mines in one chord
- **WHEN** a chord reveals two mines with 3 health left
- **THEN** the run reports two mine hits and 1 health left

#### Scenario: Maximum
- **WHEN** the player owning Heart has 4 health
- **THEN** healing is refused as full health

### Requirement: Hint charges
A run SHALL start with the hint charges its loadout gives, 2 for Standard, and none at ladder level 4 and above. Using a hint SHALL be a run action that spends one charge, so a replay reproduces every charge spent. It SHALL be refused, spending nothing, when no charges are left or the current room's board is already won. The hint shown is computed from the player's view of the board, outside the run.

#### Scenario: Spending a charge
- **WHEN** a hint is used on the first board of a new run
- **THEN** the run reports 1 charge left

#### Scenario: No charges left
- **WHEN** a hint is used with no charges left
- **THEN** the run refuses it and nothing changes

#### Scenario: Board already won
- **WHEN** a hint is used after the current room's board is won
- **THEN** the run refuses it and keeps its charges
