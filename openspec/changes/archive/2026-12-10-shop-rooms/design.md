# Design

## Context

`run-economy` left runs with gold (10 per room, 25 per elite) and 2 hint charges, but nothing to spend gold on. A typical solver run ends with about 58 gold.

The map is `Map{elites, scouts_left}`, drawn from the run's seed:
- the elites first;
- then 30 scout-side draws (`below(2)`, with edges overridden inward).

The fog is `MapTile{Fogged, Scouted{danger}, Entered{kind, danger}}`. `elite_chances` is an exact DP over floors with integer weights, checked against a brute-force count. The simulator's `cautious_choice` picks the reachable room with the lowest elite chance, then the one nearest the middle.

The user chose:
- non-elite columns for shops;
- one shop on each of floors 2 to 5;
- a fixed stock of 2 hint charges at 15 and 1 healing at 25;
- an ordinary board in every shop room. A model of shops without boards showed that a shop-seeking player skips about 2.3 of the 4 middle boards per run.

## Goals / Non-Goals

**Goals:**
- Shops on the map, discovered as the fog clears, that keep every seed's elites, scout sides and boards.
- Buying as a run action, so replays stay exact.
- Exact elite chances that account for what a shop's place says about elites.
- A shop panel on the map screen, and a script step and simulator policy to buy.
- The `difficulty` target still holds at merge.

**Non-Goals:**
- Relics, and price tuning beyond the starting values (`relics`, `economy-tuning`).
- Route planning toward shops in the simulator.

## Decisions

### Shops are drawn last, from the same stream

After the elites and the 30 scout-side draws, floors 2 to 5 each draw `below(non-elite columns)` and take that index among the floor's non-elite columns, left to right. Drawing last keeps every seed's elites and scout sides: the existing pinned tests stay as they are, and a new pin records seed 0's shops.

Room boards use `room_seed(seed, pos)`, and a shop's board is the ordinary one, so no existing board changes either.

*Alternative:* a separate RNG stream for shops. This is no better, since drawing last already leaves everything earlier untouched.

### `RoomKind::Shop`, with the ordinary board

A third kind keeps "what is this room" in one place. `room_config(floor, Shop)` returns `FLOORS[floor]`. Every exhaustive match in `run`, `app` and `sim` gains the arm.

Danger numbers count elites only. A shop entered shows its danger number like any room.

### Sight is derived, not stored

A shop is known when some entered room `(f, c)` has `f < floor <= f + 2` and `|column - c| <= 2`. The entered rooms only grow, so a shop once known stays known without any extra state.

`MapView` gains `known_shop(pos) -> bool` and `in_shop_sight(pos) -> bool`. The fog's tile type gains the shop mark as a field on `Fogged` and `Scouted` (`Fogged{shop: bool}`, `Scouted{danger, shop: bool}`), so the map screen and the dump read it from the tile.

### Elite chances: a likelihood factor per floor

Given a floor's elite columns `E` (with `m = 5 - |E|` non-elite columns), what the player sees of that floor's shop has a probability that depends only on `E`:
- **a known shop at column `s`:** `1/m` if `s` is not in `E`, else 0;
- **sight columns `S` with no shop:** `(m - |S \ E|) / m`;
- **floor not in sight, or floor 1 or 6:** 1.

The shop draw depends only on the elites, so multiplying each layout's weight by this factor keeps the DP exact.

To stay in integers, every factor is scaled by 12 (since `m` is 3 or 4). Weights stay below 20^5 × 12^4 ≈ 6.6 × 10^10, far under 2^52.

The brute-force reference enumerates shop columns too, and the `counted` test compares the two over many small cases, including known shops and sight columns with no shop.

*Alternative:* ignore shops in the chances. This is inexact, and it breaks the spec's promise. The effect is real: a known shop in column 2 makes columns 1 and 3 likelier to be elites.

### The shop lives in the run

`Run` gains `shop: Option<Stock>`, where `Stock{hints: u8, heals: u8}`:
- it is set when a shop room's board is won, after `GoldEarned`, with `RunEvent::ShopOpened{stock}`;
- it is cleared by `Enter`.

`RunAction::Buy(ShopItem)`, where `ShopItem` is `Hint` or `Heal`:
- emits `RunEvent::Bought{item, gold}`, where `gold` is what is left. The item's effect needs no event of its own: the view reads charges and health.

Refusals are checked in this order, after `RunOver`:
1. `NotAShop`: the room's kind isn't a shop.
2. `ShopClosed`: the board isn't won.
3. `SoldOut`.
4. `FullHealth`: healing only.
5. `NotEnoughGold`.

Constants are `SHOP_HINTS = 2`, `SHOP_HEALS = 1`, `HINT_PRICE = 15`, `HEAL_PRICE = 25` and `MAX_HEALTH = 3`; the last is the existing starting health, now named.

`RunView::shop() -> Option<Stock>` and `price(item)` give the panel what it needs.

### The shop panel is on the map screen

When the run's view has a shop open, the map screen spawns a panel beside the map, with one row per item: name, price and stock left. It has the same lifetime as the map's entities (`DespawnOnExit(AppState::Map)`), and is rebuilt after each purchase.

- **Clicks:** they go through the map's pointer handling, and buy through `Game`, which applies `RunAction::Buy`.
- **Unavailable items:** greyed when `Run` would refuse them, which the panel checks with a `can_buy` on the view. The view mirrors the refusal rules, so the two can't drift.
- **Fitting the window:** the map screen's zoom-to-fit includes the panel.
- **Script steps:** `buy:hint` and `buy:heal` click the panel's row through the same pointer path. The map `dump` adds `$` for known shops (`$3` when scouted with danger 3, `S` when entered), and a stock line.

### Simulator: buy, then choose

When a shop opens, `play_run`:
1. buys healing if hurt and affordable;
2. then, with hints on, buys hint charges while affordable.

The cautious path needs no change: a known shop's elite chance is 0, which it already prefers, then nearer the middle.

`RunRecord` changes its gold fields:
- `gold` (held at the end) becomes `gold_earned`;
- it adds `gold_spent`, `hints_bought` and `heals_bought`.

The report prints "gold earned per run", "gold spent per run", "hint charges bought per run" and "healing bought per run". The earned figure stays comparable with run-economy's measurements; before shops, gold held equalled gold earned.

### Tuning inside the card

Healing at 25 gold makes runs easier. After the code is done, run the `difficulty` test, which requires the solver on cautious paths to win 45% to 55%, and rules agents on random paths to end before floor 5 more than half the time.

If the target fails, retune the floor table with the tuning harness, as `danger-numbers` did: keep the density monotonic, and keep elite configs at mines + max(1, mines/3). Then update the README tables. If it passes, record the measurements as they are.

## Risks / Trade-offs

- **A cautious solver now heals:** it may win well above 55%, forcing a retune of mine counts that `economy-tuning` will redo with a new reference player. This is accepted, because each merge keeps the stated target; the retune is small and measured.
- **DP complexity grows with sight bookkeeping.** This is mitigated by the brute-force `counted` test extended to shops, and a test of the "known shop makes its neighbours likelier" case.
- **A shop panel crowds small windows.** This is mitigated by including it in the map's zoom-to-fit, and checked with a scripted screenshot at the web build's minimum size.
- **A breaking change to `MapTile` and `RoomKind`.** All callers are in this workspace; there is no external API.
