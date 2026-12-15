//! Developer tools, compiled only with the `dev` feature. Every `MINESWEPT_*`
//! environment variable is read here, so player builds ignore them all.
//!
//! - `MINESWEPT_SEED=N`: seed of the first run (or single board)
//! - `MINESWEPT_BOARD=W,H,M`: play single boards of this size instead of runs
//! - `MINESWEPT_LOADOUT=standard|scout|hoarder`: every run starts with this
//!   loadout, with every relic and event
//! - `MINESWEPT_LEVEL=0..5`: every run is played at this ladder level
//! - `MINESWEPT_PROFILE=PATH`: read and save the profile at PATH instead of
//!   the player's
//!
//! `MINESWEPT_LOADOUT`, `MINESWEPT_LEVEL` and `MINESWEPT_SCRIPT` skip the
//! profile screen: every run, restarts included, starts at once with the
//! overrides' setup, and isn't recorded in the profile (a run at a level the
//! profile hasn't opened would make the saved file unreadable). A scripted
//! run without `MINESWEPT_PROFILE` plays a fresh profile that is never saved.
//!
//! - `MINESWEPT_PRESENT=vsync|novsync|fifo|immediate|mailbox`: frame presentation
//! - `MINESWEPT_FPS_CAP=N`: frame-rate cap when vsync is off (default 120)
//! - `MINESWEPT_NO_GUESS=1`: with single boards, every board is swapped, at
//!   its first reveal, for one that can be won without guessing (see
//!   [`no_guess`]); runs ignore it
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
use mineswept_run::{Loadout, MAX_LEVEL, RunSetup};

use crate::config::Settings;
use crate::saving::Store;

/// The developer tools, built from the environment.
pub struct DevPlugin {
    /// Problems found while reading overrides, logged once logging is up.
    warnings: Vec<String>,
    present_mode: PresentMode,
    no_guess: bool,
}

impl DevPlugin {
    /// Reads `MINESWEPT_SEED`, `MINESWEPT_BOARD`, `MINESWEPT_LOADOUT`,
    /// `MINESWEPT_LEVEL` and `MINESWEPT_PRESENT` into
    /// `settings`, and `MINESWEPT_NO_GUESS` into the plugin. Invalid values
    /// keep the default (an invalid board keeps runs) and are reported as
    /// warnings when the plugin is added; so is the no-guess setting in a
    /// run, which is ignored.
    pub fn from_env(settings: &mut Settings, store: &mut Store) -> Self {
        Self::from_vars(settings, store, var)
    }

    /// [`Self::from_env`], reading variables through `var`.
    fn from_vars(
        settings: &mut Settings,
        store: &mut Store,
        var: impl Fn(&str) -> Option<String>,
    ) -> Self {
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
                Ok(board) => settings.single_board = Some(board),
                Err(problem) => warnings.push(format!(
                    "MINESWEPT_BOARD={value:?}: {problem}; playing a run"
                )),
            }
        }
        if let Some(value) = var("MINESWEPT_LOADOUT") {
            match parse_loadout(&value) {
                Some(loadout) => settings.setup = RunSetup::with_loadout(loadout),
                None => warnings.push(format!(
                    "MINESWEPT_LOADOUT={value:?} is not one of standard, scout, hoarder; using standard"
                )),
            }
        }
        if let Some(value) = var("MINESWEPT_LEVEL") {
            match parse_level(&value) {
                Some(level) => settings.setup.level = level,
                None => warnings.push(format!(
                    "MINESWEPT_LEVEL={value:?} is not a level from 0 to {MAX_LEVEL}; using level 0"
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
        settings.skip_screen = ["MINESWEPT_LOADOUT", "MINESWEPT_LEVEL", "MINESWEPT_SCRIPT"]
            .into_iter()
            .any(|name| var(name).is_some());
        if let Some(path) = var("MINESWEPT_PROFILE").filter(|path| !path.trim().is_empty()) {
            *store = Store::File(path.into());
        } else if var("MINESWEPT_SCRIPT").is_some() {
            *store = Store::Memory;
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
        if no_guess && settings.single_board.is_none() {
            warnings.push(
                "MINESWEPT_NO_GUESS applies to single boards (MINESWEPT_BOARD) only; \
                 the run's boards are ordinary"
                    .into(),
            );
            no_guess = false;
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

/// Parses a `MINESWEPT_LEVEL` value: a ladder level from 0 to
/// [`MAX_LEVEL`].
fn parse_level(value: &str) -> Option<u8> {
    value
        .trim()
        .parse()
        .ok()
        .filter(|&level| level <= MAX_LEVEL)
}

/// Parses a `MINESWEPT_LOADOUT` value: a loadout's name, in any case.
fn parse_loadout(value: &str) -> Option<Loadout> {
    Loadout::ALL
        .into_iter()
        .find(|loadout| loadout.name().eq_ignore_ascii_case(value.trim()))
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

    /// The settings and plugin from these variables only.
    fn from(vars: &[(&str, &str)]) -> (Settings, DevPlugin) {
        let (settings, _, plugin) = from_with_store(vars);
        (settings, plugin)
    }

    /// The settings, store and plugin from these variables only.
    fn from_with_store(vars: &[(&str, &str)]) -> (Settings, Store, DevPlugin) {
        let mut settings = Settings::default();
        let mut store = Store::Unavailable("the player's".into());
        let plugin = DevPlugin::from_vars(&mut settings, &mut store, |name| {
            vars.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        });
        (settings, store, plugin)
    }

    #[test]
    fn overrides_skip_the_screen() {
        for name in ["MINESWEPT_LOADOUT", "MINESWEPT_LEVEL", "MINESWEPT_SCRIPT"] {
            assert!(from(&[(name, "x")]).0.skip_screen, "{name}");
        }
        assert!(!from(&[("MINESWEPT_SEED", "4")]).0.skip_screen);
    }

    #[test]
    fn profile_stores() {
        let player = Store::Unavailable("the player's".into());
        assert_eq!(from_with_store(&[]).1, player);
        assert_eq!(
            from_with_store(&[("MINESWEPT_PROFILE", "/tmp/p.txt")]).1,
            Store::File("/tmp/p.txt".into())
        );
        assert_eq!(
            from_with_store(&[("MINESWEPT_SCRIPT", "hud")]).1,
            Store::Memory
        );
        assert_eq!(
            from_with_store(&[("MINESWEPT_SCRIPT", "hud"), ("MINESWEPT_PROFILE", "p.txt")]).1,
            Store::File("p.txt".into())
        );
        assert_eq!(from_with_store(&[("MINESWEPT_LEVEL", "3")]).1, player);
    }

    #[test]
    fn runs_by_default() {
        let (settings, plugin) = from(&[("MINESWEPT_SEED", "42")]);
        assert_eq!((settings.single_board, settings.first_seed), (None, 42));
        assert_eq!(plugin.warnings, Vec::<String>::new());
    }

    #[test]
    fn board_selects_single_boards() {
        let (settings, plugin) = from(&[("MINESWEPT_BOARD", "3,3,8")]);
        assert_eq!(settings.single_board, Some(BoardConfig::new(3, 3, 8)));
        assert_eq!(plugin.warnings, Vec::<String>::new());
    }

    #[test]
    fn invalid_board_keeps_runs() {
        let (settings, plugin) = from(&[("MINESWEPT_BOARD", "1,1,5")]);
        assert_eq!(settings.single_board, None);
        assert!(
            plugin.warnings[0].contains("playing a run"),
            "{:?}",
            plugin.warnings
        );
    }

    #[test]
    fn scout_in_the_app() {
        let (settings, plugin) = from(&[("MINESWEPT_LOADOUT", "scout")]);
        assert_eq!(settings.setup, RunSetup::with_loadout(Loadout::Scout));
        assert_eq!(plugin.warnings, Vec::<String>::new());
        // A run and its restart both start from the setup.
        for seed in [settings.first_seed, 7] {
            let game = crate::game::Game::with_setup(None, settings.setup, seed);
            let run = game.run_view().unwrap();
            assert_eq!(run.relics(), [mineswept_run::Relic::Compass]);
            assert_eq!(run.hint_charges(), 0);
            assert_eq!(run.setup(), settings.setup);
        }
    }

    #[test]
    fn level_in_the_app() {
        let (settings, plugin) =
            from(&[("MINESWEPT_LEVEL", "5"), ("MINESWEPT_LOADOUT", "hoarder")]);
        assert_eq!(
            settings.setup,
            RunSetup::with_loadout(Loadout::Hoarder).at_level(5)
        );
        assert_eq!(plugin.warnings, Vec::<String>::new());
        for seed in [settings.first_seed, 7] {
            let game = crate::game::Game::with_setup(None, settings.setup, seed);
            let run = game.run_view().unwrap();
            assert_eq!((run.health(), run.max_health()), (2, 2));
            assert_eq!(run.setup().level, 5);
        }
    }

    #[test]
    fn bad_level() {
        for value in ["9", "-1", "top"] {
            let (settings, plugin) = from(&[("MINESWEPT_LEVEL", value)]);
            assert_eq!(settings.setup.level, 0);
            assert!(
                plugin.warnings[0].contains(&format!("{value:?}")),
                "{:?}",
                plugin.warnings
            );
        }
        let (settings, _) = from(&[]);
        assert_eq!(settings.setup.level, 0);
    }

    #[test]
    fn unknown_loadout() {
        let (settings, plugin) = from(&[("MINESWEPT_LOADOUT", "knight")]);
        assert_eq!(settings.setup, RunSetup::DEFAULT);
        assert!(
            plugin.warnings[0].contains("\"knight\""),
            "{:?}",
            plugin.warnings
        );
    }

    #[test]
    fn no_guess_needs_single_boards() {
        let (_, plugin) = from(&[("MINESWEPT_NO_GUESS", "1")]);
        assert!(!plugin.no_guess);
        assert!(
            plugin.warnings[0].contains("single boards"),
            "{:?}",
            plugin.warnings
        );
        let (_, plugin) = from(&[("MINESWEPT_NO_GUESS", "1"), ("MINESWEPT_BOARD", "9,9,10")]);
        assert!(plugin.no_guess);
        assert_eq!(plugin.warnings, Vec::<String>::new());
    }
}
