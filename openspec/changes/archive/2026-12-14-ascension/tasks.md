# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/ascension` (from `develop`), verify that `scripts/ci.sh` passes before any change.

## 2. The ladder in the run (`crates/run`)

- [x] 2.1 Add `ladder.rs` with `MAX_LEVEL`, the modifier constants and their helpers, and `RunSetup.level` with `at_level` (design, Decision 1). Re-export from `lib.rs`; update the setup module docs. Tests:
  - "Levels stack" at level 5;
  - each helper below, at and above its threshold;
  - the rounding: 57, 63, 119 mines; 19, 25, 38 gold.
- [x] 2.2 Health and hints by level: `relics::max_health(owned, level)`, the starting health, and `ladder::starting_hints` (design, Decision 2). Tests:
  - "Level 5 health" with Heart;
  - "Level 4 hints" for every loadout;
  - healing, rests and event heals cap at the level's maximum.
- [x] 2.3 Boards by level: `floor_config`, and `elite_config` and `room_config` taking the level, used by the run for every room. Tests:
  - "Level 3 elite board";
  - "Harder with depth" holds at every level.
- [x] 2.4 Elites by level: `Map::generate_with` takes the level; the map and map view keep `extra_elites`; `chances.rs` weighs layouts by it (design, Decision 3). Tests:
  - "More elites up the ladder", with a shop column free on every shop floor;
  - "Up the ladder": the counting tests at level 2;
  - levels 0 and 1 give identical maps.
- [x] 2.5 Prices by level: `ShopItem::price_at`, `RunView::price`, and buying and refusals using the level's price. Tests:
  - "Level 1 prices", "Level 0 prices";
  - a purchase refused for lack of gold at the raised price.
- [x] 2.6 "Level 0 unchanged": every existing run test and pin passes untouched, and a level 0 setup equals `RunSetup::DEFAULT`. "Level shown" in the run view. Verify `cargo test -p mineswept-run` and clippy.

## 3. Profiles and levels (`crates/meta`)

- [x] 3.1 `Tally::with_setup(setup)` and `RunSummary::from_events_with(setup, events)` take the level from the setup (design, Decision 4). Update the existing summary tests, and add one summarising a level 2 run.
- [x] 3.2 `Profile::levels_unlocked`, and `Profile::setup(loadout, level)` with the `Locked` enum replacing `LockedLoadout`. Tests:
  - "New profile", "Win opens the next level", "Losses open nothing", "Top of the ladder";
  - "Locked level";
  - the updated unlocks setup scenarios at level 0.
- [x] 3.3 Reading checks for "Level above the ladder" and "Level no win opened". Update the round-trip tests to record only at open levels. Update the format module docs and the crate docs. Verify `cargo test -p mineswept-meta` and clippy.

## 4. Simulator (`crates/sim`)

- [x] 4.1 Prices in the simulator's shopping from the run (design, Decision 5). The tally starts from `options.setup` with its level. `progress` uses `setup(Standard, 0)`.
- [x] 4.2 `runs --level N`: the flag, the header text, the usage text, and `--profile` refused above level 0. CLI tests:
  - "Level run", "Level 0 unchanged", "Level above the ladder";
  - "Profile at a locked level".
- [x] 4.3 Add the ignored release test `ladder`. Run it with the other target tests (`cargo test --release -p mineswept-sim -- --ignored --nocapture`), and record each level's win rate here. If the target misses (a level above the one below; levels 1, 2, 3 or 5 not lower; level 5 below 5%), stop and bring the measurements and a proposed change to the user. The other targets must pass unchanged.

  First measurement, with the order of the first draft (health at 1, prices at 4, no hints at 5), solver without hints: 51.1%, 29.6%, 21.1%, 10.2%, 8.3%, 8.3%; with hints, 43.0%, 21.6%, 12.7%, 5.3%, 4.8%, 4.8%. It missed the first draft's target. The user chose to reorder (prices, elites, mines, no hints, health) and to measure without hints, with level 4 exempt from falling.

  Measured after reordering (solver, cautious, no hints, 2,000 runs, seed 0): level 0 51.1%, 1 50.5%, 2 34.4%, 3 20.9%, 4 20.9%, 5 8.3%. The target passes, as do difficulty, scouting_pays, economy, loadouts_balanced and progression, unchanged.

## 5. App (`crates/app`)

- [x] 5.1 The shop panel shows `view.price(item)`.
- [x] 5.2 `MINESWEPT_LEVEL` in `DevPlugin::from_vars`, with unit tests for a level, a bad value and the default. Run the app at `MINESWEPT_LEVEL=5` with a script that opens a shop, and check the health and the prices shown ("Level in the app", "Shop prices shown", "Bad level").

## 6. Docs and wrap-up

- [x] 6.1 Update the README:
  - a Ladder section: the table of levels, how levels open, and the measured win rates;
  - `--level` in the simulator table;
  - `MINESWEPT_LEVEL` in the developer variables;
  - the profile's reading checks.
- [x] 6.2 Run `scripts/ci.sh` and the release target tests, and record the results here.

  `scripts/ci.sh`: all checks passed. Release targets (147 s): difficulty, scouting_pays, economy, loadouts_balanced, progression and ladder all pass; numbers under 4.3. In the app, `MINESWEPT_LEVEL=5` starts at Health 2/2 with no hints, a shop lists 19, 25 and 38 gold, and a hint charge costs 19; `MINESWEPT_LEVEL=9` warns and plays level 0.
- [x] 6.3 Push `feature/ascension` and open a pull request into `develop`, with approval.

## Workflow follow-up

- Merge the pull request from `feature/ascension` into `develop`, with approval.
- Archive the change:
  - create the new `ladder` main spec by hand;
  - sync the run, dungeon-map, unlocks, profile, sim and dev-tools deltas;
  - check that `openspec validate --specs --strict` passes;
  - push the archive commit to `develop`, with approval.
- Next card: profile-screen (choose a loadout and level, see unlocks and records, save the profile on desktop and web).
