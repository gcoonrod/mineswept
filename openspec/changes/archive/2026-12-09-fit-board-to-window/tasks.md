# Tasks

## 1. Setup

- [x] 1.1 Branch `feature/fit-board-to-window` from `develop`, and verify `scripts/ci.sh` passes before any change

## 2. Fit

- [x] 2.1 Add `crates/app/src/camera.rs` with `FitArea`, `Fit`, the pure `fit` function and the `fit_camera` system. Unit tests:
  - a 9×9 board at 1280×800 fits at scale 1, centred in the free space below the HUD;
  - a 30×16 board at 1280×800 fits at about 1.03, and at 460×540 at about 3.0, with all four outer edges inside the free space;
  - scale never drops below 1, even with a tiny board in a huge window;
  - a window smaller than the reserved space doesn't divide by zero.
- [x] 2.2 Centre the board on the origin and set `FitArea` from `spawn_board`; remove `BOARD_OFFSET_Y`; open the window at 1280×800 with `fit_canvas_to_parent`; make the web page fill the tab in `scripts/build-web.sh`

## 3. Verification and docs

- [x] 3.1 Verify with scripted developer runs, each left-clicking all four corner tiles and then `dump`, that every corner tile responds:
  - `MINESWEPT_BOARD=9,9,10`
  - `MINESWEPT_BOARD=16,16,40`
  - `MINESWEPT_BOARD=30,16,99`

  Also run one with `key:h` and `hud`, to check that hints still frame the right tile, and build the web version with `scripts/build-web.sh`.

  Results:
  - **Right clicks** (`R` on each corner, the clicks that missed before): all four corners flagged on all three sizes.
  - **Left clicks:** all four corners revealed on 9×9 (seed 1), 16×16 (seed 2) and 30×16 (seed 4). On the other seeds a corner held a mine: the click reached its tile and ended the game.
  - **Hint:** 30×16 seed 3, `L15,8 key:h hud` gives `Hints 1` and `hint: safe`. The frame's position can't be seen here, because screenshots come out black.
  - **Web build:** succeeds, and the page fills the tab.
- [x] 3.2 Update the README with the window size and the fit, and verify the commands shown still run as documented

## 4. Hosted verification

- [x] 4.1 Push `feature/fit-board-to-window` and open a pull request into `develop`; verify all three CI jobs pass. Ask the user to check: (PR #8: fmt, clippy 36s; test 1m1s; web build 48s. The user checked expert boards and resizing on desktop, and the page fill on the web: all right.)
  - on desktop: expert boards, and shrinking and enlarging the window;
  - on the web: the page is filled, and resizing the tab works.

## Workflow follow-up

- Implement on `feature/fit-board-to-window` from `develop`, and merge into `develop` through the pull request from task 4.1.
- Archive this change after the merge, syncing the `board-view` changes.
