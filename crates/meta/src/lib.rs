//! Meta-progression for Mineswept: what a player keeps across runs.
//!
//! A run's events are folded by a [`Tally`] into a [`RunSummary`]: the
//! ladder level it was played at, how it ended, the deepest floor reached,
//! and the elites cleared and puzzles solved on the way. A [`Profile`] adds
//! summaries up into records: totals over every run, and runs, wins and the
//! best floor for each ladder level.
//!
//! A profile is saved as a short, versioned text file
//! ([`Profile::to_text`], [`Profile::from_text`]):
//!
//! ```text
//! mineswept-profile 1
//! runs 12
//! wins 3
//! elites 15
//! puzzles 7
//! level 0 runs 12 wins 3 best 6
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

pub use format::{FORMAT_VERSION, ProfileError, ProfileErrorKind};
pub use profile::{LevelRecord, Profile};
pub use summary::{Ending, RunSummary, Tally};
