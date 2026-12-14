# Design: save-profile

## Context

See proposal.md for why.

**Crates touched:**
- `meta` (new): run summaries, the profile and its save format;
- `sim`: summaries for simulated runs, and `runs --profile`.

`core`, `solver`, `run` and `app` are unchanged. `meta` depends only on `run` (and through it `core`), never on Bevy, so no game rule moves into the app.

**The current state that shapes the approach:**
- **Run events.** `Run::apply` returns `Vec<RunEvent>`; nothing keeps the whole list.
  - The simulator folds each action's events into a `RunRecord` as it plays (`play_run` in `crates/sim/src/runs.rs`).
  - The app plays them as animations.
  - Everything a summary needs is in the events: `RoomEntered { room, kind, .. }` gives the floor (`room.floor`, 0-based) and the room kind; `RoomCleared` after an elite's `RoomEntered` is an elite cleared; `PuzzleAnswered { solved }` is a puzzle solved; `RunWon` and `RunLost` end the run.
- **Text formats.** The simulator's replays (`crates/sim/src/replay.rs`) are hand-written line formats: a `mineswept-replay 1` header, `key value` lines, `#` comments, and errors that name the line. No crate uses `serde`.
- **Floors.** `mineswept_run::FLOORS` has 6 entries, the number of floors in every run today.

## Goals / Non-Goals

**Goals:**

- A summary can be built one event at a time, so neither the simulator nor, later, the app has to keep a run's whole event list.
- The save format is small, readable and strict. A damaged or unexpected file is reported, never silently read as something else.
- Later v0.6 cards can add keys to the format by raising the version and reading version 1 files as before.

**Non-Goals:**

- Unlocks, loadouts and ladder rules. Only the level number is recorded; it is always 0 until ascension.
- Saving to disk in the app, browser storage, backups, or deciding when a run is recorded. Those belong to profile-screen.
- Recording per-run history (a list of past runs). Totals and per-level records are enough for v0.6.

## Decisions

### Decision 1: A new `meta` crate, depending on `run`

The project's context already names `meta` as an engine-free rules crate.
- **Why depend on `run`:** summaries are built from `RunEvent`, and the later cards' unlocks will name `Relic`s and events from `run`.
- **The dependency points one way:** `run` never depends on `meta`. When run-setup lets a profile restrict a run, `meta` will build a `run` setup value; `run` won't read profiles.
- **Alternative considered:** putting the profile in `run`. Rejected: `run` is one run's rules, and the profile outlives runs. A separate crate also keeps the save format's churn out of the crate every test pins.

### Decision 2: `Tally` folds events into a `RunSummary`

- `Tally::new(level)` starts a summary. `Tally::observe(&RunEvent)` updates it, and `Tally::summary()` returns the `RunSummary` so far.
- `RunSummary::from_events(level, events)` is a convenience over the same fold, for tests.
- **What the tally does:**
  - It remembers the kind of the last room entered, so a following `RoomCleared` counts as an elite cleared only after an elite's `RoomEntered`.
  - Floors come from `RoomEntered`'s `room.floor + 1`. The start room has no `RoomEntered` event, so a new tally starts at floor 1.
- **Ending:** `Won` or `Lost` once `RunWon` or `RunLost` is seen, `Abandoned` until then. An abandoned summary is what a run reached before it was left.
- **Alternative considered:** summarising from a finished `RunView`. Rejected: the view doesn't say which rooms were elites once they are behind the player, or how many puzzles were solved.

### Decision 3: `Profile` keeps totals and a `BTreeMap` of levels

- **Fields:**
  - `runs`, `wins`, `elites` and `puzzles` (all `u64`);
  - `levels: BTreeMap<u8, LevelRecord>`, where `LevelRecord { runs: u64, wins: u64, best_floor: u8 }`.
- **Why a map:** a level appears only once it has been played, and writing is in level order without sorting.
- **`record(&RunSummary)`** follows the spec's rules.
- **Totals and per-level counts both stay**, even though the totals could be computed from the levels. The duplication is what lets a reader catch a damaged file, and the format stays plain to read. The reader checks that the totals equal the sums over levels.

### Decision 4: A hand-written, strict, versioned text format

- **Shape:** a `mineswept-profile 1` header, then `runs N`, `wins N`, `elites N` and `puzzles N`, then the `level L runs N wins N best F` lines, as in the spec. `Profile::to_text()` writes it, and `Profile::from_text(&str)` reads it.
- **Errors:** `ProfileError` gives the line number (`None` for faults in the file as a whole, such as a missing total or totals that differ from the levels) and a kind:
  - `Header`;
  - `NewerVersion(u32)`;
  - `UnknownKey(String)`;
  - `Malformed`, for a line with the wrong words or word count;
  - `BadNumber`;
  - `Missing(&'static str)`;
  - `Repeated`;
  - `LevelOrder`;
  - `Inconsistent(&'static str)`.

  `NewerVersion` is its own kind so the app can refuse to overwrite a file from a newer build, instead of replacing it with an empty profile.
- **Reading follows the replay parser's style:**
  - trimmed lines;
  - blank and `#` lines skipped;
  - whitespace-separated words;
  - `str::parse` for numbers.
- **Future versions:** when a later card adds keys, it raises `FORMAT_VERSION` and keeps reading version 1. Missing keys mean nothing unlocked, and version 1 keys mean the same.
- **Alternatives considered:**
  - `serde` with RON or JSON. Rejected: it would be the workspace's first data-format dependency, and its forgiving defaults (missing fields defaulted, unknown ones ignored) hide damage. A dozen lines don't need it.
  - A binary format. Rejected: people can't read or fix it.

### Decision 5: The simulator records every run

- `RunRecord` gains `summary: RunSummary`. `play_run` feeds every event it already loops over to a `Tally::new(0)`.
- `run_runs`'s report gains `profile: Profile`, recorded from each run's summary in seed order. The report's `Display` is unchanged, so the printed statistics stay identical.
- `runs --profile FILE` writes `report.profile.to_text()` with `fs::write`, as `play --out` does. A write failure is `Failure::Failed`, which exits with status 1.
- A test checks the spec's scenarios: runs played, and wins equal to the report's wins.

## Risks / Trade-offs

- **[Abandoned runs count as played]** A player could restart a bad run so it never counts as a loss. → Only records are at stake in this card. The profile-screen card decides when the app records a run. Milestones only ever look at what a run reached, so abandoning gains nothing.
- **[Strictness locks out hand edits]** Someone editing a save by hand and breaking a sum gets an error rather than a fixed file. → The error names the line and what disagrees. The format is plain, so the file is easy to fix.
- **[The format will change in this milestone]** milestones-unlocks and ascension each add keys. → Each raises the version and keeps reading the old one, with a test that a version 1 file still reads. No save files exist in the wild until profile-screen ships, so the format can still change freely within v0.6.
- **[Floor count is fixed at 6]** The reader checks best floors against `FLOORS.len()`. → If ascension changes how many floors a run has, it changes that check along with the version.
