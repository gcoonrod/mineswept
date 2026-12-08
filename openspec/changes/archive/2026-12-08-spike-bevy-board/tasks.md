# Tasks

Time-box: 3 working sessions in total. When it runs out, skip to group 4 and record unanswered questions as open.

## 1. Spike setup

- [x] 1.1 Branch `feature/spike-bevy-board` from the branch that has board-core task groups 1-5 done; verify `cargo test -p mineswept-core` passes on it
- [x] 1.2 Add a `crates/app` binary crate depending on Bevy and `core`; verify `cargo run -p mineswept-app` opens an empty window
- [x] 1.3 Measure clean and incremental build times with and without Bevy's dynamic linking; verify the numbers are written in the notes draft (question 6)

## 2. Board on screen

- [x] 2.1 Store the `Board` in a Bevy resource and spawn one sprite entity per tile from `Board::view()`; verify a 9x9 board renders as hidden tiles
- [x] 2.2 Map mouse clicks to tile positions and send `Reveal` / `ToggleFlag` / `Chord` actions to `Board::apply`; verify clicks reveal, flag and chord the correct tiles (question 2)
- [x] 2.3 Push returned `GameEvent`s into a queue resource and play them one at a time with a short delay; verify a flood fill visibly ripples outward from the clicked tile (question 3)
- [x] 2.4 Show mine count, flag count and status as HUD text, trying bevy_ui first; verify the HUD updates as flags change (question 5)

## 3. Flow and platforms

- [x] 3.1 Add Playing and GameOver states with a restart key that starts a new board with a new seed; verify win, loss and restart all work without restarting the app (question 4)
- [x] 3.2 Attempt a WASM build and run it in a browser; verify it either runs, with its download size recorded, or the blocking problem is recorded (question 7)

## 4. Findings

- [x] 4.1 Write `docs/spikes/bevy-board.md` answering questions 1-9 from proposal.md, including the recommended Bevy version to pin and every `core` interface change proposed; verify each question has an answer or is explicitly marked open
- [x] 4.2 Merge only `docs/spikes/bevy-board.md` into `develop` through a pull request from a separate `feature/spike-bevy-board-notes` branch; verify `develop` contains the notes and no spike code

## Workflow follow-up

- Raise each proposed `core` interface change as an amendment to `board-core` (if not yet archived) or as a new change.
- Create the next card, the v0.1 Bevy board view, scoped by the spike's findings.
- Keep `feature/spike-bevy-board` unmerged for reference.
- Archive this change once the notes pull request is merged.
