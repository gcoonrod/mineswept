//! Developer tools, compiled only with the `dev` feature. Every `MINESWEPT_*`
//! environment variable is read here, so player builds ignore them all.
//!
//! - `MINESWEPT_SEED=N`: seed of the first board
//! - `MINESWEPT_BOARD=W,H,M`: size and mine count of every board
//! - `MINESWEPT_PRESENT=vsync|novsync|fifo|immediate|mailbox`: frame presentation
//! - `MINESWEPT_FPS_CAP=N`: frame-rate cap when vsync is off (default 120)
//! - `MINESWEPT_NO_GUESS=1`: every board is swapped, at its first reveal,
//!   for one that can be won without guessing (see [`no_guess`])
//! - `MINESWEPT_DIAG=1`: frame-rate, focus and click-latency logging
//! - `MINESWEPT_SCRIPT="..."`: a scripted run (see [`script`])

mod diag;
#[cfg(not(target_arch = "wasm32"))]
mod limiter;
mod no_guess;
mod script;

use bevy::prelude::*;
use bevy::window::PresentMode;
use mineswept_core::BoardConfig;

use crate::config::{DEFAULT_BOARD, Settings};

/// The developer tools, built from the environment.
pub struct DevPlugin {
    /// Problems found while reading overrides, logged once logging is up.
    warnings: Vec<String>,
    present_mode: PresentMode,
    no_guess: bool,
}

impl DevPlugin {
    /// Reads `MINESWEPT_SEED`, `MINESWEPT_BOARD` and `MINESWEPT_PRESENT` into
    /// `settings`, and `MINESWEPT_NO_GUESS` into the plugin. Invalid values
    /// keep the default and are reported as warnings when the plugin is
    /// added.
    pub fn from_env(settings: &mut Settings) -> Self {
        let mut warnings = Vec::new();
        if let Some(value) = var("MINESWEPT_SEED") {
            match value.trim().parse() {
                Ok(seed) => settings.first_seed = seed,
                Err(_) => warnings.push(format!(
                    "MINESWEPT_SEED={value:?} is not a number; using a random seed"
                )),
            }
        }
        if let Some(value) = var("MINESWEPT_BOARD") {
            match parse_board(&value) {
                Ok(board) => settings.board = board,
                Err(problem) => warnings.push(format!(
                    "MINESWEPT_BOARD={value:?}: {problem}; using {}x{} with {} mines",
                    DEFAULT_BOARD.width, DEFAULT_BOARD.height, DEFAULT_BOARD.mines
                )),
            }
        }
        if let Some(value) = var("MINESWEPT_PRESENT") {
            match parse_present_mode(&value) {
                Some(mode) => settings.present_mode = mode,
                None => warnings.push(format!(
                    "MINESWEPT_PRESENT={value:?} is not one of vsync, novsync, fifo, immediate, mailbox; using vsync"
                )),
            }
        }
        let mut no_guess = false;
        if let Some(value) = var("MINESWEPT_NO_GUESS") {
            match parse_switch(&value) {
                Some(on) => no_guess = on,
                None => warnings.push(format!(
                    "MINESWEPT_NO_GUESS={value:?} is not 1 or 0; boards are ordinary"
                )),
            }
        }
        Self {
            warnings,
            present_mode: settings.present_mode,
            no_guess,
        }
    }
}

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        for warning in &self.warnings {
            warn!("{warning}");
        }
        diag::plugin(app);
        #[cfg(not(target_arch = "wasm32"))]
        limiter::plugin(app, self.present_mode);
        script::plugin(app);
        if self.no_guess {
            no_guess::plugin(app);
        }
    }
}

/// An environment variable, if set and valid Unicode.
fn var(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// Parses `width,height,mines` into a valid board configuration.
fn parse_board(value: &str) -> Result<BoardConfig, String> {
    let parts: Vec<&str> = value.split(',').map(str::trim).collect();
    let [width, height, mines] = parts[..] else {
        return Err("expected width,height,mines".into());
    };
    let number = |text: &str| format!("{text:?} is not a valid number");
    let config = BoardConfig::new(
        width.parse().map_err(|_| number(width))?,
        height.parse().map_err(|_| number(height))?,
        mines.parse().map_err(|_| number(mines))?,
    );
    config.validate().map_err(|error| error.to_string())?;
    Ok(config)
}

/// Parses an on/off setting: `1` is on; `0` or empty is off.
fn parse_switch(value: &str) -> Option<bool> {
    match value.trim() {
        "1" => Some(true),
        "0" | "" => Some(false),
        _ => None,
    }
}

/// Parses a `MINESWEPT_PRESENT` value.
fn parse_present_mode(value: &str) -> Option<PresentMode> {
    match value.trim() {
        "vsync" => Some(PresentMode::AutoVsync),
        "novsync" => Some(PresentMode::AutoNoVsync),
        "fifo" => Some(PresentMode::Fifo),
        "immediate" => Some(PresentMode::Immediate),
        "mailbox" => Some(PresentMode::Mailbox),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_board() {
        assert_eq!(parse_board("3,3,8"), Ok(BoardConfig::new(3, 3, 8)));
        assert_eq!(
            parse_board(" 16, 16 ,40 "),
            Ok(BoardConfig::new(16, 16, 40))
        );
    }

    #[test]
    fn malformed_board() {
        for value in ["", "9,9", "9,9,10,1", "a,9,10", "9,9,-1", "9;9;10"] {
            assert!(parse_board(value).is_err(), "{value:?} accepted");
        }
    }

    #[test]
    fn invalid_board() {
        // Parses, but has too many mines for its size.
        let error = parse_board("1,1,5").unwrap_err();
        assert!(!error.contains("number"), "{error}");
    }

    #[test]
    fn switches() {
        assert_eq!(parse_switch("1"), Some(true));
        assert_eq!(parse_switch(" 1 "), Some(true));
        assert_eq!(parse_switch("0"), Some(false));
        assert_eq!(parse_switch(""), Some(false));
        for value in ["yes", "true", "2", "on"] {
            assert_eq!(parse_switch(value), None, "{value:?}");
        }
    }

    #[test]
    fn present_modes() {
        assert_eq!(parse_present_mode("vsync"), Some(PresentMode::AutoVsync));
        assert_eq!(
            parse_present_mode("novsync"),
            Some(PresentMode::AutoNoVsync)
        );
        assert_eq!(parse_present_mode("fifo"), Some(PresentMode::Fifo));
        assert_eq!(
            parse_present_mode("immediate"),
            Some(PresentMode::Immediate)
        );
        assert_eq!(parse_present_mode("mailbox"), Some(PresentMode::Mailbox));
        assert_eq!(parse_present_mode("fast"), None);
    }
}
