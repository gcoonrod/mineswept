# Proposal: run-setup

Milestone: v0.6 meta-progression. The second of the milestone's five cards:
- save-profile (done);
- run-setup (this card);
- milestones-unlocks;
- ascension;
- profile-screen.

## Why

Every v0.6 feature changes how a run starts:
- **Unlocks** narrow which relics and events a run may draw.
- **Loadouts** change what a run starts with.
- **The ladder** will change the run's rules.

Today a run is set by its seed alone (`Run::new(seed)`), and everything else is a constant. That is what makes replays, the simulator and every test pin work. This card makes a run's starting point an explicit, recorded input, so runs stay reproducible from the seed, the setup and the actions. It adds no unlocks and no profile logic. Those come next, built on this.

## What Changes

- **A run setup (`run`).** A run is created from a seed and a `RunSetup`:
  - **Relic pool:** the relics offers, shops, events and puzzles may draw. A relic outside the pool is never offered, stocked or named.
  - **Event pool:** the events the map may place. An event room whose event isn't in the pool takes the next pooled event not yet used. If none is left, it becomes a treasure.
  - **Loadout:** what the run starts with.

  The default setup has the full pools and the Standard loadout. `Run::new(seed)` keeps meaning a run with the default setup, so every existing seed, pin and target stays as it is. The run view shows the setup.
- **Loadouts (`run`).** Three to start with. All values are tuning values:

  | Loadout | Starts with |
  |---|---|
  | Standard | today's start: 3 health, 2 hint charges, no gold, no relics |
  | Scout | the Compass relic, and no hint charges |
  | Hoarder | 60 gold, and no hint charges |

  - **Starting relic:** a loadout's relic is owned from the start whatever the relic pool holds, and is never offered again.
  - **Unlocking:** which loadouts are unlocked is the milestones-unlocks card's concern. Here every loadout can be chosen.
  - **Why these trades:** the first drafts, Scout with Spyglass and Hoarder giving up 1 maximum health, missed the balance band by +16 and −20 points. Spyglass is too strong a start for a player who reads the map, and the shops' stock caps what extra gold can buy. Both loadouts now give up their hint charges instead, and Scout starts with Compass.
  - **Name:** the third loadout is called Hoarder rather than Prospector, the name used during exploration, because Prospector is already an event.
- **Replays (`run`).** A run replays from its seed, its setup and its actions. Replaying with the default setup works as before.
- **Simulator (`sim`):**
  - `runs` takes `--loadout standard|scout|hoarder` and `--relics` / `--events` lists naming the pools. The report's header names any setup that isn't the default.
  - Each loadout is measured with the solver agent, as a check that loadouts are sidegrades. Each should win within 5 points of Standard over 2,000 runs. If one doesn't, only its own values are tuned.
- **Dev tools (`dev-tools`):** `MINESWEPT_LOADOUT=scout|hoarder` starts every run of a dev build with that loadout, so loadouts can be seen in the app before the profile-screen card adds a way to choose one.
- **Unchanged:**
  - Every seed with the default setup: maps, boards, draws and events.
  - The target tests.
  - The player build of the app, which always plays the default setup.

## Capabilities

### New Capabilities

None. The setup is part of what a run is, so it lives in `run`.

### Modified Capabilities

- `run`:
  - Run replay: replays take the setup.
  - New requirements: the run setup, relic pools, loadouts, and loadout tuning.
- `encounters`: new "Event pools" requirement. Event rooms hold only pooled events, falling back as above. The full pool gives today's maps.
- `sim`: new "Run setup in simulated runs" requirement covering `--loadout`, `--relics` and `--events`, and the loadout measurements.
- `dev-tools`: new "Loadout override" requirement for `MINESWEPT_LOADOUT`.

## Impact

- **`crates/run`:**
  - `RunSetup`, `RelicPool`, `EventPool` and `Loadout`;
  - `Run::with_setup` and `Run::replay_with`;
  - the pool filter in relic draws (`relics.rs`) and in map event assignment (`map.rs`);
  - `RunView::setup()`.
- **`crates/sim`:** `RunOptions` gains the setup, three flags are added, and the report header and the README change.
- **`crates/app`:** the dev settings read `MINESWEPT_LOADOUT`. `game.rs` builds runs from a setup, which is always the default in player builds.
- **`crates/meta`:** unchanged. Summaries don't record setups yet; milestones-unlocks decides what it needs.
