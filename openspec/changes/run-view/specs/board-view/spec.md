# Spec Delta

## MODIFIED Requirements

### Requirement: Starting board
On launch the game SHALL open a 1280×800 window and start a new run (see the run-view capability), showing its first room's 9x9 board with 10 mines, created with a new random seed, with every tile hidden.

#### Scenario: Launch
- **WHEN** the game starts
- **THEN** 81 hidden tiles are shown and the board accepts actions

#### Scenario: Fresh seed each launch
- **WHEN** the game is started twice
- **THEN** the two runs use different seeds

#### Scenario: Window size
- **WHEN** the desktop game starts
- **THEN** its window is 1280 by 800 logical pixels

### Requirement: End of game
When the final event of a finished game has played, the game SHALL show the result. A run ends as described by the run-view capability. A single board (a developer option) ends with a win banner, or a loss banner with every mine and wrong flag marked. No further board actions SHALL be accepted until a new run or board starts.

#### Scenario: Loss
- **WHEN** the player reveals a mine on a single board and the resulting events finish playing
- **THEN** the hit mine is drawn as detonated, other unflagged mines are marked, wrong flags are marked, correct flags stay, and a loss banner offering a restart is shown

#### Scenario: Win
- **WHEN** the player reveals the last safe tile of a single board and its events finish playing
- **THEN** a win banner offering a new board is shown

#### Scenario: Clicks after the end
- **WHEN** the player clicks a tile after the banner appears
- **THEN** the board does not change

### Requirement: Restart
Pressing R SHALL start a new run with a new random seed at any time, or a new single board when single boards are selected. Any queued playback and any banner SHALL be discarded.

#### Scenario: Restart after a loss
- **WHEN** the player presses R while the loss banner is shown
- **THEN** a new run's first board with all tiles hidden is shown, the banner is gone, and the board accepts actions

#### Scenario: Restart mid-game
- **WHEN** the player presses R during a game
- **THEN** a new board with all tiles hidden is shown and no events from the old board play

### Requirement: HUD
The game SHALL show the current board's mine count, the number of flags placed and the seed of the run (or of the single board), kept up to date as the game is played.

#### Scenario: Flag count
- **WHEN** the player places two flags and then removes one
- **THEN** the flag count shows 2 and then 1

#### Scenario: Seed shown
- **WHEN** a new run starts
- **THEN** its seed is shown

### Requirement: Hint key
Pressing H on a board in progress or not started SHALL show the solver's hint: the hinted tile SHALL get a frame coloured by the kind of hint (safe, wrong flag or guess), and the HUD SHALL describe it, giving the chance of a mine for a guess. The HUD SHALL count the hints used in the current run, or on the current single board. The hint SHALL stay until the next action, a new room or a new run. On a finished board or the map screen, H SHALL do nothing.

#### Scenario: Safe hint
- **WHEN** the player presses H on a board where a hidden tile is proven safe
- **THEN** that tile gets the safe frame, the HUD reads "hint: safe", and the hint count goes up by one

#### Scenario: Guess hint
- **WHEN** the player presses H on a board where nothing is proven
- **THEN** the safest tile gets the guess frame and the HUD gives its chance of a mine as a percentage

#### Scenario: Hint cleared by an action
- **WHEN** the player makes any action after a hint is shown
- **THEN** the frame and the hint text are gone

#### Scenario: Hints count across a run
- **WHEN** the player uses a hint in the first room and then enters the second
- **THEN** no hint is shown and the hint count is still one

#### Scenario: New board
- **WHEN** a new run, or a new single board, starts
- **THEN** no hint is shown and the hint count is zero

#### Scenario: Finished board
- **WHEN** the player presses H after a board is won or the run is lost
- **THEN** nothing changes
