# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/run-setup` (from `develop`), verify that `scripts/ci.sh` passes before any change.

## 2. Setup types and default runs (`crates/run`)

- [x] 2.1 Add `RelicPool` and `EventPool` (`u16` bitmasks with `FULL`, `contains`, `with`, `iter` and `FromIterator`) and `RunSetup` with its `Default` (design, Decision 1). Add `Run::with_setup`, `Run::replay_with` and `RunView::setup()`. Make `Run::new` and `Run::replay` use the default setup. Tests:
  - "Default setup": `Run::new(seed) == Run::with_setup(seed, RunSetup::default())` over 100 seeds;
  - "Setup shown";
  - "Replay with a setup";
  - pool round trips through `iter` and `FromIterator`.

  Every existing `run` test passes unchanged.

## 3. Pools (`crates/run`)

- [x] 3.1 Replace `unowned` with `available(pool, owned)`, and pass the relic pool to `offer`, `shop_relic`, `event_relic` and `Puzzle::generate` (design, Decision 2). Tests:
  - "Full pool unchanged": the old and new draws agree for every room of 1,000 seeds, with no relics owned and with some owned;
  - "Only pooled relics": scripted runs through elites, shops, events and puzzles with a four-relic pool;
  - "Pool used up".
- [x] 3.2 Add the event pool to `Map::generate_with`, with the placement rule of design Decision 3, keeping `Map::generate(seed)` on the full pool. Tests:
  - "Only pooled events" and no repeats over 10,000 seeds with a three-event pool;
  - "Pool used up" with a one-event pool, using a seed with two event rooms found by search and recorded in the test;
  - "Full pool unchanged" against the pinned maps;
  - "Pools don't move the map";
  - the existing "Tables don't move events" test unchanged.

## 4. Loadouts (`crates/run`)

- [x] 4.1 Add `Loadout` with its starting values and tuning constant, and start runs from the loadout, taking its relic through `take_relic` with no event (design, Decision 4). Tests:
  - "Scout", including shops seen three floors ahead from the first room;
  - "Hoarder";
  - "Starting relic outside the pool";
  - a Scout run never offered Compass over 1,000 seeds;
  - the Relics scenario "A new run has none" for Standard.
- [x] 4.2 Verify: `cargo test -p mineswept-run` and clippy pass, and the crate docs describe setups, pools and loadouts.

## 5. Simulator (`crates/sim`)

- [x] 5.1 Add `setup` to `RunOptions`, used by `play_run`. Add `--loadout`, `--relics` and `--events` to `runs`, the non-default header parts, and the usage text (design, Decision 5). CLI tests:
  - "Default setup unchanged";
  - "Loadout run";
  - "Pools named", checking that relics gained stay in the pool;
  - "Unknown name" for a loadout, a relic and an event.
- [x] 5.2 Add the ignored release test `loadouts_balanced`. Run it with the other target tests (`cargo test --release -p mineswept-sim -- --ignored --nocapture`). Record each loadout's win rate and interval here. If Scout or Hoarder is outside ±5 points of Standard, tune only that loadout's constants, re-run, and record each attempt. The other targets must pass unchanged.

  Results (solver, cautious paths, 2,000 runs, base seed 0; Standard wins 51.1%, 95% CI 49.0% to 53.3%):

  | Attempt | Scout | Hoarder |
  |---|---|---|
  | 1. Draft: Scout with Spyglass and 0 hints; Hoarder with 60 gold and maximum health 2 | 67.3% (65.2–69.3), **+16.2** | 30.8% (28.8–32.8), **−20.4** |
  | Hoarder with 120, 200 or 300 gold | | 30.8% each: gold beyond 60 buys nothing |
  | Scout with Spyglass and maximum health 2 | 38.9%, −12.2 | |
  | 2. Kept: Scout with Compass and 0 hints; Hoarder with 60 gold and 0 hints | 52.5% (50.3–54.7), **+1.4** | 52.2% (50.0–54.4), **+1.1** |

  Attempt 1 was beyond what tuning a loadout's own numbers could fix, so the loadouts' content was changed with the user's approval, and the proposal, the run spec and the design were updated to match. With `--hints`: Standard 43.0%, Scout 43.1%, Hoarder 49.9%. The other targets pass unchanged: difficulty (solver 51.1%), scouting_pays and economy.

## 6. App (`crates/app`)

- [x] 6.1 Add `setup` to `Settings`, pass it to `Run::with_setup` in `Game::new`, and read `MINESWEPT_LOADOUT` in `DevPlugin::from_vars` (design, Decision 6). Tests through `from_vars`: "Scout in the app" (settings carry the loadout) and "Unknown loadout" (a warning, and the default kept). Verify that a restart keeps the setup.
- [x] 6.2 Play scripted dev runs with `MINESWEPT_LOADOUT=scout` and `MINESWEPT_LOADOUT=hoarder` (`MINESWEPT_SCRIPT` with `hud`, `dump` and a screenshot). Check that the HUD shows Compass and 0 hints, and 60 gold and 0 hints. Record the seeds and results here.

  Results, seed 7, script `hud solve dump hud shot:…` (run outside the sandbox, which blocks the GPU):
  - `scout`: "Health 3/3   Gold 0 … Hints 0", "Relics: Compass". After the first room, the map shows shops on floors 2, 3 and 4 (Compass's three floors).
  - `hoarder`: "Health 3/3   Gold 60 … Hints 0"; 78 gold after the first room.
  - Restart (`key:r`) with `scout`: the new run (random seed) still shows "Relics: Compass" and 0 hints.
  - `knight`: warns `MINESWEPT_LOADOUT="knight" is not one of standard, scout, hoarder; using standard`, and the HUD shows 2 hints.

## 7. Docs and wrap-up

- [x] 7.1 Update the README:
  - the run setup and loadouts in the Runs section;
  - the new `runs` flags in the simulator table and Simulated runs;
  - `MINESWEPT_LOADOUT` in the developer tools;
  - the loadout win rates.
- [x] 7.2 Run `scripts/ci.sh` and the release target tests, and record the results here.

  `scripts/ci.sh`: all checks passed. Release target tests: 4 passed in 144 s. difficulty: solver 51.1% (49.0–53.3). scouting_pays, economy (fallible 8.5%, 8.1%, 8.1% on base seeds 0 to 2), and loadouts_balanced: Scout 52.5%, Hoarder 52.2%.
- [x] 7.3 Push `feature/run-setup` and open a pull request into `develop`, with approval.

## Workflow follow-up

- Merge the pull request from `feature/run-setup` into `develop`, with approval.
- Archive the change: sync the run, encounters, sim and dev-tools deltas, check that `openspec validate --specs --strict` passes, and push the archive commit to `develop`, with approval.
- Next card: milestones-unlocks (the fresh-profile pools, milestones, and unlocking loadouts, using `--relics` and `--events` to measure the fresh pool).
