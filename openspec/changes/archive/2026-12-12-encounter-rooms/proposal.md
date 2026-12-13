# Proposal: encounter-rooms

Milestone: v0.5 encounters. This is the first of four cards: encounter-rooms, then choice-events and puzzle-encounters (in either order), then encounter-tuning.

## Why

Today every room in a run is a board: ordinary, elite or shop, the shop being a board with a shop after it. v0.5 brings encounters, rooms that offer something other than a board to clear. Before any encounter content can be written, the game needs a room that has no board. That means the map placing such rooms, the run clearing them, the app showing them and the simulator playing them.

This card builds that foundation with the two simplest encounters, rest and treasure. They prove the whole flow without content design getting in the way. Placement and rewards are tuning tables from the start, because they are expected to change after play testing.

## What Changes

- **Encounter rooms on the map (`dungeon-map`):**
  - Each of floors 2 to 5 has one encounter room, in a column with no elite and no shop. Floors 1 and 6 have none.
  - Each encounter room is a rest or a treasure.
  - An encounter room is hidden until entered: the fog shows nothing new, and danger numbers still count only elites.
  - Placement is drawn after the shops, with a fixed number of draws per floor. Existing seeds keep their elites, scout sides and shops, and changing a tuning table never moves another part of the map.
- **Tuning tables (`run` crate):**
  - `ENCOUNTER_CHANCE`: the chance, by floor, that a floor has an encounter. It starts at `[0, 100, 100, 100, 100, 0]`.
  - `ENCOUNTER_WEIGHTS`: the weights of each kind, by floor. It starts with rest and treasure even.
  - `REST_HEAL`: 2 health to start.
  - `TREASURE_GOLD`: 30 gold to start.
  - These are starting values. encounter-tuning sets the final ones.
- **Rooms without a board (`run`, new `encounters`):**
  - An encounter room has no board, and is cleared as soon as it is entered.
  - It offers one or more options, and choosing one is a run action. Moving on without choosing leaves the encounter behind, as with a relic offer.
  - Board actions and hints are refused in a room without a board.
  - Encounter rooms earn no room gold, and so no Purse bonus either; their options are their reward.
  - Rest's one option heals `REST_HEAL`, up to the maximum. It is refused at full health.
  - Treasure's one option gives `TREASURE_GOLD`.
- **Elite chances stay exact (`dungeon-map`):** an entered room's kind now also hints at the elite count on its floor. An encounter is likelier where fewer columns are free, and an ordinary room likelier where more are. The chance calculator mirrors the new draw, as it already does for shops.
- **App (`run-view`):**
  - Entering an encounter room keeps the map screen, with the room drawn as its kind.
  - A panel beside the map offers the encounter's options, much like the relic offer panel. Clicking an option takes it, and clicking a reachable room moves on.
- **Dev scripts (`dev-tools`):** a `choose:N` step clicks option N in the encounter panel.
- **Simulator (`sim`):**
  - The simulated player rests when hurt and always opens treasure.
  - Run statistics add encounter rooms entered per run, rests taken and treasure gold per run.
- **Targets deferred to encounter-tuning (decided during implementation):** with encounters, the solver wins 57.5% (target 45–55%) and the shop relic gains under 0.05 floors per purchase. Lower rest and treasure values didn't help, because the rise comes from the boards encounter rooms replace. This card lands with these two misses recorded, and the ignored `difficulty` and `economy` tests fail on develop until encounter-tuning restores them, before the v0.5.0 release. CI doesn't run the ignored tests.

## Capabilities

### New Capabilities

- `encounters`: rooms without a board. Covers the encounter kinds, their options, choosing an option, and what rest and treasure do. Choice events and puzzle encounters will extend it.

### Modified Capabilities

- `dungeon-map`:
  - Map layout: rooms can be ordinary, elite, shop or encounter.
  - Map from the seed: encounters too, without moving elites, scout sides or shops.
  - Elite chances: exact with encounter rooms.
  - New "Encounter rooms" requirement: placement, kinds, tuning tables and hidden kinds.
- `run`:
  - Moving on: encounter rooms are cleared on entry, and their options close when the player moves on.
  - Run view: exposes whether the room has a board, and the open encounter.
  - Gold: encounter rooms earn no room gold.
- `run-view`:
  - Map screen: encounter rooms are drawn by kind once entered.
  - Choosing the next room: entering an encounter room stays on the map.
  - New "Encounter panel" requirement.
- `dev-tools`: Run script steps gains `choose:N`, and `solve` does nothing in a room without a board.
- `sim`:
  - Simulated runs: the board agent plays only rooms with a board.
  - Run statistics: encounter numbers.
  - New "Encounters in simulated runs" requirement.

## Impact

- **`crates/run`:**
  - `map.rs`: a `RoomKind::Encounter(Encounter)` variant, the encounter draw and the tuning tables.
  - `lib.rs`: `Run.board` becomes optional. A `Choose` action, an open-encounter state and new rejections are added, and `RoomEntered` carries the board only when there is one.
  - `chances.rs`: mirrors the encounter draw.
  - `tests.rs`: new tests.
- **`crates/app`:**
  - `game.rs`, `anim.rs`: the room-entry flow.
  - `map_view.rs`: rest and treasure tiles.
  - `panel.rs`: the encounter panel.
  - `dev/script.rs`: `choose:N`.
- **`crates/sim`:** `runs.rs` and `main.rs`: an encounter policy, the statistics and the report lines.
- **Replays:** maps gain encounter rooms, so a given seed's runs change. Old action lists may no longer replay; runs still replay exactly within a version.
- **README:** room kinds, the map legend, the rest and treasure rules and the re-measured runs table.
- **Not in this card:**
  - choice events and puzzle encounters (cards 2 and 3);
  - showing encounters on the map before they are entered;
  - bosses.
