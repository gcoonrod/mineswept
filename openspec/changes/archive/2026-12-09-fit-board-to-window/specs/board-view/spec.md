## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Starting board
On launch the game SHALL open a 1280×800 window and show a 9x9 board with 10 mines, created with a new random seed, with every tile hidden.

#### Scenario: Launch
- **WHEN** the game starts
- **THEN** 81 hidden tiles are shown and the board accepts actions

#### Scenario: Fresh seed each launch
- **WHEN** the game is started twice
- **THEN** the two boards use different seeds

#### Scenario: Window size
- **WHEN** the desktop game starts
- **THEN** its window is 1280 by 800 logical pixels

### Requirement: Web build
The game SHALL also run in a web browser, with the same behaviour as the desktop build, including random seeds. The game SHALL fill the browser page and follow it when it is resized.

#### Scenario: Play in a browser
- **WHEN** the web build is opened in a browser
- **THEN** a board is shown and responds to clicks and the restart key as on desktop

#### Scenario: Fill the page
- **WHEN** the web build is opened, and when the browser is later resized
- **THEN** the game covers the whole page, and the board fits inside it
