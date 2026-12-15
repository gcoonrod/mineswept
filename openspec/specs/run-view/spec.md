# run-view Specification

## Purpose

Lets a person play a run on screen: rooms played as boards with health shown, a fogged map to choose the next room from, and the run's end and restart.

## Requirements

### Requirement: Starting a run
A run SHALL start only from the profile screen (see the profile-screen capability), with a new random seed, showing its first room's board with every tile hidden, full health and floor 1.

#### Scenario: Launch
- **WHEN** the game starts and the player clicks Start with Standard at level 0
- **THEN** the first room's 9x9 board is shown with every tile hidden, and the HUD shows floor 1 of 6 and 3 health

#### Scenario: Fresh seed each run
- **WHEN** two runs are started
- **THEN** they use different seeds

### Requirement: Run HUD
While a run is played, the HUD SHALL show the current floor and the number of floors, the health left out of the maximum, the gold, the hint charges left, the relics owned, whether the current room is an elite, the run's ladder level when it isn't 0, and the run's seed, kept up to date as the run is played.

#### Scenario: Floor and health
- **WHEN** the player is in a room on the second floor with 2 health
- **THEN** the HUD shows floor 2 of 6 and 2 health

#### Scenario: Elite room
- **WHEN** the player enters an elite room
- **THEN** the HUD says the room is an elite

#### Scenario: Gold and charges
- **WHEN** the player clears the first room without using a hint
- **THEN** the HUD shows 18 gold and 2 hint charges

#### Scenario: Relics and maximum health
- **WHEN** the player owns Heart and Lantern with 4 health
- **THEN** the HUD shows 4 of 4 health and lists Heart and Lantern

#### Scenario: Ladder level
- **WHEN** the player plays a run at level 2
- **THEN** the HUD shows level 2, and a run at level 0 shows no level

### Requirement: Mine hits in a run
When a revealed mine is played back in a run, it SHALL be drawn as detonated, the HUD SHALL show the health left, and, while health remains, the board SHALL go on accepting actions.

#### Scenario: Surviving a mine
- **WHEN** the player reveals a mine with 3 health
- **THEN** the mine is drawn as detonated, the HUD shows 2 health, and the player can keep revealing tiles

### Requirement: Room cleared
When the events of a room's won board have finished playing, and the run is not over, the game SHALL pause briefly on the cleared board and then show the map screen.

#### Scenario: Board to map
- **WHEN** the player reveals the last safe tile of a room on the first floor
- **THEN** the board's final reveals play, and then the map screen is shown

### Requirement: Map screen
The map screen SHALL show every room of the map, one row per floor with the first floor at the bottom. Rooms the player has neither entered nor scouted SHALL look fogged and identical, unless they are known shops. Each room entered SHALL show its kind, with elites, shops, rests, treasures and events each drawn distinctly, and its danger number. Each scouted room SHALL look fogged and show its danger number, 0 included. Known shops SHALL be marked as shops. The current room SHALL be marked.

#### Scenario: Fog
- **WHEN** the map screen is first shown in a run
- **THEN** only the starting room shows a kind and a danger number, the room on its scout side shows only its danger number, the shops in sight are marked, and every other room is drawn as fogged, whether or not it is an elite

#### Scenario: Entered rooms
- **WHEN** the map screen is shown after entering an elite room on the second floor and clearing it
- **THEN** that room is drawn as an elite with its danger number, and it is marked as the current room

#### Scenario: Scouted zero
- **WHEN** a scouted room has danger number 0
- **THEN** it shows "0", while a fogged room shows no number

#### Scenario: Known shop
- **WHEN** a shop is known but not entered
- **THEN** it is drawn fogged with a shop mark, and with its danger number only if it is scouted

#### Scenario: Entered encounter
- **WHEN** the player enters a treasure room
- **THEN** it is drawn as a treasure with its danger number, distinct from rests, events, shops, elites and ordinary rooms, and marked as the current room

#### Scenario: Entered event
- **WHEN** the player enters an event room
- **THEN** it is drawn as an event with its danger number, distinct from rests, treasures, shops, elites and ordinary rooms

### Requirement: Choosing the next room
On the map screen, the rooms reachable from the current room SHALL be highlighted, and highlighted while the pointer is over them. Clicking a reachable room SHALL enter it. A room with a board SHALL then show its board, with every tile hidden. An encounter room SHALL keep the map screen, with the room entered, the next rooms highlighted and the encounter panel open. Clicking any other room SHALL do nothing.

#### Scenario: Enter a room
- **WHEN** the player clicks a highlighted room on the map
- **THEN** that room's board is shown with every tile hidden, and the HUD shows the next floor

#### Scenario: Unreachable room
- **WHEN** the player clicks a fogged room that is not highlighted
- **THEN** the map screen stays as it is

#### Scenario: Enter an encounter room
- **WHEN** the player clicks a highlighted room that is an encounter
- **THEN** the map screen stays, showing the room entered with its kind, the encounter panel, the rooms reachable from it highlighted, and the HUD shows the next floor

### Requirement: Map fits the window
The whole map SHALL be visible below the HUD at any window or browser size, under the same rules as a board: shrunk just enough when needed, never enlarged beyond full size, and every room responding to clicks at any zoom.

#### Scenario: Small window
- **WHEN** the map screen is shown in a window smaller than the map
- **THEN** the whole map is visible, and clicking a highlighted room enters it

### Requirement: End of a run
When the events that end a run have finished playing, the game SHALL show a banner: a victory banner when a room on the last floor was cleared, or a loss banner when health reached 0. The banner SHALL name each milestone the run earned with what it unlocks, and the ladder level it opened, if any, and SHALL offer to continue with R. No further board or map actions SHALL be accepted until the player continues.

#### Scenario: Run won
- **WHEN** the player clears a room on the last floor
- **THEN** a victory banner offering to continue is shown

#### Scenario: Run lost
- **WHEN** the player reveals a mine with 1 health left
- **THEN** the mine is drawn as detonated, the HUD shows 0 health, and a loss banner offering to continue is shown

#### Scenario: New milestone
- **WHEN** a fresh profile's run is lost on floor 3
- **THEN** the banner names "Reach floor 3" and Spyglass

#### Scenario: Level opened
- **WHEN** a profile's first won run at level 0 ends
- **THEN** the banner says level 1 is open

#### Scenario: Clicks after the end
- **WHEN** the player clicks a tile after a run-end banner appears
- **THEN** nothing changes

### Requirement: New run
Pressing R SHALL leave the run at any time, on a board, on the map screen or at the end banner, and show the profile screen, where the next run is started. Any queued playback, map screen and banner SHALL be discarded.

#### Scenario: Restart from the map
- **WHEN** the player presses R on the map screen
- **THEN** the profile screen is shown, and no board or map

#### Scenario: Restart mid-room
- **WHEN** the player presses R on a deeper floor during play
- **THEN** the profile screen is shown and no events from the old run play

### Requirement: Shop panel
While a shop is open, the map screen SHALL show a shop panel listing each item, its price and the stock left, a relic row naming the relic and its effect when the shop has one. Clicking an item SHALL buy it. An item the player can't buy, being sold out, too dear, or healing at full health, SHALL be drawn as unavailable, and clicking it SHALL change nothing. The HUD SHALL show the gold, health, charges and relics after each purchase.

#### Scenario: Shop after a board
- **WHEN** the player wins a shop room's board
- **THEN** the map screen shows the shop panel with 2 hint charges at 15 gold, 1 healing at 20 gold, and its relic at 30 gold if it has one

#### Scenario: Buying
- **WHEN** the player with 35 gold clicks the hint charge item
- **THEN** the HUD shows 20 gold and one more hint charge, and the panel shows 1 hint charge left

#### Scenario: Unavailable item
- **WHEN** the player at full health looks at the healing item
- **THEN** it is drawn as unavailable, and clicking it changes nothing

#### Scenario: No shop
- **WHEN** the map screen is shown after a room that isn't a shop
- **THEN** no shop panel is shown

#### Scenario: Buying a relic
- **WHEN** the player with 30 gold clicks the shop's relic
- **THEN** the HUD shows 0 gold and lists the relic, and the panel shows the relic sold

### Requirement: Relic offer panel
While a relic offer is open, the map screen SHALL show an offer panel with one row per relic offered, naming it and its effect. Clicking a row SHALL take that relic, after which the panel closes. Choosing a room without taking one SHALL leave the relics behind.

#### Scenario: Offer after an elite
- **WHEN** the player wins an elite room's board and the run goes on
- **THEN** the map screen shows the offer panel with the relics offered and their effects

#### Scenario: Taking a relic
- **WHEN** the player clicks a relic in the offer panel
- **THEN** the HUD lists the relic as owned, and the panel is gone

#### Scenario: No offer
- **WHEN** the map screen is shown after a room that isn't an elite
- **THEN** no offer panel is shown

### Requirement: Encounter panel
While an encounter is open, the map screen SHALL show an encounter panel titled with the encounter's kind, with one row per option, naming it and what it does. An option that cannot be chosen, such as resting at full health, SHALL be greyed. Clicking an available row SHALL choose that option, after which the panel closes; clicking a greyed row SHALL change nothing and log the refusal. Choosing a room without choosing an option SHALL leave the encounter behind.

#### Scenario: Rest panel
- **WHEN** the player with 1 of 3 health enters a rest
- **THEN** the map screen shows a "Rest" panel with one row to rest, healing 2

#### Scenario: Choosing an option
- **WHEN** the player clicks "Open" in a treasure's panel with 10 gold
- **THEN** the HUD shows 40 gold, and the panel is gone

#### Scenario: Greyed option
- **WHEN** the player at full health enters a rest
- **THEN** the rest row is greyed, and clicking it changes nothing

#### Scenario: No encounter
- **WHEN** the map screen is shown after a room that isn't an encounter
- **THEN** no encounter panel is shown

### Requirement: Event panel
For an open event, the encounter panel SHALL be titled with the event's name, with the line saying who or what it is. Each option row SHALL name the option, its cost and its gain, and name a relic gain's relic with its effect. Options that cannot be chosen SHALL be greyed, as for every encounter.

#### Scenario: Event panel
- **WHEN** the player with 10 gold and 2 hint charges enters a Sapper
- **THEN** the panel is titled "Sapper" with its line, and shows two rows: buying lessons for 20 gold, greyed, and selling notes for 1 hint charge, gaining 20 gold

#### Scenario: Relic named
- **WHEN** the player at full health enters a Shrine
- **THEN** its row shows the cost of 1 health and names the relic to be gained, with its effect

### Requirement: Puzzle rooms on the map
An entered puzzle room SHALL be drawn as a puzzle, with its danger number, distinct from every other room kind: ordinary rooms, elites, shops, rests, treasures and events.

#### Scenario: Entered puzzle
- **WHEN** the player answers a puzzle and the map screen is shown
- **THEN** the puzzle room is drawn as a puzzle with its danger number, distinct from every other kind, and marked as the current room

### Requirement: Puzzle screen
Entering a puzzle SHALL show its board on the board screen, with the revealed tiles already shown. While the puzzle is open, the HUD SHALL say the room is a puzzle, its goal, to reveal a safe tile, and its reward, naming a relic reward's relic. The player's reveal SHALL answer it, and the HUD SHALL then say whether it was solved. Then, as for any cleared board, the game SHALL pause briefly and show the map screen. A wrong answer SHALL NOT change the health shown.

#### Scenario: Puzzle on the board screen
- **WHEN** the player enters a puzzle that pays 2 hint charges
- **THEN** the board screen shows its board with 11 covered tiles, and the HUD says it is a puzzle, to reveal a safe tile, for 2 hint charges

#### Scenario: Solved
- **WHEN** the player left-clicks a covered safe tile of a puzzle that pays 40 gold
- **THEN** the tile is revealed, the HUD shows the puzzle solved and 40 gold more, and after a pause the map screen is shown

#### Scenario: Failed
- **WHEN** the player left-clicks a covered mine in a puzzle
- **THEN** the mine is shown, the HUD shows the puzzle failed with the health unchanged, and after a pause the map screen is shown

#### Scenario: No hint in a puzzle
- **WHEN** the player presses the hint key in a puzzle
- **THEN** no hint is shown, and the hint charges are unchanged
