# Design

## Context

What the solver can read (see proposal.md, Why):
- `BoardView` in `mineswept-core` exposes exactly what a player sees:
  - the size, the mine count and the flags placed
  - the status
  - each tile as `Hidden`, `Flagged`, `Revealed(n)` or `Detonated`
- The first reveal places the mines. They never go on the first tile, nor on its neighbours while enough other tiles remain, so the first reveal always opens a region.
- Board sizes have no upper limit beyond `u16` sides, so the solver can't assume small numbers.

What the simulator provides:
- An `Agent` trait that returns a `Move { action, guess }`.
- `AgentKind`, which maps names to agents; the CLI's `--agent` and replays use those names.
- `play()` and `run_batch()`, so a new agent needs no other simulator change.

**Crates touched:**
- `crates/solver`: new library.
- `crates/sim`: a new agent and a dependency on `mineswept-solver`.
- `crates/core` and `crates/app`: unchanged. No rule moves, and nothing involves Bevy.

## Goals / Non-Goals

**Goals:**
- Proofs that are never wrong, including when the search budget runs out.
- Exact mine chances, coupled through the total mine count.
- Bit-identical results on native and web builds.
- Fast enough for real batches:
  - 10,000 games on 9,9,10 within 10 seconds in a release build;
  - 1,000 games on 30,16,99 within 60 seconds.

**Non-Goals:**
- Choosing guesses by how much they would reveal, or by the chance of winning from there. Only the immediate chance counts.
- Caching or reusing work between analyses, beyond what the agent does in [Agent](#agent).
- Multi-threading.
- A public API for hints or for no-guess generation. Those cards will shape the API they need; this card exposes only what the agent and tests need.

## Decisions

### Crate layout

```
crates/solver/src/
  lib.rs        analyse(), Analysis, Knowledge, Recommendation
  constraints.rs  view -> covered tiles, number constraints, interior count
  search.rs     split into groups and classes, backtracking per group, search budget
  combine.rs    coupling through the mine count, chances, proofs
  recommend.rs  recommended move and tie-breaking
  brute.rs      #[cfg(test)] exhaustive reference for small boards
```

Dependencies: `mineswept-core` only.

*Alternative:* put the solver in `crates/sim`. Rejected: no-guess generation and hints need it, and neither is a simulation. Board generation may later call it from core's clients without pulling in the simulator.

### Public API

```rust
pub fn analyse(view: BoardView<'_>) -> Analysis;

pub enum Knowledge { Safe, Mine, Chance(f64) }

pub struct Recommendation { pub pos: Pos, pub guess: bool }

impl Analysis {
    pub fn tile(&self, pos: Pos) -> Option<Knowledge>; // None if uncovered or off the board
    pub fn safe_tiles(&self) -> impl Iterator<Item = Pos>; // row-major order
    pub fn mines(&self) -> impl Iterator<Item = Pos>;
    pub fn is_exact(&self) -> bool;
    pub fn recommend(&self) -> Option<Recommendation>;
}
```

`Analysis` is self-contained. It doesn't borrow the view, so an agent can keep it across moves.

### Reading the view

- **Covered tiles:** every `Hidden` or `Flagged` tile. Flags are ignored, and the mine count used is the board's, not "mines minus flags".
- **Constraints:** every `Revealed(n)` tile with at least one covered neighbour gives one: the number of mines among its covered neighbours equals `n`.
- **Frontier and interior:** a covered tile in at least one constraint is on the frontier; the rest are interior tiles, `U` of them. Interior tiles are interchangeable.
- **Edge cases:**
  - a board not started is handled by `recommend()` directly;
  - a won or lost board gives an empty analysis with no recommendation.

### Search

1. **Groups.** Frontier tiles that share a constraint are joined with union-find. A group's order is fixed by its lowest tile index in row-major order, and so is the order of tiles within it.
2. **Classes.** Tiles in exactly the same constraints are interchangeable, so they form a class, and the search chooses how many mines each class holds, weighting each choice by `C(size, m)`. Classes are visited breadth-first through shared constraints, so constraints fill up and are checked early.
3. **Backtracking.** Each class tries 0 mines upwards. A constraint prunes a branch when its assigned mines exceed `n`, or when its assigned mines plus its unassigned tiles fall short of `n`.
4. **Recording.** Each complete layout with `k` mines and weight `w` adds `w` to `count[k]`, and `w × m/size` to each class's mine weight at `k`. It also records whether a layout with `k` mines can put a mine in the class, or leave one of its tiles safe. Those booleans are what the proofs use.
5. **Budget.** One budget of search steps, `SEARCH_BUDGET = 1,000,000`, covers the whole analysis. Groups are searched smallest first, so a large group can't starve the small ones. A group that runs out of budget is marked unsolved, and the analysis is not exact.

*Alternative:* matrix reduction or SAT-style propagation. Rejected for now: these are faster on large boards but harder to make exact for chance counting. The backtracking with local pruning is simple, and its results are easy to check against brute force. The budget keeps the worst case bounded, and the risk section covers the slow cases.

### Combining groups through the mine count

The board's total mine count `M` couples all groups. A choice of `k_i` mines in each solved group, plus `r` interior mines with `Σk_i + r = M` and `0 ≤ r ≤ U`, has weight `Π count_i[k_i] × C(U, r)`.

- **Proofs use exact booleans, never floating point.** `feasible_i[k]` is true when `count_i[k] > 0` and the other groups and the interior can make up the rest of `M`; this is a boolean convolution. Then:
  - a frontier tile is proven safe when `mine_count[k][t] = 0` for every feasible `k`;
  - it is a proven mine when `mine_count[k][t] = count[k]` for every feasible `k`;
  - interior tiles are proven safe when every feasible total leaves `r = 0`, and proven mines when every one leaves `r = U`.

  Rounding therefore never makes a false proof.
- **Chances use `f64` with scaled weights:**
  - each group's `count_i` is divided by its largest entry;
  - the binomials `C(U, r)` are built from the ratio `C(U, r+1) / C(U, r) = (U − r)/(r + 1)`, walking outward from the largest term so every value stays within `(0, 1]`. Values that underflow to 0 were negligible anyway.
  - For each group `i`, the combined weight of all other groups with the interior is convolved over `k`.
  - A tile's chance is `Σ_k mine_count_i[k][t] · rest_i(k) / total`.
  - An interior tile's chance is the expected `r` divided by `U`.
- **Reproducibility:** only `+ − × ÷` are used, in a fixed loop order, with no `ln`/`exp` and no hash-map iteration. Rust doesn't fuse multiply-adds unless asked, so native and wasm builds give identical bits. A test pins a few chances to exact bit patterns, so a change in operation order shows up.

*Alternative:* exact big-integer counting. Rejected: it needs a new dependency or a hand-written bignum, and proofs already avoid floating point.

### When the budget runs out

- **Unsolved groups** get only sound local rules:
  - single-number rules, the same proofs the `rules` agent makes;
  - the subset rule: if one constraint's tiles contain another's, their difference holds exactly `n₁ − n₂` mines.
  - Their remaining tiles get a local estimate of their chance: the largest `remaining mines / remaining covered tiles` over their constraints.
- **Solved groups** still prove from their own layouts, but ignore the mine-count coupling. Dropping a constraint only adds layouts, so the proofs stay sound. Their chances weigh each group's layouts by `C(U', M' − k)`, where:
  - `U'` counts the interior and unsolved tiles;
  - `M'` is `M` less the other solved groups' expected mines.
- **Interior tiles** get the mines left over, spread evenly.

`is_exact()` returns false, and the simulator's per-game record doesn't need to know.

### Recommended move

1. **Not started:** `(width / 2, height / 2)`, not a guess.
2. **Finished:** `None`.
3. **A proven-safe tile exists:** the first in row-major order, not a guess.
4. **Otherwise:** the covered tile with the lowest chance, comparing `f64` values exactly, with ties going to the first in row-major order. It is marked as a guess. Proven mines are never chosen, since a better tile always exists while a safe tile remains.

### Agent

`SolverAgent` lives in `crates/sim/src/agents.rs`:
- **A queue of proven-safe tiles.** It keeps them from its last analysis and plays them in order, skipping any a flood fill has since uncovered.
- **Re-analysing.** It analyses the view again only when the queue is empty. Uncovering a proven-safe tile only adds information, so the remaining proofs stay valid. This saves one analysis per move on open boards.
- **Guesses.** When a fresh analysis has no safe tile, it plays `recommend()` as a guess.
- **No randomness and no flags.** The agent seed is unused, so games depend only on the board seed.

`AgentKind::Solver` is named `solver`. `AgentKind::ALL` becomes `[Random, Rules, Solver]`. Existing names and replays are unchanged.

### Testing

- **Brute-force reference.** `brute.rs` enumerates every placement of `M` mines on boards up to 5×5 with 5 mines (53,130 layouts). It keeps the placements that match the view, and computes each covered tile's exact share. Views come from seeded boards played part-way by the `rules` agent's logic. The test asserts:
  - every proof agrees;
  - every chance is within `1e-9`.
- **Hand-built patterns:**
  - a 1-2-1 along an edge;
  - a 1-1 against a wall;
  - a case decided only by the mine count;
  - a wrong flag;
  - a board with no numbers on its frontier.
- **Budget:** with a tiny budget forced through a test-only constructor, a large view is marked not exact. The test checks it against the brute force (or against the real board) for the soundness of every proof it still reports.
- **Agent:**
  - over 1,000 seeded 9,9,10 games, no deduced move uncovers a mine;
  - the same seed gives the same record;
  - the solver beats `rules` on the same 1,000 boards.

## Risks / Trade-offs

- **[Exhaustive search can blow up on wide frontiers (30,16,99 late game)]** → The budget bounds each analysis, and the fallback stays sound. Task 2.2 measures how often analyses aren't exact on each board size, and tunes the budget against the 60-second target.
- **[The CI test profile has no optimisation, so the 1,000-game agent tests may be slow]** → They run only on 9,9,10, where groups are tiny. If the test job grows by more than about 30 seconds, the batch shrinks to 300 games, with the 10,000-game figures still measured in release builds.
- **[Lowest-chance guessing isn't the best possible strategy]** → It's a clear, testable rule. Information-aware guessing is listed as a non-goal, and can be compared later in the simulator.
- **[Float chances hide ties that are really equal]** → Two tiles with equal true chance may differ in the last bit, so the tie-break isn't purely row-major. That doesn't matter for correctness, and the result is still reproducible because the operations are fixed.

## Migration Plan

None: a new crate and a new agent name. Existing replays (`random`, `rules`) replay unchanged.
