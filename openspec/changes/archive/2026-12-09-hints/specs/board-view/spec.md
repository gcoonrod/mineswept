# Spec Delta

## ADDED Requirements

### Requirement: Hint key
Pressing H on a board in progress or not started SHALL show the solver's hint: the hinted tile SHALL get a frame coloured by the kind of hint (safe, wrong flag or guess), and the HUD SHALL describe it, giving the chance of a mine for a guess. The HUD SHALL count the hints used on the current board. The hint SHALL stay until the next action or a new board. On a finished board, H SHALL do nothing.

#### Scenario: Safe hint
- **WHEN** the player presses H on a board where a hidden tile is proven safe
- **THEN** that tile gets the safe frame, the HUD reads "hint: safe", and the board's hint count goes up by one

#### Scenario: Guess hint
- **WHEN** the player presses H on a board where nothing is proven
- **THEN** the safest tile gets the guess frame and the HUD gives its chance of a mine as a percentage

#### Scenario: Hint cleared by an action
- **WHEN** the player makes any action after a hint is shown
- **THEN** the frame and the hint text are gone

#### Scenario: New board
- **WHEN** a new board starts
- **THEN** no hint is shown and the hint count is zero

#### Scenario: Finished board
- **WHEN** the player presses H after winning or losing
- **THEN** nothing changes
