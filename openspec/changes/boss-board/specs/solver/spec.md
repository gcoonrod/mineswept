## MODIFIED Requirements

### Requirement: Consistent layouts
A mine layout SHALL count as consistent with a view when every uncovered tile is free of mines and shows the number of mines among its neighbours, and the layout has exactly the board's mine count. Every consistent layout SHALL be treated as equally likely.

On a boss board, a layout SHALL also name which of its mines is the boss, and the numbers SHALL count the boss as 2. Each pair of mines and boss consistent with the view SHALL be equally likely.

#### Scenario: Layouts respect the mine count
- **WHEN** a covered region could hold either one or two mines locally, but only one mine remains on the board
- **THEN** the solver counts only the layouts with one mine there

#### Scenario: Boss layouts match exhaustive counting
- **WHEN** the solver analyses views of small boss boards, up to 5 wide, 5 high with 5 mines, played to different points
- **THEN** every mine chance and boss chance is within one part in a billion of the share found by checking every placement of the mines and the boss

#### Scenario: A number too big for its covered neighbours
- **WHEN** an uncovered 3 on a boss board has exactly two covered neighbours
- **THEN** both are proven mines, and one of them is the boss

### Requirement: Recommended move
The solver SHALL recommend one move:
- on a board not yet started, uncover a fixed central tile, which is not a guess
- on a boss board waiting for the mark, mark the tile most likely to be the boss, which is a guess unless it is proven
- otherwise uncover a proven-safe tile, which is not a guess
- when there is none, uncover the covered tile with the lowest chance, marked as a guess

Ties SHALL be broken by a fixed rule. A finished board SHALL get no move.

#### Scenario: Proven tile preferred
- **WHEN** a view has at least one proven-safe tile
- **THEN** the recommended move uncovers a proven-safe tile and is not a guess

#### Scenario: Safest guess
- **WHEN** a view has no proven-safe tile
- **THEN** the recommended move uncovers a tile whose chance is the lowest of all covered tiles, and is marked as a guess

#### Scenario: Finished board
- **WHEN** the board is won or lost
- **THEN** the solver recommends no move

#### Scenario: Mark the boss
- **WHEN** a boss board with a findable boss waits for the mark
- **THEN** the recommended move marks the boss mine, and is not a guess

## ADDED Requirements

### Requirement: Boss chances
On a boss board in progress or waiting for the mark, the solver SHALL give every covered tile its share of the consistent layouts that make it the boss. It SHALL report a tile as the proven boss when every consistent layout makes it the boss, and as proven not the boss when none does. Ordinary boards SHALL have no boss chances.

#### Scenario: Proven safe is never the boss
- **WHEN** a covered tile is proven safe on a boss board
- **THEN** its boss chance is zero

#### Scenario: Boss chances add up
- **WHEN** a boss board in progress is analysed exactly
- **THEN** the boss chances of its covered tiles add up to one, within one part in a billion

#### Scenario: Ordinary board
- **WHEN** an ordinary board is analysed
- **THEN** no tile has a boss chance, and every other result is as before

### Requirement: Boss analysis within the budget
The whole analysis of a boss board, every supposed boss position included, SHALL finish within the fixed search budget. When it runs out, the analysis SHALL be marked as not exact, and its proofs, of mines, safe tiles and the boss, SHALL still be correct.

#### Scenario: Oversized boss view
- **WHEN** a boss board view has more layouts near the numbers than the budget allows
- **THEN** the analysis finishes, is marked as not exact, and reports nothing as proven unless it is
