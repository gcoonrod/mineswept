# Proposal

## Why

This card belongs to milestone **v0.3 (dungeon + fogged map)**, and is its last card before the v0.3 release.

Runs are now playable, but nobody knows how hard they are. The hints are that they're too easy:
- the solver won 838 of 1,000 runs in the `run-core` tests, before the map existed;
- in the `run-view` checks, it won every run it played, even going straight up the middle.

Nor do we know whether the danger numbers are worth reading: does choosing rooms by them make runs easier? Simulated runs answer both questions. This card then uses the numbers to retune the floors, so a strong player wins about half their runs.

## What Changes

- **Run simulation (`mineswept-sim`).** Agents play whole runs headless:
  - **Rooms:** a board agent (`random`, `rules` or `solver`) plays each room's board through the run.
  - **Paths:** a path policy chooses the next room.
    - `random` picks any reachable room.
    - `cautious` takes the reachable room least likely to be an elite, judged from the danger numbers seen so far.
  - **Reproducible:** a run is reproducible from its seed, its board agent and its path policy.
- **Run statistics.** A batch of seeded runs reports:
  - wins, with a 95% interval, and losses;
  - where runs ended, floor by floor;
  - mean health left after a win, and mines hit and elites entered per run;
  - the seeds of the first lost runs.
  - The new `runs` subcommand prints these: `mineswept-sim runs --agent solver --path cautious --runs 2000 --seed 0`.
- **Elite chances (`mineswept-run`).** From what the player can see of the map, each room on the next floor gets its chance of being an elite. This is the map's counterpart of the board solver: exact, given how maps are generated. The cautious policy uses it, and the map screen can show it later.
- **The rules agent counts detonated mines as known mines.** Without that, it misreads numbers next to a mine it has hit and flags safe tiles, which only happens in runs.
- **Retuning (`mineswept-run`).** Change the floor table and the elite mine bonus until:
  - the `solver` agent with `cautious` paths wins between 45% and 55% of 2,000 seeded runs;
  - the `rules` agent ends most runs before the last two floors.
  - Health stays at 3, and boards stay at today's sizes, so the run view's layouts don't change.
- **Docs:** the README's Simulation and Runs sections, with the measured table.

## Out of scope

- **Run replay files.** A run is reproducible from its seed, board agent and path policy, and the seeds of lost runs are printed: `play_run` replays one exactly, and `MINESWEPT_SEED` opens the same map and boards in the game. (`runs --seed` is a base seed that run seeds are drawn from, not a run seed.) A run replay file format can come with a saved-run card.
- **Showing elite chances in the game,** for example as a map hint.
- **Health, healing, rewards and boss boards** (v0.4 and later).
- **Tuning with no-guess boards.** Run rooms are ordinary boards.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sim`:
  - simulated runs, path policies and run statistics;
  - the `runs` subcommand;
  - the rules agent reading detonated mines.
- `dungeon-map`: elite chances for the next floor, from the player's view of the map.
- `run`: a difficulty target the floor table is tuned to, measured by the simulator.

## Impact

- **`crates/sim`:**
  - a new dependency on `mineswept-run`;
  - run play, path policies, the run batch report, and the `runs` subcommand;
  - the rules-agent fix.
- **`crates/run`:**
  - an elite-chances module;
  - new `FLOORS` mine counts and a new elite bonus.
  - Pinned room seeds and map layouts don't change: they depend only on the seed. Tests that pin mine counts are updated.
- **`crates/app`:** no code changes. The game picks up the new floors, and the README tables are updated.
- **No new third-party dependencies.**
