# Proposal: save-profile

Milestone: v0.6 meta-progression. The first of the milestone's five cards:
- save-profile (this card);
- run-setup;
- milestones-unlocks;
- ascension;
- profile-screen.

## Why

Nothing in Mineswept lasts beyond a run: every run starts from the same state, and its result is gone once a new run begins. v0.6 adds content unlocked by milestones, loadouts chosen before a run, and a ladder of harder levels. All three rest on a profile: something that remembers what a player has done across runs and is saved to disk. It is built first and on its own because its save format is the one part of v0.6 that must stay readable once players have saved files. The project context also defers recurring NPCs until the save format is stable.

## What Changes

- **A new engine-free crate, `crates/meta`:**
  - **The run summary.** `RunSummary` is the record of one finished or abandoned run, built from the run's events:
    - the ladder level it was played at (always 0 until the ascension card);
    - how it ended: won, lost or abandoned;
    - the deepest floor reached;
    - elites cleared and puzzles solved.
  - **The profile.** `Profile` holds records (option D from the exploration):
    - **Totals:** runs played, runs won, elites cleared, puzzles solved.
    - **Per ladder level:** runs played, runs won and the best floor reached.

    `Profile::record(&RunSummary)` adds one run. A new profile is empty.
  - **The save format.** The profile is saved as a hand-written, line-based text file. Its first line names the format version (`mineswept-profile 1`), as replays do. Parsing is strict:
    - an unknown key, a bad number or a repeated line is an error;
    - a file from a newer version is reported as such, so the app can refuse to overwrite it.

    Every value is in the file, so reading what was written gives back the same profile.
  - **No storage.** The crate reads and writes text only. Files, browser storage and when to save belong to the app, in the profile-screen card.
- **Simulator (`sim`):**
  - `runs` takes `--profile FILE`. Every simulated run is recorded in one profile, written to the file after the batch.
  - This is the first real user of the format, and it gives the milestones-unlocks card a way to see what a solver-level player has done after N runs.
- **Unchanged:**
  - The game, `crates/run` and the app. No run plays differently.
  - Every seed, replay and target test.

## Capabilities

### New Capabilities

- `profile`: what a player keeps across runs. That means run summaries, the records a profile keeps, and the versioned text format it is saved in. Later v0.6 cards extend this capability with unlocks, loadouts and ladder levels.

### Modified Capabilities

- `sim`: the `runs` subcommand gains `--profile FILE`.

## Impact

- **New crate:** `crates/meta`, which depends on `mineswept-run` (for `RunEvent` and `RunStatus`). It adds no external dependencies and no `serde`.
- **`crates/sim`:**
  - now depends on `mineswept-meta`;
  - `runs` gains `--profile`;
  - the usage text and the README change.
- **Docs:** the README's workspace layout lists `meta`.
- **Later cards:**
  - milestones-unlocks and ascension add keys to the format (unlocks, highest level won), each raising the version with a migration from version 1;
  - profile-screen adds storage in the app.
