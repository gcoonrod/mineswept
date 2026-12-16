## Why

Roadmap milestone: **v0.7 content**, card 2 of 4 (boss-board → **boss-room** → boss-view → vault-room).

A run ends today by clearing any room on floor 6, which feels like stopping rather than finishing. boss-board built the boss board, its solver and its simulator support, but nothing plays one yet. This card puts it at the end of act 1: a seventh floor holding only the boss room, which every path reaches. A run is won by beating the boss.

## What Changes

- **The boss floor.** After the map's six floors comes a seventh with a single room, the **boss room**, in the middle column. It is reachable from every room on floor 6, whatever its column. The map grid, its draws and every seed's elites, shops, encounters and scout sides stay as they are: the boss floor sits after the grid, and has no draws of its own.
- **The boss room** holds a boss board (boss-board's rules). Its size is a tuning value, fixed for every ladder level, and its seed comes from the run's seed and the room, like every room.
  - Ordinary mines cost health as on any run board, and Charm applies.
  - Revealing the boss mine **loses the run**, whatever the health left.
  - Once every safe tile is open, the board waits for the **boss mark**. The right tile **wins the run**; any other loses it.
  - The boss room earns no gold and opens no shop or offer: winning it ends the run.
  - Hints work as on any board, and are refused while the board waits for the mark.
  - Detector never flags the boss mine; Lantern works as usual.
- **BREAKING (rules):** clearing a room on floor 6 no longer wins the run; it opens the way to the boss. Elite rooms on floor 6 now offer relics, since the run goes on.
- **Tuning.** The solver's cautious-path win rate stays in its 45–55% band with the boss included. The boss room's board is tuned first, and the floor table only if the boss alone can't keep the run in the band. The other run targets are re-checked: the weaker-player target, economy, loadout balance, and the progress target.
- **Profile:** a won run now reaches floor 7, and a level's best floor may be 1 to 7. Profiles saved before this change stay valid.
- **Simulator:** simulated runs play the solver's recommended mark when the boss board waits, whichever agent plays. The run report adds the runs that reached the boss and how those ended: won, lost on the boss mine, lost by a wrong mark, or lost to health.
- **App, minimal** (boss-view adds the real look):
  - the map draws the boss room above floor 6, reachable from every floor-6 room;
  - the HUD counts 7 floors;
  - while the boss board waits, the HUD asks for the mark, and clicking a covered tile marks it;
  - the run-end banners follow the new win and loss;
  - the app's own uses of the solver's recommendation (auto-play, dev scripts) play the mark when the recommendation is one.

## Capabilities

### New Capabilities
- `boss-room`: the boss floor and its single room, the boss board in a run, how it wins or loses the run, what it earns, how hints and relics act on it, and its tuning.

### Modified Capabilities
- `run`: the run's structure (a boss room after the last map floor), moving on and winning (floor 6 no longer wins), hint charges (refused while waiting for the mark), gold (none for the boss room), board-setup relics (Detector skips the boss), and the difficulty target with the boss included.
- `dungeon-map`: the map's layout and reachable rooms, with the boss room after the last floor.
- `profile`: a won run's summary reaches floor 7, and a best floor may be up to 7.
- `sim`: simulated runs play the boss mark, and the run statistics report the boss.
- `run-view`: the map screen draws the boss room, the HUD asks for the mark and a click on a covered tile marks it, and the end-of-run banners follow the boss.

## Impact

- **Code:**
  - `mineswept-run`: the boss floor and room, `RoomKind::Boss`, entering it, the boss board, and the run won or lost on it; tuning tables.
  - `mineswept-meta`: the floor range of a profile's best floor.
  - `mineswept-sim`: the mark in simulated runs, and the boss report lines.
  - `mineswept-app`: the boss room on the map, the floor count in the HUD, the mark input and prompt, and the recommendation callers.
- **Tuning numbers** in the README change: run win rates, per-floor ends, and the economy and loadout tables.
- **Saved data:** no format change. Profiles stay at version 2, and run replays need no new syntax: the mark is a board action.
- **Not in this card:**
  - the boss board's own look, sounds and victory moment (boss-view);
  - the vault room (vault-room);
  - acts after the first.
