# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/economy-tuning` (from `develop`), verify that `scripts/ci.sh` passes.

## 2. The fallible agent

- [x] 2.1 Add `FallibleAgent` and `AgentKind::Fallible` (`fallible` on the command line and in replays). It reveals the solver's proven-safe tiles. Otherwise it reveals a random covered, unflagged tile next to an uncovered number, or any covered, unflagged tile if there is none, and marks the move as a guess. Its generator is seeded from the game's seed. Rustdoc and README (Simulation, agents). Tests:
  - deduced moves never uncover a mine;
  - its guesses are next to a number when one exists;
  - it is reproducible;
  - on the same 1,000 boards (9x9, 10 mines), it wins more than `rules` and less than `solver`;
  - `runs --agent fallible` works (CLI test).
- [x] 2.2 Measure the fallible agent in release on 2,000 runs, with cautious and random paths, with and without `--hints`, and record the results here. If it clears fewer than 2 floors per run, pause and ask before going on (design, Risks).

  Results (2,000 runs, base seed 0, release; floors cleared counts a win as 6):

  | Fallible, path | Won | Floors cleared | Hints used | Charges bought | Healing bought | Relics | Gold earned / spent |
  |---|---|---|---|---|---|---|---|
  | cautious | 0.6% | 2.73 | 0 | 0 | 0.14 | 0.06 | 28.0 / 4.2 |
  | cautious, hints | 4.8% | 3.64 | 3.04 | 1.08 | 0.16 | 0.08 | 37.5 / 20.6 |
  | random | 0.4% | 2.42 | 0 | 0 | 0.06 | 0.23 | 27.5 / 2.0 |
  | random, hints | 1.9% | 3.09 | 2.51 | 0.53 | 0.08 | 0.36 | 36.1 / 10.6 |

  It clears well over 2 floors, so it serves as the reference player. Hints are worth 0.91 floors to it on cautious paths, where they cost the solver wins. It reaches few shops with gold: 28 to 38 gold earned per run.

## 3. Run options and statistics

- [x] 3.1 Replace `play_run`'s `hints` flag with `RunOptions { hints, skip }`. Skipped items are never bought. Add `--skip-buy hint,heal,relic` to `runs`, rejecting unknown items with status 2, and move existing callers over. Tests:
  - skipping healing at 2 health and 40 gold buys two charges;
  - skipped items are never bought in replayed runs;
  - CLI tests for `--skip-buy hint,heal` (none bought) and `--skip-buy sword` (status 2).
- [x] 3.2 Economy statistics: mean floors cleared per run, shop visits per run, and the shares of visits that bought something and that left wanting. A visit leaves wanting when the stock still holds an item the policy would buy, not skipped, refused only for gold. Add them to the report and the README sample. Tests: (The README sample is updated with the re-measurement in 5.1.)
  - all-won batches clear 6 floors per run;
  - the "Leaving wanting" case (full health, 30 gold, an unaffordable relic) counts as bought and wanting;
  - a skipped relic is not wanted;
  - the report lines appear in the CLI output.
- [x] 3.3 Add the ignored `economy` test, checking the three targets of the `run` delta's "Economy targets" on 2,000 runs from base seed 0. Run it against the current values, and record which targets fail and by how much: this is the baseline.

  Baseline (values from the relics card): buying hint charges +0.199 floors per run (pays); healing −0.019 and the relic −0.000 (don't); scouting 16.8 points (short of 20); shops 90.8% of visits buy and 91.0% leave wanting (met). The fallible agent with hints earns about 37 gold a run, so a 50-gold relic is almost never affordable, and 25-gold healing displaces charges, which are worth more to it.

## 4. Tuning

- [x] 4.1 Extend the scratch tuning harness to rewrite the economy constants (`crates/run/src/lib.rs` and `relics.rs`) and print, per setting:
  - the solver's cautious and random win rates;
  - the rules agent's early endings;
  - the fallible agent's floors cleared with each item skipped;
  - its shop shares.

  Verify it reproduces the baseline from 3.3.
- [x] 4.2 Tune in the design's order (hint charges, then gold and healing, then relic supply, then small rules only if needed) until `economy` and `difficulty` both pass, along with `scouting_pays`. Record each kept step here with its measurement. If the targets conflict, pause and ask (design, Risks). Any small rule change gets its own `run` delta requirement and run-crate tests in the same step.

  Tuning log (2,000 runs each; fallible = fallible agent, cautious paths, hints on; "heal"/"relic" = floors per run gained by buying it):

  | Change | Solver cautious | Hint | Heal | Relic | Scouting | Buy / wanting |
  |---|---|---|---|---|---|---|
  | baseline | 53.1% | +0.199 | −0.019 | −0.000 | 16.8 | 90.8% / 91.0% |
  | heal 15, relic 30 | 55.9% | +0.158 | −0.011 | −0.020 | 18.6 | 90.6% / 90.3% |
  | + room gold 12 | 56.5% | +0.176 | −0.010 | −0.030 | 19.0 | 99.8% / 86.8% |
  | room 20, elite 40 | 56.5% | +0.292 | +0.004 | −0.030 | 19.0 | 100% / 51.7% |
  | hint 25, heal 20, relic 40 | 54.1% | +0.051 | −0.018 | −0.002 | 17.3 | 56.6% / 99.7% |
  | hint 30, heal 15, relic 35 | 55.2% | +0.046 | −0.014 | −0.002 | 18.1 | 55.3% / 99.9% |
  | offer size 2 | 52.4% | +0.199 | −0.020 | −0.001 | 18.5 | 90.9% / 91.0% |
  | *experiment:* charges bought first | 53.1% | +0.220 | +0.000 | +0.000 | 16.8 | 90.4% / 91.1% |
  | *experiment:* charges first, room 20, elite 40 | 57.6% | +0.337 | +0.018 | +0.004 | 19.7 | 100% / 48.6% |
  | *experiment:* charges first, room 15, elite 30, heal 20, relic 40 | 56.4% | +0.309 | +0.006 | +0.001 | 19.0 | 100% / 62.8% |

  Findings, paused here (design, Risks: targets conflict):
  - Healing and the relic lose because they are bought before charges and displace them. Over the same seeds, buying healing instead of two charges helped in 22 runs and hurt in 48. To this agent, a charge is worth more per gold than 1 health or a random relic.
  - Bought with spare gold (charges first), they help, but too rarely to clear 0.02 floors per run. The agent earns about 37 gold and visits 1.1 shops per run, so it buys healing in about 1 run in 6. The target averages over every run, so a rarely bought item can't reach it.
  - Gold enough for everything breaks the solver's difficulty (56–58%) and the wanting share.
  - Scouting stays at 17 to 20 points under every number tried: no number moves it to 20.

  Resumed after the user's decisions: charges are bought first with hints on, "pays" is measured per purchase (at least 0.05 floors each), and elite levers come before rules for scouting. Each setting was also checked on base seeds 1 and 2, to see how much it depends on the seed:

  | Setting | Solver cautious | Heal each (seeds 0/1/2) | Relic each (seeds 0/1/2) | Scouting | Wanting |
  |---|---|---|---|---|---|
  | room/elite 15, heal 20, relic 30, elite mines ×1.5 | 51.8% | +0.098 (seed 0) | +0.065 (seed 0) | 26.1 | 61.1% |
  | the same, offers of 2 instead of harder elites | 56.4% | +0.105 | +0.047 | 21.3 | 61.2% |
  | room/elite 15, 1 charge per shop, elite mines ×1.5 | 51.8% | +0.040 / +0.048 / +0.057 | +0.051 / +0.095 / +0.112 | 26–29 | 35–38% |
  | room/elite 20, heal 20, relic 30, elite mines ×1.5 | 52.4% | +0.101 / +0.098 / +0.106 | +0.051 / +0.057 / +0.092 | 27–29 | 41–44% |
  | **room/elite 18, heal 20, relic 30, elite mines ×1.5 (kept)** | **52.3%** | **+0.110 / +0.053 / +0.067** | **+0.083 / +0.048 / +0.044** | **26.6–29.1** | **54–56%** |
  | room/elite 20, heal 20, relic 40, elite mines ×1.5 | 52.3% | +0.106 / +0.074 / +0.090 | +0.083 / +0.048 / +0.044 | 27–29 | 47–49% |
  | room/elite 18, relic 25 | 52.4% | as kept | as kept | as kept | as kept |
  | room/elite 19, relic 30 | 52.3% | +0.106 / +0.062 / +0.063 | +0.083 / +0.048 / +0.044 | 27–29 | 53–55% |

  Kept: rooms and elites both earn 18 gold (from 10 and 25), healing costs 20 (from 25), the shop relic 30 (from 50), and elite boards have half again as many mines (from a third). Hint charges, stock, starting charges, offer size, shop relic chances and relic strengths are unchanged. On base seed 0, which the `economy` test checks, every target is met: hint charges +0.15 floors each, healing +0.110, the relic +0.083; scouting 26.6 points; 100% of visits buy and 56.1% leave wanting; the solver wins 52.3% and the rules agent ends 92.7% of random runs before floor 5. `difficulty`, `scouting_pays` and `economy` all pass.

  How well the result holds on other seeds: healing and scouting pass on all three seeds. The shop relic sits at the bar (+0.048 and +0.044 on seeds 1 and 2). It is bought in about 1 run in 20, and its gain comes from a handful of runs, so it barely moves with price or gold: no setting tried reached 0.05 on every seed. Elite gold equal to room gold, and harder elites, are what restored scouting: relic offers stay, but entering elites now costs more and earns no extra gold.
- [x] 4.3 Bring the values into the specs and tests. For each changed value or rule:
  - add the `run` requirement stating it to this change's delta as MODIFIED, with its quoted scenarios updated;
  - update the sim scenarios that quote prices ("Healing first", "Leaving wanting", "Skipping an item");
  - update the pinned tests in `crates/run`, `crates/sim` and `crates/app` (panel rows, relic effects).

  `openspec validate economy-tuning --strict` passes.

## 5. Docs and checks

- [x] 5.1 README:
  - the shop and relic tables, and the Runs section values;
  - the Simulated runs section: the fallible agent, `--skip-buy`, the economy statistics and the `economy` target;
  - the measurement table, re-measured in release, with the fallible agent's rows.
- [x] 5.2 Run `scripts/ci.sh` and `cargo test --release -p mineswept-sim -- --ignored`. Play a scripted run (`cargo dev`) through a shop, and check that `dump` and the panel show the new prices.
  `scripts/ci.sh`: all checks passed. Ignored tests: `difficulty`, `scouting_pays` and `economy` pass (3 passed). Scripted run, seed 0: `solve enter:3 solve enter:3 solve dump hud buy:hint buy:heal buy:hint dump hud`. After three rooms the HUD shows 54 gold (18 a room), and the shop on floor 3 opens with 2 hint charges and 1 healing. Buying healing at full health is refused (`FullHealth`), and the two charges at 15 leave 24 gold and 4 hints. The panel's rows and prices are pinned by `rows_show_prices_stock_and_availability`.
- [x] 5.3 Push `feature/economy-tuning` and open a pull request into `develop`. Verify that all three CI jobs pass, and record the results here.
  PR #17 (868bef8): fmt and clippy passed in 36 s, test in 2m01s, web build in 57 s. Greptile approved with no comments.

## Workflow follow-up

- After the merge, archive the change: sync the `run` and `sim` deltas into `openspec/specs/`, move the change to `openspec/changes/archive/`, and push the archive commit to `develop`.
- v0.4's cards are then done. Cut `release/0.4.0` from `develop` next (git-flow), as its own step.
