# Proposal

## Why

`run-economy` gave runs gold, but nothing spends it, and hint charges can't be restocked. Shops are where v0.4's economy becomes a choice: a route toward a shop, and what to buy there. This card belongs to **v0.4 (economy/relics)**.

Decisions from exploration and planning:
- **Shops are rooms on the map, discovered as the fog clears.** A shop is known once it is within two floors ahead, and two columns either side, of a room the player has entered.
- **Placement:** one shop on each of floors 2 to 5, in a column without an elite. Floor 1 is the start, and floor 6 is the last board.
- **A shop room has an ordinary board.** Clearing it earns gold as usual, then the shop opens before the player moves on. A model of shops without boards showed that a player who takes any reachable shop skips about 2.3 of the 4 middle boards per run, which would make runs far shorter and easier. With a board in every shop room, every run still plays 6 boards.
- **Fixed stock:** each shop sells 2 hint charges at 15 gold each, and 1 healing (+1 health, never above 3) at 25 gold. Bought items leave the shop's stock. Relics join the stock in the `relics` card.

## What Changes

- **Map generation:**
  - After the elites and scout sides, each of floors 2 to 5 draws its shop column uniformly among that floor's non-elite columns.
  - Every seed keeps its elites and scout sides.
  - A shop room's board is the floor's ordinary board.
  - Danger numbers keep counting only elites.
- **Shop sight:** the player's view of the map knows a shop once it is within two floors ahead, and two columns either side, of any room entered. Seen shops stay known. The room's danger number stays hidden until it is entered or scouted.
- **Elite chances:** these use what the player knows about shops. A known shop is never an elite. Where a floor's shop was drawn depends on where its elites are, so the chances account for both a seen shop and the columns in sight that show no shop. The brute-force reference test covers this.
- **Buying:**
  - New run action: buy an item, a hint charge or healing, in a shop room whose board is won.
  - It is refused when the room isn't a shop, the board isn't cleared, the item is sold out, the gold is short, or, for healing, health is already full.
  - Each purchase reports the gold left and the item's effect.
- **Run view:** exposes the current shop's stock and prices.
- **Map screen:**
  - Known shops are marked on fogged and scouted rooms.
  - An entered shop is drawn as a shop.
  - In a cleared shop room, the map screen shows a shop panel with each item, its price and the stock left; clicking an item buys it.
- **Scripts:** a `buy:hint` and `buy:heal` step; the map `dump` marks shops.
- **Simulator:**
  - A simple buying policy: heal when hurt, then buy hint charges when the hint option is on.
  - Run statistics add gold spent, and the hint charges and healing bought per run.
  - Cautious paths treat a known shop as a room with an elite chance of 0, which they already prefer.
- **Tuning:** shops make runs easier through healing. Measure the effect, and retune the floors' mine counts in this card if the `difficulty` target no longer holds, so the target holds at every merge.
- **README:** shops, prices, sight, the map screen and the measurements.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `dungeon-map`:
  - new requirements for shop rooms and shop sight;
  - changed requirements for fog (known shops), the map from the seed (shop columns), and elite chances (shop information).
- `run`: a new shops requirement (opening, stock, buying, refusals); the run view shows the current shop's stock.
- `run-view`: the map screen draws shops; a new shop panel requirement.
- `dev-tools`: run script steps gain `buy:`; inspection steps mark shops in the map dump.
- `sim`: a new requirement for shopping in simulated runs; run statistics add spending.

## Out of scope

- **Relics in shops and elite relic picks** (`relics`).
- **Price and stock tuning beyond the starting values,** and the reference player (`economy-tuning`).
- **Route planning toward shops in the simulator.** The cautious policy only prefers a shop when one is reachable now.
- **Rest and treasure rooms** (v0.5).

## Impact

- **`crates/run`:**
  - map gains shop columns, `RoomKind::Shop` (a shop's board is the ordinary one) and `MapView::known_shop`;
  - `elite_chances` folds in shop information;
  - new `RunAction::Buy(ShopItem)`, `RunEvent::ShopOpened` and `RunEvent::Bought`, and new `RunRejection` variants;
  - `RunView::shop()`.

  Adding a `RoomKind` variant breaks exhaustive matches in `run`, `app` and `sim`, which are updated here.
- **`crates/app`:** the map screen's shop markers and shop panel, buy clicks, script steps, and the map dump. Rules stay in `run`.
- **`crates/sim`:** the buying policy, statistics, tests and measurements.
- **No new dependencies.** Existing seeds keep their elites, scout sides and room boards.
