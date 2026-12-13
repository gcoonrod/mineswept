# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/encounter-rooms` (from `develop`), verify that `scripts/ci.sh` passes, and record the baseline here: the solver cautious win rate, rules random ended before floor 5, and the economy lines on base seeds 0, 1 and 2, all from `cargo test --release -p mineswept-sim -- --ignored --nocapture`.

  `scripts/ci.sh`: all checks passed. Ignored tests: 3 passed in 114 s. Baseline:
  - **Solver, cautious:** 52.3% won (95% CI 50.2% to 54.5%), 93.3 gold earned per run.
  - **Rules, random:** 92.5% of runs ended on floors 1 to 4.

  | Base seed | Hint each | Heal each | Relic each | Scouting | Wanting |
  |---|---|---|---|---|---|
  | 0 | +0.139 | +0.114 | +0.100 | +26.3 | 64.7% |
  | 1 | +0.124 | +0.069 | +0.067 | +28.8 | 62.2% |
  | 2 | +0.133 | +0.071 | +0.065 | +29.2 | 63.7% |

## 2. The map draws encounter rooms (`crates/run`)

- [x] 2.1 In `map.rs`:
  - add `Encounter { Rest, Treasure }` and `RoomKind::Encounter(Encounter)`;
  - add the tuning tables `ENCOUNTER_CHANCE` and `ENCOUNTER_WEIGHTS`, with rustdoc;
  - draw the encounters after the shops, three draws on every floor, as design decision 5 says;
  - make `Map::kind` return encounters, and keep `danger` counting only elites;
  - add arms to every `match` on `RoomKind` (`room_config`, gold, the app, the sim), so the workspace builds.

  Tests in `tests.rs`, from the dungeon-map spec:
  - one encounter per middle floor, none on floors 1 and 6, never an elite or a shop;
  - uniform columns;
  - both kinds near half;
  - "Tables don't move the map", with a floor's chance set to 0 through a test-only generator parameter;
  - the "Pinned map" test keeps its recorded elites, scout sides and shops, and records the encounters.

  Verify: `cargo test -p mineswept-run`.
- [x] 2.2 In `chances.rs`, add the encounter likelihood factor for entered rooms on encounter floors, reading the same tables (design decision 6), and update the module doc. Extend the "matches counting" test with paths that enter encounter rooms and paths that enter ordinary rooms on encounter floors. Verify: `cargo test -p mineswept-run chances`, and the cautious policy's `scouting_pays` ignored test still passes.

## 3. Rooms without a board (`crates/run`)

- [x] 3.1 In `lib.rs`:
  - `Run.board: Option<Board>` and `Run.encounter: Option<Encounter>`;
  - `cleared()`, with `Enter` checking it;
  - `RoomEntered { board: Option<(BoardConfig, u64)> }`; for an encounter room, `Enter` emits `RoomEntered`, `RoomCleared`, `EncounterOpened`, and on the last floor `RunWon`;
  - `RunRejection::NoBoard` for board actions and hints;
  - `RunView::board() -> Option<BoardView>`, `RunView::encounter()` and `can_choose`.

  Encounter rooms earn no gold.

  Tests, from the run and encounters specs: "Into an encounter room", "No board to play", "Moving straight on", "Encounter rooms earn no room gold", "Reading an encounter", and "Same seed, same encounters".

  Verify: `cargo test -p mineswept-run`.

  Done. Seed 0's encounters are pinned as treasure, treasure, rest, treasure in columns 0, 1, 4, 1 of floors 2 to 5; its elites, scout sides and shops are unchanged. Four older tests whose fixed paths now enter encounter rooms skip those rooms or pick a board room. The solver replay test also chooses options, and checks that some run did.
- [x] 3.2 Add `RunAction::Choose(usize)`:
  - the options, as data (design decision 4);
  - `REST_HEAL = 2` and `TREASURE_GOLD = 30`, with rustdoc;
  - the refusals `NoEncounter`, `NoSuchOption` and `FullHealth`;
  - the events `EncounterChosen`, `Healed` and `GoldGained`;
  - moving on closes the encounter.

  Tests, from the encounters spec: Rest, "Rest heals up to the maximum", Treasure, "One choice per encounter", "Resting at full health", "Leaving an encounter behind", "No encounter", and a replay through an encounter.

  Verify: `cargo test -p mineswept-run`.

## 4. App (`crates/app`)

- [x] 4.1 Room flow:
  - `game.rs`, `hint.rs` and the other `.board()` callers handle `None`;
  - `anim.rs` gives `RoomEntered { board: None }` `Flow::Stay`, staying on the map, and doesn't pause on a board-free `RoomCleared`;
  - `game.rs` gains `choose(index)`.

  Test the flow function in `anim.rs`'s tests.

  Verify: `cargo test -p mineswept-app`.
- [x] 4.2 `map_view.rs`: rest and treasure tiles, distinct from the other kinds. `panel.rs`: the encounter panel, titled with the kind, with one row per option and its effect, greyed when `can_choose` refuses; clicking a row sends `Choose`.

  Tests, from the run-view spec: "Rest panel", "Greyed option", "No encounter", and an entered-encounter map tile.

  Verify: `cargo test -p mineswept-app`.
- [x] 4.3 `dev/script.rs`: the `choose:N` step, and `solve` doing nothing without a board. Tests for parsing `choose:N`. Verify: `cargo test -p mineswept-app --features=dev`.

## 5. Simulator (`crates/sim`)

- [x] 5.1 In `runs.rs`:
  - in a cleared room, check the offer, then the encounter (`Choose(0)` when `can_choose(0)` is `Ok`), then the shop, then the path;
  - rebuild the board agent only for rooms with a board;
  - add `RunRecord` and report fields for encounters, rests and treasure gold, and print them in `main.rs`.

  Tests, from the sim spec: "Resting when hurt", "Not resting at full health", "Opening treasure", "Through encounter rooms" and "Encounters counted". Re-record the pinned sim values that move, and note why here.

  Verify: `cargo test -p mineswept-sim`.

## 6. Targets

- [x] 6.1 Run the ignored tests (`difficulty`, `scouting_pays`, `economy` on three seeds) in release, and record the results here against the baseline from 1.1.
  - **If any fails:** adjust `REST_HEAL` (try 1) and `TREASURE_GOLD` (toward 18) first, logging each try in a table here.
  - **If no values pass:** stop and ask (design, Risks).

  Verify: `cargo test --release -p mineswept-sim -- --ignored` passes.

  **Paused: the targets fail, and the planned adjustment doesn't fix them.**

  | Rest heal / treasure gold | Solver cautious | Rules random ended <5 | Relic each (seeds 0/1/2) | Heal each | Hint each | Scouting | Wanting |
  |---|---|---|---|---|---|---|---|
  | baseline (no encounters) | 52.3% | 92.5% | +0.100 / +0.067 / +0.065 | +0.114 / +0.069 / +0.071 | +0.139 / +0.124 / +0.133 | +26.3 to +29.2 | 62–65% |
  | 2 / 30 (start) | **57.5%** (CI 55.3–59.7) | 83.2% | **+0.039 / +0.038 / +0.030** | +0.070 / +0.095 / +0.083 | +0.128 / +0.120 / +0.127 | +27.8 to +30.4 | 62–64% |
  | 1 / 18 | **57.4%** (CI 55.2–59.5) | — | +0.100 / **+0.031** / +0.055 | +0.060 / +0.094 / +0.076 | +0.127 / +0.118 / +0.126 | — | — |

  - The solver's runs enter 0.81 encounter rooms per run, rest 0.05 times and gain 12.0 treasure gold. The win rate rises because encounter rooms replace boards, not because of what they give: halving rest and treasure changes it by 0.1 points.
  - Relic purchases are rare (0.03–0.05 per run), so the relic's gain per purchase is noisy: it swings from +0.031 to +0.100 between the two tries.
  - The code keeps the starting values, 2 and 30, which match the specs.

  **Decision (asked):** defer both misses to encounter-tuning. This card lands with them recorded; the ignored `difficulty` and `economy` tests fail on develop until encounter-tuning, before v0.5.0. `scouting_pays` passes.

## 7. Docs and verification

- [x] 7.1 README:
  - room kinds and the map legend;
  - the rest and treasure rules, under Runs and Playing;
  - the `choose:N` script step;
  - the new report lines, the re-measured runs table and sample output on 2,000 runs from base seed 0;
  - the economy paragraph.

  Verify: the README describes every room kind the map can draw.
- [x] 7.2 Run `scripts/ci.sh`. Play a scripted run (`cargo dev` with `MINESWEPT_SCRIPT`) into a treasure and a rest:
  - after `choose:1` on the treasure, the HUD gold rises by 30;
  - the rest heals, or is greyed at full health;
  - `state` logs the map screen in an encounter room.

  Record the seeds and steps here.
  Scripted in the game: seed 6, `solve pick:1 choose:1 pick:1` enters a floor-2 treasure (gold 18 to 48), then floor 3. Seed 9, `solve pick:2 choose:1` enters a rest at full health; the choice is refused with `FullHealth`, as the spec says. The screenshots showed a bug: the map wasn't redrawn when entering a room without a board, so the encounter tile stayed fogged and the panel fell outside the view. Fixed in `map_view.rs`: the map redraws when the current room changes, and the encounter panel is part of the fitted area.
- [ ] 7.3 Push `feature/encounter-rooms` and open a pull request into `develop`, with approval. Verify that all three CI jobs pass, and record the results here.

## Workflow follow-up

- Merge the pull request from `feature/encounter-rooms` into `develop`, with approval.
- Archive the change: sync the dungeon-map, run, run-view, dev-tools and sim deltas, and create `openspec/specs/encounters/spec.md`. The scratchpad sync script must handle a new capability. Check that `openspec validate --specs` passes, and push the archive commit to `develop`, with approval.
- Next cards: choice-events and puzzle-encounters, then encounter-tuning, which must bring back the solver's 45–55% win rate and the relic's 0.05 floors per purchase, and then the v0.5.0 release.
