//! Startup settings and seeds.

use bevy::prelude::*;
use bevy::window::PresentMode;
use mineswept_core::BoardConfig;

/// The v0.1 board: 9x9 with 10 mines.
pub const DEFAULT_BOARD: BoardConfig = BoardConfig::new(9, 9, 10);

/// Used only if the platform cannot provide randomness.
const FALLBACK_SEED: u64 = 0x5EED_5EED_5EED_5EED;

/// Settings fixed at startup. Player builds always use the defaults; developer
/// builds may override them (see `dev`).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Size and mine count of every board.
    pub board: BoardConfig,
    /// Seed of the first board; later boards always get a fresh seed.
    pub first_seed: u64,
    /// How frames are presented to the window.
    pub present_mode: PresentMode,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            board: DEFAULT_BOARD,
            first_seed: fresh_seed(),
            present_mode: PresentMode::AutoVsync,
        }
    }
}

/// A new random seed from OS randomness (the browser's crypto API on the
/// web). `SystemTime::now()` is not an option: it panics on
/// `wasm32-unknown-unknown`.
pub fn fresh_seed() -> u64 {
    getrandom::u64().unwrap_or_else(|error| {
        warn!("no randomness available ({error}); using a fixed seed");
        FALLBACK_SEED
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_board_is_valid() {
        assert_eq!(DEFAULT_BOARD.validate(), Ok(()));
        assert_eq!(
            (
                DEFAULT_BOARD.width,
                DEFAULT_BOARD.height,
                DEFAULT_BOARD.mines
            ),
            (9, 9, 10)
        );
    }

    #[test]
    fn fresh_seeds_differ() {
        assert_ne!(fresh_seed(), fresh_seed());
    }

    #[test]
    fn default_settings_use_vsync_and_default_board() {
        let settings = Settings::default();
        assert_eq!(settings.board, DEFAULT_BOARD);
        assert_eq!(settings.present_mode, PresentMode::AutoVsync);
    }
}
