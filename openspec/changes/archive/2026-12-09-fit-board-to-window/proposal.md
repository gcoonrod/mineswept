# Proposal

## Why

This card belongs to milestone **v0.3 (dungeon + fogged map)**. It is a bug found while testing no-guess boards in v0.2.

The window opens at 460 by 540 pixels and is sized for the 9×9 board. The web canvas has the same fixed size. Tiles are drawn at a fixed size: 40 pixels plus a 3-pixel gap, so 43 pixels per tile. Larger boards don't fit:

| Board | Width × height |
|---|---|
| 9×9 | 387 × 387 |
| 16×16 | 688 × 688 |
| 30×16 | 1290 × 688 |

On a 16×16 or 30×16 board, the outer tiles are off-screen. Players can't see or click them, and scripted clicks such as `R0,0` miss.

Zooming out alone isn't enough at the current window size. Fitting a 30×16 board into 460×540 means zooming out 2.93×: 14-pixel tiles with 7.5-pixel numbers, which can't be read. The space has to grow too.

Today only developer builds reach these sizes, through `MINESWEPT_BOARD`. The v0.3 dungeon will have boards of several sizes and a fogged map, so the view must fit any of them first.

## What Changes

- **A larger desktop window.** It opens at 1280×800 instead of 460×540. The 30×16 board then plays at about 1.03× zoom, with 39-pixel tiles; smaller boards stay at full size in the middle.
- **The web canvas fills the browser tab** instead of staying 460×540, and follows the tab when it is resized.
- **The camera fits the board.** When a board is spawned, and whenever the window or tab is resized, the camera zooms out just enough to show the whole board. It never zooms in past 1×, so small boards keep their size.
- **The HUD keeps its own space.** The HUD is drawn in screen pixels. The board is centred on the world origin, and the camera is shifted so the board sits below the HUD at any zoom. This replaces today's fixed 20-unit board offset.
- **The fit is not tied to the board.** The camera fits a rectangle of the world, which the board view provides. The v0.3 dungeon map can provide its own.
- **Clicks need no change.** Picking and the script's pointer steps already go through the camera, so they keep landing on the right tile at any zoom.
- **Verification:**
  - scripted runs on 9,9,10, 16,16,40 and 30,16,99, with `L` clicks on all four corner tiles;
  - a run in a window shrunk below the board's size;
  - the user checks the look on desktop and web, since screenshots from the development environment come out black.

## Out of scope

- **A minimum tile size,** with panning once tiles would shrink below it (about 20 pixels). Today's largest board never gets that small, but v0.3 boards might. That decision is left for when it does.
- **Changing the tile size or the HUD's layout.**

## Risks

- **Text scaled down:** numbers are drawn at full size and then shrunk by the zoom, which may look jagged at strong zoom. At 1280×800 this only happens after the player makes the window small.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `board-view`: the starting window and web canvas sizes, and a requirement that the whole board is visible and clickable at any supported board size and window size.

## Impact

- `crates/app` only: the window settings, the camera and the board's placement. The game rules are unchanged.
- `scripts/build-web.sh`: the page styles that let the canvas fill the tab.
- No new dependencies.
