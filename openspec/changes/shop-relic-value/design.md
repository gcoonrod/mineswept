# Design: shop-relic-value

## Context

**How a shop decides on a relic:** `relics::shop_relic(run_seed, room, owned)` draws from its own stream (`Draw::Shop`). It stocks a relic when `rng.below(SHOP_RELIC_FIFTHS) < room.floor`. `room.floor` is 0-based, so the chance is 1 in 5 on floor 2, up to 4 in 5 on floor 5. It then draws the relic uniformly among those not owned.

**The economy measures:** the `economy` ignored test in `crates/sim/src/runs.rs` measures each target on 2,000 runs from base seed 0. The tuning harness (scratchpad `econ.sh`, with `econ3.sh` for three seeds) rewrites constants and runs the `economy` and `difficulty` tests.

**Last measurement:** the economy-tuning change kept rooms and elites at 18 gold, healing at 20, the relic at 30, and elite boards with half again as many mines. On base seeds 0, 1 and 2, the relic gained +0.083, +0.048 and +0.044 floors per purchase, and was bought about 0.05 times a run.

**Crates touched:** `run` (the chance table and its test) and `sim` (the `economy` test). The rule stays in `run`; nothing in Bevy changes.

## Goals / Non-Goals

**Goals:**
- **Paying relic:** the shop relic pays at least 0.05 floors per purchase on base seeds 0, 1 and 2, with every other economy target still met on all three.
- **Difficulty still met:** the `difficulty` target holds on base seed 0, as before.
- **Robust test:** the `economy` test checks all three seeds, so tuning can't rest on one seed.

**Non-Goals:**
- A pick of 2 relics in shops, stronger relics, or new relics. If needed, that's a later change.
- Changing prices, gold, stock or elites, unless the table alone can't meet the targets. In that case, ask first.
- Checking `difficulty` or `scouting_pays` on more seeds.

## Decisions

### A chance table per floor, in percent

Replace `SHOP_RELIC_FIFTHS` with `SHOP_RELIC_CHANCE: [u64; FLOOR_COUNT]`, in percent and indexed by the 0-based floor. Floors 1 and 6 have 0, since they have no shops. A shop stocks a relic when `rng.below(100) < SHOP_RELIC_CHANCE[floor]`.

- **Why percent:** a table is clearer than the formula once the chances no longer rise with the floor. Percent allows values like 50% or 35% that fifths can't express.
- **Draw order kept:** the same stream draws the chance first, then the relic, so the relic choice code doesn't change. Which shops stock a relic does change, so seed-specific test fixtures (`at_open_shop`, the purse and shop tests) must be checked.

**Alternative:** keep the formula and flip it to `5 - floor`. It is less flexible, and tuning may want a flat or partly flat table.

### Tune the table, starting from two candidates

Start from these two tables, for floors 2 to 5:
- 80, 60, 40, 20: the current chances in reverse;
- 50, 50, 50, 50: flat.

Then adjust from the results. For each table:
- run `econ3.sh` (base seeds 0, 1 and 2);
- extend the harness to rewrite the table.

Keep the first table that meets every target on all three seeds. Prefer the one closest to the current average number of shop relics (2 per run), so gold isn't flooded with relics.

- **Why earlier relics should help:** a relic bought on floor 2 acts on four floors, one bought on floor 5 on just one. Heart, Charm, Lantern and Detector are worth more the earlier they arrive.
- **Outcome:** both candidates met every target. The flat 50% was kept, because it has the larger margin on every seed. With the reversed table, the fallible agent spends its early gold on charges and rarely buys floor-2 relics, so it bought half as many relics (0.02 per run against 0.04).
- **What could go wrong:** more early relics also compete with charges for gold early on. The "wanting" share may rise and the hint charge's gain may fall. Both are measured.

### The economy test checks base seeds 0, 1 and 2

The test runs its measurements once per base seed and collects every miss, labelled by seed, before failing. That's 6 batches of 2,000 runs per seed, about 40 s per seed in release.

**Alternative:** pool the three seeds into 6,000 runs. That's less noise but weaker: one bad seed could hide in the average. The user chose per-seed.

### Archive: removing a requirement

The archive sync script handles only ADDED and MODIFIED. For this change it must also handle REMOVED, by deleting the requirement block by its header. Do that at archive time, in the scratchpad script, not in the repo.

## Risks / Trade-offs

- **No table might reach 0.05 on all three seeds.** The relic is still bought rarely, so its estimate is noisy, about ±0.02 per seed. **Mitigation:** stop and ask, offering a pick of 2 in shops, more runs per seed, or a lower bar.
- **Scouting and difficulty could move.** More early relics help the solver's random paths too: Heart and Charm forgive mines. **Mitigation:** both are measured in every tuning step.
- **Seeds' shops change.** Seed-specific tests and README examples that rely on a shop's relic may need new seeds. A scripted run confirms the panel.
- **Slower ignored tests:** they take about 2 minutes instead of 40 s. They are run by hand, not in CI, so this is acceptable.
