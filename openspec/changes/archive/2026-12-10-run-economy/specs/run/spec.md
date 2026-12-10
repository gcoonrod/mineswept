# Spec Delta

## ADDED Requirements

### Requirement: Hint charges
A run SHALL start with 2 hint charges. Using a hint SHALL be a run action that spends one charge, so a replay reproduces every charge spent. It SHALL be refused, spending nothing, when no charges are left or the current room's board is already won. The hint shown is computed from the player's view of the board, outside the run.

#### Scenario: Spending a charge
- **WHEN** a hint is used on the first board of a new run
- **THEN** the run reports 1 charge left

#### Scenario: No charges left
- **WHEN** a hint is used with no charges left
- **THEN** the run refuses it and nothing changes

#### Scenario: Board already won
- **WHEN** a hint is used after the current room's board is won
- **THEN** the run refuses it and keeps its charges

### Requirement: Gold
A run SHALL start with 0 gold. Clearing an ordinary room SHALL earn 10 gold, and clearing an elite room 25, the last floor included. The run SHALL report each amount earned and the new total.

#### Scenario: Clearing rooms
- **WHEN** a run clears its first room, then an elite on the second floor
- **THEN** it reports 10 gold earned, then 25 more, for a total of 35

#### Scenario: A lost board earns nothing
- **WHEN** the run is lost on a board
- **THEN** its gold stays what it was before that board

## MODIFIED Requirements

### Requirement: Run view
A run SHALL expose a view with its health, gold and hint charges, the current room's map position and the number of floors, the run's status, the player's view of the map, and the current room's board as the player sees it. The view MUST NOT reveal hidden mines, or the kinds and danger numbers of rooms not entered.

#### Scenario: Reading the run
- **WHEN** a frontend reads the view of a run on its second floor with 2 health
- **THEN** it reads floor 2 of the total, the current column, 2 health, the gold earned and the charges left, the fogged map, and the second room's board as the player sees it
