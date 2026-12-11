# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/relics` from `develop`, and verify that `scripts/ci.sh` passes

## 2. Core

- [x] 2.1 Add `Board::mine_at(pos) -> Option<bool>` (owner-side, not on `BoardView`), with rustdoc. Tests:
  - `None` before the first reveal, and off the board;
  - after the first reveal, exactly the mine count of tiles are mines, the first revealed tile isn't one, and the answers agree with a loss revealing a mine.

## 3. Relics in `mineswept-run`

- [x] 3.1 Add `Relic` (eight variants, `ALL`, `name`, `effect`), the run's `relics`, `max_health`, the `relics` hook module, `relic_seed`, `RunAction::TakeRelic`, `RunEvent::{RelicsOffered, RelicTaken, RelicUsed}`, `RunRejection::{NoOffer, NotOffered}` and view accessors (`relics`, `offer`, `max_health`). Rename `MAX_HEALTH` to `BASE_MAX_HEALTH`. Tests:
  - an elite's win offers 3 different relics after `GoldEarned`;
  - offers are fixed by the seed and the room;
  - taking works, and the refusals change nothing;
  - entering closes the offer;
  - 2 left gives an offer of 2, and none left gives no offer;
  - a run-winning elite offers nothing;
  - replays are exact.
- [x] 3.2 Run-rule effects. Tests:
  - Heart: 2/3 to 3/4, and healing refused at 4;
  - Purse: 15 and 30 gold;
  - Satchel: +2 charges;
  - Charm: the first hit per board is absorbed with `RelicUsed`, the second costs health, and the next board absorbs again.
- [x] 3.3 Board-setup effects, with the win and loss checks moved after setup. Tests:
  - Lantern reveals a zero tile when one is hidden, otherwise a safe tile;
  - Detector flags a hidden mine;
  - both act only on the first reveal, in order, with `RelicUsed` before their board events;
  - their tiles are fixed by the seed;
  - a board won by Lantern's reveal clears the room;
  - none act when the first reveal loses the run.
- [x] 3.4 Shop relics:
  - `Stock.relic` and `Stock.relics`, `ShopItem::Relic` and `RELIC_PRICE`;
  - the floor-weighted roll, then the pick among relics not owned;
  - buying emits `Bought` then `RelicTaken`.

  Tests:
  - over 4,000 seeds, the share of shops with a relic on floors 2 to 5 is near 20%, 40%, 60% and 80%;
  - the same seed gives the same yes or no whatever is owned;
  - buying gives the relic, and sold out, too dear and refusals change nothing.
- [x] 3.5 Map relics: Spyglass scouting both sides and Compass sight at 3 floors, in `MapView`. Extend the `counted` brute force with the map rules, and run `matches_counting` with and without them. Tests:
  - the Spyglass and Compass scenarios;
  - `known_shops_have_chance_0` and `certain_chances_are_right` with relics.

## 4. Game

- [x] 4.1 Rename `shop_view.rs` to `panel.rs`:
  - rows are `Buy(item)` or `Take(relic)`;
  - the offer panel is titled "Pick a relic";
  - the shop shows a relic row when stocked;
  - clicks go through `Game::buy` and `Game::take_relic`.

  Tests: rows for an offer, a shop with and without a relic, and availability.
- [x] 4.2 HUD: health out of the maximum, and a relics line. `flow` maps the new events to `Stay`. Tests: HUD text with Heart and two relics.
- [ ] 4.3 Scripts:
  - `take:NAME` and `buy:relic`, logging refusals when there is no row;
  - the dump's `offer:` and `relics:` lines, and the shop relic.

  Scripted check: find a seed where an elite is entered early; take a relic, and check `hud` and `dump`. Buy a shop relic on a seed whose shop has one. Take a screenshot of the offer panel.

  Done: seed 0 (elite above the start) offers Satchel, Heart, Spyglass; `take:heart` gives Health 4/4 and "Relics: Heart" in the HUD and dump, `take:charm` (not offered) and a second `take:heart` are refused. Seed 8 (`enter:2 enter:2 enter:1 enter:0`) buys the floor-5 shop's Heart with `buy:relic` for 50 gold; the dump shows it sold, and a second `buy:relic` is refused (SoldOut). Still open: the screenshot came out black, as did one of the opening board, because the display was off when it ran.

## 5. Simulator

- [x] 5.1 The relic preference order, offers taken through `RunAction::TakeRelic`, and shopping as heal, relic, then charges. `RunRecord.relics`, the report line and CLI tests. Tests:
  - records with relics replay;
  - the preferred relic is taken;
  - the relic is bought before charges (65 gold, full health).
- [x] 5.2 Measure, in release, 2,000 runs each: solver cautious with and without hints, solver random, and the rules agent on both paths with and without hints. Run `cargo test --release -p mineswept-sim -- --ignored`. If `difficulty` fails, retune the floor table with the harness, update the pins and README tables, and re-measure. Record the results here.

  Results (2,000 runs each, base seed 0, floor table unchanged; both ignored tests pass):

  | Agent, path | Won | Gold earned | Gold spent | Relics | Healing | Charges bought |
  |---|---|---|---|---|---|---|
  | solver, cautious | 53.1% (51.0–55.3) | 55.3 | 16.7 | 0.28 | 0.49 | 0 |
  | solver, cautious, hints | 49.0% (46.8–51.2) | 54.5 | 30.3 | 0.21 | 0.30 | 1.44 |
  | solver, random | 36.4% (34.3–38.5) | 60.9 | 9.4 | 0.91 | 0.26 | 0 |
  | rules, cautious | 0.0% | 25.8 | 5.3 | 0.04 | 0.21 | 0 |
  | rules, random | 0.0%, 92.2% end before floor 5 | 25.5 | 2.3 | 0.20 | 0.09 | 0 |
  | rules, random, hints | 0.0% | 28.1 | 6.7 | 0.24 | 0.08 | 0.31 |

  Before relics, solver cautious won 50.0% and solver random 26.2%. Relics reward elites, so random paths (which enter more of them) gain the most: a lead for `economy-tuning`.

## 6. Docs and checks

- [x] 6.1 README:
  - relics in Playing (offers, shop relics, a table of the eight);
  - Runs (hooks, draws, maximum health);
  - Developer tools (`take:`, `buy:relic`, dump lines);
  - the Simulated runs table and sample.
- [x] 6.2 Run `scripts/ci.sh`, and play a scripted run to the end that takes a relic.
- [x] 6.3 Push `feature/relics` and open a pull request into `develop`. Verify that all three CI jobs pass.

  PR #16: on 1a8733e, fmt and clippy, test and web build passed, and Greptile passed with two P2 comments. Both were fixed in c201379: the HUD keeps 88 pixels for three lines, and the simulator no longer counts removing a Detector flag as a guess (the measurements are unchanged). On c201379, all three jobs passed again.
