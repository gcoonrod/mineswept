# solver Specification

## Purpose

Analyses what a player can see of a board: proves which covered tiles are safe or mines, gives every other covered tile its chance of holding a mine, and recommends the next move. Agents, hints and board generation build on it.

## Requirements

### Requirement: Analysis uses only the player's view
The solver SHALL analyse a board using only what a player could see: the board size, the mine count, and for each tile whether it is covered, flagged, uncovered with the number shown, or a detonated mine. It SHALL NOT be given hidden mine positions.

#### Scenario: Same view, same analysis
- **WHEN** two boards with different hidden mines show the player exactly the same view
- **THEN** the solver gives both the same analysis

### Requirement: Flags are not trusted
The solver SHALL treat a flagged tile as covered and unknown, because a player's flag may be wrong. A flagged tile SHALL get a result like any other covered tile.

#### Scenario: Wrong flag
- **WHEN** a player has flagged a tile that the uncovered numbers prove is safe
- **THEN** the solver reports that tile as proven safe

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

### Requirement: Proven safe tiles
The solver SHALL report a covered tile as proven safe when no consistent layout puts a mine on it. When the analysis is exact, it SHALL report every such tile.

#### Scenario: A one beside a known mine
- **WHEN** an uncovered 1 has two covered neighbours, and another number proves one of them is a mine
- **THEN** the other covered neighbour is reported as proven safe

#### Scenario: Proofs that need several numbers
- **WHEN** a covered tile is safe only by combining two or more uncovered numbers, as in a 1-2-1 pattern along an edge
- **THEN** the solver reports it as proven safe

### Requirement: Proven mines
The solver SHALL report a covered tile as a proven mine when every consistent layout puts a mine on it. When the analysis is exact, it SHALL report every such tile.

#### Scenario: Number equals its covered neighbours
- **WHEN** an uncovered 2 has exactly two covered neighbours
- **THEN** both are reported as proven mines

### Requirement: Mine chances
For each covered tile that is neither proven safe nor a proven mine, the solver SHALL report the share of consistent layouts that put a mine on it. This includes covered tiles that touch no uncovered number.

#### Scenario: Matches exhaustive counting
- **WHEN** the solver analyses views from small boards, up to 5 wide, 5 high with 5 mines, played to different points
- **THEN** every reported chance is within one part in a billion of the share found by checking every possible mine layout

#### Scenario: Tiles away from the numbers
- **WHEN** some covered tiles touch no uncovered number
- **THEN** each of them gets the same chance, derived from the mines left over by the layouts near the numbers

### Requirement: Search budget
Each analysis SHALL finish within a fixed amount of search. When a view is too large to analyse exactly within it, the solver SHALL say the analysis is not exact. A tile it then reports as proven SHALL still be correct, and every other covered tile SHALL still get an estimated chance.

#### Scenario: Oversized view
- **WHEN** a view has more possible layouts near the numbers than the search budget allows
- **THEN** the analysis finishes, is marked as not exact, and reports no tile as proven unless it is

### Requirement: Reproducible analysis
Analysing the same view SHALL give identical results, chances included, every time and on every platform the game builds for, including the web build.

#### Scenario: Repeat analysis
- **WHEN** the same view is analysed twice
- **THEN** both analyses are identical, bit for bit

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

### Requirement: Detonated mines are known
On a board that survives mine hits, the solver SHALL treat each detonated tile as a known mine: it SHALL count towards its neighbours' numbers and the board's mine total, it SHALL have no knowledge entry of its own, and it SHALL never be recommended or hinted.

#### Scenario: Detonated mine satisfies a number
- **WHEN** a revealed 1 has a detonated neighbour and one other hidden neighbour
- **THEN** the solver proves that hidden neighbour safe

#### Scenario: Matches a brute-force count
- **WHEN** the solver analyses small views with detonated tiles
- **THEN** its proofs and chances match an exhaustive count of the layouts consistent with the view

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
