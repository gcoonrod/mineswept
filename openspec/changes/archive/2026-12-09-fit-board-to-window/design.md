# Design

## Context

**Today:**
- `main.rs` opens a 460×540 window. The web page centres a canvas of that fixed size.
- `view.rs` spawns a plain `Camera2d` once, at 1×: one world unit is one logical pixel.
- `spawn_board` centres the board on the origin, then moves it down 20 world units to leave room for the HUD. Tiles are 40 units apart plus a 3-unit gap.
- The HUD (counters, the hint line and the game-over banner) is `bevy_ui`, laid out in logical screen pixels. It doesn't move or scale with the camera.
- Picking and the script's pointer steps (`world_to_viewport`) go through the camera, so they follow any camera change.

**Bevy 0.20.1 provides:**
- `Window::fit_canvas_to_parent`, which sizes the web canvas to its parent element;
- the camera's `Projection::Orthographic`, whose `scale` sets world units per logical pixel.

**Crates touched:** `crates/app` (window settings, a camera module, the board's placement) and `scripts/build-web.sh` (page styles). `crates/core`, `crates/solver` and `crates/sim` are unchanged, and no game rule moves into Bevy.

## Goals / Non-Goals

**Goals:**
- Every supported board size is fully visible and clickable, at any window size.
- Boards are shown at full size whenever they fit.
- A camera fit that the v0.3 dungeon map can reuse.

**Non-Goals:**
- Panning, or a minimum tile size.
- Sharper text at strong zoom.
- Changing tile sizes or the HUD's layout.

## Decisions

### Fit a rectangle, not the board

- **`FitArea`:** a new `crates/app/src/camera.rs` holds a `FitArea(Rect)` resource, the world rectangle the camera must show.
- **The board sets it:** `spawn_board` sets it to the board's outer edges, which run half a tile beyond the outer tile centres. A later map view sets its own.
- **No more offset:** the board is centred on the origin, and `BOARD_OFFSET_Y` is removed. The HUD's room becomes the camera's job.

*Alternative:* `ScalingMode::AutoMin`. Rejected: it also enlarges small boards and knows nothing about the HUD.

### The fit, as a pure function

```rust
pub struct Fit { pub scale: f32, pub centre: Vec2 }
pub fn fit(area: Rect, window: Vec2) -> Fit
```

**Screen space reserved, in logical pixels:**

| Edge | Reserved | Why |
|---|---|---|
| Top | `HUD_SPACE` = 64 | the counters line and the hint line, from `top: 12` |
| Left, right, bottom | `MARGIN` = 16 each | breathing room |

The free space is `window - (2 × MARGIN, HUD_SPACE + MARGIN)`, with each side clamped to at least 1.

**The fit:**
- `scale = max(1, area.width / free.x, area.height / free.y)`: shrink only, never enlarge.
- The free space's centre sits `(HUD_SPACE - MARGIN) / 2` pixels below the window's centre. So the camera looks at `area.center() + (0, (HUD_SPACE - MARGIN) / 2 × scale)`, which puts the area's centre in the free space's centre.

**Worked cases:**

| Window | Board | Area | Scale |
|---|---|---|---|
| 1280×800 | 9×9 | 384 | 1 |
| 1280×800 | 30×16 | 1287×685 | 1287 / 1248 ≈ 1.03 |
| 460×540 | 30×16 | 1287×685 | 1287 / 428 ≈ 3.0 |

### Apply it every frame, write only on change

- **The system:** `fit_camera` runs in `Update`, after boards are spawned. It reads the primary window's logical size and `FitArea`, computes the fit, and writes the camera's projection scale and translation only when they differ.
- **Why every frame:** checking each frame covers window resizes, browser resizes, scale-factor changes and new boards in one place, for the price of a few float compares.
- **First frame:** the fit runs before the board's first frame is drawn, so no unfitted frame flashes.

### Window and page

- **Desktop:** `resolution: (1280, 800)`.
- **Web:** `fit_canvas_to_parent: true`. The page styles drop the flex centring and give `body` and the canvas the full page (`width: 100%; height: 100%; display: block`), so the canvas follows the tab. The fit centres the board itself.

## Risks / Trade-offs

- **[Text drawn at full size and shrunk looks jagged at strong zoom]** → At 1280×800, expert zoom is about 1.03×. Strong zoom only comes from a shrunk window. Accepted for now; a fix such as scaling font sizes with the zoom is left for a later card.
- **[A HUD reserve that doesn't match the HUD's real height]** → The reserve is a constant taken from the HUD's layout. Scripted screenshots can't check it here, since they come out black, so the user checks the look on desktop and web.
- **[A window can't be resized from a script]** → The fit is a pure function with unit tests for small, large and shrunk windows. The resize behaviour itself is checked by hand.

## Migration Plan

None: window and view only.
