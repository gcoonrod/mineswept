# Proposal: ascension

Milestone: v0.6 meta-progression. The fourth of the milestone's five cards:
- save-profile (done);
- run-setup (done);
- milestones-unlocks (done);
- ascension (this card);
- profile-screen.

## Why

Once a player has won, nothing in the game gets harder: the next win is like the first. The milestone's plan, agreed in exploration, adds a ladder of harder levels that stack, each unlocked by winning at the one below. The profile already keeps runs, wins and the best floor for each ladder level, but every run is level 0 because levels have no rules yet. This card gives them rules.

## What Changes

- **Ladder levels in the run setup.** `RunSetup` gains a ladder level, 0 to 5, default 0. Level 0 is the game as it is: every seed, pin and replay is unchanged. Each level adds one modifier, and a level has every modifier of the levels below it:

  | Level | Adds |
  |---|---|
  | 1 | shop prices +25%, rounded up (hint 19, healing 25, relic 38) |
  | 2 | one more elite room on every floor after the first (2 or 3) |
  | 3 | 10% more mines, rounded up, on floors 4 to 6 (elite boards follow) |
  | 4 | no starting hint charges for Standard |
  | 5 | −1 maximum health (start with 2; Heart still adds 1) |

  The order climbs gently: the first level costs little, and the biggest step, a third of the health, comes last. (An earlier order, with −1 health at level 1, dropped the solver from 51% to 30% at the first level.)

- **Elite chances stay exact** at every level: they follow the level's elite count.
- **Shop prices come from the run.** The run view gives each item's price at the run's level, and the app's shop panel shows it.
- **Levels unlocked by wins.** Level 0 is always open. A win at level N opens level N+1, up to 5. This follows from the records a profile already keeps per level, so it needs no new save lines.
- **Profile:**
  - `Profile::setup(loadout, level)` refuses a locked level as it refuses a locked loadout;
  - `Profile::levels_unlocked()` gives the highest open level;
  - summaries take their level from the run's setup.
- **Strict reading.** A saved profile with a level above 5, or with runs at a level that no win opened, is reported as damaged. The format stays version 2.
- **Simulator:** `runs --level N`, named in the header when not 0. A new ignored release test, `ladder`, checks the solver:
  - no level wins more often than the one below it, and levels 1, 2, 3 and 5 win less (the solver never spends hints, so it can't feel level 4);
  - level 5 still wins at least 5% of runs.
- **Developer builds:** `MINESWEPT_LEVEL=N` starts every run at that level.

Choosing a level in the app, and saving the profile there, are profile-screen's.

## Capabilities

### New Capabilities

- `ladder`: the ladder levels, what each adds, how they stack, which a profile has opened, and the difficulty target.

### Modified Capabilities

- `run`:
  - Run setup gains the level;
  - Health and Hint charges refer to the ladder for their level-dependent values (shop prices are in the ladder's own requirements).
- `dungeon-map`: Elite rooms and Elite chances follow the level's elite count.
- `unlocks`: Setups from a profile take a level, and refuse a locked one.
- `profile`: damaged profiles include levels above 5, and runs at a level no win opened.
- `sim`: `runs --level` (and `--profile` refused above level 0).
- `dev-tools`: the level override.

## Impact

- **`crates/run`:**
  - `setup.rs`: the level, plus `MAX_LEVEL`;
  - `lib.rs`: starting health and hints, floor configs and prices by level;
  - `map.rs`: elite count by level;
  - `chances.rs`: layouts by level;
  - `relics.rs`: maximum health by level.
- **`crates/meta`:** `Tally::with_setup` takes the level from the setup; `Profile::setup` takes a level; `levels_unlocked`; reading checks levels.
- **`crates/sim`:** `--level`; prices from the run; the `ladder` target test.
- **`crates/app`:** the shop panel's prices; `MINESWEPT_LEVEL`.
- **README:** a Ladder section with the measured win rates.
- No new dependencies. Level 0 changes nothing: the existing targets must pass unchanged.
