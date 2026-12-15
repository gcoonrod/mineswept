# Design: boss-board

## Context

See proposal.md for why.

**Crates touched:**
- `core`: boss boards, the boss mine, the waiting status, the mark, and their events, rejections and view;
- `solver`: boss layouts, boss chances, recommendations and hints;
- `sim`: `--boss`, the mark in the game loop, replays and report lines;
- `run` and `app`: only the new match arms that the new `BoardStatus` and `Action` variants require. Neither creates a boss board yet.

Every rule lives in `core` and `solver`, which don't depend on Bevy.

**The current state that shapes the approach:**
- **Placement.** `Board::place_mines` shuffles the candidate tiles with `GameRng::new(seed)` and takes the first `mines`, then `compute_adjacency` fills each tile's `adjacent: u8`. A board's mines depend only on config, seed and first tile.
- **Status and actions.**
  - `BoardStatus` is `NotStarted | InProgress | Won | Lost`, and `check_win` sets `Won` when `revealed_safe` reaches the safe-tile count.
  - `Action` is `Reveal | ToggleFlag | Chord`. Neither enum is `#[non_exhaustive]`; `GameEvent` is.
- **Surviving hits.** On `MineHits::Survive` a mine becomes a revealed mine tile (`TileView::Detonated`), which the solver treats as a known mine (`Cell::Mine`). `Problem::new` subtracts known mines from each number.
- **The solver:**
  - `Problem` turns covered tiles into variables and numbers into "exactly `m` of these" constraints.
  - `search::groups` splits the variables into independent groups. Within a group, tiles in exactly the same constraints form a class.
  - `solve_all` counts each group's layouts by mine count `k`, with weights **normalised so the largest is 1**.
  - `combine::exact` convolves the groups with the interior's binomials through the mine count.
  - Proofs come from booleans (`exists`, `can_mine`, `can_safe`), never floats.
- **Recommendations.** `Recommendation { pos, guess }` always means "uncover". `hint` returns nothing when the view isn't in progress.
- **Simulator.**
  - Agents choose `Action`s from a view, and the game loop applies them.
  - Replays have a version line and header lines (size, seed), then actions.
  - `--no-guess` swaps the board at the first reveal.

## Goals / Non-Goals

**Goals:**
- Ordinary boards are untouched, bit for bit. Every existing seed, pin and replay holds.
- Boss rules live in one place in `core`. The solver reads them only through the view, never through hidden state.
- The boss analysis reuses the existing search and combine, and keeps their guarantee that proofs never depend on floating point.
- It is fast enough for the simulator to tune a boss room in the next card. The spike checks this first.

**Non-Goals:**
- No boss room, board size, health rules, or run win condition. These are boss-room's.
- No drawing, input or HUD. These are boss-view's.
- No no-guess boss boards, and no early marks.

## Decisions

### 1. A boss board is a board with a boss, not a new type

`Board::with_boss(config, seed, mine_hits)` creates a board with a `boss: Option<Boss>` field. `Boss` holds:
- the boss tile, set by the first reveal;
- whether it was findable.

Every rule checks `self.boss` where it differs. **Why not** a separate `BossBoard` type? The run, the view, the solver's snapshot and the simulator all take a `Board` or a `BoardView`. A second type would double every path for one room.

### 2. The boss is drawn after the mines, from its own stream

`place_mines` runs unchanged, so the mines match the ordinary board with the same seed. Then:
1. List the mines in row-major order. For each mine, take its sorted list of safe neighbours.
2. A mine is **findable** when that list is non-empty and no other mine has the same list. This is a sort and a comparison of neighbours, with no solver involved.
3. Draw one findable mine with `GameRng::new(seed ^ BOSS_SALT)`, or one of all the mines if none is findable. Record which case it was.
4. Set the boss tile, and add 1 to `adjacent` for each of its neighbours. That makes the boss count 2.

**Why a separate salted stream:** drawing from the placement stream would also work, but a salt makes it plain that the boss can never move the mines. It also matches how rooms derive seeds (`ROOM_SALT`).

**Why findability is decided at placement:** "the numbers point to one mine at the end" is a fact about the finished board. Every tile is open then, so it depends only on the layout. The full-clearance argument:
- When every safe tile is open, every covered tile is a mine.
- A number's excess over its covered neighbours is 1 exactly when it touches the boss.
- So the candidates are the mines whose safe neighbours are exactly the boss's.

### 3. New status, action, events and rejections

| | Added |
|---|---|
| `BoardStatus` | `AwaitingMark`: not finished. `is_finished()` stays `Won \| Lost`. |
| `Action` | `MarkBoss(Pos)` |
| `GameEvent` | `AwaitingMark` (after the last safe tile's reveals); `BossMarked { pos, right }` (before `GameWon`/`GameLost`) |
| `Rejection` | `AwaitingMark` (a reveal, flag or chord while waiting); `NotAwaitingMark` (a mark at any other time, or on an ordinary board); a mark on an uncovered tile reuses `AlreadyRevealed` |
| `GameOver` | `boss: Option<Pos>`, `mark: Option<Pos>` |
| view | `is_boss_board()`; `status()` shows `AwaitingMark` |
| board (owner) | `boss_findable() -> Option<bool>` |

- **The boss hit.** Revealing the boss mine goes through `lose()` whatever `mine_hits` says. Its `MineHit` and `GameLost` are the existing events, and `GameOver.hit` is the boss tile.
- **Chords** keep their rule (flags plus detonated mines must equal the number). Near the boss they rarely match, because a number counts the boss twice but its flag once. That's visible play, not a leak. A chord that uncovers the boss loses as a reveal does.
- **Why a new status** rather than `InProgress` plus a flag: everything that switches on status has to decide what waiting means. The app must not offer reveals, the run must not pay for a cleared room, and the solver must recommend a mark. A variant makes the compiler find every one of them.
- **Why `GameEvent::AwaitingMark`** as well: frontends play events back in order. The app will need a moment that says "now mark", just as `GameWon` says "now celebrate".
- **Why `boss_findable()` is on the board and not the view:** it's a fact about the generation, needed by the simulator's report and the run's tests. Players don't need it.

### 4. The solver supposes each boss position in turn, and only re-solves what it changes

The snapshot gains `boss: bool` from the view. For a boss board, the analysis sums over cases, one per possible boss position. Supposing the boss is on covered tile `b`:
- `b` is a known mine of weight 2. Every number next to `b` loses 2, where it loses 1 for a detonated mine today.
- `b` leaves the variables, and the board's remaining mine count drops by one.
- The rest is an ordinary problem.

Three things keep this affordable:
- **Classes, not tiles.** Tiles in the same class touch exactly the same numbers, so they are interchangeable as the boss. One case covers a class, weighted by its size. Interior tiles (touching no number) are one more case: the boss is one of the interior's mines.
- **Only the boss's group changes.** Supposing `b` changes only the constraints on `b`'s group. Every other group's `Solved` is computed once and shared by all cases, and only `b`'s group is searched again; it may split. The interior case changes no group at all.
- **Without and with the boss, per group.** (Changed during implementation; the first plan carried a log₂ scale through every case, but `log2`/`exp2` aren't guaranteed bit-identical across platforms, the web build included.) Each group's layouts are split in two:
  - **without** the boss: its ordinary `Solved`;
  - **with** the boss on one of its tiles: the sum of its cases, one per class.

  Both halves need only the group's own scale, so `Solved` records `largest`, the factor its counts were divided by. The board is then combined as `combine::exact` does, carrying a pair (no boss yet, boss placed) through the prefix and suffix convolutions: a layout has exactly one boss, in one group or in the interior. The interior pair is `C(I, r)` and `r · C(I, r)`, the boss being one of its `r` mines. Only `+ − × ÷` in a fixed order, as today.

**What comes out:**
- **Mine chances:** the case-weighted sum of each case's chances, counting the boss tile itself as a mine.
- **Boss chances:** each case's weight over the total, divided among the tiles of its class.
- **Proofs** come from booleans as today:
  - a tile is proven safe or proven a mine when every feasible case agrees;
  - it is the proven boss when exactly one case is feasible and its class has one tile;
  - it is proven not the boss when its case is infeasible.

**The budget.** `SEARCH_BUDGET` is shared. The ordinary groups are solved first, then each case's group, in a fixed order. If the budget runs out, the analysis is marked not exact. Cases not solved are then estimated with the existing estimator, which treats the supposed boss as weight 2. Proofs stay sound: a tile is proven only from cases all solved exactly. If any case is unsolved, the analysis proves nothing that unsolved case could contradict.

**When the board waits for the mark,** every covered tile is a mine, and every case's group is fully determined. The analysis then reduces to the full-clearance rule.

**Alternatives considered:**
- *Weighted constraints everywhere* (each variable 0, 1 or 2, with "exactly one 2" as a global constraint): this would rewrite search, classes and combine, and slow every ordinary board.
- *One whole analysis per candidate tile:* simplest, but on a 30 by 16 mid-game, with dozens of frontier classes, it repeats every unaffected group's search each time. It's kept as the brute-force cross-check in tests, not the method.

### 5. Recommendations and hints

- `Recommendation` gains `mark: bool`. It is `false` for every move today, so `{ pos, guess }` keeps meaning "uncover" unless `mark` is set. When the board waits for the mark, `recommend()` returns the tile with the highest boss chance (first in row-major order on a tie), with `mark: true`, and `guess` set unless that tile is the proven boss.
- **Why a field** rather than an enum of moves: the existing callers (sim agents, hints, the app's hint glow) match on `pos` and `guess`. A field leaves them compiling and correct for ordinary boards.
- `hint()` already returns `None` unless the view is in progress, so the waiting state needs no hint code, only a test. During play on a boss board, hints use the boss analysis. A proven-safe hint is then still sound.

### 6. Simulator

- **`--boss`** builds games with `Board::with_boss`. With `--no-guess`, it is refused at parsing (exit 2).
- **The mark.** When the board waits for the mark, **the game loop** plays the solver's recommended mark, whichever agent is playing. The agents stay as they are: random, rules and fallible were never meant to reason about bosses. The mark is recorded as an action like any other. The rules agent's single-number logic assumes every mine weighs 1, so on a boss board it can mis-deduce near the boss. That makes it a weaker baseline there, which is fine.
- **Replays** gain an optional `boss` header line (after `seed`), and the mark is written as `mark X,Y`, like the other actions' full words. Replays without the line read as ordinary boards, as today, so the version is unchanged.
- **The batch report** adds three lines for boss batches: losses on the boss mine, wrong marks, and bosses not findable (from `boss_findable()`).

### 7. The timing spike comes first

Before the full solver work, a task times a deliberately naive version: one whole analysis per class, release build. It runs on boss boards 16 by 16 with 40 mines and 30 by 16 with 99, at the first reveal, mid-game and near the end. The incremental version (decision 4) is the plan either way. The spike tells us whether it's enough, and gives the next card a number for "a simulated boss board takes X ms".

## Risks / Trade-offs

- **[Too slow for the simulator]** → The spike measures first. If incremental analysis is still slow, there are fallbacks:
  - cap the cases per analysis, and estimate the rest as not exact;
  - or have the simulator's agents analyse once per action, not per tile.

  Either fallback keeps proofs sound.
- **[Float precision across many cases]** → Cases are added within their group, on the group's own scale, and each step of the combination is normalised as today. The brute-force tests compare mine and boss chances to one part in a billion on small boards, and repeat-analysis tests check results bit for bit.
- **[A boss not findable]** → It only happens on boards too crowded for a boss room. The board reports it, the simulator counts it, and a test checks that 1,000 boards 16 by 16 with 40 mines are all findable. The next card picks the room's size with this in view.
- **[New enum variants ripple]** → `BoardStatus` and `Action` gain variants, so every exhaustive match in `run`, `sim` and `app` needs an arm. Nothing there creates a boss board yet, so those arms are plain refusals or no-ops. The compiler finds each one; none is new behaviour.
- **[Chords feel broken near the boss]** → This is a play feel question for boss-view and boss-room, which can explain it ("the boss counts double"). The rule itself stays simple and consistent.
- **[Rules agent mis-deduces on boss boards]** → Accepted, and documented in the README's agent notes. The solver and fallible agents are the tuning references.
