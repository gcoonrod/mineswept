# Tasks

## 1. Setup

- [x] 1.1 On branch `feature/boss-board` (from `develop`), verify that `scripts/ci.sh` passes before any change.

## 2. Boss boards in core (`crates/core`)

- [x] 2.1 `Board::with_boss(config, seed, mine_hits)` and the `boss` field (design, Decision 1). After `place_mines`, draw the boss from the findable mines with `GameRng::new(seed ^ BOSS_SALT)`, or from all mines when none is findable, and add the boss's extra 1 to its neighbours' numbers (Decision 2). Add `boss_findable()`. Tests:
  - "Same mines as the ordinary board";
  - "One boss", "Same boss every time" (pin a seed's boss tile);
  - "Beside the boss" (a 3), "Away from the boss"; a 9 on a hand-built layout;
  - "Findable on a roomy board" (1,000 seeds, 16 by 16 with 40 mines);
  - "Numbers point to one mine at the end", checked on every cleared board of that batch;
  - "Nothing findable", on a crowded board.
- [x] 2.2 `BoardStatus::AwaitingMark`, `Action::MarkBoss`, the `AwaitingMark` and `BossMarked` events, the `AwaitingMark` and `NotAwaitingMark` rejections, and `GameOver.boss` and `GameOver.mark` (Decision 3). Tests:
  - "Last safe tile" (no game-won event), "Flag while waiting";
  - "Right mark", "Wrong mark", "Too early";
  - a mark on an ordinary board and on a revealed tile is refused;
  - "Boss on a board that survives hits"; "Ordinary mine on a board that survives hits";
  - a chord that uncovers the boss loses.
- [x] 2.3 The view: `is_boss_board()`, the waiting status, and the boss and the mark in the finished details. Tests:
  - "Hidden while playing": the views of two boss boards with the same mines and numbers but different bosses are equal while in progress;
  - "Shown at the end";
  - "Replay a boss game".
- [x] 2.4 "Ordinary boards unchanged": every existing core test and pin passes untouched. Add the new match arms in `run`, `sim` and `app`, which refuse the mark or treat waiting as not finished. Update the core crate docs. Verify `cargo test -p mineswept-core`, then the workspace builds and clippy.

## 3. Timing spike (`crates/solver`)

- [x] 3.1 Behind `#[cfg(test)]`, write the naive boss analysis: one whole ordinary analysis per class, with the supposed boss as a known mine of weight 2 (design, Decision 7). Write an ignored release test that times it on 16 by 16 with 40 mines and on 30 by 16 with 99, at the first reveal, mid-game and near the end, over 20 seeds each. Record the times here. If the mid-game median on 30 by 16 exceeds 50 ms even after the plan of Decision 4 is estimated from them, stop and bring the numbers and the fallbacks (Risks) to the user.

  Measured (`boss_spike`, release, 20 seeds, safe tiles revealed outward from the middle; "cases" is the number of classes, each one ordinary analysis):

  | Board | Stage | Naive median (max) | Ordinary median | Cases median (max) |
  |---|---|---|---|---|
  | 16×16×40 | first reveal | 0.8 ms (1.4) | 0.02 ms | 39 (53) |
  | 16×16×40 | half cleared | 1.9 ms (2.7) | 0.04 ms | 59 (71) |
  | 16×16×40 | 90% cleared | 2.3 ms (2.6) | 0.04 ms | 57 (62) |
  | 30×16×99 | first reveal | 0.9 ms (2.2) | 0.02 ms | 41 (65) |
  | 30×16×99 | half cleared | 6.0 ms (9.2) | 0.07 ms | 92 (110) |
  | 30×16×99 | 90% cleared | 11.8 ms (14.1) | 0.10 ms | 114 (118) |

  Well under 50 ms even naive, so the plan holds. Each case costs about one ordinary analysis, so re-solving only the boss's group (Decision 4) should bring a case well below that: it matters for simulator batches of thousands of boss boards, not for play.

## 4. The boss analysis (`crates/solver`)

- [x] 4.1 Record each `Solved`'s scale (`largest`, the factor its counts were divided by), so a group's layouts with and without the boss can share one scale (design, Decision 4, "Without and with the boss, per group"; changed from a log₂ scale, which isn't bit-identical across platforms). Ordinary analyses stay bit for bit identical: test this against every existing solver test and against pinned chances.
- [x] 4.2 Extend the brute-force reference to boss boards: every placement of the mines and the boss consistent with the view.
- [x] 4.3 The boss analysis:
  - the snapshot's `boss` flag;
  - one case per class plus the interior;
  - only the boss's group re-searched, the others shared;
  - cases summed on one scale;
  - mine chances, boss chances and proofs from booleans;
  - the shared budget.

  Add `Analysis::boss_chance(pos)` and `Analysis::boss()` (the proven boss). Tests:
  - "Boss layouts match exhaustive counting" (small boards, to one part in a billion, against the brute-force reference of 4.2; the naive version of 3.1 only times, since its cases can't be added without the shared scale);
  - "A number too big for its covered neighbours";
  - "Proven safe is never the boss", "Boss chances add up", "Ordinary board";
  - "Oversized boss view";
  - "Repeat analysis" bit for bit on boss boards.
- [x] 4.4 Recommendations and hints: `Recommendation.mark`, the mark recommendation while waiting (Decision 5), and hints on boss boards. Tests:
  - "Mark the boss" on every cleared findable board of a batch;
  - "Waiting for the mark" (no hint);
  - "Following hints" on boss boards: no safe hint reveals a mine or the boss.
- [x] 4.5 Re-run the timing test of 3.1 against the real analysis, and record the times here. Update the solver crate docs (boss boards, boss chances). Verify `cargo test -p mineswept-solver` and clippy.

  Measured (`boss_spike`, release, same boards; "ordinary" reads the same view as an ordinary board):

  | Board | Stage | Boss median (max) | Naive median | Ordinary median |
  |---|---|---|---|---|
  | 16×16×40 | first reveal | 0.12 ms (0.31) | 0.86 ms | 0.02 ms |
  | 16×16×40 | half cleared | 0.26 ms (0.52) | 2.1 ms | 0.04 ms |
  | 16×16×40 | 90% cleared | 0.22 ms (0.42) | 2.5 ms | 0.05 ms |
  | 30×16×99 | first reveal | 0.14 ms (0.34) | 0.87 ms | 0.02 ms |
  | 30×16×99 | half cleared | 0.96 ms (1.7) | 5.8 ms | 0.07 ms |
  | 30×16×99 | 90% cleared | 1.4 ms (1.7) | 10.8 ms | 0.10 ms |

  Re-solving only the boss's group makes the boss analysis 6 to 10 times faster than the naive one, and every boss view of the spike is analysed exactly.

## 5. Simulator (`crates/sim`)

- [x] 5.1 `--boss` for `run` and `play`. The game loop plays the recommended mark when the board waits. `--boss` with `--no-guess` is refused (design, Decision 6). CLI tests:
  - "Boss report lines", "Not with no-guess".
- [x] 5.2 Replays: the `boss` header line and `mark X,Y` actions (the fixture was recorded by the `develop` build). Tests:
  - "Boss round trip", "Older replay" (a replay file from before this change, checked in as a fixture).
- [x] 5.3 The boss lines in the batch report. Add the ignored release test "Solver on boss boards" (1,000 boards 16 by 16 with 40 mines: no wrong marks, and every game reaches the mark or is lost on a mine). Record the solver's and the fallible agent's win rates on boss boards 16 by 16 with 40 mines and 30 by 16 with 99 here, for boss-room to tune from. The existing release targets must pass unchanged.

  Measured (`solver_on_boss_boards`, release, 1,000 games each, base seed 0; the ordinary rate is the same seeds without a boss):

  | Agent | Board | Boss win rate (95% CI) | Ordinary | Lost on the boss | Wrong marks | Not findable |
  |---|---|---|---|---|---|---|
  | solver | 16×16×40 | 84.9% (82.5–87.0) | 85.5% | 2 | 0 | 0 |
  | fallible | 16×16×40 | 74.2% (71.4–76.8) | 74.7% | 9 | 0 | 0 |
  | solver | 30×16×99 | 50.2% (47.1–53.3) | 51.0% | 3 | 0 | 0 |
  | fallible | 30×16×99 | 12.7% (10.8–14.9) | 15.6% | 5 | 0 | 0 |

  The boss costs the solver under a point: the mark is always proven, so the only new risk is guessing onto the boss. The fallible agent's proofs come from the boss-aware solver too, so the boss can't mislead its deductions; only its guesses, blind among the tiles beside a number, differ, because the boss changes the numbers they are drawn from. Its 2.9-point drop on the larger board sits at the edge of the interval. Only the rules agent reads the boss's numbers as ordinary ones.

## 6. Docs and wrap-up

- [x] 6.1 Update the README:
  - boss boards: the boss mine, the numbers, the mark, findable bosses;
  - `--boss` in the simulator table, its report lines, and the measured win rates;
  - the rules agent's limit on boss boards.
- [x] 6.2 Run `scripts/ci.sh` and the release target tests, and record the results here.

  `scripts/ci.sh`: all checks passed (fmt, clippy for the player and dev builds, tests, docs, wasm32). Release targets (`cargo test --release --workspace --exclude mineswept-app -- --ignored`, the timing spike apart): all 7 simulator targets pass, the 6 existing ones unchanged and "Solver on boss boards" new, in 2 min 41 s.
- [x] 6.3 Push `feature/boss-board` and open a pull request into `develop`, with approval.

## Workflow follow-up

- Merge the pull request from `feature/boss-board` into `develop`, with approval.
- Archive the change:
  - create the new `boss-board` main spec by hand;
  - sync the board, solver, hints and sim deltas;
  - check that `openspec validate --specs --strict` passes;
  - push the archive commit to `develop`, with approval.
- Next card: boss-room (a seventh floor with only the boss room, a run won by beating the boss, the room's size tuned from the numbers in 5.3).
