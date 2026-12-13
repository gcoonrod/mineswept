# Design: encounter-rooms

## Context

See proposal.md for why. Crates touched: `run` (rules, map, chances), `app` (map screen, panel, flow, dev script) and `sim` (encounter policy and statistics). `core` and `solver` are untouched. All game rules stay in `run`: the app only reads `RunView` and sends `RunAction`s.

The current state that shapes the approach:

- **`Run.board`.** `Run` holds `board: Board`, always present. About 12 sites in `run/src/lib.rs` read it, plus about 12 `.board()` calls in `app` (`game.rs`, `panel.rs`, `dev/script.rs`) and `sim` (`runs.rs`, `main.rs`).
  - `Enter` is refused unless `board.status() == Won`.
  - `RunEvent::RoomEntered` carries the new board's `config` and `seed`.
- **Map draws.** `Map::generate` draws elites, then scout sides, then shops, from one `GameRng`. The draw order is part of the map format.
- **Elite chances.** `chances.rs` restates the generator to give exact elite chances. Shops enter it as a likelihood weight per floor (`SHOP_SCALE`), because seeing a shop, or a column known not to be one, says something about how many columns were free.
- **Open shop and offer.** Both are `Option`s on `Run`, closed by `Enter`. The app shows each in `panel.rs` beside the map. The relic offer is the closest model for an encounter: optional, closed by moving on, chosen by clicking a row.
- **App screens.** The app moves between `AppState::Playing` (board) and `AppState::Map`. In `anim.rs`, `RoomEntered` means "show its board", and `RoomCleared` means "pause, then show the map".

## Goals / Non-Goals

**Goals:**

- An optional board, done once, so that choice events (card 2) only add encounter kinds and options.
- Puzzle encounters (card 3) can bring their own board back through the same `Option`.
- Tuning tables whose values can change without moving any other part of a seed's map.
- Elite chances stay exact, with a test against counting.

**Non-Goals:**

- Content beyond rest and treasure.
- Showing encounters before they are entered.
- Re-tuning the floors. The targets only need to keep holding; encounter-tuning does the full re-tune.

## Decisions

### 1. `RoomKind::Encounter(Encounter)`, with `Encounter` an enum of kinds

```rust
pub enum Encounter { Rest, Treasure }          // card 2 adds Event(..), card 3 Puzzle(..)
pub enum RoomKind { Ordinary, Elite, Shop, Encounter(Encounter) }
```

The kind lives on the map, like shops, so `Map::kind(pos)` answers everything and `MapTile::Entered { kind, .. }` already carries it to the app.

The alternative was a separate `encounters` field read only by the run. Every frontend would then need two lookups to draw a room.

`RoomKind` stays `Copy` and `Eq`. Matches that today use `Ordinary | Shop` get an explicit arm, so the compiler finds every site.

### 2. `Run.board: Option<Board>`, and "cleared" as a method

```rust
board: Option<Board>,             // None in a room without a board
encounter: Option<Encounter>,     // the open encounter, like `offer`

fn cleared(&self) -> bool {
    self.board.as_ref().map_or(true, |b| b.status() == BoardStatus::Won)
}
```

- `Enter` checks `cleared()`.
- `RunAction::Board` and `RunAction::Hint` are refused with a new `RunRejection::NoBoard` when `board` is `None`.
- `RunView::board()` returns `Option<BoardView>`.

This is a slightly breaking API change inside the workspace, and every caller is updated in this card.

The alternative was a `Room` enum, `Room::Board(Board) | Room::Encounter(..)`. That reads better, but `shop` and `offer` already sit beside `board` as options. A second pattern would make the next card's puzzle (a board plus a goal) harder to place. Revisit if card 3 wants it.

### 3. `RunEvent::RoomEntered { room, kind, danger, board: Option<(BoardConfig, u64)> }`

- With a board, the order is unchanged: `RoomEntered`, then play, then `RoomCleared`.
- Without a board, `Enter` emits `RoomEntered { board: None }`, then `RoomCleared`, then `EncounterOpened { encounter, options }`.

`RoomCleared` keeps its meaning ("you may move on"), so the sim and the app need no new notion of clearing. No gold is earned, so there is no `GoldEarned` and no Purse bonus, because the gold step lives in the board-won branch.

### 4. Options as data, `RunAction::Choose(usize)`

```rust
pub struct EncounterOption { pub kind: OptionKind }   // OptionKind::Rest { heal } | Treasure { gold }
fn options(e: Encounter) -> Vec<EncounterOption>      // Rest: [Rest{REST_HEAL}], Treasure: [Treasure{TREASURE_GOLD}]
```

`Choose(index)` is checked by `can_choose(index)`, which `RunView` also exposes, as `can_buy` is. Refusals:

- `NoEncounter`: nothing open;
- `NoSuchOption`: no option at that index;
- `FullHealth`: resting at full health, reusing the shop's reason.

A choice applies the option, closes the encounter and reports `EncounterChosen { index }` and its effect:

- `Healed { health }`, a new event;
- `GoldGained { amount, total }`, distinct from `GoldEarned`, so room gold and treasure gold stay separable in statistics.

Choosing by index rather than by an option enum keeps card 2's events, which have free-form options, on the same action.

### 5. Map draws: three per floor, every floor, after the shops

```text
for floor in 0..FLOOR_COUNT:          // all six floors, whatever the tables say
    roll   = rng.below(100)           // < ENCOUNTER_CHANCE[floor]  -> the floor has one
    column = rng.below(free.len())    // index among columns with no elite and no shop
    kind   = rng.below(total_weight)  // picked by ENCOUNTER_WEIGHTS[floor]
```

- **Count.** The count is fixed at 18 draws. Changing a chance or a weight changes only that floor's outcome, never another floor's draws. That meets "Tables don't move the map".
- **Columns.** `free` always has at least 2 columns: up to 2 elites, plus 1 shop, out of 5.
- **Zero weight.** With a total weight of 0 the floor has no encounter, and the draw is still made, as `below(1)`.
- **Order.** The draws come after the shops, so the elites, scout sides and shops of every seed are unchanged. The "Pinned map" test keeps its recorded values and adds the encounters.
- **Tables.** `ENCOUNTER_CHANCE: [u64; FLOOR_COUNT] = [0, 100, 100, 100, 100, 0]` and `ENCOUNTER_WEIGHTS: [[u64; ENCOUNTER_KINDS]; FLOOR_COUNT]`, with rest and treasure at 1:1 on floors 2–5. Floors 1 and 6 are 0 by table, and a test pins that.

### 6. Elite chances: one more likelihood factor per entered floor

An entered room's kind is evidence beyond "elite or not". On a floor whose chance is `p` (in percent) and whose free set has `n` columns:

- seeing an encounter has likelihood `p/100 × 1/n`;
- seeing an ordinary room has likelihood `1 − p/100 × 1/n`.

`n` depends on the floor's elite count, with 5 − elites − 1 on shop floors, so this weighs layouts. Entered shops and elites add no factor.

`chances.rs` already multiplies integer weights per floor for shops. The encounter factor joins it, with a scale of `100 × lcm(2, 3, 4, 5) = 6000` to keep weights integral. With the default tables, floors 1 and 6 contribute a factor of 1.

Like the generator, `chances.rs` reads the tables rather than copying their values, so tuning never desynchronises them. The existing "matches counting" test is extended with paths through encounter and ordinary rooms on encounter floors, and it covers this.

The alternative was placing encounters without regard to elites, uniformly over all five columns and dropping the draw when it lands on an elite or shop. The likelihood then still depends on the elite count, so it doesn't avoid the factor and does make the encounter rarer. Rejected.

### 7. App: the map screen is the encounter screen

`anim.rs`'s `flow` reads `RoomEntered { board: None }` as `Flow::Stay`. The app stays in `AppState::Map`, the map redraws, and no board is spawned. `RoomCleared` after a board-free entry doesn't pause.

`panel.rs` gains an encounter branch: title `"Rest"` or `"Treasure"`, with one row per option, greyed when `can_choose` refuses. Clicking a row sends `Choose(i)`. The panel order is offer, then encounter, then shop, though at most one is ever open.

`map_view.rs` adds rest and treasure tiles, each with its own colour and label, as shops have. `dev/script.rs` adds `choose:N` (1-based, clicking the row) and makes `solve` a no-op when `board()` is `None`.

### 8. Sim: a tiny encounter policy, before the path policy

In `play_run`, a cleared room checks the offer, then the encounter, then the shop:

- With an encounter open, the agent sends `Choose(0)` when `can_choose(0)` is `Ok`: rest when hurt, treasure always.
- Otherwise the path policy moves on.

The board agent is rebuilt only for rooms with a board. `RunRecord` gains `encounters`, `rests` and `treasure_gold`, and the report prints them after the economy lines.

## Risks / Trade-offs

- **The difficulty target moves.** Four fewer boards are available per run, about 1–2 of them on a typical path, and rest heals. The solver's win rate will rise from 52.3% and may pass 55%.
  - Mitigation: lower `REST_HEAL` to 1 and `TREASURE_GOLD` toward 18 first.
  - If the rate still sits above 55%, stop and ask. Re-tuning the floors belongs to encounter-tuning.
  - **Outcome:** 57.5% with the starting values, and 57.4% with 1 and 18. Asked, and the decision was to defer: this card lands with the miss recorded, and encounter-tuning restores the target before v0.5.0.
- **The economy targets move.** Encounter rooms pay no room gold, so shops see less gold; treasure gives some back. The three-seed economy test will show it, and the same stop-and-ask rule applies.
- **Exactness bugs in `chances.rs`.** These are subtle and silent: the cautious policy would just play slightly worse. The counting test covers them, and it must include encounter-floor paths with both outcomes.
- **Replays.** Seeds now produce different runs, because encounter rooms take columns that were ordinary boards. Old recorded action lists may fail; this is the same as every map-format change so far. Pinned test values in `run` and `sim` will be re-recorded, and the reasons noted in the commit.
- **API ripple.** `board()` becoming optional touches every frontend site. The compiler finds them all, which is why `Option` beats a sentinel board.

## Open Questions

- The final `REST_HEAL` and `TREASURE_GOLD` values, and the 1:1 kind weights, are starting points; encounter-tuning settles them.
- The colours and labels of the rest and treasure tiles are settled during implementation, following the shop's style.
