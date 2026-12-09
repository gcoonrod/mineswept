# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/headless-sim` from `develop`; create `crates/sim` (`mineswept-sim`, library and binary, workspace lints, depends only on `mineswept-core`) with module stubs; verify `scripts/ci.sh` passes and `cargo tree -p mineswept-sim` shows no dependency besides `mineswept-core` and its own

## 2. Agents and the runner

- [x] 2.1 Write `Agent`, `Move` and agent seeding (`AGENT_SALT`), and `play()` with `Outcome` (`Won`, `Lost`, `Abandoned` for a refused action or the 4 × tile-count action limit) and `GameRecord`; with tests: a scripted agent that wins, one that loses, one whose action is refused (kept as the last move), and one that toggles a flag forever (action limit)
- [x] 2.2 Write `RandomAgent` and `RulesAgent`, and `AgentKind` with the names `random` and `rules`; with tests:
  - the same seed gives identical records for each agent
  - the first move is never a guess
  - over 1,000 seeded 9,9,10 games, no deduced `rules` move reveals a mine or flags a safe tile (checked against the finished board's mine list)
  - `random` only ever reveals covered, unflagged tiles

## 3. Batches and replays

- [x] 3.1 Write `run_batch()` and `BatchReport` (counts, Wilson 95% interval, mean actions and guesses, uncovered share at loss, first five losing seeds); with tests:
  - the counts add up
  - the same arguments give equal reports
  - the Wilson interval matches known values and contains the win rate
  - over 1,000 games on 9,9,10, `rules` wins a larger share than `random`
- [x] 3.2 Write the replay format (write and parse, version 1, `#` comments and blank lines, line-numbered errors) and `replay()` with its result check; with tests:
  - a won, a lost and an abandoned game each round-trip
  - an edited action list reports a mismatch
  - a bad version, a missing header, a bad action and a bad result line each fail with the right line number

## 4. Command line

- [x] 4.1 Write `main.rs`: `run`, `play` (`--out` or stdout), `replay`, the defaults, usage text, and exit codes 0, 1 and 2; with integration tests against the built binary:
  - `run` prints the report and exits 0
  - running `run` twice gives identical output
  - `play` then `replay` exits 0
  - a tampered replay exits 1
  - an unreadable replay exits 1 and names the line
  - an invalid board, an unknown agent, an unknown subcommand and a missing `--seed` for `play` each exit 2 with usage
- [x] 4.2 Time `cargo run --release -p mineswept-sim -- run --games 10000` for each agent; verify each finishes within 10 seconds, and record the times and win rates in this task
  - Release build on the developer's Mac, board 9,9,10, base seed 0:
    - `random`: 0.13s. It won 2 of 10,000 games (95% CI 0.0% to 0.1%), with 3.3 guesses per game.
    - `rules`: 0.20s. It won 80.3% (95% CI 79.5% to 81.1%), with 0.8 guesses per game. No game was abandoned.
  - For reference, `rules` won 48.6% on 16,16,40 and 1.7% on 30,16,99.
- [x] 4.3 Add a README "Simulation" section (subcommands, the board format, the agents, the replay format, an example session) and list `crates/sim` in the workspace layout; verify every command shown runs as documented

## 5. Hosted verification

- [x] 5.1 Push `feature/headless-sim` and open a pull request into `develop`; verify all three CI jobs pass and the warm run stays under 5 minutes (PR #4: fmt, clippy 40s; test 1m11s; web build 43s)

## Workflow follow-up

- Implement on `feature/headless-sim` from `develop`, and merge into `develop` through the pull request from task 5.1.
- Archive this change after the merge, syncing the new `sim` spec.
