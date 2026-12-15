## MODIFIED Requirements

### Requirement: Hints before and after play
A board not yet started SHALL get its central tile as a safe hint, since the first reveal is always safe. A won or lost board SHALL get no hint, and neither SHALL a boss board waiting for the boss mark: the mark is the player's to find.

#### Scenario: New board
- **WHEN** a hint is asked for a board not started
- **THEN** the hint is the central tile, as a safe hint

#### Scenario: Finished board
- **WHEN** a hint is asked for a won or lost board
- **THEN** there is no hint

#### Scenario: Waiting for the mark
- **WHEN** a hint is asked for a boss board waiting for the mark
- **THEN** there is no hint
