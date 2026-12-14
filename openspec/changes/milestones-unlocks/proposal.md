# Proposal

Roadmap milestone: **v0.6, meta-progression**. This is card 3 of 5, after save-profile and run-setup, and before ascension and profile-screen.

## Why

v0.6 adds progression without permanent power: a new player starts with part of today's content and earns the rest by playing well, through milestones rather than a currency.

The pieces are in place:
- save-profile gave a profile that records runs;
- run-setup gave runs a relic pool, an event pool and a loadout.

What is missing is the link: which content a fresh profile has, what earns the rest, and how a profile turns into the setup a run may use.

The simulator shows a fresh profile isn't punished. With only the fresh pools, the solver wins 54.7% (51.1% with every relic and event), and the fallible agent 8.0% (8.5%). Treasure barely changes (4.9 gold per run against 4.8). So unlocks add variety, not power, as v0.6 intends.

## What Changes

- **Fresh content (`unlocks`).** A new profile has:
  - **relics:** Heart, Purse, Satchel and Charm;
  - **events:** Herbalist, Prospector and Tinker;
  - **loadouts:** Standard.
- **Milestones (`unlocks`).** Seven, each earned once, the first time a recorded run meets it, and each unlocking content for good:

  | Milestone | Met by | Unlocks |
  |---|---|---|
  | Floor 3 | a run reaching floor 3 | Spyglass |
  | Floor 5 | a run reaching floor 5 | Compass, and the Scout loadout |
  | Two elites | a run clearing 2 elites | Detector |
  | Three puzzles | 3 puzzles solved across all runs | Sapper |
  | Three relics | a run owning 3 relics | Shrine |
  | Hoard | a won or lost run ending with 100 gold or more | Idol, and the Hoarder loadout |
  | Win | a won run | Lantern |

  Ladder level 1, which the exploration tied to a win, is left to the ascension card. Every relic, event and loadout is either fresh or unlocked by exactly one milestone.
- **Setups from a profile (`unlocks`).** A profile gives the relic and event pools it has unlocked, and the loadouts it may choose. It builds the `RunSetup` for a run with an unlocked loadout, and refuses a locked one.
- **Run summaries and recording (`profile`):**
  - A summary also holds the relics the run owned at its end and the gold it held, its loadout's included. A tally is started from the run's setup, which gives its starting gold and relic.
  - Recording a summary also earns any milestone it meets, and says which were newly earned, for the profile screen to announce later.
- **Save format version 2 (`profile`).** `milestone NAME` lines follow the level lines, in a fixed order.
  - Reading checks that milestones agree with the records. For example, a `win` milestone in a profile with no wins is damaged.
  - Version 1 files still read. Milestones that follow from their records (floors, puzzles, a win) are earned on reading. The ones that need a single run's details are not, because a version 1 file doesn't hold them.
- **Simulator (`sim`):**
  - A new `progress` subcommand plays one fresh profile through N runs from a base seed. Each run uses the profile's current pools and the Standard loadout, and the command prints the run that earned each milestone.
  - An ignored release test checks that the solver earns every milestone within 200 runs.
  - `runs --profile` profiles hold the milestones too.
- **Not in this card:**
  - ladder levels: ascension;
  - saving the profile in the app, showing unlocks and choosing a loadout: profile-screen.

  Until profile-screen, the app keeps playing the default setup.

## Capabilities

### New Capabilities
- `unlocks`: what a fresh profile has, the milestones that unlock the rest, and the run setup a profile allows.

### Modified Capabilities
- `profile`: summaries hold relics and gold at the end of the run; recording earns milestones; the save format becomes version 2, with milestone lines and version 1 still read.
- `sim`: the `progress` subcommand and its target, and milestones in `runs --profile` profiles.

## Impact

- **`crates/meta`:**
  - `Milestone`, the fresh pools and the unlock table (new `unlocks.rs`);
  - `RunSummary` gains `relics` and `gold`, and `Tally::with_setup` starts from a setup;
  - `Profile` gains its earned milestones; `record` returns the new ones;
  - `Profile::relic_pool`, `event_pool`, `loadouts` and `setup`;
  - format version 2.
- **`crates/run`:** none expected. The meta crate builds `RelicPool`, `EventPool` and `RunSetup` through their public API.
- **`crates/sim`:** `progress`, tallies started from each run's setup, and README docs.
- **`crates/app`:** unchanged.
- **Saved profiles:** only the simulator writes them so far. Version 1 files remain readable.
