# Design: milestones-unlocks

## Context

See proposal.md for why.

**Crates touched:**
- `meta`: milestones, the unlock table, the profile's pools and setups, summary fields, and format version 2;
- `sim`: tallies started from the run's setup, and the `progress` subcommand and its target.

`core`, `run`, `solver` and `app` are unchanged. Every rule here is plain data in `meta`, which doesn't depend on Bevy. The app is wired up later, by profile-screen.

**The current state that shapes the approach:**
- **The run crate already has the pieces.** `RunSetup`, `RelicPool` and `EventPool` (`FULL`, `EMPTY`, `with`, `contains`, `iter`, `FromIterator`), and `Loadout` (`ALL`, `relic()`, `gold()`), are all public. `RunSetup::with_loadout` gives full pools.
- **`Tally`** (`summary.rs`) folds `RunEvent`s into a `RunSummary`. It starts with `Tally::new(level)`. It doesn't know the setup, so it can't know a loadout's starting gold (Hoarder: 60) or starting relic (Scout: Compass). A new run emits no event for either.
- **Gold:** every event that changes gold carries the new total: `GoldEarned`, `GoldGained`, `GoldSpent` and `Bought { gold, .. }`. Relics only ever arrive through `RelicTaken`, besides the loadout's.
- **Profile** keeps totals and per-level records. The format (`format.rs`) is version 1, and reads versions up to `FORMAT_VERSION`. It checks the records against each other and reports `Inconsistent(&str)`.
- **Simulator:**
  - `RunRecord` holds a private `Tally` started with `Tally::new(0)`.
  - `run_runs` draws run seeds from `GameRng::new(base_seed)`.
  - `RunBatchReport.profile` records every run.
- **Measured:** the fresh pools change little. Solver 54.7% against 51.1%; fallible with hints 8.0% against 8.5%; treasure gold per run 4.9 against 4.8. The cautious solver enters 0.39 elites per run and gains 0.86 relics. So Two elites and Three relics will be its slowest milestones.

## Goals / Non-Goals

**Goals:**

- All the content rules in one table: which content is fresh, which milestone unlocks each thing, and each milestone's threshold, as named constants in `meta`. Tests check the table covers every relic, event and loadout exactly once.
- Milestones are earned only by recording summaries, so a profile is still the fold of its summaries.
- Saved profiles stay strict. A milestone that disagrees with the records is damage, as totals that disagree already are.

**Non-Goals:**

- Ladder levels: ascension.
- Saving the profile in the app, an unlock screen or toasts, and choosing a loadout: profile-screen.
- Tuning thresholds beyond the progress target. If a milestone misses it, the threshold is reported and decided with the user, not changed silently.

## Decisions

### Decision 1: Milestones and unlocks are an enum and a table in `meta/src/unlocks.rs`

- **Milestones:** `pub enum Milestone { Floor3, Floor5, TwoElites, ThreePuzzles, ThreeRelics, Hoard, Win }`, deriving `Ord`, with:
  - `ALL`, in the spec's order;
  - `name()`, its save name (`floor-3`, …, `win`);
  - `title()`, the words for players ("Reach floor 3", …), for profile-screen;
  - `unlocks() -> &'static [Unlock]`.
- **Content:** `pub enum Unlock { Relic(Relic), Event(Event), Loadout(Loadout) }`.
- **Fresh content and thresholds** are public constants:
  - `FRESH_RELICS`, `FRESH_EVENTS`;
  - `FLOOR_MILESTONES` (3 and 5);
  - `ELITES_IN_A_RUN = 2`, `PUZZLES_SOLVED = 3`, `RELICS_IN_A_RUN = 3`, `HOARD_GOLD = 100`.
- **Meeting a milestone:** `Milestone::met(self, summary, puzzles_after)`. Three puzzles is the only milestone that depends on records across runs, and it needs only the new puzzle total.
- **Tests:**
  - every `Relic::ALL`, `Event::ALL` and `Loadout::ALL` member is fresh, Standard, or in exactly one milestone's `unlocks()`;
  - the fresh content is unlocked by none.
- **Alternatives considered:**
  - Unlocks as data in the profile file. Rejected: the table is game rules and must change with builds, while the file records only what the player did.
  - A milestone per piece of content. Rejected: the agreed design pairs some content, such as Compass with Scout.

### Decision 2: Summaries start from the setup

- `RunSummary` gains `relics: u8` and `gold: u32`.
- `Tally::with_setup(level, setup)` starts gold at `setup.loadout.gold()`, and relics at 1 if the loadout has a relic. `Tally::new(level)` becomes `with_setup(level, RunSetup::DEFAULT)`, and so does `RunSummary::from_events`; `from_events_with` is added beside it.
- `observe`:
  - `RelicTaken` adds a relic;
  - `GoldEarned`, `GoldGained` and `GoldSpent` set gold to their `total`, and `Bought` to its `gold`.

  Taking the total rather than adding amounts means one event type missed can't make every later number drift.
- **Tests:**
  - unit tests per event;
  - the "Summary matches the run" check: scripted solver runs with every loadout, comparing the summary with `run.view()` at the end.
- **Alternative considered:** summarising from the final `Run` instead of events. Rejected: the app only sees events as they happen, and the profile must not depend on keeping the run around.

### Decision 3: The profile holds a set of milestones; `record` returns the new ones

- `Profile` gains `pub milestones: BTreeSet<Milestone>`.
- `record(&mut self, summary) -> Vec<Milestone>` updates the records as now, then adds each milestone in `ALL` order that `met` says yes to and the set lacks, and returns those.
- **Queries:**
  - `relic_pool() -> RelicPool`: the fresh relics plus unlocked ones;
  - `event_pool() -> EventPool`, likewise;
  - `loadouts() -> Vec<Loadout>`: Standard plus unlocked ones, in `Loadout::ALL` order;
  - `setup(loadout) -> Result<RunSetup, LockedLoadout>`.
- `LockedLoadout(Loadout)` displays "the Scout loadout is locked".
- With every milestone, `setup(Standard) == RunSetup::DEFAULT`, which a test checks.
- **Alternative considered:** storing unlocked content instead of milestones. Rejected: milestones are the facts, and the content follows from the table. If a later build moves Detector to another milestone, existing profiles follow it.

### Decision 4: Format version 2 adds milestone lines; version 1 still reads

- `FORMAT_VERSION = 2`. Writing appends `milestone NAME` lines after the levels, in `ALL` order.
- **Reading** accepts versions 1 and 2:
  - **Version 1:** a `milestone` line is an unknown key, as before. After parsing, the milestones that follow from the records are added: `Floor3`/`Floor5` from any level's best floor, `ThreePuzzles` from `puzzles >= 3`, `Win` from `wins > 0`.
  - **Version 2:** milestone lines must name known milestones, in increasing order without repeats. Otherwise reading fails with `UnknownMilestone(String)` or `MilestoneOrder` at the line.
- **Consistency** (version 2), as new `Inconsistent` messages:
  - each milestone that follows from the records is present exactly when they hold it;
  - `TwoElites` needs `elites >= 2`;
  - `ThreeRelics` and `Hoard` need `runs >= 1`.
- **Why "exactly when":** recording always earns these together with the records, so a mismatch can only come from editing or damage.
- **Alternative considered:** rejecting version 1. Rejected: reading it costs a few lines, and simulator profiles from v0.6 development already exist.

### Decision 5: `progress` plays one profile through a run sequence

- `pub fn progress(agent, path, runs, base_seed) -> ProgressReport` in `sim`, beside `run_runs`, with the same seed sequence.
- Each run uses `RunOptions { setup: profile.setup(Loadout::Standard)?, ..RunOptions::default() }`, and its `RunRecord`'s summary is recorded.
- `ProgressReport` holds each milestone's earning run (`Option<u32>`, from 1), the final profile, and the wins. Its `Display` prints one line per milestone, then the wins and the final pools.
- `RunRecord`'s tally starts with `Tally::with_setup(0, options.setup)`, so `runs --profile` and `progress` both summarise correctly for any loadout.
- **CLI:** `mineswept-sim progress [--agent A] [--path P] [--runs N] [--seed S]`, defaults solver, cautious, 200 and 0.
- **Target:** the ignored release test `progression` asserts the solver earns every milestone within 200 runs from base seed 0, and prints the fallible agent's progress too, for the README.
- **Alternative considered:** a `--fresh` flag on `runs`. Rejected: a batch with fixed pools can't show the pools growing, and progress is a sequence, not a batch.

## Risks / Trade-offs

- **[Slow milestones]** The cautious solver avoids elites and buys few relics, so Two elites or Three relics might not come within 200 runs. → The progress target measures this. On a miss, the measured run counts go to the user with a proposed threshold. Thresholds are constants in one table.
- **[Unlocks dilute the strongest relics]** The fresh relics (Heart, Charm) suit the solver better than later ones, so its win rate falls slightly as content unlocks (54.7% fresh against 51.1% full). → Intended: v0.6 adds variety, not power. The README records both rates.
- **[The progress agents aren't players]** A player will meet milestones in a different order and pace. → The target is only a sanity check that every milestone is reachable in reasonable play. Pacing is revisited once profile-screen ships and real profiles exist.
- **[Strict reading can reject a hand-edited profile]** → Errors name the milestone and the disagreement, and the newer-version guard is unchanged.
