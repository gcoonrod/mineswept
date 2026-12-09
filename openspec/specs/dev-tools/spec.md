# dev-tools Specification

## Purpose

Gives developers ways to drive and inspect the game without a person at the mouse: scripted runs, diagnostics and rendering overrides, all left out of player builds.

## Requirements

### Requirement: Developer builds only
Developer tools SHALL exist only in builds made with the developer feature enabled. A player build MUST ignore every `MINESWEPT_*` environment variable and behave as if none were set.

#### Scenario: Player build ignores tools
- **WHEN** a player build is started with `MINESWEPT_SCRIPT` and `MINESWEPT_SEED` set
- **THEN** the game starts normally with a random seed and runs no script

#### Scenario: Developer build honours tools
- **WHEN** a developer build is started with `MINESWEPT_SEED=42`
- **THEN** the first board uses seed 42

### Requirement: Board overrides
In a developer build, `MINESWEPT_SEED` SHALL set the first board's seed, and `MINESWEPT_BOARD=width,height,mines` SHALL set the board size for every board. An invalid value SHALL be reported as a warning and the default used instead.

#### Scenario: Custom size
- **WHEN** a developer build starts with `MINESWEPT_BOARD=3,3,8`
- **THEN** every board is 3x3 with 8 mines

#### Scenario: Invalid size
- **WHEN** a developer build starts with `MINESWEPT_BOARD=1,1,5`
- **THEN** a warning is logged and the 9x9 board with 10 mines is used

### Requirement: Scripted runs
In a developer build, `MINESWEPT_SCRIPT` SHALL hold space-separated steps, run in order, each only once event playback is idle, with the game exiting after the last step. An unknown step SHALL stop the run with an error naming it.

#### Scenario: Script runs and exits
- **WHEN** a developer build starts with a script of three steps
- **THEN** the steps run in order and the game exits after the third

#### Scenario: Unknown step
- **WHEN** the script contains the step `jump`
- **THEN** the game exits with an error that names `jump`

### Requirement: Script steps
Scripts SHALL support these steps. `rX,Y`, `fX,Y` and `cX,Y` send a reveal, flag toggle or chord directly. `LX,Y`, `RX,Y` and `MX,Y` click a tile with the left, right or middle button through the same pointer handling a player uses. `key:r` presses the restart key, and `key:h` presses the hint key.

#### Scenario: Synthetic click uses player input handling
- **WHEN** a script runs `L4,4` on a new board
- **THEN** tile (4,4) is revealed exactly as if the player had left-clicked it

#### Scenario: Restart key
- **WHEN** a script runs `key:r` after a loss
- **THEN** a new board starts

#### Scenario: Hint key
- **WHEN** a script runs `key:h` on a board in progress and then `hud`
- **THEN** the logged HUD text shows the hint

### Requirement: Inspection steps
Scripts SHALL support inspection steps. `dump` logs the tiles as drawn, as a text grid. `hud` logs the HUD and banner text. `state` logs whether the game is playing or over. `shot:PATH` saves a screenshot to PATH and waits until it is written.

#### Scenario: Dump reflects the screen
- **WHEN** a script flags tile (0,0) and then runs `dump`
- **THEN** the logged grid shows a flag at (0,0) and hidden markers on untouched tiles

#### Scenario: HUD text
- **WHEN** a script places a flag and then runs `hud`
- **THEN** the logged HUD text shows one flag placed

### Requirement: Diagnostics
In a developer build, `MINESWEPT_DIAG=1` SHALL log the frame rate and frame time about once a second, each change of window focus, and, for every click, the time and frame count from the click to its first visible change.

#### Scenario: Click latency logged
- **WHEN** diagnostics are on and the player clicks a hidden tile
- **THEN** a log line reports the milliseconds and frames until the tile first changed

### Requirement: Vsync override
In a developer build, `MINESWEPT_PRESENT` SHALL select how frames are presented: `vsync` (the default), `novsync`, `fifo`, `immediate` or `mailbox`.

#### Scenario: Vsync off
- **WHEN** a developer build starts with `MINESWEPT_PRESENT=novsync`
- **THEN** frames are presented without waiting for the display refresh

### Requirement: Frame-rate cap
In a developer build with vsync off, the frame rate SHALL be capped at `MINESWEPT_FPS_CAP` frames per second, defaulting to 120.

#### Scenario: Default cap
- **WHEN** a developer build runs with `MINESWEPT_PRESENT=novsync` and diagnostics on
- **THEN** the logged frame rate stays at or below about 120

#### Scenario: Custom cap
- **WHEN** a developer build runs with `MINESWEPT_PRESENT=novsync` and `MINESWEPT_FPS_CAP=60`
- **THEN** the logged frame rate stays at or below about 60

### Requirement: No-guess setting
In a developer build, `MINESWEPT_NO_GUESS=1` SHALL make every board no-guess: at the player's first reveal, the board SHALL be swapped for its no-guess version, using its seed as the base seed, and the HUD SHALL show the new seed. When none is found, the board SHALL be played as it is and a warning logged. Any other value SHALL be reported as a warning and ignored.

#### Scenario: No-guess play
- **WHEN** a developer build starts with `MINESWEPT_NO_GUESS=1` and the player makes the first reveal
- **THEN** the board is swapped for its no-guess version, and the seed it was found with is shown and logged

#### Scenario: Player builds
- **WHEN** a player build starts with `MINESWEPT_NO_GUESS=1`
- **THEN** boards are ordinary and the setting is ignored
