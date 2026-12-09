# Spec Delta

## ADDED Requirements

### Requirement: No-guess setting
In a developer build, `MINESWEPT_NO_GUESS=1` SHALL make every board no-guess: at the player's first reveal, the board SHALL be swapped for its no-guess version, using its seed as the base seed, and the HUD SHALL show the new seed. When none is found, the board SHALL be played as it is and a warning logged. Any other value SHALL be reported as a warning and ignored.

#### Scenario: No-guess play
- **WHEN** a developer build starts with `MINESWEPT_NO_GUESS=1` and the player makes the first reveal
- **THEN** the board is swapped for its no-guess version, and the seed it was found with is shown and logged

#### Scenario: Player builds
- **WHEN** a player build starts with `MINESWEPT_NO_GUESS=1`
- **THEN** boards are ordinary and the setting is ignored
