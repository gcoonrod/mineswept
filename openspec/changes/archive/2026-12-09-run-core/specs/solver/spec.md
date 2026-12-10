## ADDED Requirements

### Requirement: Detonated mines are known
On a board that survives mine hits, the solver SHALL treat each detonated tile as a known mine: it SHALL count towards its neighbours' numbers and the board's mine total, it SHALL have no knowledge entry of its own, and it SHALL never be recommended or hinted.

#### Scenario: Detonated mine satisfies a number
- **WHEN** a revealed 1 has a detonated neighbour and one other hidden neighbour
- **THEN** the solver proves that hidden neighbour safe

#### Scenario: Matches a brute-force count
- **WHEN** the solver analyses small views with detonated tiles
- **THEN** its proofs and chances match an exhaustive count of the layouts consistent with the view

## MODIFIED Requirements

### Requirement: Analysis uses only the player's view
The solver SHALL analyse a board using only what a player could see: the board size, the mine count, and for each tile whether it is covered, flagged, uncovered with the number shown, or a detonated mine. It SHALL NOT be given hidden mine positions.

#### Scenario: Same view, same analysis
- **WHEN** two boards with different hidden mines show the player exactly the same view
- **THEN** the solver gives both the same analysis
