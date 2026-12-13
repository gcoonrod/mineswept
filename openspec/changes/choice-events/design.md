# Design: choice-events

## Context

See proposal.md, Why. encounter-rooms left these pieces in place:
- `RoomKind::Encounter(Encounter)`, with `Encounter` a `Copy` enum of rest and treasure.
- `Encounter::options()`, returning a static list of `EncounterOption`. That's an enum, one variant per effect.
- `Run.encounter: Option<Encounter>`, the open encounter.
- `RunAction::Choose(index)` and `can_choose`, whose only refusal beyond indexing is resting at full health.
- In `map.rs`, three encounter draws on every floor (roll, column, kind by weight), made whatever the tables hold.

Game rules stay in the `run` crate. The change touches:
- `run`: the rules, the event content and the map draw;
- `sim`: the event rule and the statistics;
- `app`: drawing only, with no rules in Bevy.

## Goals / Non-Goals

**Goals:**
- Adding an event, or changing its values, is a data edit in one place in the `run` crate.
- No existing seed's elites, scout sides, shops or encounter columns move.
- The three target tests still pass when the card lands.

**Non-Goals:**
- Loading events from a file: see Decision 1.
- Options with random outcomes, options that cost relics, and options that change the map.
- A per-event value target in the simulator, like the shop's economy target. The report counts events, but doesn't judge them.

## Decisions

### 1. Events are Rust data in the `run` crate

There's a new `Event` enum with six variants. `Event::name()`, `Event::description()` and `Event::options()` return static data, as `Relic::name()` and `Relic::effect()` already do for relics. Each cost and gain is a named `const`, like `REST_HEAL` and `TREASURE_GOLD`.

Alternative: a RON or JSON file loaded at start. Rejected for now:
- it would add a parser dependency and a loading path for the web build;
- it would add a failure mode, malformed content, that the type system rules out today;
- six events don't need it.

"Data-driven" here means the content is a table rather than code: one match per event with no behaviour of its own. Every effect is generic (see Decision 2). Moving the table to a file later changes no rules.

### 2. An option is a cost and a gain

`EncounterOption` becomes a struct `{ label, cost: Cost, gain: Gain }`, where:
- `Cost` is `None | Gold(u32) | Health(u8) | HintCharge`;
- `Gain` is `Gold(u32) | Heal(u8) | HintCharges(u8) | Relic`.

Rest becomes `{ None, Heal(REST_HEAL) }` and treasure becomes `{ None, Gold(TREASURE_GOLD) }`, so their behaviour and events don't change. One code path pays a cost and applies a gain. `Gain::Relic` carries no relic: the run names it when the encounter opens (Decision 4).

Alternative: one variant per effect pair, as now. Rejected: every new event would need new rules code, which is what this card is meant to avoid.

### 3. Event assignment: one shuffle, a slot per floor

There are two changes to `Map::generate_with`, and nothing before them moves:
- **Kind weights:** `ENCOUNTER_KINDS` becomes 3, and `ENCOUNTER_WEIGHTS` gets an event column, `[1, 1, 2]` on floors 2 to 5. The kind draw is still one `below(total)`, so the number of draws stays fixed. Only which kind a pick lands on changes.
- **The shuffle:** after the encounter loop, the map shuffles `Event::ALL` once, every time. Floor `f`'s event room, if it has one, holds `shuffled[f]`. A compile-time assert keeps `Event::ALL.len() >= FLOOR_COUNT`, which is why the list starts at six.

Giving each floor a fixed slot is what keeps events from repeating while still allowing retuning. With events handed out in floor order instead, setting one floor's chance to 0 would shift every later floor's event, and break the tuning-tables requirement.

`chances.rs` doesn't change: `encounter_weight` depends only on whether the entered room is the encounter, not on its kind. The pinned-map test keeps its elite, scout, shop and encounter-column expectations, and gets new kind and event expectations.

Alternative: draw without replacement as each floor is generated. Rejected: the number of draws would depend on the tables.

### 4. The event's relic is drawn on entry and kept open

- **The draw:** there's a new `Draw::Event` stream in `relics.rs`, with its own salt, seeded from the room like `Draw::Shop`. On entering an event with a relic gain, the run draws one relic uniformly among those not owned.
- **The state:** `Run` keeps the named relic beside the open encounter, in an `encounter_relic: Option<Relic>` field cleared with it, and `RunEvent::EncounterOpened` gains `relic`.
- **The view:** `RunView::encounter_relic()` exposes the relic, so the panel can name it.
- **Refusal:** with no relic left, the option is refused as `NoRelicLeft`.

The relic is drawn at entry rather than at choosing, so the player sees what they're paying for. This matches the shop, whose relic is fixed when it opens.

### 5. Refusals, and the order of events

`can_choose` checks, in order:
1. the run is over;
2. no encounter is open;
3. there's no such option;
4. the cost: `NotEnoughGold`, `NoHintCharges`, or a new `TooHurt` when a health cost is at least the health held;
5. the gain: `FullHealth` for a heal at maximum health, or `NoRelicLeft`.

The existing rejections are reused where their meaning fits.

Choosing emits `EncounterChosen`, then the cost's event, then the gain's event:

| | Gold | Health | Hint charge | Relic |
|---|---|---|---|---|
| Cost | new `GoldSpent { amount, total }` | `HealthLost { health }` | new `HintChargesChanged { charges }` | – |
| Gain | `GoldGained` | `Healed` | `HintChargesChanged` | `RelicTaken` |

`RunEvent` is `#[non_exhaustive]`, so the new variants don't break matches outside the crate. Heart from a Shrine: the cost is paid first (3 to 2), then Heart raises the maximum and current health (to 3 of 4).

### 6. The simulated player's rule

The rule: take the first option `can_choose` accepts, skipping health costs below full health.
- It keeps rest and treasure exactly as they were, so the existing tests and scenarios hold.
- It's one line in `runs.rs`, beside the shop logic.
- It needs no knowledge of particular events.

It isn't a good player: for example, it sells a Sapper notes whenever it can't afford lessons. But the targets measure board agents and shop items, not event play.

The statistics: `RunRecord` counts events entered and event options chosen, and the report adds two lines.

### 7. The app shows; the run decides

These are read from the run crate, so the app gains no rules:
- **The map:** an event tile with its own colour (brick red) in `map_view.rs`, told apart by colour like rests and treasures.
- **The panel:** `panel.rs` titles it with `Event::name()` and a subtitle with `Event::description()`. Each option row shows its label and a line such as "−1 health · +45 gold", or "−1 health · Lantern: …" for a relic gain.
- **Greying:** an option is greyed from `RunView::can_choose`.
- **Dev scripts:** `dev/script.rs` marks entered events `v` in `dump`, and lists the open encounter's options.

## Risks / Trade-offs

- **[Events shift the targets]** Relics and gold from events make runs stronger, and health costs make them weaker. Mitigation: run the three ignored target tests before the pull request, and tune only the new events' values (as a last resort, the event weight) until they pass. Record the numbers in tasks.md.
- **[`HealthLost` read as a mine hit]** The app or the simulator may treat `HealthLost` as a mine, for example as a counted hit or an animation. Mitigation: check every consumer. If needed, count mines from board events rather than `HealthLost`, and test that an event's health cost doesn't count as a mine hit.
- **[The simulated rule undervalues some options]** Accepted: see Decision 6. A smarter event agent can come with a per-event value target, if one is ever wanted.
- **[Six events is little variety]** Accepted for a first card: the slot rule needs at least six, and adding more is a data edit.

## Migration Plan

Encounter kinds change on some seeds, so action lists recorded before this card may not replay. As before, runs replay exactly within a version, and there's no save format yet. Rollback is reverting the merge.
