//! Engine-free game rules for Mineswept.
//!
//! This crate must never depend on a game engine: frontends drive it through
//! [`Action`]s, render the [`GameEvent`]s that [`Board::apply`] returns, and
//! read only what [`Board::view`] exposes.
//!
//! A game is fully reproducible from its [`BoardConfig`], its seed and the
//! list of actions played.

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
