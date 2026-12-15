## MODIFIED Requirements

### Requirement: Loadout override
In developer builds, `MINESWEPT_LOADOUT` (`standard`, `scout` or `hoarder`) SHALL skip the profile screen: every run, including restarts, SHALL start at once with that loadout and the full pools. An unknown value SHALL be reported as a warning and keep the Standard loadout. A run started by an override SHALL NOT be recorded in the profile. Player builds SHALL always choose the setup on the profile screen.

#### Scenario: Scout in the app
- **WHEN** a developer build starts with `MINESWEPT_LOADOUT=scout`
- **THEN** a run starts at once, owning Compass with 0 hint charges, and so does the run after R

#### Scenario: Unknown loadout
- **WHEN** a developer build starts with `MINESWEPT_LOADOUT=knight`
- **THEN** a warning names the value, and the run uses the Standard loadout

#### Scenario: Override not recorded
- **WHEN** a developer build with `MINESWEPT_LOADOUT=scout` loses a run
- **THEN** the profile's records are unchanged

### Requirement: Level override
In developer builds, `MINESWEPT_LEVEL` (a ladder level from 0 to 5) SHALL skip the profile screen: every run, including restarts, SHALL start at once at that level, together with any loadout `MINESWEPT_LOADOUT` gives. A value that isn't a level from 0 to 5 SHALL be reported as a warning and keep level 0. A run started by an override SHALL NOT be recorded in the profile. Player builds SHALL always choose the level on the profile screen.

#### Scenario: Level in the app
- **WHEN** a developer build starts with `MINESWEPT_LEVEL=5`
- **THEN** a run starts at once with 2 health and maximum health 2, and so does the run after R

#### Scenario: Shop prices shown
- **WHEN** a developer build at `MINESWEPT_LEVEL=1` opens a shop
- **THEN** the shop panel shows a hint charge at 19 gold, healing at 25 and a relic at 38

#### Scenario: Bad level
- **WHEN** a developer build starts with `MINESWEPT_LEVEL=9`
- **THEN** a warning names the value, and the run is played at level 0

## ADDED Requirements

### Requirement: Profile file override
In developer builds on desktop, `MINESWEPT_PROFILE=PATH` SHALL make the game read and save the profile at PATH instead of the player's, with the same handling of missing, damaged and newer files.

#### Scenario: Profile at a path
- **WHEN** a developer build with `MINESWEPT_PROFILE` naming a new file records a run
- **THEN** that file holds a profile with 1 run, and the player's profile is untouched

### Requirement: Scripts don't touch the player's profile
A scripted run (`MINESWEPT_SCRIPT`) without `MINESWEPT_PROFILE` SHALL use a fresh profile that is never saved. A scripted run SHALL skip the profile screen at launch: its first run starts at once, as with an override, and isn't recorded.

#### Scenario: Script with no profile path
- **WHEN** a script plays a run from the profile screen to its end
- **THEN** no profile is read or written

### Requirement: Profile screen script steps
Scripts SHALL support `menu`, which leaves the run as R does and shows the profile screen even when an override is set; `loadout:NAME` and `level:N`, which click that choice on the open screen through pointer handling, logging the refusal when there is no such choice or it is locked; and `start`, which clicks Start. A run started with `start` SHALL be recorded like a player's.

#### Scenario: Choose and start
- **WHEN** a script with `MINESWEPT_PROFILE` naming a profile with Floor 5 runs `menu loadout:scout start hud`
- **THEN** the run owns Compass and has 0 hint charges

#### Scenario: Locked choice
- **WHEN** a script with a fresh profile runs `menu level:3`
- **THEN** the refusal is logged and level 0 stays chosen

### Requirement: Profile screen inspection
On the profile screen, `dump` SHALL log what it shows: the loadouts and levels with which are locked and which are chosen, the records, the milestones and any saving problem. `state` SHALL report `Profile` while the screen is open.

#### Scenario: Screen dump
- **WHEN** a script runs `menu dump state`
- **THEN** the log shows the loadouts, the levels, the chosen ones and the milestones, then `Profile`
