# Proposal

## Why

This card belongs to milestone **v0.3 (dungeon + fogged map)**. It is a bug found while testing no-guess boards in v0.2.

The window opens at 460 by 540 pixels and is sized for the 9×9 board. Tiles are drawn at a fixed size: 40 pixels plus a 3-pixel gap, so 43 pixels per tile. Larger boards don't fit:

| Board | Width × height |
|---|---|
| 9×9 | 387 × 387 |
| 16×16 | 688 × 688 |
| 30×16 | 1290 × 688 |

On a 16×16 or 30×16 board, the outer tiles are off-screen. Players can't see or click them, and scripted clicks such as `R0,0` miss.

Today only developer builds reach these sizes, through `MINESWEPT_BOARD`. The v0.3 dungeon will have boards of several sizes, so the view must fit any board before then.

## What Changes

- **The camera fits the board.** When a board is spawned and when the window is resized, the camera zooms so the whole board shows, with room for the HUD above it. Small boards keep their current size and are never zoomed past 1×.
- **Clicks follow the zoom.** Picking and the script's pointer steps go through the camera, so they keep landing on the right tile at any zoom.
- **Verification:** scripted runs on 9,9,10, 16,16,40 and 30,16,99, with `L` clicks on all four corner tiles.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `board-view`: a requirement that the whole board is visible and clickable at any supported board size and window size.

## Impact

- `crates/app` only (the view and its camera). The game rules are unchanged.
- No new dependencies.

## Status

Backlog card. Its specs, design and tasks will be written when the card is picked up.
