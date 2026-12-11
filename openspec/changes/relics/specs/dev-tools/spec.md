## MODIFIED Requirements

### Requirement: Run script steps
Scripts SHALL support steps for runs. `enter:C` SHALL choose the room in column C on the next floor directly. `pick:C` SHALL click that room on the map screen through the same pointer handling a player uses. `solve` SHALL play the solver's moves on the current room's board until it is won or the run ends. `buy:hint`, `buy:heal` and `buy:relic` SHALL click that item in the open shop's panel. `take:NAME` SHALL click that relic in the open offer panel.

#### Scenario: Clearing a room and choosing the next
- **WHEN** a script runs `solve`, then `pick:2`, then `state`
- **THEN** the first room is cleared, the map screen is shown, the room in column 2 of the second floor is entered, and the logged state is playing

#### Scenario: Choosing directly
- **WHEN** a script runs `solve`, then `enter:3`, then `hud`
- **THEN** the logged HUD text shows floor 2

#### Scenario: Unreachable column
- **WHEN** a script runs `solve` and then `enter:0`
- **THEN** the run refuses it, the map screen stays, and the refusal is logged

#### Scenario: Buying
- **WHEN** a script clears a shop room's board, then runs `buy:hint` and `hud`
- **THEN** the logged HUD text shows 15 gold fewer and one more hint charge

#### Scenario: Nothing to buy
- **WHEN** a script runs `buy:hint` where no shop is open
- **THEN** nothing changes, and the refusal is logged

#### Scenario: Taking a relic
- **WHEN** a script clears an elite room's board, then runs `take:` with an offered relic's name and `hud`
- **THEN** the logged HUD text lists that relic

#### Scenario: Nothing to take
- **WHEN** a script runs `take:heart` where no offer holds Heart
- **THEN** nothing changes, and the refusal is logged

### Requirement: Inspection steps
Scripts SHALL support inspection steps. `dump` logs what is drawn as a text grid: the tiles of the board, or the rooms of the map on the map screen, with scouted rooms and known shops marked apart from entered and fogged ones, an open shop's stock, an open relic offer, and the relics owned. `hud` logs the HUD and banner text. `state` logs whether a board is being played, the map is shown, or the game is over. `shot:PATH` saves a screenshot to PATH and waits until it is written.

#### Scenario: Dump reflects the screen
- **WHEN** a script flags tile (0,0) and then runs `dump`
- **THEN** the logged grid shows a flag at (0,0) and hidden markers on untouched tiles

#### Scenario: Dump on the map
- **WHEN** a script runs `solve` and then `dump`
- **THEN** the logged grid shows the map, with the starting room's kind and danger number, the scouted room's danger number, the known shops, the reachable rooms marked, and every other room fogged

#### Scenario: HUD text
- **WHEN** a script places a flag and then runs `hud`
- **THEN** the logged HUD text shows one flag placed

#### Scenario: Dump with an offer
- **WHEN** a script clears an elite room's board and runs `dump`
- **THEN** the logged map is followed by the relics offered
