# Design

## Context

- **`Map`** (`crates/run/src/map.rs`) holds `elites: [[bool; 5]; 6]`. `Map::generate` draws from `GameRng::new(seed ^ MAP_SALT)`: for each floor after the first, a count and then columns. A comment fixes that draw order as part of the map format, so later draws must come after it.
- **`MapView::tile`** returns `Fogged` or `Entered { kind, danger }`. It returns `Entered` for rooms on `run.path`.
- **`elite_chances`** (`crates/run/src/chances.rs`) runs a DP over floors. It checks each seen room's kind, and its danger number once the floor above it is added. Seen rooms carry `elite: bool`.
- **In `crates/app`,** `map_view::room_look(tile, reachable)` styles rooms, and `dev/script.rs::map_dump` writes `##`, `??` or `o2`/`e1`.
- **In `crates/sim`,** `CautiousPath` reads `elite_chances`. The ignored `difficulty` test asserts the `run` target.
- **Measurements:** the `run-sim` measurement and a Python model of the same DP (in the proposal) show that numbers counting all three reachable rooms alike give no help. One scouted side room cuts a careful player's elites from 1.44 to about 0.67 per run.

**Crates touched:** `run` (rules), `sim` (test and tuning), and `app` (view only). No new dependencies.

## Goals / Non-Goals

**Goals:**
- Danger numbers that tell reachable rooms apart, so reading the map measurably pays.
- Maps and boards stay the same for every existing seed.
- The difficulty target still holds after retuning.

**Non-Goals:**
- Elite rewards, or other room kinds.
- Showing chances in the game.
- Changing what a danger number counts.

## Decisions

### Scout sides are drawn after the elites

```rust
pub struct Map { elites: [[bool; MAP_WIDTH]; FLOOR_COUNT], scouts_left: [[bool; MAP_WIDTH]; FLOOR_COUNT] }
impl Map { pub fn scouted(&self, pos: MapPos) -> MapPos }   // the neighbour pos scouts
```

- **Drawing:** after the elite draws, the same generator draws `below(2)` for every room, floor by floor and column by column, with 0 meaning left. The draw is made at the edges too, then overridden toward the only neighbour. That keeps the draw count fixed at 30, so the format stays simple.
- **Stability:** the elites, the pinned map (`PINNED_ELITES`) and the room seeds don't change, because they use their own salt. A new `PINNED_SCOUTS` pins seed 0's sides.
- **Alternative:** a separate generator for the sides, with its own salt. That also leaves elites alone, but adds a salt for no benefit. The draw-order comment already allows later draws.

### The view: `MapTile::Scouted { danger }`

- **`MapView::tile`** returns `Entered` for path rooms. For other rooms, it returns `Scouted { danger }` when the room is `map.scouted(p)` for some entered `p`, and otherwise `Fogged`.
- **Same-floor only:** a scouted room is always on the same floor as the room that scouted it, so it can never be reachable later.
- **API change:** adding a variant breaks exhaustive matches downstream. The only ones are in `crates/app` (`room_look`, `map_dump` and their tests) and in `chances.rs`, all updated here.
- **Alternative:** a scouted flag on `Fogged`. Rejected, because a separate variant makes "number without kind" explicit.

### Elite chances

- `Seen.elite` becomes `Option<bool>`. Scouted rooms are added with `None`, and their danger is checked like any other.
- The DP already checks the numbers of rooms on floor `f-1` when it adds floor `f`. Scouted rooms on the current floor are checked when it adds the next floor, which is the floor whose chances are asked for. So no structural change is needed.
- The brute-force reference test includes scouted rooms.

### App

**`room_look`:**
- A scouted room uses the fogged colour, and the reachable colour if it is reachable (which never happens, but the function stays total).
- Its label is the number, 0 included, in a muted colour, so it doesn't read as an entered ordinary room.
- Entered rooms stay unchanged.

**`map_dump`:** scouted rooms appear as `s2`, alongside `##`, `??` and `o2`/`e1`. The existing exact-grid test is updated.

### Simulator check and retune

- **New ignored release test, `scouting_pays`:** cautious solver runs enter at most 0.75× the elites per run of random runs (2,000 runs, base seed 0). It runs alongside `difficulty`.
- **Retuning:** fewer elites make cautious runs easier, so the mine counts get retuned with the same harness and procedure as `run-sim`, keeping board sizes, health 3 and "Harder with depth". Each attempt is recorded in tasks.md.
- **Follow-on updates:** the run crate's elite-config test, the README tables, and the `FLOORS` doc.

## Risks / Trade-offs

- **[Scouting still too strong or too weak in real play]** The model measured 0.67 elites per run. → The simulator reports the real number. The user's own play of the map screen is the check on feel.
- **[Elite avoidance makes elites pointless until v0.4]** → This is accepted. Elites stay a risk that can't always be avoided (0.67 per run), and v0.4 rewards will make them a choice.
- **[`elite_chances` drifting from the generator]** → The brute-force and layout-frequency tests cover elites. Scout sides are visible facts rather than inferred ones, so the chances don't depend on how they're drawn.
