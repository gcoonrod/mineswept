# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/danger-numbers` from `develop`, and verify that `scripts/ci.sh` passes

## 2. Scouted rooms in `mineswept-run`

- [x] 2.1 Add scout sides to `Map`: drawn after the elites (30 draws of `below(2)`, with edges forced inward), plus `Map::scouted(pos)` and rustdoc. Tests:
  - `PINNED_ELITES` is unchanged;
  - new `PINNED_SCOUTS` for seed 0;
  - edge columns scout inward;
  - both sides occur in the middle columns;
  - the same seed gives the same sides.
- [x] 2.2 Add `MapTile::Scouted { danger }` to `MapView::tile`, with docs. Tests:
  - a new run shows the start and its scouted neighbour, with everything else fogged;
  - entering a room scouts its neighbour without revealing its kind;
  - entered rooms stay `Entered` even if they were also scouted.
- [x] 2.3 Include scouted rooms in `elite_chances` (`Seen.elite: Option<bool>`). Extend the brute-force reference test to views with scouted rooms, and update the doc example if seed 0's chances change.

## 3. Map screen and scripts

- [x] 3.1 Make `room_look` draw scouted rooms fogged, with the number in a muted colour and 0 shown. Tests: scouted against fogged against entered looks, including a scouted 0.
- [x] 3.2 Make `map_dump` write scouted rooms as `s<danger>`. Update the exact-grid test. Run a scripted check: `MINESWEPT_SEED=0 MINESWEPT_SCRIPT="solve dump"` shows the start, its scouted neighbour and the reachable rooms.
  - Seed 0, `solve dump enter:3 solve dump`: the first dump has `## ## o1 s1 ##` on floor 1 with `?? ?? ??` above it; the second adds `## ## ## o2 s0` on floor 2, current 1,3. A screenshot shows scouted rooms dark with a muted number, apart from the light entered rooms.

## 4. Simulator and retune

- [x] 4.1 Add the ignored release test `scouting_pays`: cautious solver runs enter at most 0.75× random's elites per run, over 2,000 runs from base seed 0. Run it and record its output here.
- [x] 4.2 Measure the four agent and path tables in release, retune the `FLOORS` mine counts and the elite bonus until the `difficulty` test passes, and record each attempt here. Update the run crate's elite-config test and the `FLOORS` docs.

### Measurements

Release build, 2,000 runs from base seed 0. "Early" is the share of runs that ended on floors 1 to 4.

With scouting, before retuning (mines 10, 12, 23, 41, 47, 99; elites a third more):
- solver, cautious: won 65.3% (63.2–67.4), 0.67 elites per run.
- solver, random: won 50.3% (48.1–52.5), 1.44 elites per run.
- `scouting_pays` passes: 0.67 is 0.47× random's 1.44.
- `difficulty` fails, as expected.

Attempts (solver with cautious paths; rules with random paths). Only rows whose mine share never drops from one floor to the next satisfy "Harder with depth":

| Mines | Solver won | Rules early | Share never drops |
|---|---|---|---|
| 10, 13, 25, 44, 51, 99 | 56.0% (53.9–58.2) | 84.8% | no |
| 10, 13, 26, 46, 54, 99 | 48.8% (46.6–50.9) | 88.7% | no |
| 10, 13, 26, 45, 53, 99 | 51.3% (49.2–53.5) | 87.6% | no |
| 10, 13, 25, 45, 53, 99 | 52.4% (50.2–54.6) | 86.2% | no |
| 10, 13, 25, 46, 52, 99 | 52.7% (50.5–54.9) | 87.3% | yes |
| **10, 13, 26, 47, 52, 99** | **50.7% (48.6–52.9)** | **90.2%** | **yes** |

Chosen: the last row, with elite boards of 13, 17, 34, 62, 69 and 132 mines.

| Agent, path | Won | Early | Elites per run |
|---|---|---|---|
| solver, cautious | 50.7% (48.6–52.9) | 9.1% | 0.64 |
| solver, random | 35.2% (33.1–37.3) | 15.3% | 1.33 |
| rules, random | 0.1% (0.0–0.3) | 90.2% | 0.68 |
| rules, cautious | 0.1% (0.0–0.3) | 83.7% | 0.33 |

`cargo test --release -p mineswept-sim -- --ignored`: `difficulty` and `scouting_pays` both pass, in 20.3 s.

## 5. Docs and checks

- [x] 5.1 Update the README:
  - Runs: scouting, and the floor table;
  - Simulated runs: the measured table, with the danger-number finding replaced by scouting's measured effect.
- [x] 5.2 Run `scripts/ci.sh` and both ignored release tests, and play a scripted run to the end on the new floors.
  - `scripts/ci.sh` passed, and both release tests passed. Seed 8, `solve` then `enter:2` on every floor: "Dungeon cleared!" with health 2/3.

## 6. Hosted verification

- [x] 6.1 Push `feature/danger-numbers` and open a pull request into `develop`. Verify that all three CI jobs pass.
  - PR #13: fmt/clippy 30s, test 1m47s, web build 46s. The Greptile review passed with no comments.

## Workflow follow-up

- Implement on `feature/danger-numbers` from `develop`, and merge into `develop` through the pull request from task 6.1.
- Archive this change after the merge, syncing `dungeon-map`, `run-view`, `dev-tools` and `sim`.
- Then cut `release/0.3.0`.
