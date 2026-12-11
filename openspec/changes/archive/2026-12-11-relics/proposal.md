# Proposal

## Why

Runs now earn gold and spend it in shops, but elites are still only a penalty with a bigger payout, and nothing a player finds changes how the rest of the run plays. Relics are that change: a lasting effect, picked or bought, that bends the run's rules. This is the last feature card of **v0.4 (economy/relics)**; `economy-tuning` follows.

The roadmap calls for an "effect/hook system, first relics". The first set reaches three depths of the game, as decided in exploration:
- **depth 1, run rules:** health, gold, hint charges and mine hits;
- **depth 2, the map:** what the player sees of it;
- **depth 3, board setup:** how each new board starts.

Decisions from planning:
- **All eight proposed relics:**

  | Relic | Depth | Effect |
  |---|---|---|
  | Heart | 1 | +1 maximum and current health |
  | Purse | 1 | +5 gold for each room cleared |
  | Satchel | 1 | +2 hint charges when taken |
  | Charm | 1 | the first mine hit on each board costs no health |
  | Spyglass | 2 | each room entered scouts both sides instead of one |
  | Compass | 2 | shops are seen three floors ahead instead of two |
  | Lantern | 3 | after each board's first reveal, one more safe tile is revealed, an opening if possible |
  | Detector | 3 | after each board's first reveal, one hidden mine is flagged |

- **Elites offer a pick of 1 of 3,** drawn from the relics not owned, from the run's seed. The player takes one or moves on without.
- **A shop sometimes stocks one relic at 50 gold, likelier on deeper floors.** The chance is 20% on floor 2, 40% on floor 3, 60% on floor 4 and 80% on floor 5, so no shop is certain to have one. These are starting values, for `economy-tuning` to adjust. The relic is drawn like an offer's.

## What Changes

- **Relics in `mineswept-run`:**
  - a run holds the relics it owns, in the order taken;
  - each relic's effect is applied at the run's hook points:
    - when taken (Heart, Satchel);
    - on gold earned (Purse);
    - on a mine hit (Charm);
    - on a board's first reveal (Lantern, Detector);
    - in the map view (Spyglass, Compass).
  - Health gains a maximum: 3, or 4 with Heart, and healing stops at it.
- **Elite offers:**
  - winning an elite's board, unless it ends the run, offers up to 3 relics not owned;
  - a new run action takes one;
  - the offer closes when the player enters the next room;
  - taking is refused, changing nothing, with no offer open or for a relic not offered.
- **Shop relics:**
  - a new shop stocks one relic with the floor's chance (20%, 40%, 60%, 80% on floors 2 to 5), chosen among those not owned, if any is left, at 50 gold;
  - buying it gives the relic.
- **Draws from the seed:** offers, whether a shop has a relic, and which one all come from the run's seed and the room, so replays and simulations stay exact. None depends on where elites are, so elite chances are unaffected.
- **Owner-side mine queries in `mineswept-core`:** the board's owner, here the run, can ask whether a tile holds a mine once mines are placed, so that Lantern and Detector can act. The player's view stays unchanged.
- **Map rules with relics:**
  - Spyglass adds the other neighbour to every entered room's scouting;
  - Compass widens shop sight to three floors.

  Neither depends on where elites are, so elite chances stay exact.
- **Game:**
  - the map screen shows an offer panel after an elite, with one row per relic and its effect; clicking takes it;
  - the shop panel gains its relic row;
  - the HUD shows health out of the current maximum, and the relics owned.
- **Scripts:** `take:<relic>` and `buy:relic` steps; the dump prints the offer and owned relics.
- **Simulator:**
  - a fixed relic policy: take the first offered relic in a preference order, and buy the shop's relic after healing if affordable;
  - statistics add relics taken per run.
- **Tuning:** measure, and retune the floor table in this card if the `difficulty` target fails, as `shop-rooms` did.
- **README:** relics, offers, shop relics, effects, and measurements.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `run`:
  - new requirements for relics, elite relic offers and relic effects;
  - changed requirements for health (maximum, Charm), shops (relic stock, healing to the maximum), and the run view (relics owned, offer, maximum health).
- `board`: a new owner-side mine query requirement; the player's view is unchanged.
- `dungeon-map`: changed requirements for scouted rooms (Spyglass) and shop sight (Compass).
- `run-view`:
  - a new relic offer panel requirement;
  - changed requirements for the run HUD (maximum health, relics) and the shop panel (relic row).
- `dev-tools`: run script steps gain `take:` and `buy:relic`; inspection steps print the offer and relics.
- `sim`: a new requirement for relics in simulated runs; run statistics add relics taken.

## Out of scope

- **Prices, offer sizes, shop relic chances and relic balance beyond the starting values** (`economy-tuning`).
- **Relics that act at deeper hooks:** board rules mid-play, the solver, scoring. They come with later relic sets.
- **Relic art and icons:** this card uses text labels.
- **Rest and treasure rooms** (v0.5).

## Impact

- **`crates/core`:** one owner-side query on `Board`.
- **`crates/run`:**
  - `Relic`;
  - the run's relic set and hooks;
  - `RunAction::TakeRelic`;
  - `ShopItem::Relic`;
  - new events (`RelicsOffered`, `RelicTaken`, `RelicUsed`) and rejections;
  - view accessors;
  - map-view changes for Spyglass and Compass.
- **`crates/app`:** the offer panel, the shop relic row, HUD changes, and script steps.
- **`crates/sim`:** the relic policy, statistics and measurements.
- **No new dependencies.** Runs without relics play exactly as before, except that elite and shop rooms now offer relics.
