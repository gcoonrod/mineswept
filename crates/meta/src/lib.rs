//! Meta-progression for Mineswept: what a player keeps across runs.
//!
//! A run's events are folded by a [`Tally`] into a [`RunSummary`]: the
//! ladder level it was played at, how it ended, the deepest floor reached,
//! the elites cleared and puzzles solved on the way, and the relics and gold
//! held at the end. A [`Profile`] adds summaries up into records: totals
//! over every run, and runs, wins and the best floor for each ladder level.
//!
//! Recording a run also earns [`Milestone`]s, which unlock content for good.
//! A new profile has only the fresh content ([`FRESH_RELICS`],
//! [`FRESH_EVENTS`] and the Standard loadout). A win at a ladder level opens
//! the next ([`Profile::levels_unlocked`]); [`Profile::setup`] gives the run
//! setup the profile allows, for a loadout and a level.
//!
//! A profile is saved as a short, versioned text file
//! ([`Profile::to_text`], [`Profile::from_text`]):
//!
//! ```text
//! mineswept-profile 2
//! runs 12
//! wins 3
//! elites 15
//! puzzles 7
//! level 0 runs 12 wins 3 best 6
//! milestone floor-3
//! milestone floor-5
//! milestone three-puzzles
//! milestone win
//! ```
//!
//! Reading is strict: a damaged file is reported with its line, never read
//! as something else, and a file from a newer version is reported as such
//! ([`ProfileErrorKind::NewerVersion`]) so it is never overwritten.
//!
//! Like `mineswept-run`, this crate holds rules only: it has no engine, and
//! it reads and writes text, never files. Where a profile is stored, and
//! when a run is recorded, is up to the app.

mod format;
mod profile;
mod summary;
mod unlocks;

pub use format::{FORMAT_VERSION, ProfileError, ProfileErrorKind};
pub use profile::{LevelRecord, Locked, Profile};
pub use summary::{Ending, RunSummary, Tally};
pub use unlocks::{
    ELITES_IN_A_RUN, FLOOR_MILESTONES, FRESH_EVENTS, FRESH_RELICS, HOARD_GOLD, Milestone,
    PUZZLES_SOLVED, RELICS_IN_A_RUN, Unlock,
};
