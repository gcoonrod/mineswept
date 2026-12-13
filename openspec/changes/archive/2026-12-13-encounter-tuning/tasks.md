# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/encounter-tuning` (from `develop`), verify that `scripts/ci.sh` passes. The baseline is the encounter-rooms result: the solver wins 57.5% of cautious runs, and `economy` fails on the relic.

## 2. Mine counts and healing (`crates/run`)

- [x] 2.1 In `lib.rs`, set `FLOORS` to 10, 14, 28, 51, 57, 108 ordinary mines, with board sizes unchanged. Update pinned values that move (tests in `tests.rs`, docs naming mine counts). Elite counts follow from `elite_config`.
- [x] 2.2 Make shop healing restore the run to its maximum health (`relics::max_health`), keeping its price, stock and the full-health refusal. Update the rustdoc, `ShopItem` docs and the `Healed`/purchase events if they carry an amount. Tests from the run spec: "Buying healing" (1 of 3 to 3) and "Healing with Heart" (2 of 4 to 4).
- [x] 2.3 Verify: `cargo test -p mineswept-run` and clippy pass.

## 3. Buy-first and the economy measure (`crates/sim`)

- [x] 3.1 Add `first: Option<ShopItem>` to `RunOptions`, honoured first by `next_purchase` (still subject to `skip` and the run's refusals). Tests from the sim spec: "Buying an item first", and the existing shopping scenarios unchanged.
- [x] 3.2 Add `--buy-first hint|heal|relic` to the `runs` subcommand and its usage text. Tests: "Buying first" and "Unknown first item".
- [x] 3.3 Rework the `economy` test's item check: for each item, buy-first runs against never-buy runs, with hint charges skipped in both sets for healing and the relic; gain per purchase from the buy-first runs' purchases; bar 0.05 for hint charges and the relic and 0.04 for healing. Keep the printed lines, and keep scouting and gold-choice checks unchanged.
- [x] 3.4 Verify: `cargo test -p mineswept-sim` and clippy pass; then `cargo test --release -p mineswept-sim -- --ignored --nocapture` passes all three target tests. Record the solver win rate, rules ended before floor 5, and each seed's per-purchase lines here.

  All three passed in 178 s:
  - **Solver, cautious:** 52.8% won (95% CI 50.6% to 55.0%).
  - **Rules, random:** 87.3% of runs ended on floors 1 to 4.

  | Base seed | Hint each | Heal each | Relic each | Scouting | Wanting |
  |---|---|---|---|---|---|
  | 0 | +0.123 | +0.048 | +0.098 | +27.4 | 65.1% |
  | 1 | +0.113 | +0.066 | +0.087 | +31.2 | 63.2% |
  | 2 | +0.124 | +0.049 | +0.107 | +30.2 | 63.2% |

## 4. App (`crates/app`)

- [x] 4.1 Change the shop panel's healing label from "Healing +1" to "Full healing", with its panel test.

## 5. Docs and wrap-up

- [x] 5.1 Update the README: mine table and the floor table in Runs, shop healing, the economy measure (forced buys, isolation, healing's 0.04 bar), the `--buy-first` flag, the re-measured runs table, sample report and tuning notes, and remove the "fail until tuned" notes.
- [x] 5.2 Run `scripts/ci.sh`, and play a scripted run that buys healing in a shop, checking the HUD's health.

  `scripts/ci.sh`: all checks passed. Seed 9, `r4,4 r3,1 solve pick:1 solve buy:heal hud`: the deliberate mine takes health to 2/3, and healing in the floor-2 shop restores 3/3 for 20 gold (36 to 16).
- [x] 5.3 Push `feature/encounter-tuning` and open a pull request into `develop`, with approval.

## Notes

- Next cards: choice-events and puzzle-encounters; the targets are re-checked before the v0.5.0 release.
