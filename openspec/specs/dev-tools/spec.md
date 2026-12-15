# dev-tools Specification

## Purpose

Gives developers ways to drive and inspect the game without a person at the mouse: scripted runs, diagnostics and rendering overrides, all left out of player builds.

## Requirements

### Requirement: Developer builds only
Developer tools SHALL exist only in builds made with the developer feature enabled. A player build MUST ignore every `MINESWEPT_*` environment variable and behave as if none were set.

#### Scenario: Player build ignores tools
- **WHEN** a player build is started with `MINESWEPT_SCRIPT`, `MINESWEPT_SEED` and `MINESWEPT_BOARD` set
- **THEN** the game starts a run normally with a random seed and runs no script

#### Scenario: Developer build honours tools
- **WHEN** a developer build is started with `MINESWEPT_SEED=42`
- **THEN** the first run uses seed 42

### Requirement: Board overrides
In a developer build, `MINESWEPT_SEED` SHALL set the seed of the first run, or of the first board when single boards are selected. `MINESWEPT_BOARD=width,height,mines` SHALL select single boards instead of runs, every board having that size. An invalid value SHALL be reported as a warning and the default used instead.

#### Scenario: Custom size
- **WHEN** a developer build starts with `MINESWEPT_BOARD=3,3,8`
- **THEN** the game plays single boards, and every board is 3x3 with 8 mines

#### Scenario: Invalid size
- **WHEN** a developer build starts with `MINESWEPT_BOARD=1,1,5`
- **THEN** a warning is logged and the game plays a run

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
- **THEN** a new run starts

#### Scenario: Hint key
- **WHEN** a script runs `key:h` on a board in progress and then `hud`
- **THEN** the logged HUD text shows the hint

### Requirement: Inspection steps
Scripts SHALL support inspection steps. `dump` logs what is drawn as a text grid: the tiles of the board, or the rooms of the map on the map screen, with scouted rooms and known shops marked apart from entered and fogged ones, an open shop's stock, an open relic offer, and the relics owned. `hud` logs the HUD and banner text. `state` logs whether a board is being played, the map is shown, or the game is over. `shot:PATH` saves a screenshot to PATH and waits until it is written.

#### Scenario: Dump reflects the screen
- **WHEN** a script flags tile (0,0) and then runs `dump`
- **THEN** the logged grid shows a flag at (0,0) and hidden markers on untouched tiles

#### Scenario: Dump on the map
- **WHEN** a script runs `solve` and then `dump`
- **THEN** the logged grid shows the map, with the starting room's kind and danger number, the scouted room's danger number, the known shops, the reachable rooms marked, and every other room fogged

#### Scenario: HUD text
- **WHEN** a script places a flag and then runs `hud`
- **THEN** the logged HUD text shows one flag placed

#### Scenario: Dump with an offer
- **WHEN** a script clears an elite room's board and runs `dump`
- **THEN** the logged map is followed by the relics offered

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
In a developer build with single boards selected, `MINESWEPT_NO_GUESS=1` SHALL make every board no-guess: at the player's first reveal, the board SHALL be swapped for its no-guess version, using its seed as the base seed, and the HUD SHALL show the new seed. When none is found, the board SHALL be played as it is and a warning logged. In a run, or with any other value, the setting SHALL be reported as a warning and ignored.

#### Scenario: No-guess play
- **WHEN** a developer build starts with `MINESWEPT_BOARD=9,9,10` and `MINESWEPT_NO_GUESS=1`, and the player makes the first reveal
- **THEN** the board is swapped for its no-guess version, and the seed it was found with is shown and logged

#### Scenario: Runs stay ordinary
- **WHEN** a developer build starts with `MINESWEPT_NO_GUESS=1` and no `MINESWEPT_BOARD`
- **THEN** a warning is logged and the run's boards are ordinary

#### Scenario: Player builds
- **WHEN** a player build starts with `MINESWEPT_NO_GUESS=1`
- **THEN** boards are ordinary and the setting is ignored

### Requirement: Run script steps
Scripts SHALL support steps for runs. `enter:C` SHALL choose the room in column C on the next floor directly. `pick:C` SHALL click that room on the map screen through the same pointer handling a player uses. `solve` SHALL play the solver's moves on the current room's board until it is won or the run ends. `buy:hint`, `buy:heal` and `buy:relic` SHALL click that item in the open shop's panel. `take:NAME` SHALL click that relic in the open offer panel.

#### Scenario: Clearing a room and choosing the next
- **WHEN** a script runs `solve`, then `pick:2`, then `state`
- **THEN** the first room is cleared, the map screen is shown, the room in column 2 of the second floor is entered, and the logged state is playing

#### Scenario: Choosing directly
- **WHEN** a script runs `solve`, then `enter:3`, then `hud`
- **THEN** the logged HUD text shows floor 2

#### Scenario: Unreachable column
- **WHEN** a script runs `solve` and then `enter:0`
- **THEN** the run refuses it, the map screen stays, and the refusal is logged

#### Scenario: Buying
- **WHEN** a script clears a shop room's board, then runs `buy:hint` and `hud`
- **THEN** the logged HUD text shows 15 gold fewer and one more hint charge

#### Scenario: Nothing to buy
- **WHEN** a script runs `buy:hint` where no shop is open
- **THEN** nothing changes, and the refusal is logged

#### Scenario: Taking a relic
- **WHEN** a script clears an elite room's board, then runs `take:` with an offered relic's name and `hud`
- **THEN** the logged HUD text lists that relic

#### Scenario: Nothing to take
- **WHEN** a script runs `take:heart` where no offer holds Heart
- **THEN** nothing changes, and the refusal is logged

### Requirement: Encounter script steps
Scripts SHALL support a `choose:N` step, which clicks the N-th option, counting from 1, in the open encounter panel. In a room without a board, `solve` SHALL do nothing.

#### Scenario: Choosing an encounter option
- **WHEN** a script enters a treasure room, then runs `choose:1` and `hud`
- **THEN** the logged HUD text shows 30 gold more

#### Scenario: Nothing to choose
- **WHEN** a script runs `choose:1` where no encounter is open
- **THEN** nothing changes, and the refusal is logged

#### Scenario: Solve without a board
- **WHEN** a script enters an encounter room, then runs `solve` and `state`
- **THEN** nothing is played, and the logged state is the map screen

### Requirement: Encounter inspection
In `dump`, entered rooms SHALL be marked by encounter kind, events and puzzles apart from rests and treasures and from each other. When an encounter is open, the map SHALL be followed by its name and its options, each with its cost and gain and whether it can be chosen. In an open puzzle, the board's grid SHALL be followed by the puzzle's reward, and once answered, by whether it was solved.

#### Scenario: Dump in an event
- **WHEN** a script enters an event room and runs `dump`
- **THEN** the logged map marks the room as an event, and is followed by the event's name and its options, each with its cost and gain, and whether it can be chosen

#### Scenario: Dump in a puzzle
- **WHEN** a script enters a puzzle room and runs `dump`
- **THEN** the logged grid shows the puzzle's board, with its covered tiles marked as hidden, followed by the puzzle's reward

#### Scenario: Puzzle on the map
- **WHEN** a script answers a puzzle and runs `dump` on the map screen
- **THEN** the logged map marks the room as a puzzle, apart from events, rests and treasures

### Requirement: Puzzle script steps
In a puzzle, the board steps (`rX,Y`, `fX,Y`, `cX,Y` and the clicks) SHALL act on the puzzle's board, through the same run actions a player's input sends. `solve` SHALL reveal one tile the solver proves safe, which answers the puzzle.

#### Scenario: Solving a puzzle by script
- **WHEN** a script enters a puzzle room, then runs `solve` and `hud`
- **THEN** the puzzle is solved, and the logged HUD text shows its reward gained

#### Scenario: Chord refused
- **WHEN** a script runs `cX,Y` on a revealed number of an open puzzle
- **THEN** the run refuses it, the refusal is logged, and the puzzle stays open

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
