# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/shop-rooms` from `develop`, and verify that `scripts/ci.sh` passes

## 2. Shops on the map in `mineswept-run`

- [x] 2.1 Add `RoomKind::Shop` and draw the shop columns after the scout sides: one per floor 2 to 5, uniform among non-elite columns; `room_config(_, Shop)` is the ordinary board. Update every exhaustive match in `run`, `app` and `sim`. Tests:
  - the existing elite and scout pins are unchanged;
  - a new pin records seed 0's shop columns;
  - over many seeds, exactly one shop per floor 2 to 5, none on 1 and 6, never an elite, and columns roughly uniform for a fixed elite set;
  - a shop room's board has the ordinary config.
- [x] 2.2 Shop sight: `MapView::known_shop` and `in_shop_sight`, derived from entered rooms (two floors up, two columns either side), and the shop mark on `MapTile::Fogged` and `Scouted`. Danger stays hidden unless entered or scouted. Tests: a new run knows floors 2 and 3's shops; an out-of-sight shop is unknown; a known shop stays known after moving away.
- [x] 2.3 Fold shop information into `elite_chances`: per floor, weight each elite layout by the scaled likelihood of a known shop's column, or of the sight columns showing none. Extend the brute force to enumerate shop columns. Tests:
  - `counted` over many small cases with shops known and absent;
  - a known shop on the next floor has chance 0;
  - a known shop in column 2 raises its neighbours' chances over the no-information case;
  - the existing tests still pass.

## 3. Buying in `mineswept-run`

- [x] 3.1 Add `Stock`, `ShopItem`, the shop constants (`SHOP_HINTS`, `SHOP_HEALS`, `HINT_PRICE`, `HEAL_PRICE`, `MAX_HEALTH`), `RunAction::Buy`, `RunEvent::{ShopOpened, Bought}`, `RunRejection::{NotAShop, ShopClosed, SoldOut, FullHealth, NotEnoughGold}`, `RunView::shop`, `price` and `can_buy`, with rustdoc and event-order docs. Tests:
  - the shop opens after `GoldEarned` on a shop board's win;
  - buying a hint charge and healing changes gold, charges, health and stock;
  - each refusal, in order, changes nothing;
  - entering the next room closes the shop, and the next shop starts full;
  - `can_buy` agrees with `apply` for every item and state reached in the tests;
  - replay reproduces purchases.

## 4. Game

- [x] 4.1 Map screen: draw known shops (fogged with a shop mark; scouted with the number too) and entered shops distinctly; include the shop panel in the zoom-to-fit.
- [x] 4.2 Shop panel: while a shop is open, list each item with its price and stock; greyed when `can_buy` is false; clicks buy through `Game` and rebuild the panel and HUD. Tests: the panel's rows and availability from a view; `flow` maps `ShopOpened` and `Bought` to `Stay`.
- [x] 4.3 Scripts: `buy:hint` and `buy:heal` click the panel row, logging a refusal where no shop is open; the map `dump` marks known shops and prints the stock line. Scripted check: clear a shop room, `buy:hint`, `hud` shows 15 gold fewer and one more charge; a screenshot of the shop panel at the web build's minimum window size.
  - Seed 0, `buy:hint solve enter:3 solve enter:3 solve dump hud buy:heal buy:hint hud dump buy:hint buy:hint hud`:
    - the first `buy:hint` logged "no shop is open";
    - floor 3's shop opened with gold 30, and the dump showed `S3` with "shop: hint charges 2, healing 1";
    - healing at full health was refused (`FullHealth`);
    - a hint charge took the HUD to `Gold 15   Hints 3`;
    - the third hint charge was refused (`SoldOut`).
  - Screenshot: the panel sits right of the map, with the healing row greyed. The first screenshot showed the hint row's label overflowing and the entered shop hiding the gold frame of the current room, so rows are now wider and shops are teal.
  - The game has no minimum window size; the camera fits any `FitArea`, and the map's area now includes the panel.

## 5. Simulator

- [x] 5.1 Buying policy in `play_run`: heal when hurt and affordable, then, with hints on, buy charges while affordable. `RunRecord` replaces `gold` with `gold_earned`, and adds `gold_spent`, `hints_bought` and `heals_bought`. Tests: records with purchases replay; with hints off, no charges are bought; a scripted case heals first.
- [x] 5.2 Report: gold earned, gold spent, charges bought and healing bought per run, with `Display` lines and CLI test updates.
- [x] 5.3 Measure, in release, 2,000 runs each: solver cautious with and without hints, and rules on random and cautious paths with and without hints. Run `cargo test --release -p mineswept-sim -- --ignored`. If `difficulty` fails, retune the floor table with the tuning harness (monotonic density, elite configs at mines + max(1, mines/3)), update the pins and README tables, and re-measure. Record the results here.

### Measurements

Release build, 2,000 runs from base seed 0. "Early" is the share of runs that ended on floors 1 to 4.

**With shops, on the old floor table** (10, 13, 26, 47, 52, 99):

| Agent, path | Hints | Won | Elites per run | Healing bought | Charges bought |
|---|---|---|---|---|---|
| solver, cautious | off | 64.4% (62.3–66.5) | 0.42 | 0.46 | 0.00 |
| solver, cautious | on | 60.8% (58.6–62.9) | 0.41 | 0.29 | 1.53 |

The solver's 64.4% is above the `difficulty` target of 45% to 55%, so the floor table was retuned. Two causes:
- **Healing:** the solver buys about one healing every two runs.
- **Fewer elites:** cautious paths now enter 0.42 elites per run, down from 0.64. A known shop is never an elite, and its column makes its neighbours likelier to be, so cautious paths read more from the map.

**Retune:** the harness tried two tables, keeping density non-decreasing by floor and elites at mines + max(1, mines/3):
- 10, 13, 27, 49, 55, 106: 50.0%;
- 10, 14, 28, 50, 56, 108: 45.1%.

The first was kept. Its elite configs are 13, 17, 36, 65, 73 and 141 mines.

**With shops, on the new floor table** (10, 13, 27, 49, 55, 106):

| Agent, path | Hints | Won | Early | Elites per run | Gold earned | Gold spent | Healing bought | Charges bought |
|---|---|---|---|---|---|---|---|---|
| solver, cautious | off | 50.0% (47.9–52.2) | 8.6% | 0.40 | 54.6 | 12.4 | 0.50 | 0.00 |
| solver, cautious | on | 46.1% (43.9–48.2) | 9.4% | 0.40 | 53.8 | 29.5 | 0.30 | 1.46 |
| solver, random | off | 26.2% (24.4–28.2) | 21.0% | 1.29 | 57.1 | 6.4 | 0.26 | 0.00 |
| rules, random | off | 0.0% (0.0–0.2) | 93.3% | 0.66 | 25.1 | 2.2 | 0.09 | 0.00 |
| rules, random | on | 0.0% (0.0–0.2) | 90.4% | 0.72 | 27.6 | 6.3 | 0.07 | 0.29 |
| rules, cautious | off | 0.0% (0.0–0.2) | 84.7% | 0.17 | 25.7 | 5.2 | 0.21 | 0.00 |
| rules, cautious | on | 0.0% (0.0–0.2) | 78.0% | 0.20 | 28.3 | 13.2 | 0.14 | 0.64 |

Findings:
- **Buying hint charges hurts the solver** (50.0% to 46.1%). Its guess is already the hint's guess, so the charges are wasted, and the gold they cost isn't there for healing. For a player who plays as well as the solver, healing is the item worth buying. `economy-tuning` should weigh this when it sets prices.
- **Cautious paths gain more than before** (50.0% against 26.2% for random paths, up from 50.7% against 35.2%). This is the elite information from shops.
- **The rules agent still almost never wins.** Shops don't change that, so the `economy-tuning` card still needs a reference player between the rules agent and the solver.

`cargo test --release -p mineswept-sim -- --ignored`: `difficulty` and `scouting_pays` both pass on the new table.

## 6. Docs and checks

- [x] 6.1 README: shops in Playing (sight, panel, prices), in Runs (placement, stock, refusals, chances), in Developer tools (`buy:`, dump marks), and the Simulated runs table and sample.
- [x] 6.2 Run `scripts/ci.sh`, and play a scripted run to the end that buys in a shop.
  - `scripts/ci.sh` passed.
  - Seed 0, `solve enter:3 solve enter:3 solve buy:hint hud enter:2 key:h solve enter:1 solve enter:2 solve hud state`:
    - after the floor-3 shop, the HUD showed `Gold 15   Hints 3`;
    - the run ended "Dungeon cleared!" with `Health 3/3   Gold 45   Hints 2` on floor 6's 106-mine board.
- [x] 6.3 Push `feature/shop-rooms` and open a pull request into `develop`. Verify that all three CI jobs pass.
  - PR #15: fmt/clippy 26s, test 1m35s, web build 51s.
  - Greptile approved with no comments.
