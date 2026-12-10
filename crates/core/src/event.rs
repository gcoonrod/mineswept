//! The action-in, events-out interface every frontend plays through.

use std::error::Error;
use std::fmt;

use crate::Pos;

/// Something the player does to a board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    /// Uncover a hidden, unflagged tile. The first reveal of a board also
    /// places the mines, never under the revealed tile.
    Reveal(Pos),
    /// Place a flag on a hidden tile, or remove the flag from a flagged tile.
    ToggleFlag(Pos),
    /// On a revealed number tile whose flagged neighbours equal its number,
    /// reveal every other hidden neighbour.
    Chord(Pos),
}

/// Something that happened on a board as the result of an [`Action`].
///
/// [`Board::apply`](crate::Board::apply) returns events in the order they
/// happened, so a frontend can play them back as a sequence. New variants
/// will be added as the game grows, so match with a wildcard arm.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    /// A safe tile was uncovered and shows `value` neighbouring mines.
    TileRevealed {
        /// The uncovered tile.
        pos: Pos,
        /// The number of mines among its neighbours, 0 to 8.
        value: u8,
    },
    /// A flag was placed (`flagged: true`) or removed (`flagged: false`).
    FlagChanged {
        /// The tile whose flag changed.
        pos: Pos,
        /// Whether the tile is flagged now.
        flagged: bool,
    },
    /// The player uncovered a mine. On an ordinary board it is followed by
    /// [`GameEvent::GameLost`]; on a board that survives mine hits
    /// ([`MineHits::Survive`](crate::MineHits::Survive)) play goes on.
    MineHit {
        /// The mine that was uncovered.
        pos: Pos,
    },
    /// Every safe tile is uncovered; the board is won.
    GameWon,
    /// The board is lost.
    GameLost {
        /// Every mine on the board, in row-major order.
        mines: Vec<Pos>,
        /// Every flag placed on a safe tile, in row-major order.
        wrong_flags: Vec<Pos>,
    },
}

/// Why an [`Action`] was refused. A refused action never changes the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    /// The position is outside the board.
    OutOfBounds(Pos),
    /// The tile is already uncovered, so it cannot be revealed or flagged.
    AlreadyRevealed(Pos),
    /// The tile is flagged; remove the flag before revealing it.
    Flagged(Pos),
    /// Only an uncovered number tile can be chorded.
    NotRevealed(Pos),
    /// The tile's number differs from its count of flagged neighbours.
    ChordMismatch {
        /// The chorded tile.
        pos: Pos,
        /// The number the tile shows.
        number: u8,
        /// How many of its neighbours are flagged.
        flags: u8,
    },
    /// The board is already won or lost.
    GameOver,
}

impl fmt::Display for Rejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds(pos) => write!(f, "{pos} is outside the board"),
            Self::AlreadyRevealed(pos) => write!(f, "{pos} is already revealed"),
            Self::Flagged(pos) => write!(f, "{pos} is flagged"),
            Self::NotRevealed(pos) => write!(f, "{pos} is not a revealed number tile"),
            Self::ChordMismatch { pos, number, flags } => {
                write!(f, "{pos} shows {number} but has {flags} flagged neighbours")
            }
            Self::GameOver => write!(f, "the game is over"),
        }
    }
}

impl Error for Rejection {}
