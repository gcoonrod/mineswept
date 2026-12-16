## Context

See proposal.md for the why. Crates touched: `mineswept-core` (one owner-side query), `mineswept-run` (the rules), `mineswept-meta` (a range check), `mineswept-sim` (the mark and the report), `mineswept-app` (the minimal view and input). The game rules stay out of Bevy: the app reads the run's view and sends run actions, as today.

Where things stand:
- **The map** (`run::map`) is a fixed grid, `[[_; MAP_WIDTH]; FLOOR_COUNT]`, with `FLOOR_COUNT = FLOORS.len() = 6`. Its draws (elites, scout sides, shops, encounters) are pinned per seed by tests. `Map::reachable` lists the touching rooms on the next floor and stops at the last floor; `MapPos::on_map` checks against the grid.
- **Winning** happens in three places in `Run`, all keyed on `room.floor + 1 == FLOOR_COUNT`: `play_board` (a won board), `enter` (an encounter on the last floor, which the tables never place), and `play_puzzle`.
- **Room boards** come from `room_board(seed, room, kind, level)`: `room_config` by floor, kind and level, seeded with `room_seed(seed, room)`, surviving mines. A run board is never lost today: health ends the run, not the board.
- **Board-setup relics** draw from the run's seed and the room (`relics::draw_rng`). Detector picks among hidden mines (`relics::detector_tile`), through the board's owner API (`Board::mine_at`).
- **boss-board** gave `Board::with_boss`, `BoardStatus::AwaitingMark`, `Action::MarkBoss`, the game-over details (`hit`, `boss`, `mark`) and `Recommendation.mark`. The simulator's single-board game loop already plays the mark; its run loop (`sim::runs`) doesn't.
- **The profile** summarises a run's floor from its `RoomEntered` events, and checks a best floor against `FLOOR_COUNT` when reading (`meta::format`).
- **The app** draws the map from `FLOOR_COUNT × MAP_WIDTH`, labels the HUD with `run.floor_count()`, and calls `Analysis::recommend()` for hint glows, auto-play and dev scripts. Each caller reveals `rec.pos`.

## Goals / Non-Goals

**Goals:**
- Every map draw, every room seed and every ordinary board stays bit for bit as it is. Only the rules for the end of a run change.
- One boss size for every ladder level, tuned with the simulator.
- develop stays playable end to end in the app.

**Non-Goals:**
- No boss look: no boss art or tile, sounds, a 9's own colour, or a confirmation before the mark. These are boss-view's.
- No new saved-data format: profiles stay at version 2, and run replays need nothing new.
- No ladder rules for the boss: levels leave the boss board alone. A harder boss up the ladder can come with a later card, from the numbers recorded here.

## Decisions

### 1. The boss room sits after the grid, not in it

The grid stays 6 × 5, and `FLOOR_COUNT` keeps meaning the grid's floors. The boss room is `MapPos::new(BOSS_FLOOR, START_COLUMN)`, with `BOSS_FLOOR = FLOOR_COUNT`, and `RUN_FLOORS = FLOOR_COUNT + 1` counts the run's floors.
- `Map::kind` returns a new `RoomKind::Boss` for the boss room. `Map::reachable` returns only the boss room from the grid's last floor, and nothing from the boss room. `MapPos::on_map` stays about the grid.
- `room_seed` already depends only on the run's seed and the position. The boss room's index (6 × 5 + 2) is new, so no existing room's seed moves.
- The map makes no draw for the boss floor, so every pinned map holds unchanged.

**Why not a seventh grid row** with four rooms walled off: every per-floor table (`ENCOUNTER_CHANCE`, `ENCOUNTER_WEIGHTS`, `has_shop`, elite counts, the elite-chance solver) would need a seventh entry and a special case. The map's draw order would need care to keep seeds pinned, and danger numbers would count a row of non-rooms. A room after the grid touches only `kind`, `reachable` and the view.

**Entering it** takes `RunAction::Enter(START_COLUMN)` from any column of floor 6: the action already names a column, and the boss room has one. Any other column is refused as unreachable.

### 2. The boss board in a run

`room_config` returns `BOSS_BOARD`, a tuning constant, for `RoomKind::Boss` at every level. `room_board` then builds it with `Board::with_boss(config, room_seed(..), MineHits::Survive)`.

The run's board loop (`play_board`) gains one check, before the health check: a board whose status is `Lost` ends the run (`RunLost`). Only a boss board can be lost, either by revealing the boss or by a wrong mark. Health is untouched, and the board's own events carry how it was lost.
- **Charm** is unaffected: it absorbs an ordinary mine's `MineRevealed`, and revealing the boss isn't one, so Charm stays ready.
- **Winning:** `cleared()` is still "board won". For the boss room, clearing it pushes `RoomCleared` and `RunWon`, and skips gold, shop and offer.
- **The last-floor checks** become `kind == RoomKind::Boss` in `play_board`. They're dropped from `enter` and `play_puzzle`, since neither can happen on the boss floor. A floor-6 elite therefore offers relics, as any elite whose run goes on.
- **Hints** are refused with the existing `NothingToHint` when the board waits for the mark, as for a won board.

### 3. Detector skips the boss, through one new owner query

`Board::boss_at(pos) -> Option<bool>` joins `mine_at` on the owner side: `None` off the board or before the first reveal, `Some(false)` on an ordinary board. `relics::detector_tile` filters out the boss before picking. On an ordinary board the candidate list is unchanged, so every existing Detector pick stays the same, and a test checks that.

**Why not on `BoardView`:** the view is what the player sees, and the boss is hidden. The run's relics already use the owner API.

### 4. Tuning: the boss first, then floor 6 if needed

1. Start at `BOSS_BOARD = 16 × 16 × 40`. boss-board measured the solver at 84.9% there with the classic rules, and a run board survives ordinary mines, so it should do better in a run.
2. Measure with `runs --agent solver --path cautious --runs 2000`. Check the win rate (45–55%) and the boss rate (at least 80% of the runs that reach it).
3. Adjust `BOSS_BOARD`'s mines, then its size. The floor table changes only if no boss size meets both targets.
4. Re-run the other targets in their own release tests: the weaker player, economy, loadout balance, ladder and progress. Record all of it in tasks.md and the README.

**Why at least 80% at the boss:** the band alone would allow a near-coin-flip boss after a cheap act. A boss the solver usually beats keeps a run's outcome about the whole act, with the boss as the last hurdle. The 45–55% band was the user's choice; the 80% floor is this design's assumption, so it can move if tuning shows it fights the band.

### 5. The simulator plays the mark in runs, and counts the boss

`sim::runs` plays a board until it's won, lost or the run ends. When the board waits for the mark, it plays `Action::MarkBoss` from the solver's recommendation, whichever agent plays, as the single-board loop does. With `--hints`, no charge is spent on the mark.

The run record gains the boss's ending, read from the board's game-over details: beaten, lost on the boss, wrong mark, lost to health, or not reached. The report adds:
- the runs that reached the boss;
- how those ended (beaten, lost on the boss, wrong mark, lost to health, abandoned);
- floor 7 in the per-floor ends.

`floors_cleared` uses `RUN_FLOORS`.

### 6. The app's minimum

- **Map:** `map_view` draws the boss room centred above the last row, in a new colour and labelled "Boss", always visible. Reachability highlighting reads `Map::reachable` as today, so it lights the boss room from every floor-6 room. `Map fits the window` takes one more row into account.
- **HUD:** shows "floor N of 7" through `floor_count()`. While the board waits, the status line says "Mark the boss: click a covered tile".
- **Input:** while the board waits, a click on a covered tile, with either button, sends `RunAction::Board(Action::MarkBoss(pos))`. A click on a revealed tile does nothing.
- **Recommendation callers** (hint glow, auto-play, dev scripts): when `rec.mark`, they send `MarkBoss` instead of `Reveal`, or glow the tile without revealing it.
- **Numbers up to 9:** `number_color` already falls back to grey from 8 up, so a 9 shows. Its own colour is boss-view's.
- **Run end:** the banner already follows `RunWon` and `RunLost`. A board lost in a run is new to the playback, so its game-over reveal (the mines shown) needs a check: see Risks.

## Risks / Trade-offs

- **[Run tests pinned to a floor-6 victory]** → The run and sim tests that play to `RunWon` on floor 6 change deliberately, and the change is breaking. Each changed test says why, and the map and board pins stay untouched as the proof that nothing else moved.
- **[A lost board in a run is new to the app's playback]** → Run boards never ended in `Lost` before, so the app may never have played a lost board's mine reveal in a run. A dev script plays a run into the boss and loses it, and the screenshot is checked.
- **[Tuning moves other targets]** → The boss only adds a hurdle at the end, so earlier floors' statistics hold, but the run win rate feeds the economy, loadout and progress targets. All their release tests run again, and any that leave their band come back to the user before anything else is retuned.
- **[An accidental click marks the boss]** → In the minimal app, one click while waiting is final. The HUD prompt makes the state clear, and boss-view adds a confirmation.
- **[The rules agent near the boss]** → It reads the boss's numbers as ordinary, so it can walk into the boss. That's fine for a baseline; its weaker-player target only counts floors 1 to 4.

## Migration Plan

No data migration: profiles saved before this change read as they are, since a best floor of 6 is still in range. Rollback is reverting the merge. Profiles written after it may then hold a best floor of 7, which an older build refuses as out of range. That's acceptable on develop, and noted in the PR.
