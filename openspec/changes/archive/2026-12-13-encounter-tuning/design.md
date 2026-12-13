# Design: encounter-tuning

## Context

See proposal.md, Why. The measurements behind every decision were taken in a scratch worktree of `develop` (dfa7d46). Game rules stay in the `run` crate; the change touches `run`, `sim` and, for one label, `app`.

## Goals / Non-Goals

**Goals:**
- `difficulty`, `scouting_pays` and `economy` pass on `develop` again.
- The economy measure is stable enough that a pass or fail reflects the game, not the seeds.

**Non-Goals:**
- Re-tuning for choice events and puzzle encounters: they don't exist yet.
- A per-gold economy target, which would need its own re-tune of prices.
- Changing rest or treasure values: halving them changed the solver's win rate by 0.1 points.

## Decisions

### 1. Raise mine counts on floors 2 to 6

The solver's cautious win rate on base seed 0, 2,000 runs:

| Ordinary mines, floors 1–6 | Won |
|---|---|
| 10, 13, 27, 49, 55, 106 (now) | 57.5% |
| 10, 14, 28, 50, 56, 107 | 54.0% |
| 10, 14, 28, 51, 57, 108 | 51.7% (52.8% with heal-to-full) |

The last row is chosen: it lands near the 52.3% that runs won before encounters, with margin on both sides of the 45–55% band. Board sizes and floor 1 stay as they are, as the difficulty target requires.

### 2. Measure each item on forced buys

The old measure compared "buy everything" with "skip this item". The `fallible` agent with hints buys hint charges first, so healing and the relic are bought in few runs, and those few runs carry all the difference. That gives a large error: roughly ±0.15 floors per purchase for the relic, against a 0.05 bar. Measured repeatedly, the relic read anywhere from 0.000 to +0.100 per purchase.

The new measure:
- **Buy first:** the agent buys the measured item before anything else whenever it can afford it (healing only when hurt).
- **Isolated:** for healing and the relic, neither set of runs buys hint charges, so the item's gold isn't taken from hint charges. Hint charges are measured without isolation, as before.
- **Gain:** floors cleared per run with buy-first, minus floors cleared per run never buying it, divided by the item's purchases per run with buy-first.

Measured on base seeds 0, 1 and 2 (with decision 1 and heal-to-full):

| Item | Purchases per run | Floors per purchase |
|---|---|---|
| Hint charge | ~1.9 | +0.123 / +0.113 / +0.124 |
| Relic | ~0.45 | +0.10 / +0.087 / +0.107 |
| Healing | ~0.26 | +0.05 / +0.066 / +0.049 |

The three seeds now agree closely.

Alternatives considered:
- **More runs:** the relic would need about 40 times as many runs. Too slow.
- **Not isolated** (buy-first without dropping hint charges): stable too, but it measures the item against the two hint charges its gold would buy. The relic then reads −0.14 to −0.18 at 30 gold, and about 0 at 20 gold. That's a different question, "does it beat hints", and not the target.

### 3. Healing restores full health, with a 0.04 bar

Healing measured on its own (decision 2):

| Healing | Floors per purchase (seeds 0/1/2) |
|---|---|
| +1 health (now) | +0.029 / +0.055 / +0.036 |
| +2 health | +0.048 / +0.066 / +0.048 |
| Full health | +0.048 / +0.066 / +0.049 |
| Full health, bought only at 1 health | +0.149 / +0.167 / +0.110, but only 0.05–0.07 bought per run, and less gain per run |
| +1 health, no encounters | +0.041 / +0.071 / +0.047 |

Healing was weak before encounters too: the old noisy measure hid it. Heal-to-full is the clearest item for a player, and it measures as well as +2. Healing gets a bar of 0.04 floors per purchase; hint charges and the relic keep 0.05.

Rests don't explain the weakness: with rest healing 1 instead of 2, healing measured the same.

### 4. The simulator's buy-first item

`RunOptions` gains `first: Option<ShopItem>`. `next_purchase` tries that item first, then the usual order. It's still subject to `skip` and to the run's own refusals (sold out, too dear, full health). The CLI takes `--buy-first hint|heal|relic`, so any economy measure can be reproduced from the command line.

## Risks / Trade-offs

- **[choice-events and puzzle-encounters shift the balance again]** They will. Mitigation: the targets are re-checked before v0.5.0, and the stable measure makes that re-check cheap.
- **[Heal-to-full makes healing stronger for the solver]** It does: the solver's win rate measured 52.8% with it, inside the band.
- **[Healing's lower bar weakens the target]** It's a deliberate, recorded choice. The bar still rejects an item that doesn't pay.
