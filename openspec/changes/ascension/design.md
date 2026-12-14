# Design: ascension

## Context

See proposal.md for why.

**Crates touched:**
- `run`: the level in `RunSetup`, and the five modifiers;
- `meta`: summaries take the level from the setup; open levels, setups by level, and reading checks;
- `sim`: `--level`, prices from the run, and the `ladder` target;
- `app`: the shop panel's prices, and `MINESWEPT_LEVEL` in developer builds.

Every rule lives in `run` and `meta`, which don't depend on Bevy. The app only reads prices from the run view and parses one developer variable.

**The current state that shapes the approach:**
- **Profile records are already per level.** `RunSummary.level` and the profile's `level L runs N wins N best F` lines exist. Every run is level 0 because `Tally` is started with level 0 everywhere.
- **Health:** `relics::max_health(owned)` is `BASE_MAX_HEALTH` (3) plus Heart. `STARTING_HEALTH` is the same 3. Heal, rest and event gains all cap at `max_health`.
- **Hint charges:** `Loadout::hint_charges()`: Standard 2, Scout and Hoarder 0.
- **Elites:** `Map::generate_with` draws, for each floor after the first, `count = 1 + below(2)`, then `partial_shuffle(columns, count)`, which makes exactly `count` draws. Scout sides, shops and encounters are drawn after it.
- **Elite chances:** `chances.rs` weighs each floor's layouts by `layouts(floor)`: a single elite weighs 2, a pair 1. That restates "1 or 2 with even odds, columns uniform". Its brute-force tests count generated maps.
- **Boards:** `FLOORS` is the table of ordinary boards. `elite_config(floor)` adds half the mines (at least 1). `room_config(floor, kind)` picks between them.
- **Prices:** `ShopItem::price()` is a `const fn` of the item alone. It is used by the run's buying, by the sim's shopping (four places) and by the app's shop panel.
- **No saved profile has a level above 0.** The app doesn't save profiles yet, and the simulator only writes level 0.

## Goals / Non-Goals

**Goals:**

- Level 0 is exactly today's game. Every pinned seed, replay and target test passes unchanged.
- One module, `run/src/ladder.rs`, holds the ladder: which level adds what, and the modified values. The rest of the run asks it.
- Elite chances stay exact at every level, checked by the same counting tests.
- Each level is measurably harder than the one below, with numbers in the README.

**Non-Goals:**

- Choosing a level in the app, showing the ladder, saving profiles: profile-screen.
- Rewards for climbing beyond opening the next level.
- Modifiers on events, puzzles or encounter odds.

## Decisions

### Decision 1: The level is a `u8` in `RunSetup`, and the ladder is one module

- **Setup:** `RunSetup` gains `pub level: u8`, 0 in `DEFAULT` and `with_loadout`, plus `const fn at_level(self, level) -> Self`.
- **The ladder module, `run/src/ladder.rs`:**
  - `pub const MAX_LEVEL: u8 = 5`;
  - one constant per modifier, naming the level it starts at: `PRICEY = 1`, `CROWDED = 2`, `DENSE = 3`, `NO_HINTS = 4`, `FRAIL = 5`;
  - `pub const fn` helpers the rest of the crate calls:
    - `max_health_cut(level)`;
    - `extra_elites(level)`;
    - `mines(floor, level)`, in effect `ceil(mines * 11 / 10)` on floors 4 to 6 from `DENSE` up;
    - `price(item, level)`, in effect `ceil(base * 5 / 4)` from `PRICEY` up;
    - `starting_hints(loadout, level)`.
- **Levels above 5:** every rule tests `level >= N`, so they play as level 5. `Run` doesn't refuse them, since the run crate has no errors at creation. The profile, the simulator and the app never make one.
- **Alternative considered:** a `Level` newtype limited to 0..=5. Rejected: it adds conversions at every boundary for a value that three callers already check, and the save format stores a plain number.

### Decision 2: Level-dependent values take the level as an argument

- **Health:** `relics::max_health(owned, level)`, and the run starts at it. `STARTING_HEALTH` and `BASE_MAX_HEALTH` keep their level 0 meaning.
- **Hint charges:** the run starts with `ladder::starting_hints(loadout, level)`. `Loadout::hint_charges()` keeps its level 0 meaning.
- **Boards:**
  - `floor_config(floor, level)` is added;
  - `elite_config(floor, level)` and `room_config(floor, kind, level)` gain the level, a breaking change inside the workspace;
  - `FLOORS` stays the level 0 table.

  The run calls these with its setup's level, so a room's board follows the level, and the board seed still depends only on the run seed and the room.
- **Prices:**
  - `ShopItem::price()` stays the level 0 price;
  - `ShopItem::price_at(level)` and `RunView::price(item)` are added;
  - buying, refusals for lack of gold, the simulator's shopping and the app's panel all use the level's price.
- **Alternative considered:** a global "current level" setting. Rejected: the level is part of a run's input and must replay.

### Decision 3: One more elite is one more draw

- `Map::generate_with` gains the level, and draws `count = 1 + below(2) + extra_elites(level)`. Levels 0 and 1 make exactly today's draws.
- At level 2 and above, `partial_shuffle` makes one more draw, so later draws (scout sides, shops, encounters) differ from level 0's for the same seed. That is fine: a level's maps only need to be reproducible from the seed and level.
- With 3 elites there are still 2 columns free, so every shop floor keeps a shop column.
- **Elite chances:** the map keeps `extra_elites`, the map view exposes it, and `layouts(floor, extra)` weighs the two counts `k` and `k + 1` (half the maps each, columns uniform) as `C(5, k + 1)` and `C(5, k)`. For 1 or 2 that is 10 : 5, today's 2 : 1. For 2 or 3 it is 10 : 10.
- The brute-force counting tests take the level, and the "Matches counting" cases run at levels 0 and 2.

### Decision 4: The profile works out open levels from its records; the format stays version 2

- **Open levels:** `Profile::levels_unlocked() -> u8` is `min(MAX_LEVEL, 1 + the highest level with a win)`, or 0 with no wins.
- **Setups:**
  - `Profile::setup(loadout, level) -> Result<RunSetup, Locked>`;
  - `Locked` is an enum, `Loadout(Loadout)` or `Level(u8)`, replacing `LockedLoadout`;
  - it displays "the Scout loadout is locked" or "level 1 is locked".
- **Recording:** `record` doesn't check the level, as it doesn't check loadouts. The setup given out is the check.
- **Summaries:**
  - `Tally::with_setup(setup)` and `RunSummary::from_events_with(setup, events)` take the level from the setup, dropping their separate level argument;
  - `Tally::new(level)` and `from_events(level, events)` stay, for the default setup at that level.
- **Reading** adds two checks:
  - a level line above `MAX_LEVEL` fails at the line, with `Inconsistent("a level above the ladder")`;
  - after parsing, a level above 0 whose level below has no wins fails with `Inconsistent("a level played before it was opened")`.
- **Why no version bump:** no line changes meaning. The checks only refuse files that no build could have written: the simulator writes level 0 only, and the app doesn't save yet.
- **Alternative considered:** storing the open level as a line. Rejected: it would duplicate what the records already prove, and need its own consistency check.

### Decision 5: The simulator plays a level; the target uses the solver with hints

- **CLI:**
  - `runs --level N` sets `options.setup.level`;
  - the header gains ", level N" when N > 0;
  - N > 5 or not a number exits with status 2;
  - `--profile` with N > 0 exits with status 2, because a new profile can't hold runs at a level it hasn't opened.
- **Shopping:** the four `item.price()` uses in the simulator's shopping become the run's price.
- **`progress`** asks `profile.setup(Standard, 0)`. It still climbs no levels.
- **The ignored release test `ladder`:**
  - plays 2,000 runs at each level 0 to 5 with `AgentKind::Solver` and cautious paths, without hints, like the other targets;
  - prints each rate with its interval;
  - asserts that no level is above the level below, that levels 1, 2, 3 and 5 are lower, and that level 5 is at least 5%.
- **Why the solver without hints, and level 4 exempt:**
  - The first measurement used the solver with hints on. With them it spends gold on charges instead of healing, so it wins less than without (43% against 51% at level 0): a poor yardstick.
  - Either way, it never misses its two starting charges, so level 4 measures equal to level 3.
  - Level 4 still matters to players, who use hints. It is checked by its own unit test, not by the target.
- **Measured before reordering** (health at level 1, prices at 4, no hints at 5): 51.1%, 29.6%, 21.1%, 10.2%, 8.3%, 8.3%. That gave a cliff at level 1, no step at level 5, and no way to meet the first draft's 10% floor. The user chose the reorder and the looser target.
- **Alternative considered:** the fallible agent with hints. Rejected: it wins 8.5% at level 0, too little room to show five steps.

### Decision 6: The app reads prices from the view, and developers can pick a level

- `panel.rs` shows `view.price(item)`.
- `DevPlugin::from_vars` reads `MINESWEPT_LEVEL` like `MINESWEPT_LOADOUT`:
  - a number from 0 to 5 sets `settings.setup.level`;
  - anything else warns and keeps 0.

  Player builds never read it.

## Risks / Trade-offs

- **[Level 3's elite boards are dense]** Floor 5's elite board goes from 85 to 94 mines on 256 tiles (37%). → The `ladder` target measures it: level 3 roughly halves the win rate (34% to 21% after reordering), which stays within the target.
- **[Level 4 only touches Standard]** Scout and Hoarder already start without hints, so from level 4 Hoarder's 60 gold is pure gain over Standard. → Accepted for v0.6, and noted in the README. Loadout balance is a level 0 target.
- **[Level 1 is a small step]** Pricier shops cost the solver only about half a point. The target needs level 1 to be lower, which holds at the fixed seed but by little. → Deterministic at base seed 0. A gentle first level is the point of the order. If a later change flips it, that change brings it to the user.
- **[A level that isn't harder]** If two neighbouring levels measure within noise, the strict "lower" assertion could flip with the seed. → It is measured at a fixed base seed, so it is deterministic. If it misses, I bring the numbers to you rather than retuning silently.
- **[Breaking signatures inside the workspace]** `room_config`, `elite_config`, `max_health`, `Tally::with_setup` and `Profile::setup` change. → All callers are in this workspace and change in the same groups.
