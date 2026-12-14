## ADDED Requirements

### Requirement: Level override
In developer builds, `MINESWEPT_LEVEL` (a ladder level from 0 to 5) SHALL start every run, including restarts, at that level, together with any loadout `MINESWEPT_LOADOUT` gives. A value that isn't a level from 0 to 5 SHALL be reported as a warning and keep level 0. Player builds SHALL always play level 0.

#### Scenario: Level in the app
- **WHEN** a developer build starts with `MINESWEPT_LEVEL=5`
- **THEN** the run has 2 health and maximum health 2, and so does the run after a restart

#### Scenario: Shop prices shown
- **WHEN** a developer build at `MINESWEPT_LEVEL=1` opens a shop
- **THEN** the shop panel shows a hint charge at 19 gold, healing at 25 and a relic at 38

#### Scenario: Bad level
- **WHEN** a developer build starts with `MINESWEPT_LEVEL=9`
- **THEN** a warning names the value, and the run is at level 0
