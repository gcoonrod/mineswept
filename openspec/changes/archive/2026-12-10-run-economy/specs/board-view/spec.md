# Spec Delta

## MODIFIED Requirements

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
