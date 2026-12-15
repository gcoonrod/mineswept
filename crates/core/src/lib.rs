//! Engine-free game rules for Mineswept.
//!
//! This crate must never depend on a game engine: frontends drive it through
//! [`Action`]s, render the [`GameEvent`]s that [`Board::apply`] returns, and
//! read only what [`Board::view`] exposes.
//!
//! A game is fully reproducible from its [`BoardConfig`], its seed, whether
//! it is a boss board, and the list of actions played.
//!
//! A boss board ([`Board::with_boss`]) has the same mines as the ordinary
//! board with the same seed, one of them the boss mine, which counts 2 in the
//! numbers. Once every safe tile is revealed it waits for the boss mark
//! ([`BoardStatus::AwaitingMark`], [`Action::MarkBoss`]): right wins the
//! board, wrong loses it, and so does revealing the boss mine.

#![forbid(unsafe_code)]

mod board;
mod config;
mod event;
mod pos;
mod rng;
mod view;

pub use board::{Board, BoardStatus, GameOver, MineHits};
pub use config::{BoardConfig, ConfigError};
pub use event::{Action, GameEvent, Rejection};
pub use pos::Pos;
pub use rng::GameRng;
pub use view::{BoardView, TileView};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod boss_tests;
