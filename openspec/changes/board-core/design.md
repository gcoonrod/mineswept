# Design

## Context

The repository is empty: no cargo workspace, no code. This change sets the structure every later milestone builds on (see proposal.md, "Roadmap context"), so the main decisions here are about boundaries rather than algorithms. Requirements are in `specs/board/spec.md`.

Decisions already made during exploration that constrain this design:
- Frontend is Bevy, but game rules must not depend on it.
- A run must be replayable from a seed plus a list of actions (debugging, simulation, balance testing).
- Later layers (run, relics, encounters, fogged map) react to board events, so events are the integration point.

## Goals / Non-Goals

**Goals:**
- A workspace layout that will hold `core`, `run`, `meta` and `app` crates without reorganising.
- A board that is deterministic, portable across platforms, and fully testable without a frontend.
- An action/event interface stable enough that the Bevy spike and the v0.2 simulator can both use it.

**Non-Goals:**
- No-guess generation, solving, hints (v0.2).
- HP, multiple boards, relics or anything run-level; a mine hit simply loses the board here (v0.3 adds damage instead of instant loss).
- Non-rectangular boards, special tile types.
- Any rendering or input handling.
- Serialization of boards (save format arrives with v0.6; replays only need seed and actions).

## Decisions

### Cargo workspace with engine-free crates

```
mineswept/
+-- Cargo.toml            [workspace], shared lints and profiles
+-- crates/
    +-- core/             this change: board, rules, RNG
    (later)
    +-- run/              v0.3: dungeon map, HP, run state machine
    +-- meta/             v0.6: save data, unlocks
    +-- app/              Bevy frontend; the only crate depending on Bevy
    +-- sim/              v0.2: headless simulation CLI
```

Only `crates/core` is created now; the others are listed so naming stays consistent. `core` has no Bevy dependency and a deny-by-default stance on new dependencies.

*Alternative considered:* a single crate with modules. Rejected because the engine-free boundary would be enforced only by discipline, and Bevy's compile times would apply to every test run of the rules.

### The board is the source of truth; frontends only see events and a player view

```
   Action ---> Board::apply(action) ---> Result<Vec<GameEvent>, Rejection>
                    |
                    +--> Board::view() ---> per-tile Hidden | Flagged | Revealed(n)
                                            (+ game-over details once finished)
```

- `Action`: `Reveal(pos)`, `ToggleFlag(pos)`, `Chord(pos)`.
- `GameEvent`: at least `TileRevealed { pos, value }`, `FlagChanged { pos, flagged }`, `MineHit { pos }`, `GameWon`, `GameLost { mines, wrong_flags }`.
- `Rejection`: an enum of reasons (out of bounds, already revealed, flagged, chord mismatch, game over).

`apply` validates fully before mutating, so a rejection never leaves partial changes (spec: "Rejection is side-effect free"). Event order is meaningful: Bevy will play events as a sequence of animations, and flood-fill order (breadth-first from the clicked tile) gives a natural ripple.

The view type deliberately cannot reveal hidden mines during play. That keeps the Bevy layer honest and lets the v0.2 solver consume exactly what a player sees.

*Alternative considered:* exposing the mine grid and letting the frontend compute state. Rejected: it duplicates rules and breaks the replay guarantee.

*Bevy fit (for the spike):* the whole `Board` lives in one Bevy resource; tile entities are a view synced from events. Game rules are not split into ECS components.

### Lazy mine placement at first reveal

Mines are placed inside the first `Reveal`, excluding the clicked tile and, when `mines <= tiles - 9` (fewer at edges/corners: excluded set is the tile plus its in-bounds neighbours), its neighbours too. The fallback for crowded boards excludes only the clicked tile.

Placement: build the list of candidate positions in row-major order, run a Fisher-Yates partial shuffle driven by the seeded RNG, take the first `mines` entries.

A chord before any reveal is rejected (there are no revealed number tiles). A flag before the first reveal is allowed and does not trigger placement; if the first reveal's exclusion set contains flagged tiles, they stay flagged.

### Portable, version-stable randomness

`rand`'s `StdRng` and `SmallRng` explicitly do not guarantee reproducible output across library versions or platforms. Instead:

- Use a generator named after its algorithm (ChaCha8), which is tested against reference vectors and is value-stable.
- Implement the bounded-integer step and Fisher-Yates inside `core` using only the generator's raw `u64` output, so a change in `rand`'s sampling helpers can never change a board.
- Wrap it in a small `GameRng` type so the algorithm is pinned in one place.
- Golden tests: a fixed list of (config, seed, first click) -> expected mine layout, which fails loudly if generation changes.

Seeds are `u64`. Later, the run layer derives per-board seeds from a run seed, so one run seed reproduces a whole dungeon.

*Alternative considered:* `StdRng` with `seed_from_u64`. Rejected because replays and shared seeds would silently break on a dependency upgrade.

### Coordinates and storage

`Pos { x: u16, y: u16 }`, origin top-left. Tiles stored in a flat `Vec` indexed `y * width + x`. `u16` bounds board size well beyond any planned board while keeping positions small in event lists.

### Testing approach

- Unit tests per rule (reveal, flags, chord, win, loss, rejections), built on a test-only constructor that takes an explicit mine layout so scenarios are exact.
- Property tests (proptest) for invariants: first reveal never hits a mine, revealed numbers match neighbour counts, rejection leaves the board unchanged, replay reproduces events.
- Golden generation tests as above.
- Each spec scenario maps to at least one named test.

### Project tooling in this change

- Rust edition and toolchain pinned with `rust-toolchain.toml` (stable).
- Workspace lints: `clippy::pedantic` warnings allowed to be tuned later; `unsafe_code = "forbid"` in `core`.
- Version in the workspace starts at `0.1.0-dev`; the semver tag `v0.1.0` is created by the git-flow release, not by this change.
- CI is out of scope here and gets its own card; tasks verify with local `cargo` commands.

## Risks / Trade-offs

- [Event granularity is wrong for later layers (relics need "on reveal", "on flag correct", etc.)] -> Keep `GameEvent` an enum marked `#[non_exhaustive]` and add variants as needed; the v0.4 effect system is designed against the real event list.
- [Lazy placement complicates "show the seed's board before play" features] -> None planned; if needed later, placement can be made eager with the exclusion zone chosen by the run layer.
- [Golden tests make intentional generation changes noisy] -> Intended: a changed board for a given seed is a breaking change for replays and must be deliberate (and, after 1.0, a semver consideration).
- [Bevy spike may show the interface is awkward to animate] -> The spike runs against this change's interface early, before other crates depend on it.

## Migration Plan

Not applicable: no existing code or data.

## Git-flow handling

This change is implemented on `feature/board-core`, branched from `develop`, and merged back to `develop` through a pull request. The repository currently has no commits and no `develop` branch; creating them is a prerequisite, done outside this change.
