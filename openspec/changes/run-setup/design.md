# Design: run-setup

## Context

See proposal.md for why.

**Crates touched:**
- `run`: the setup types, pools in relic and event draws, loadouts, replays;
- `sim`: setups in simulated runs, three flags, and the loadout measurements;
- `app`: building runs from a setup, and `MINESWEPT_LOADOUT` in dev builds.

`core`, `solver` and `meta` are unchanged. The setup is plain data in `run`, and the app only passes it to `Run::with_setup`, so no game rule moves into Bevy.

**The current state that shapes the approach:**
- **Creating runs.**
  - `Run::new(seed)` builds the map (`Map::generate(seed)`) and the first room's board, and sets health, gold, hint charges and relics from constants: `STARTING_HEALTH`, `STARTING_HINTS`, `0` and an empty list.
  - `Run::replay(seed, actions)` calls `Run::new`.
  - The app's `Game::new` calls `Run::new(seed)`, and so do the simulator's `play_run` and every test.
- **Relic draws** (`relics.rs`):
  - `offer`, `shop_relic` and `event_relic` all draw from `unowned(owned)`, the relics in `Relic::ALL` order minus those owned.
  - `Puzzle::generate` names its relic through `event_relic`.
  - Each draw uses its own seeded generator, and draws from the filtered list. So a smaller list changes only the outcome of that one draw, never another draw.
- **Event placement** (`map.rs`, `generate_with`):
  - The map draws elites, scout sides, shops and encounter rooms, then makes one `partial_shuffle` of `Event::ALL`.
  - An event room on floor `f` gets `events[f]`.
  - Nothing is drawn after the shuffle, so changing which event a room gets can't move any other draw.
- **Taking a relic** (`take_relic`) applies Heart's +1 health and Satchel's +2 hint charges when it is taken. Every other relic acts through checks of `self.relics`.

## Goals / Non-Goals

**Goals:**

- The default setup is today's game, exactly. Every pin, replay and target test passes untouched. This is the card's main acceptance check.
- A pool only filters. It never adds a draw or changes the order of draws, so a setup changes only the draws that land on content outside it.
- One setup value is the whole input a run needs besides its seed. The simulator and the app pass it through without knowing what is in it.

**Non-Goals:**

- Which pools and loadouts a fresh profile gets, and how they unlock. That is milestones-unlocks.
- Ladder levels. Ascension will add a level to `RunSetup`.
- A way to choose a setup in the player build, and recording the setup in run summaries or profiles.

## Decisions

### Decision 1: `RunSetup` is a small `Copy` value in `run`

- **The types:**
  - `pub struct RunSetup { pub relics: RelicPool, pub events: EventPool, pub loadout: Loadout }`.
  - `RelicPool` and `EventPool` are bitmasks over the indices of `Relic::ALL` and `Event::ALL` (`u16`, leaving room for v0.7 content; 8 relics and 6 events today).
  - Each pool has `FULL`, `contains`, `with`, `iter` (in `ALL` order) and `FromIterator`.
- **Default:** `Default` is the full pools and `Loadout::Standard`.
- **Derives:** `Copy`, `Eq` and `Hash`, so `Run`, the simulator's `RunOptions` and the app's settings can hold it without allocating. Equality is cheap for tests.
- **API:**
  - `Run::with_setup(seed, setup)` builds a run from both.
  - `Run::new(seed)` becomes `Run::with_setup(seed, RunSetup::default())`.
  - `Run::replay_with(seed, setup, actions)` joins `Run::replay(seed, actions)`, which keeps its signature and uses the default setup.
  - `RunView::setup()` returns the setup.
- **Alternatives considered:**
  - `Vec<Relic>` pools. Rejected: they make `Run` and `RunOptions` allocate, and lose `Copy`.
  - Changing `Run::new` to take a setup. Rejected: it touches every test and caller for no gain, and the default *is* today's run.

### Decision 2: Relic draws filter by pool after removing owned relics

- `unowned(owned)` becomes `available(pool, owned)`: `Relic::ALL` in order, keeping relics that are pooled and not owned.
- `offer`, `shop_relic`, `event_relic` and `Puzzle::generate` take the pool. Each draw's generator and order of draws is unchanged.
- **Full pool:** `available` returns exactly what `unowned` did, so every draw is unchanged. A test pins this over many seeds.
- **Shops:** `shop_relic` still draws its stock roll first, and returns `None` when nothing is available. That is today's behaviour when every relic is owned.
- **A loadout's relic** is in `owned` from the start. So it is never offered, whether or not it is pooled.

### Decision 3: Event placement replaces unpooled events after the shuffle

`Map::generate_with(seed, tables, events: EventPool)`. `Map::generate(seed)` passes `EventPool::FULL`, and `Run::with_setup` passes the setup's pool.
- **The shuffle is unchanged:** all of `Event::ALL`, whatever the pool.
- **The rule:** going through the event rooms in floor order, a room takes `events[f]` if that event is pooled and not yet placed. Otherwise it takes the first pooled, unplaced event in shuffled order, and when none is left the room becomes `Encounter::Treasure`.
- **Why this order:** with the full pool, `events[f]` is always pooled and unplaced, because the shuffle has no repeats. So maps are unchanged. Other pools change only the kind of an event room, never a column or any other draw.
- **Why treasure:** it is the simplest kind that needs no further content.
- **Alternatives considered:**
  - Re-drawing the shuffle among pooled events. Rejected: it changes how many draws are made with the pool, and moves every floor's event when one event is removed.
  - Allowing repeats. Rejected: events are one-off by spec.

### Decision 4: `Loadout` holds its starting values

- **The type:** `pub enum Loadout { Standard, Scout, Hoarder }` with `ALL`, `name()` and `const fn`s for its starting values:
  - `relic() -> Option<Relic>`;
  - `hint_charges() -> u8`;
  - `gold() -> u32`.
- **Values:**

  | Loadout | Relic | Hint charges | Gold |
  |---|---|---|---|
  | Standard | none | `STARTING_HINTS` | 0 |
  | Scout | Compass | 0 | 0 |
  | Hoarder | none | 0 | 60 |

  Every loadout starts with `STARTING_HEALTH`, and maximum health is unchanged. Gold is a named tuning constant next to the type (`HOARDER_GOLD`).
- **Why these values:** the first draft had Scout start with Spyglass, and Hoarder trade 1 maximum health for 60 gold. Measured, Scout won 16.2 points more than Standard and Hoarder 20.4 less. Gold couldn't compensate: shops stock one heal and one relic, which 60 gold already covers, so Hoarder won the same 615 runs with 60, 120, 200 or 300 gold. Both loadouts now trade Standard's hint charges, and Scout starts with Compass. The measurements are recorded in the tasks.
- **Starting the run:** `Run::with_setup` starts from the loadout's values, then takes the loadout's relic through `take_relic`. So any relic with a take effect behaves as if taken at once (none of today's loadouts has one), without emitting an event. A new run has no events.
- **Alternatives considered:**
  - Loadouts as data passed in from outside (custom values). Rejected: the values are tuning, like every other constant in `run`. An enum keeps setups small, named and recordable.

### Decision 5: The simulator passes the setup through `RunOptions`

- `RunOptions` gains `setup: RunSetup`, and `play_run` uses `Run::with_setup`. `RunOptions` is already the "how a run plays" value that replays need, so a run is still reproducible from `play_run(seed, agent, path, options)`.
- **Flags:**
  - `--loadout` parses `Loadout` names (lower case);
  - `--relics` and `--events` parse comma-separated `Relic` and `Event` names (lower case) into pools.
- **The header** appends `, loadout X`, `, relics a+b+…` and `, events …` only when they aren't the default, so default output stays byte-identical.
- **Loadout balance:** a new ignored release test, `loadouts_balanced`, plays 2,000 solver runs for each loadout and asserts each is within 5 points of Standard, as the spec says. It sits beside `difficulty`, `scouting_pays` and `economy`, and runs with them.

### Decision 6: The app holds a setup in its settings

- `Settings` gains `setup: RunSetup`, default `RunSetup::default()`, and `Game::new` passes it to `Run::with_setup`.
- Restarts already go through `Game::new` with the settings, so a dev loadout carries over.
- `DevPlugin::from_vars` reads `MINESWEPT_LOADOUT` the way it reads `MINESWEPT_SEED`: an unknown value warns and keeps the default.
- Player builds never set it. profile-screen will set `Settings.setup` from the profile.

## Risks / Trade-offs

- **[The balance measure barely values hints or gold]** The solver without hints never spends hint charges, and shops' stock caps what gold buys. So both loadouts' cost, their hint charges, is invisible to the measure, and their gains are small. They sit inside the band partly because what they trade matters little to that agent. With hints on, Hoarder wins 6.9 points more than Standard, because playing hints lowers the solver's wins (Standard drops from 51.1% to 43.0%). → The band is a check against a loadout that is clearly better or worse, not proof of a sidegrade. Revisit once the profile-screen card makes loadouts choosable and players' results can be seen.
- **[The pool fallback skews kinds]** A small event pool turns some event rooms into treasures, so a fresh profile sees more treasure. → That is a milestones-unlocks concern. The simulator can now measure it with `--events`, before that card picks the fresh pool.
- **[A bitmask caps the pools]** A `u8` holds 8 relics and 6 events. → v0.7 content will need more, so the pools use `u16`. That costs nothing, and the bitmask is private behind the pool types' methods.
- **[A replay without its setup plays a different run]** → `Run::replay` is documented as the default setup only. Code that records non-default runs (the simulator) stores the setup in `RunOptions`, next to the seed.
