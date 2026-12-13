# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/choice-events` (from `develop`), verify that `scripts/ci.sh` passes before any change.

## 2. Options as trades (`crates/run`)

- [x] 2.1 In `encounters.rs`, replace the `EncounterOption` enum with `{ label, cost: Cost, gain: Gain }` (design, Decision 2), and express rest and treasure as trades with no cost. Their existing tests and the `encounters` scenarios "Rest", "Rest heals up to the maximum" and "Treasure" must pass unchanged.
- [x] 2.2 In `lib.rs`, pay the cost and apply the gain in `RunAction::Choose`, with the new events `GoldSpent` and `HintChargesChanged`, and `HealthLost`, `Healed`, `GoldGained` and `RelicTaken` reused (design, Decision 5). Extend `can_choose` with the new refusal order and the `TooHurt` and `NoRelicLeft` rejections. Tests from the spec: "Paying gold", "Paying health", "Not the last health", "Not enough gold" and "No hint charge to give".
- [x] 2.3 Verify: `cargo test -p mineswept-run` and clippy pass.

## 3. Events (`crates/run`)

- [x] 3.1 Add the `Event` enum with its six events: name, description and options, with every cost and gain a named `const`. Add `Encounter::Event(Event)`, with `options()` delegating to it. Tests: "Sapper" and "Herbalist at full health".
- [x] 3.2 In `map.rs`, add the event weight column (`[1, 1, 2]` on floors 2 to 5), the one shuffle of `Event::ALL` after the encounter loop with a slot per floor, and a compile-time assert that there are at least `FLOOR_COUNT` events (design, Decision 3). Update the pinned-map test: elites, scout sides, shops and encounter columns stay the same, while kinds and events get new expectations. Tests from the specs: "Both kinds", "All kinds", "Pinned map with events", "No repeats", "Every event appears" and "Tables don't move events". Also check that the existing elite-chance tests pass unchanged.
- [x] 3.3 Add `Draw::Event` in `relics.rs`, the open encounter's named relic, `relic` on `EncounterOpened`, and `RunView::encounter_relic()` (design, Decision 4). Tests: "Shrine relic" (including Heart taking health 3 to 2 and then to 3 of 4), "Same seed, same relic", "Every relic owned", and "Walking away".
- [x] 3.4 Verify: `cargo test -p mineswept-run`, clippy and the replay tests pass.

## 4. Simulator (`crates/sim`)

- [x] 4.1 In `runs.rs`, change the encounter rule to "the first option `can_choose` accepts, skipping health costs below full health". Check that no consumer counts an event's `HealthLost` as a mine hit, and add a test that it isn't counted. Tests from the spec: "Paying health only at full health", "First option it can take", and the existing rest and treasure scenarios.
- [x] 4.2 Count events entered and event options chosen in `RunRecord`, add them to the report and its lines, and update "Encounters counted".
- [x] 4.3 Verify: `cargo test -p mineswept-sim` and clippy pass. Then run `cargo test --release -p mineswept-sim -- --ignored --nocapture` until all three target tests pass, tuning only the event values (and, as a last resort, the event weight). Record here the solver win rate, the share of `rules` runs that end before floor 5, each seed's per-purchase lines, and any values changed.

  All three passed in 138 s, with the starting values and no tuning needed:
  - **Solver, cautious:** 50.5% won (95% CI 48.3% to 52.7%), down from 52.8%.
  - **Rules, random:** 87.8% of runs ended on floors 1 to 4.
  - **Events in the sample report** (solver, cautious): 0.39 events entered and 0.28 options chosen per run.

  | Base seed | Hint each | Heal each | Relic each | Scouting | Wanting |
  |---|---|---|---|---|---|
  | 0 | +0.112 | +0.055 | +0.095 | +26.6 | 66.5% |
  | 1 | +0.110 | +0.056 | +0.079 | +30.8 | 64.7% |
  | 2 | +0.114 | +0.063 | +0.107 | +29.6 | 65.1% |

## 5. App (`crates/app`)

- [x] 5.1 In `map_view.rs`, give entered events their own colour, distinct from every other kind. Test: "Entered event", and the extended "Entered encounter".
- [x] 5.2 In `panel.rs`, title the panel with the event's name and description, show each option's cost and gain line, name a relic gain with its effect, and grey out options from `can_choose`. Tests: "Event panel" and "Relic named", with the rest and treasure panel tests unchanged.
- [x] 5.3 In `dev/script.rs`, mark entered events `v` in `dump`, and list the open encounter's options with their costs and gains and whether each can be chosen. Test: "Dump in an event".
- [x] 5.4 Verify: `cargo test -p mineswept-app` and clippy pass.

## 6. Docs and wrap-up

- [x] 6.1 Update the README: encounter kinds and weights, the event table, option costs and refusals, the map legend and dump letters, the simulated player's event rule, the new report lines, and the re-measured runs table and sample report.
- [x] 6.2 Run `scripts/ci.sh`. Then play a scripted run (`MINESWEPT_SCRIPT`) on a seed with an early event: enter it, `dump`, `choose:1`, `hud`, and take a screenshot of the panel, checking that the cost and gain show in the HUD.

  `scripts/ci.sh`: all checks passed. Seed 25, `solve hud enter:2 shot:… dump choose:1 hud dump`:
  - **Before:** the HUD reads Health 3/3 and Gold 18.
  - **The map:** the dump marks the room `v3`, then `encounter: Shrine` and `1. Offer blood: Lantern: Lose 1 health · opens a safe tile on each board (ok)`.
  - **After `choose:1`:** the HUD reads Health 2/3 and "Relics: Lantern", and the dump shows no open encounter.
  - **Still open:** the screenshot came out black, as on earlier cards, so the panel's layout (the title, the wrapped description line and the rows) still needs a look in the game.
- [x] 6.3 Push `feature/choice-events` and open a pull request into `develop`, with approval.

## Workflow follow-up

- Merge the pull request from `feature/choice-events` into `develop`, with approval.
- Archive the change: sync the encounters, dungeon-map, run-view, dev-tools and sim deltas, check that `openspec validate --specs --strict` passes, and push the archive commit to `develop`, with approval.
- Next card: puzzle-encounters. After that, re-check the targets and cut the v0.5.0 release.
