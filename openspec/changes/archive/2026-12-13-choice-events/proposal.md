# Proposal: choice-events

Milestone: v0.5 encounters. The second of the milestone's content cards, after encounter-rooms and encounter-tuning; puzzle-encounters follows, and the target tests are re-checked before the v0.5.0 release.

## Why

Encounter rooms exist, but rest and treasure are free gifts: there's nothing to decide, only to take. The roadmap's v0.5 promises one-off NPC events, and the game's premise is risk taken knowingly. Choice events are encounters whose options each trade something the run holds (health, gold or hint charges) for something else, so entering one asks a real question: is this worth it, now, with this much health? encounter-rooms built the room without a board, the options panel and the choose action so that this card only has to add encounter kinds and options.

## What Changes

- **A third encounter kind, the event (`encounters`, `dungeon-map`):**
  - An encounter room can now be a rest, a treasure or an event. Kind weights start at 1 : 1 : 2, so about half of encounters are events.
  - Each event is drawn from a fixed list, and an event appears at most once per run.
  - Encounter columns and the draws before them don't change: existing seeds keep their elites, scout sides, shops and encounter rooms. Only the kinds of some encounter rooms change.
- **Options become trades (`encounters`):**
  - Every option is a cost and a gain. Costs: nothing, gold, health or a hint charge. Gains: gold, health, hint charges or a relic.
  - Rest and treasure keep their behaviour as trades with no cost.
  - An option is refused, changing nothing, when the run can't pay its cost (not enough gold, no hint charge, or a health cost that would take the last health) or its gain would be empty (healing at full health, or a relic when every relic is owned).
  - A relic gain names its relic when the event opens, drawn from the seed and the room among the relics not owned.
- **The first six events.** All values are tuning values, and these are starting points to be tested:

  | Event | Option | Cost | Gain |
  |---|---|---|---|
  | Shrine | Offer blood | 1 health | a relic |
  | Sapper | Buy lessons | 20 gold | 2 hint charges |
  |  | Sell notes | 1 hint charge | 20 gold |
  | Prospector | Dig them out | 1 health | 45 gold |
  | Herbalist | Buy a remedy | 15 gold | 2 health |
  |  | Trade a hint | 1 hint charge | 1 health |
| Tinker | Buy a trinket | 30 gold | a relic |
| Idol | Pry out its eyes | 1 health | 2 hint charges |

  As with every encounter, the player can walk away by moving on.
- **App (`run-view`):**
  - Entered event rooms get their own colour on the map.
  - The encounter panel is titled with the event's name, with a short line about who or what it is.
  - Each option row names the option and shows its cost and its gain.
- **Dev scripts (`dev-tools`):**
  - `dump` marks entered events on the map, and lists an open encounter's options.
  - `choose:N` works unchanged.
- **Simulator (`sim`):**
  - The simulated player takes the first option it can, except that it pays health only at full health.
  - Run statistics add events met and event options chosen per run.
  - The target tests (`difficulty`, `scouting_pays`, `economy`) must still pass when the card lands. Only the new events' values get tuned to make that happen.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `encounters`:
  - Encounter kinds: adds the event kind, and options become trades.
  - Choosing an option: options can be refused for their cost or an empty gain.
  - New requirements: option costs and gains, the event list, one appearance per run, and relics from events.
- `dungeon-map`:
  - Encounter rooms: three kinds, weighted 1 : 1 : 2.
  - New "Events don't move the map" requirement: adding events moves no elites, scout sides, shops or encounter columns.
- `run-view`:
  - Map screen: events are drawn distinctly.
  - New "Event panel" requirement: event titles, descriptions, and cost and gain lines.
- `dev-tools`: new "Encounter inspection" requirement: `dump` marks events and lists an open encounter's options.
- `sim`:
  - Encounters in simulated runs: the event rule.
  - Encounter statistics: events met and options chosen.

## Impact

- **`crates/run`:**
  - `map.rs`: `Encounter::Event(Event)`, a third weight column, and one shuffle of the six events after the encounter draws, giving each floor its own.
  - `encounters.rs`: the `Event` list, options as cost and gain, and the tuning values.
  - `relics.rs`: a new draw stream for an event's relic.
  - `lib.rs`: paying costs, applying gains, new rejections and events, and the open event's relic.
  - `tests.rs`: new tests.
  - `chances.rs` doesn't change: elite chances depend only on where encounters are, not on their kind.
- **`crates/app`:**
  - `map_view.rs`: the event tile.
  - `panel.rs`: the event panel and option lines.
  - `dev/script.rs`: the dump.
- **`crates/sim`:** `runs.rs` and `main.rs`: the event rule, the statistics and the report lines.
- **Replays:** some seeds' encounter kinds change, so old action lists may not replay. Runs still replay exactly within a version.
- **README:** encounter kinds, the event table, the map legend and the re-measured runs table.
- **Not in this card:**
  - gambles (options with a random outcome);
  - options that cost a relic or change the map;
  - recurring NPCs (deferred until the save format is stable);
  - puzzle encounters (the next card).
