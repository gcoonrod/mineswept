## ADDED Requirements

### Requirement: Loadout override
In developer builds, `MINESWEPT_LOADOUT` (`standard`, `scout` or `hoarder`) SHALL start every run, including restarts, with that loadout and the full pools. An unknown value SHALL be reported as a warning and keep the Standard loadout. Player builds SHALL always play the default setup.

#### Scenario: Scout in the app
- **WHEN** a developer build starts with `MINESWEPT_LOADOUT=scout`
- **THEN** the run owns Compass and has 0 hint charges, and so does the run after a restart

#### Scenario: Unknown loadout
- **WHEN** a developer build starts with `MINESWEPT_LOADOUT=knight`
- **THEN** a warning names the value, and the run uses the Standard loadout
