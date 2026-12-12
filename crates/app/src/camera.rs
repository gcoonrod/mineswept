//! The camera, and fitting a rectangle of the world into the window.
//!
//! Views say what must be visible by setting [`FitArea`]; the camera then
//! zooms out just enough to show it below the HUD, and never zooms in past
//! full size.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// Logical pixels kept free at the top of the window for the HUD: up to
/// three lines of 18-pixel text (the run line, the relics line, and a hint
/// or where to go next) below a 12-pixel inset.
pub const HUD_SPACE: f32 = 88.0;
/// Logical pixels kept free at the left, right and bottom.
pub const MARGIN: f32 = 16.0;

/// The world rectangle the camera must show.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct FitArea(pub Rect);

impl Default for FitArea {
    fn default() -> Self {
        Self(Rect::from_center_size(Vec2::ZERO, Vec2::ONE))
    }
}

/// How the camera shows a [`FitArea`]: world units per logical pixel, and
/// the world point at the window's centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    pub scale: f32,
    pub centre: Vec2,
}

/// Fits `area` into a window of logical size `window`, below the HUD.
pub fn fit(area: Rect, window: Vec2) -> Fit {
    let free = (window - Vec2::new(2.0 * MARGIN, HUD_SPACE + MARGIN)).max(Vec2::ONE);
    let needed = area.size() / free;
    let scale = needed.x.max(needed.y).max(1.0);
    // The free space's centre is this far below the window's centre.
    let below = (HUD_SPACE - MARGIN) / 2.0;
    Fit {
        scale,
        centre: area.center() + Vec2::new(0.0, below * scale),
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<FitArea>()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_systems(Update, fit_camera.after(crate::start_new_game));
}

/// Applies [`fit`] every frame, writing only when the result changes, so
/// window resizes, scale-factor changes and new boards are all covered.
fn fit_camera(
    area: Res<FitArea>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&mut Projection, &mut Transform), With<Camera2d>>,
) {
    let size = window.size();
    if size.x <= 0.0 || size.y <= 0.0 {
        return; // minimised
    }
    let Fit { scale, centre } = fit(area.0, size);
    let (mut projection, mut transform) = camera.into_inner();
    // Exact comparison on purpose: write only when the fit really changed,
    // so change detection stays quiet on still frames.
    if let Projection::Orthographic(ortho) = projection.as_ref()
        && ortho.scale.to_bits() != scale.to_bits()
        && let Projection::Orthographic(ortho) = projection.as_mut()
    {
        ortho.scale = scale;
    }
    if transform.translation.truncate() != centre {
        transform.translation = centre.extend(transform.translation.z);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{GAP, TILE_SIZE};

    /// The world rectangle of a `width` by `height` board.
    fn board(width: u16, height: u16) -> Rect {
        let step = TILE_SIZE + GAP;
        let size = Vec2::new(f32::from(width), f32::from(height)) * step - GAP;
        Rect::from_center_size(Vec2::ZERO, size)
    }

    /// Where a world point lands on screen, in logical pixels from the
    /// window's top-left corner.
    fn on_screen(point: Vec2, fit: Fit, window: Vec2) -> Vec2 {
        let offset = (point - fit.centre) / fit.scale;
        Vec2::new(window.x / 2.0 + offset.x, window.y / 2.0 - offset.y)
    }

    /// Asserts every corner of `area` is inside the free space.
    fn assert_inside(area: Rect, window: Vec2) {
        let fit = fit(area, window);
        let epsilon = 1e-3;
        for corner in [
            area.min,
            area.max,
            area.min.with_y(area.max.y),
            area.max.with_y(area.min.y),
        ] {
            let screen = on_screen(corner, fit, window);
            assert!(screen.x >= MARGIN - epsilon, "{corner} at {screen}");
            assert!(
                screen.x <= window.x - MARGIN + epsilon,
                "{corner} at {screen}"
            );
            assert!(screen.y >= HUD_SPACE - epsilon, "{corner} at {screen}");
            assert!(
                screen.y <= window.y - MARGIN + epsilon,
                "{corner} at {screen}"
            );
        }
    }

    const START: Vec2 = Vec2::new(1280.0, 800.0);

    #[test]
    fn small_board_at_full_size() {
        let area = board(9, 9);
        assert_eq!(area.size(), Vec2::splat(384.0));
        let fit = fit(area, START);
        assert_eq!(fit.scale, 1.0);
        assert_inside(area, START);
        // Centred in the free space below the HUD.
        let top = on_screen(Vec2::new(0.0, area.max.y), fit, START).y;
        let bottom = on_screen(Vec2::new(0.0, area.min.y), fit, START).y;
        assert!((top - HUD_SPACE - (START.y - MARGIN - bottom)).abs() < 1e-3);
    }

    #[test]
    fn expert_board_fits() {
        let area = board(30, 16);
        let wide = fit(area, START);
        assert!(
            (wide.scale - 1287.0 / 1248.0).abs() < 1e-5,
            "{}",
            wide.scale
        );
        assert_inside(area, START);

        let small = Vec2::new(460.0, 540.0);
        let narrow = fit(area, small);
        assert!(
            (narrow.scale - 1287.0 / 428.0).abs() < 1e-5,
            "{}",
            narrow.scale
        );
        assert_inside(area, small);
    }

    #[test]
    fn never_zooms_in() {
        let fit = fit(board(2, 2), Vec2::new(4000.0, 3000.0));
        assert_eq!(fit.scale, 1.0);
    }

    #[test]
    fn tiny_window() {
        let fit = fit(board(9, 9), Vec2::new(10.0, 10.0));
        assert!(fit.scale.is_finite() && fit.scale >= 1.0);
        assert!(fit.centre.is_finite());
    }
}
