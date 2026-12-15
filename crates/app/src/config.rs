//! Startup settings and seeds.

use bevy::prelude::*;
use bevy::window::PresentMode;
use mineswept_core::BoardConfig;
use mineswept_run::RunSetup;

/// Used only if the platform cannot provide randomness.
const FALLBACK_SEED: u64 = 0x5EED_5EED_5EED_5EED;

/// Settings fixed at startup. Player builds always use the defaults; developer
/// builds may override them (see `dev`).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Single boards of this size instead of runs: a developer option.
    pub single_board: Option<BoardConfig>,
    /// Seed of the first run (or board); later ones always get a fresh seed.
    pub first_seed: u64,
    /// How frames are presented to the window.
    pub present_mode: PresentMode,
    /// The setup of runs started without the profile screen: by developer
    /// overrides.
    pub setup: RunSetup,
    /// Whether runs start at once with `setup`, skipping the profile screen
    /// and unrecorded: a developer option.
    pub skip_screen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            single_board: None,
            first_seed: fresh_seed(),
            present_mode: PresentMode::AutoVsync,
            setup: RunSetup::DEFAULT,
            skip_screen: false,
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
    fn fresh_seeds_differ() {
        assert_ne!(fresh_seed(), fresh_seed());
    }

    #[test]
    fn default_settings_use_vsync_and_runs() {
        let settings = Settings::default();
        assert_eq!(settings.single_board, None);
        assert_eq!(settings.present_mode, PresentMode::AutoVsync);
        assert_eq!(settings.setup, RunSetup::DEFAULT);
    }
}
