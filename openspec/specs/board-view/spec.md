# board-view Specification

## Purpose

Lets a person play a board on screen: what each tile looks like, how clicks become board actions, how the results are animated, and how a game ends and restarts.

## Requirements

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

### Requirement: Tile appearance
Each tile SHALL be drawn according to what the player may know. A hidden tile, a flagged tile and a revealed tile MUST look distinct. A revealed tile SHALL show its number, with a distinct colour per number, and SHALL show no number when it is 0.

#### Scenario: Revealed number
- **WHEN** a tile showing 3 is revealed
- **THEN** it is drawn as revealed with the digit 3 in the colour used for 3

#### Scenario: Revealed zero
- **WHEN** a tile showing 0 is revealed
- **THEN** it is drawn as revealed with no digit

#### Scenario: Flag
- **WHEN** a hidden tile is flagged
- **THEN** it is drawn with a flag marker, distinct from hidden and revealed tiles

### Requirement: Hidden mines stay hidden
While a board is in progress, the screen MUST NOT reveal which hidden tiles hold mines.

#### Scenario: During play
- **WHEN** a board is in progress
- **THEN** every hidden tile is drawn identically, whether or not it holds a mine

### Requirement: Hover highlight
A hidden, unflagged tile SHALL be highlighted while the pointer is over it, and return to normal when the pointer leaves.

#### Scenario: Pointer over a hidden tile
- **WHEN** the pointer moves onto a hidden tile and then off it
- **THEN** the tile is highlighted while the pointer is over it and drawn normally afterwards

#### Scenario: Pointer over a revealed tile
- **WHEN** the pointer moves onto a revealed tile
- **THEN** the tile's appearance does not change

### Requirement: Pointer input
Clicking a tile SHALL send one action to the board. A left click reveals a hidden tile and chords a revealed tile. A right click toggles a flag. A middle click chords.

#### Scenario: Left click on a hidden tile
- **WHEN** the player left-clicks a hidden tile
- **THEN** a reveal of that tile is sent to the board

#### Scenario: Left click on a revealed number
- **WHEN** the player left-clicks a revealed tile
- **THEN** a chord on that tile is sent to the board

#### Scenario: Right click
- **WHEN** the player right-clicks a tile
- **THEN** a flag toggle on that tile is sent to the board

#### Scenario: Middle click
- **WHEN** the player middle-clicks a tile
- **THEN** a chord on that tile is sent to the board

#### Scenario: Refused action
- **WHEN** the board refuses an action, such as revealing a flagged tile
- **THEN** nothing on screen changes

### Requirement: Event playback order
The screen SHALL change only by playing back the board's events, one at a time, in the order the board reported them.

#### Scenario: Flood fill ripples outward
- **WHEN** a reveal opens a region of tiles
- **THEN** tiles appear in the board's reveal order, starting with the clicked tile and moving outward

### Requirement: Event playback timing
When no playback is in progress, the first change caused by an action SHALL appear on the next rendered frame. The remaining events of the action SHALL be paced to finish within about 350 ms, with at most 30 ms between consecutive changes.

#### Scenario: Single change is immediate
- **WHEN** the player flags a tile
- **THEN** the flag appears on the next rendered frame

#### Scenario: Large region is paced
- **WHEN** a reveal uncovers 50 tiles
- **THEN** the first tile appears on the next frame and the last within about 350 ms

### Requirement: Input during playback
Actions made while earlier events are still playing SHALL be applied to the board immediately, and their events SHALL play after the ones already queued.

#### Scenario: Flag during a flood fill
- **WHEN** the player flags a hidden tile while a flood fill is still playing
- **THEN** the flag appears after the flood fill's remaining tiles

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

### Requirement: Web build
The game SHALL also run in a web browser, with the same behaviour as the desktop build, including random seeds. The game SHALL fill the browser page and follow it when it is resized.

#### Scenario: Play in a browser
- **WHEN** the web build is opened in a browser
- **THEN** a board is shown and responds to clicks and the restart key as on desktop

#### Scenario: Fill the page
- **WHEN** the web build is opened, and when the browser is later resized
- **THEN** the game covers the whole page, and the board fits inside it

### Requirement: Hint key
Pressing H on a board in progress or not started SHALL show the solver's hint: the hinted tile gets a frame coloured by its kind (safe, wrong flag or guess), and the HUD describes it, with the chance of a mine for a guess. In a run, showing a new hint SHALL spend a charge; with none left, H SHALL show nothing and the HUD SHALL say so. On a single board, hints SHALL be free and counted. The hint SHALL stay until the next action, room or run. On a finished board or the map, H SHALL do nothing.

#### Scenario: Safe hint
- **WHEN** the player presses H on a board where a hidden tile is proven safe
- **THEN** that tile gets the safe frame, the HUD reads "hint: safe", and in a run one charge is spent (on a single board, the hint count goes up by one)

#### Scenario: Guess hint
- **WHEN** the player presses H on a board where nothing is proven
- **THEN** the safest tile gets the guess frame and the HUD gives its chance of a mine as a percentage

#### Scenario: Hint cleared by an action
- **WHEN** the player makes any action after a hint is shown
- **THEN** the frame and the hint text are gone

#### Scenario: Hints count across a run
- **WHEN** the player uses a hint in the first room and then enters the second
- **THEN** no hint is shown and the run still has one charge left

#### Scenario: New board
- **WHEN** a new run, or a new single board, starts
- **THEN** no hint is shown; a run has 2 charges, and a single board's hint count is zero

#### Scenario: Finished board
- **WHEN** the player presses H after a board is won or the run is lost
- **THEN** nothing changes

#### Scenario: Same hint again
- **WHEN** the player presses H twice in a run with no action between
- **THEN** only one charge is spent

#### Scenario: Out of charges
- **WHEN** the player presses H in a run with no charges left
- **THEN** no frame is shown, the HUD says there are no hints left, and the run is unchanged

### Requirement: Board fits the window
The whole board SHALL be visible below the HUD, at any supported board size and any window or browser size. When the board would not fit at full size, the view SHALL shrink it just enough to fit. It SHALL never enlarge a board beyond full size. The view SHALL fit again whenever the window or browser is resized and whenever a new board starts. Every visible tile SHALL respond to clicks at any zoom.

#### Scenario: Small board at full size
- **WHEN** a 9×9 board is shown in the starting window
- **THEN** its tiles are shown at full size, not enlarged

#### Scenario: Expert board fits
- **WHEN** a 30×16 board is shown
- **THEN** all 480 tiles are visible below the HUD

#### Scenario: Corner tiles respond
- **WHEN** the player left-clicks each corner tile of a 30×16 board
- **THEN** each click reveals or chords that tile

#### Scenario: Window shrunk
- **WHEN** the player makes the window smaller than the board
- **THEN** the board shrinks so it is still wholly visible, and clicks still reach the tile under the pointer

#### Scenario: Window enlarged again
- **WHEN** the player makes the window large again
- **THEN** the board returns to full size, and is not enlarged past it
