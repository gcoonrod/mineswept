# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/hints` from `develop`; verify `scripts/ci.sh` passes before any change, and record the full web build's wasm size from `scripts/build-web.sh` on `develop` in task 3.2 (28,465,037 bytes; 7,053,881 gzipped)

## 2. Hint API

- [x] 2.1 Write `crates/solver/src/hint.rs` (`Hint`, `HintKind`, `hint`), re-exported with a rustdoc example; with tests on real seeded boards:
  - safe before wrong flag: a view with a proven-safe hidden tile and a flagged proven-safe tile hints the hidden one
  - wrong flag: after flagging every proven-safe hidden tile, the hint is the first of them as a wrong flag
  - forced guess: at a point where nothing is proven, the hint is a guess at the lowest-chance hidden tile, with that chance
  - guesses avoid flags: flagging that tile moves the guess to the next-lowest hidden tile
  - the centre on a board not started; nothing on a won or lost board
  - soundness: over 1,000 seeded 9,9,10 games, played by following the hint and also flagging a random hidden tile every fifth move, no safe hint reveals a mine and every wrong-flag hint is a tile without a mine

## 3. App

- [x] 3.1 Make `mineswept-solver` an ordinary dependency (`dev = []`); add `crates/app/src/hint.rs` (the `Hints` resource, `hint_on_key`, `clear_on_action`, `reset_on_new_board`, the frame entity and colours) and the HUD's `Hints N` counter and hint line; add the `key:h` script step; with unit tests for the hint text (`safe`, `wrong flag`, guess percentages including `<1%` and rounding) and for parsing `key:h`
- [x] 3.2 Verify with scripted developer runs on 9,9,10:
  - `key:h hud` on a new board shows the centre hint
  - after a first reveal, `key:h hud shot:...` shows the frame and `hint: safe`
  - an action then `hud` clears the hint
  - pressing `key:h` twice counts one hint
  - `key:r hud` resets the count

  Then build the web version with `scripts/build-web.sh`, and record its wasm size next to `develop`'s.
  - Seed 42, `key:h hud L4,4 hud key:h hud shot:… key:h hud f8,8 hud key:h key:h hud key:r hud`. The HUD read, in turn:
    - `Hints 1` with `hint: safe` (the centre);
    - no hint after the reveal;
    - `Hints 2` with `hint: safe`, unchanged by a second H;
    - no hint after the flag;
    - `Hints 3` after a double H;
    - `Hints 0` on the new board.
  - Seed 132, `L4,4 key:h hud f3,2 key:h hud dump`: `hint: guess, 4% mine` at (3,2). After flagging that tile, `hint: guess, 6% mine` points at another tile.
  - Screenshots from this environment come out black, the same as in earlier sessions, so the frame colours are checked by the user in task 4.2.
  - Web wasm: 28,556,156 bytes (7,083,038 gzipped), against `develop`'s 28,465,037 (7,053,881): 91,119 bytes more, or 0.3% (29,157 more gzipped).

## 4. Docs and hosted verification

- [x] 4.1 Update the README: H in the Playing section with the hint order and colours, and `key:h` in the script steps; verify the commands shown run as documented
- [x] 4.2 Push `feature/hints` and open a pull request into `develop`; verify all three CI jobs pass and the warm run stays under 5 minutes; ask the user to try H in the web build (PR #7: fmt, clippy 30s; test 59s; web build 44s. The user checked H in the web build: frames, colours and HUD text are right.)

## Workflow follow-up

- Implement on `feature/hints` from `develop`, and merge into `develop` through the pull request from task 4.2.
- Archive this change after the merge, syncing the new `hints` spec, the `board-view` requirement and the `dev-tools` change.
