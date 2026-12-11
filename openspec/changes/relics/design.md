# Design

## Context

v0.4 has given runs:
- gold: 10 a room, 25 an elite;
- hint charges: 2 at the start;
- shops on floors 2 to 5, each with 2 hint charges at 15 and 1 healing at 25.

The floor table was retuned to 10/13/27/49/55/106 so that the solver on cautious paths wins 50.0%.

Today `Run::apply` handles everything in one match:
- `Enter` builds the next board;
- `Board` plays an action and handles mine hits and the win (gold, the shop opening, `RunWon`);
- `Hint` and `Buy`.

`MapView::tile` derives scouting from the path and the seed's scout sides. `in_shop_sight` uses two constants: two floors, two columns. `elite_chances` reads tiles and shop sight from the view, so it already handles any set of scouted rooms and any sight, as long as neither depends on the elites.

The board owns its mines privately. Its only public window is `BoardView`, which hides unrevealed mines. The run holds a `Board`, but `mineswept-core` gives it no way to ask where mines are.

The user chose:
- all eight proposed relics;
- elite offers of 1 relic in 3;
- shop relics at 50 gold that are not always stocked, with a chance rising with depth: 20%, 40%, 60% and 80% on floors 2 to 5.

## Goals / Non-Goals

**Goals:**
- A small hook layer in `mineswept-run` that later relic sets can extend.
- Every relic effect visible in the run's events, so frontends and replays need nothing else.
- Exact replays, and exact elite chances, with relics.
- Offer and shop panels in the game, script steps, and a simulator policy.
- The `difficulty` target still holding at merge.

**Non-Goals:**
- Balancing relics against each other, or tuning prices, offer size and chances (`economy-tuning`).
- Hooks inside board rules, the solver or scoring.

## Decisions

### Relics are an enum, effects are named hook functions

`Relic` is a `Copy` enum of the eight relics, with `Relic::ALL`, `name()` and `effect()` (one-line text for panels and docs). The run keeps `relics: Vec<Relic>`, in the order taken.

Effects live in a `relics` module as hook functions that the run calls at fixed points. Each matches on the relics owned:

| Hook | Called | Relics |
|---|---|---|
| `on_taken` | taking a relic | Heart, Satchel |
| `gold_bonus` | a room's gold | Purse |
| `absorbs_mine_hit` | each mine hit | Charm |
| `board_setup` | after a board's first reveal | Lantern, Detector |
| `scouts_both_sides` | `MapView::tile` | Spyglass |
| `shop_sight_floors` | `MapView::in_shop_sight` | Compass |

A later relic set adds match arms, or new hooks at new points.

*Alternative:* a `trait RelicEffect` with boxed objects. This was rejected: `Run` must stay `Clone`, `Eq` and `Hash` for replays and tests, and an enum keeps every effect visible in one file.

### Draws: one derived seed per purpose

`relic_seed(run_seed, room, purpose)` mixes a salt per purpose (offer, shop roll, shop pick, Lantern, Detector) with the room index, like `room_seed`. Each draw is therefore fixed by the seed and the room, whatever path or actions led there. All of these draws are independent of the map's elites, so `elite_chances` stays exact.

- **Offer:** a partial shuffle of the relics not owned, in `Relic::ALL` order, taking the first `min(3, left)`. None left means no offer.
- **Shop:** first roll `below(5) < floor` (floor is 0-based, so 1 to 4 give 20% to 80%), then pick `below(left)` among the relics not owned. The roll comes first and ignores what is owned, so the same seed gives the same yes or no whatever relics the player holds.

### Health gets a maximum

`max_health()` is 3, plus 1 with Heart. Taking Heart also adds 1 current health. The view exposes both, and healing's `FullHealth` check uses the maximum. `MAX_HEALTH` becomes `BASE_MAX_HEALTH`.

### Charm: once per board

`Run` gains `charm_ready: bool`, set true on entering a room and in `Run::new`. On a mine hit with Charm owned and `charm_ready`:
- no health is lost;
- `RunEvent::RelicUsed { relic: Charm }` replaces `HealthLost`;
- `charm_ready` becomes false.

Owning Charm mid-board, after taking it from a shop, still allows one absorbed hit on the current board if none was absorbed there.

### Board setup after the first reveal

In the `Board` branch:
1. Note whether the board was `NotStarted` before the action.
2. Apply the player's action and its mine hits.
3. If it was the first reveal, the board is still in play and health is above 0, run `board_setup`:
   - **Lantern:** among hidden, unflagged safe tiles, prefer those with 0 mines around them. Pick one with the Lantern draw and apply `Reveal` to it: `RelicUsed { Lantern }`, then the board's events.
   - **Detector:** among hidden, unflagged mines, pick one with the Detector draw and apply `ToggleFlag`: `RelicUsed { Detector }`, then the board's events.
4. Then the win and loss checks. Moving them after setup lets Lantern's reveal win a board.

Both setups use the new owner-side query on the board.

### Owner-side mine query in core

`Board::mine_at(pos) -> Option<bool>` (named so because a test-only `is_mine` already exists):
- `None` before mines are placed, or off the board;
- otherwise whether the tile holds a mine.

It is a method on `Board`, not on `BoardView`, so frontends and agents, which only get views, still can't see mines. The run is the only caller.

### Offers, taking, and shop relics in the run

- **Offers:** `offer: Option<Vec<Relic>>` is set after an elite's `GoldEarned`, unless the run was won, with `RunEvent::RelicsOffered { relics }`. Entering a room clears it.
- **Taking:** `RunAction::TakeRelic(Relic)` checks `RunOver`, then `NoOffer`, then `NotOffered`. It then pushes the relic, applies `on_taken`, and emits `RelicTaken { relic }`.
- **Shop stock:** `Stock` gains `relic: Option<Relic>` (what the shop has) and `relics: u8` (1 until bought). `ShopItem::Relic` is priced at `RELIC_PRICE = 50`. Buying it emits `Bought`, then `RelicTaken`.

An elite is never a shop, so an offer and a shop are never open together.

### The map view reads relics

- **Spyglass:** `MapView::tile` scouts a room if it is any entered room's scout side, or, with Spyglass, any same-floor neighbour of an entered room.
- **Compass:** `in_shop_sight` uses `shop_sight_floors()`, which is 2, or 3 with Compass.

Both are retroactive: they describe what the player knows while owning the relic.

The `counted` brute force gains a `MapRules { both_sides, sight_floors }` argument and mirrors these rules from the path alone. `matches_counting` runs with and without them.

### The game: one panel module for shop and offer

`shop_view.rs` becomes `panel.rs`. A row is either `Buy(ShopItem)` or `Take(Relic)`, and the module draws whichever panel the run has open, titled "Shop" or "Pick a relic". The offer rows show `name — effect`, and the shop's relic row shows `name — effect   50 gold`.

- **Messages:** clicks send `PanelClick(row)`, and `main.rs` applies `Buy` or `TakeRelic` through `Game`.
- **HUD:** shows `Health h/max`, and a `Relics: Heart, Lantern` line when any are owned.
- **Board-setup effects:** Lantern and Detector need no extra drawing. Their board events play like any other.

### Scripts and dump

- `take:NAME` takes the lowercase relic name (`take:lantern`), and `buy:relic` buys the shop's relic. Both click panel rows through pointer handling, and log a refusal when no such row exists.
- The dump adds an `offer: …` line, a `relics: …` line, and the relic in the shop line.

### Simulator: fixed preferences

The preference order for offers is Heart, Charm, Lantern, Detector, Spyglass, Compass, Purse, Satchel: survival first, map information next, and gold and charges last. Satchel comes last because the measurements show hint charges don't help the solver.

Shopping buys healing if hurt, then the relic if affordable, then hint charges with `--hints`. `RunRecord` and the report add `relics` (gained per run, from `RelicTaken`).

### Tuning inside the card

Measure solver cautious, solver random and the rules agent, with and without hints. If `difficulty` fails, retune the floor table with the harness under the same constraints (density non-decreasing, elite configs at mines + max(1, mines/3)), update the pins and the README, and record both tables.

## Risks / Trade-offs

- **Relics push the solver well above 55%, forcing larger mine counts,** which a player without relics then feels. This is accepted, because the target is about a run as played. The measurements record runs with relics alongside, and `economy-tuning` revisits the reference player.
- **Lantern's reveal can win a small board outright.** That is allowed: the win checks run after setup, and a test covers a board won by Lantern.
- **Detector's flag can be removed by the player.** That is allowed: it is an ordinary flag.
- **Effects spread over hook points,** which this design accepts. They are mitigated by one `relics` module holding every hook, and a test per relic.
- **Changing `MAX_HEALTH` and `Stock` breaks callers in `app` and `sim`.** All callers are in this workspace.
