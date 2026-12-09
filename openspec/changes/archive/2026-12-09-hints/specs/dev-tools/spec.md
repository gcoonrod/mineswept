# Spec Delta

## MODIFIED Requirements

### Requirement: Script steps
Scripts SHALL support these steps. `rX,Y`, `fX,Y` and `cX,Y` send a reveal, flag toggle or chord directly. `LX,Y`, `RX,Y` and `MX,Y` click a tile with the left, right or middle button through the same pointer handling a player uses. `key:r` presses the restart key, and `key:h` presses the hint key.

#### Scenario: Synthetic click uses player input handling
- **WHEN** a script runs `L4,4` on a new board
- **THEN** tile (4,4) is revealed exactly as if the player had left-clicked it

#### Scenario: Restart key
- **WHEN** a script runs `key:r` after a loss
- **THEN** a new board starts

#### Scenario: Hint key
- **WHEN** a script runs `key:h` on a board in progress and then `hud`
- **THEN** the logged HUD text shows the hint
