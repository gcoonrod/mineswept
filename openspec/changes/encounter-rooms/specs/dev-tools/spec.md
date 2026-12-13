## ADDED Requirements

### Requirement: Encounter script steps
Scripts SHALL support a `choose:N` step, which clicks the N-th option, counting from 1, in the open encounter panel. In a room without a board, `solve` SHALL do nothing.

#### Scenario: Choosing an encounter option
- **WHEN** a script enters a treasure room, then runs `choose:1` and `hud`
- **THEN** the logged HUD text shows 30 gold more

#### Scenario: Nothing to choose
- **WHEN** a script runs `choose:1` where no encounter is open
- **THEN** nothing changes, and the refusal is logged

#### Scenario: Solve without a board
- **WHEN** a script enters an encounter room, then runs `solve` and `state`
- **THEN** nothing is played, and the logged state is the map screen
