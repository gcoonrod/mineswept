## MODIFIED Requirements

### Requirement: Encounter kinds
An encounter room SHALL be one of these kinds: rest, treasure, event or puzzle. Rest SHALL offer one option, resting, which heals 2 health up to the maximum. Treasure SHALL offer one option, opening it, which gives 30 gold. An event SHALL offer its own options: see Choice events. A puzzle SHALL offer no options: see Puzzle boards. The heal and the gold SHALL be tuning values.

#### Scenario: Rest
- **WHEN** the player with 1 of 3 health enters a rest and rests
- **THEN** the run has 3 of 3 health

#### Scenario: Rest heals up to the maximum
- **WHEN** the player with 2 of 3 health enters a rest and rests
- **THEN** the run has 3 of 3 health

#### Scenario: Treasure
- **WHEN** the player with 10 gold enters a treasure and opens it
- **THEN** the run reports 30 gold gained and has 40 gold

#### Scenario: Puzzle has no options
- **WHEN** the player enters a puzzle and tries to choose its first option
- **THEN** the choice is refused because no encounter is open, and nothing changes

### Requirement: Rooms without a board
Every encounter room but a puzzle SHALL have no board. It SHALL be cleared as soon as it is entered, and the player SHALL be able to move on from it at once. Board actions and hints SHALL be refused in it with a reason, changing nothing.

#### Scenario: Entering an encounter room
- **WHEN** the player enters an encounter room that isn't a puzzle
- **THEN** the run reports the room entered, with its kind and danger number and no board, then the room cleared, and the encounter's options are open

#### Scenario: No board to play
- **WHEN** the player tries to reveal a tile or use a hint in an encounter room that isn't a puzzle
- **THEN** the action is refused and nothing changes

#### Scenario: Moving straight on
- **WHEN** the player enters an encounter room that isn't a puzzle and then moves on to a reachable room
- **THEN** the run enters that room

## ADDED Requirements

### Requirement: Puzzle boards
A puzzle SHALL hold a board of 6 × 6 tiles with 8 mines, with every safe tile revealed except three, and every mine covered. The board SHALL show its mine count. The revealed numbers and the mine count SHALL prove at least one of the three hidden safe tiles safe. The board's size, its mines and the number of hidden safe tiles SHALL be tuning values.

#### Scenario: Puzzle board
- **WHEN** a frontend reads the board of a puzzle just entered
- **THEN** it is 6 by 6 with 8 mines, and exactly 11 of its tiles are covered and none flagged

#### Scenario: A safe tile is proven
- **WHEN** the solver analyses the board of a puzzle just entered, for many seeds and rooms
- **THEN** in every one it proves at least one covered tile safe, exactly

### Requirement: Opening a puzzle
Entering a puzzle SHALL report the room entered with its board, then the puzzle opened with its reward. The room SHALL NOT be cleared until the puzzle is answered, and the player SHALL NOT move on before answering.

#### Scenario: Entering a puzzle
- **WHEN** the player enters a puzzle
- **THEN** the run reports the room entered, with its kind, danger number and board, and then the puzzle opened with its reward, and the room is not cleared

#### Scenario: Answer before moving on
- **WHEN** the player enters a puzzle and tries to move on without answering
- **THEN** the move is refused because the room is not cleared

### Requirement: Answering a puzzle
The player SHALL answer a puzzle by revealing one of its covered tiles, as a run action. If the tile is safe, the puzzle SHALL be solved: the run reports the tile revealed, the puzzle answered and solved, its reward gained, and the room cleared. If the tile is a mine, the puzzle SHALL be failed: the run reports the tile revealed as a mine, the puzzle answered and failed, and the room cleared, with no reward and no health lost.

#### Scenario: Solving a puzzle
- **WHEN** the player reveals a covered safe tile of a puzzle that pays 40 gold, with 10 gold
- **THEN** the run reports the puzzle solved, 40 gold gained and the room cleared, and has 50 gold

#### Scenario: Failing a puzzle
- **WHEN** the player with 2 of 3 health reveals a mine in a puzzle
- **THEN** the run reports the puzzle failed and the room cleared, gains nothing, and still has 2 of 3 health


### Requirement: Puzzle actions
Before answering, the player MAY toggle flags on a puzzle's covered tiles. Chords and hints SHALL be refused in a puzzle, changing nothing. After the answer, every further board action SHALL be refused, changing nothing.

#### Scenario: Flags before answering
- **WHEN** the player flags a covered tile of a puzzle and then reveals another
- **THEN** the flag is placed, and the reveal is the answer

#### Scenario: No chords or hints
- **WHEN** the player tries to chord a revealed number, or to use a hint, in a puzzle
- **THEN** the action is refused and nothing changes, hint charges included

#### Scenario: One answer
- **WHEN** the player answers a puzzle and then tries to reveal another covered tile
- **THEN** the reveal is refused and nothing changes

### Requirement: Puzzle rewards
Each puzzle SHALL have one reward, shown when the puzzle opens: 40 gold, 2 hint charges, or a relic, drawn with equal weights from the run's seed and the room. A relic reward SHALL name its relic when the puzzle opens, drawn from the relics not owned; when every relic is owned, the reward SHALL be 40 gold instead. Solving the puzzle SHALL gain exactly that reward. The gold and the hint charges SHALL be tuning values.

#### Scenario: Reward shown before answering
- **WHEN** the player enters a puzzle
- **THEN** the view shows its reward before any answer

#### Scenario: Relic reward
- **WHEN** the player solves a puzzle whose reward names Lantern
- **THEN** the run reports Lantern taken, and owns it

#### Scenario: No relic left
- **WHEN** the player owns every relic and enters a puzzle whose reward would be a relic
- **THEN** its reward is 40 gold

### Requirement: Puzzles from the seed
A puzzle's board, its hidden tiles and its reward SHALL be determined by the run's seed, the room and the relics owned when it is entered, however the run reached it. Two runs with the same seed entering the same puzzle room with the same relics SHALL see the same puzzle and reward.

#### Scenario: Same seed, same puzzle
- **WHEN** two runs with the same seed and no relics enter the same puzzle room by different paths
- **THEN** both show the same board, with the same tiles covered, and the same reward
