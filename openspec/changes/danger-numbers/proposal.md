# Proposal

## Why

`run-sim` found that danger numbers don't help the player choose a room. When the player picks the next room, the current room's number counts all three reachable rooms alike: it tells how many elites lie ahead, but not which rooms they're in. No earlier room touches the next floor. So a player who reads the map enters as many elites as one who picks rooms at random (1.45 against 1.44 per run, measured).

A model of other mechanics, using the exact elite-chance calculation, measured elites entered per run by a careful player, against 1.44 for random paths:
- Counting only the three rooms ahead: 1.48.
- One room beside the entered room also showing its number: 0.67.
- Both side rooms showing their numbers: 0.24.
- The three reachable rooms showing their numbers: 0.13.

The single side room makes reading the map pay off while keeping risk, and it is the one chosen. This belongs in **v0.3 (dungeon + fogged map)**: the fogged map is the milestone's point, and `release/0.3.0` waits on it.

## What Changes

- **Scouted rooms:**
  - Each room gets a scout side, left or right, from the map's seed. At the map's edges it is the only side there is.
  - Entering a room reveals the danger number of the neighbouring room on its scout side, on the same floor. The kind of that room stays hidden.
  - Map generation draws the scout sides after the elites, so every seed keeps its elites and the pinned map stays the same.
- **Fog:** the player's view gains scouted rooms, which show a danger number and no kind (`MapTile::Scouted`).
- **Elite chances:** these use scouted numbers too. The calculation already handles a number without a kind.
- **Map screen:** a scouted room is drawn fogged with its number, distinct from entered rooms, and a scouted 0 shows as "0". The script `dump` marks scouted rooms.
- **Simulator:** cautious paths have to measurably beat random ones: over 2,000 solver runs, they enter at most three quarters as many elites per run.
- **Retune:** fewer elites make runs easier. The `FLOORS` mine counts and the elite bonus get retuned so the `run` difficulty target holds again: the solver with cautious paths wins 45–55% of 2,000 runs, and the rules agent with random paths ends most runs on floors 1 to 4. Health stays at 3, and board sizes stay as they are.
- **README:** document scouting, and the new measurements and floor table.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `dungeon-map`:
  - New requirement for scouted rooms.
  - Fog: scouted rooms show their number but not their kind.
  - Map from the seed: scout sides come from the seed, and the pinned map keeps its elites and pins its scout sides.
- `run-view`: the map screen draws scouted rooms.
- `dev-tools`: `dump` on the map shows scouted rooms.
- `sim`: path policies, so that cautious paths measurably beat random ones.

## Out of scope

- **Rewards for elites, and other room types** (v0.4 and later). Once elites give rewards, avoiding them becomes a choice rather than always right, and the scouting strength may be revisited then.
- **Showing elite chances in the game.**
- **Changing how danger numbers are counted.** A room still counts its up to 8 neighbours.

## Impact

- **`crates/run`:**
  - `Map` gains scout sides;
  - `MapView::tile` gains `MapTile::Scouted`, which is a public API change;
  - `elite_chances` includes scouted rooms;
  - tests, pins and docs are updated;
  - `FLOORS` and `elite_config` are retuned.
- **`crates/sim`:** a test that cautious paths beat random ones, the ignored difficulty test re-run, and the README tables.
- **`crates/app`:** `room_look` and the script `map_dump` handle scouted rooms. Rules stay out of Bevy.
- **No new dependencies.** Existing run replays and seeds keep their maps and boards. Only what the player sees, and the mine counts, change.
