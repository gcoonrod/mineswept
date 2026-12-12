# Proposal: shop-relic-value

Milestone: v0.4 economy/relics (a follow-up to economy-tuning).

## Why

The economy-tuning change met every target on base seed 0, but the shop relic only scrapes past the "every purchase can pay" bar. On base seeds 1 and 2 it gains +0.048 and +0.044 floors per purchase, under the 0.05 bar.

The likely cause is when relics appear. A shop stocks one with a chance of 20%, 40%, 60% and 80% on floors 2 to 5. Most shop relics therefore turn up on floors 4 and 5, where only one or two floors are left for them to pay off. A relic bought on floor 2 has four floors to help.

## What Changes

- **Earlier shop relics (`run`):** fewer shop relics wait until the deepest floors. The current 20%, 40%, 60%, 80% becomes a per-floor table chosen in tuning, starting from 80%, 60%, 40%, 20% and a flat 50%. Tuning kept the flat 50% (see tasks.md 4.1).
  - Unchanged: the relic's price (30 gold), which relic is drawn (among those not owned), that the draw comes from the run's seed and the room, and that it doesn't depend on where elites are.
- **Robust economy targets (`run`):** the economy targets must hold on 2,000 runs from each of base seeds 0, 1 and 2, not only seed 0. Then a result can't rest on one lucky seed. The `economy` ignored test checks all three. The `difficulty` target stays on base seed 0.
- **Tuning (no rule change beyond the table):** the chance table is tuned with the existing harness, so that all economy targets hold on the three seeds and the difficulty and scouting targets still hold.
  - If no table reaches the bar on all three seeds, implementation stops and asks. The next option is a pick of 2 relics in shops, which would be a separate rule change.
- **Docs:** the README's shop rules, re-measured table and economy paragraph.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `run`:
  - "Shop relics" is replaced by "Shop relic stock": the new per-floor chances, with the scenario "Relics as often on every floor". The validator won't let a modified requirement drop the old "Deeper shops" scenario, so the old requirement is removed and the new one added.
  - Shops: its reference now points to "Shop relic stock".
  - Economy targets: measured on base seeds 0, 1 and 2.

## Impact

- **`crates/run`:** `relics.rs` replaces `SHOP_RELIC_FIFTHS` and its `floor / 5` chance with a per-floor chance table. The "deeper shops" test in `tests.rs` becomes a test of the table.
- **`crates/sim`:** the `economy` test in `runs.rs` loops over base seeds 0, 1 and 2. That makes the ignored tests about 1.5 minutes slower in release.
- **No change** to `app`, the shop panel, prices or the simulator's shopping order.
- **Replays:** the shop relic draw keeps its stream, but which shops stock a relic changes. A given seed's shops may differ from before; runs still replay exactly within a version.
- **README:** the shop rule text, the measured table and the economy paragraph.
