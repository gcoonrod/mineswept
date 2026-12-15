//! The solver's recommended move.

use mineswept_core::{BoardStatus, Pos};

use crate::{Analysis, Knowledge};

/// A tile to uncover, or on a boss board waiting for the mark, the tile to
/// mark as the boss; and whether doing so is a guess.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Recommendation {
    /// The tile to uncover, or to mark.
    pub pos: Pos,
    /// `true` when the tile is not proven safe, or, for a mark, not proven
    /// to be the boss.
    pub guess: bool,
    /// `true` for the boss mark ([`Action::MarkBoss`](mineswept_core::Action::MarkBoss)):
    /// only on a boss board waiting for it.
    pub mark: bool,
}

impl Analysis {
    /// The tile to uncover next:
    /// - on a board not started, the central tile, since the first reveal
    ///   is always safe;
    /// - on a boss board waiting for the mark, the tile most likely to be the
    ///   boss, the first in row-major order on a tie, to mark;
    /// - otherwise the first proven-safe tile in row-major order;
    /// - otherwise the covered tile with the lowest chance of a mine, the
    ///   first in row-major order on a tie, as a guess.
    ///
    /// A won or lost board gets `None`.
    ///
    /// ```
    /// use mineswept_core::{Action, Board, BoardConfig, BoardStatus, Pos};
    /// use mineswept_solver::analyse;
    ///
    /// let mut board = Board::new(BoardConfig::new(9, 9, 10), 3).unwrap();
    /// // The first move is the centre, and isn't a guess.
    /// let first = analyse(board.view()).recommend().unwrap();
    /// assert_eq!((first.pos, first.guess), (Pos::new(4, 4), false));
    ///
    /// // Play recommended moves until the board is finished.
    /// while let Some(next) = analyse(board.view()).recommend() {
    ///     board.apply(Action::Reveal(next.pos)).unwrap();
    /// }
    /// assert!(matches!(board.status(), BoardStatus::Won | BoardStatus::Lost));
    /// ```
    #[must_use]
    pub fn recommend(&self) -> Option<Recommendation> {
        match self.status {
            BoardStatus::NotStarted => {
                return Some(Recommendation {
                    pos: Pos::new(self.width / 2, self.height / 2),
                    guess: false,
                    mark: false,
                });
            }
            BoardStatus::Won | BoardStatus::Lost => return None,
            BoardStatus::AwaitingMark => return self.recommend_mark(),
            BoardStatus::InProgress => {}
        }
        if let Some(pos) = self.safe_tiles().next() {
            return Some(Recommendation {
                pos,
                guess: false,
                mark: false,
            });
        }
        let mut best: Option<(usize, f64)> = None;
        for (index, tile) in self.tiles.iter().enumerate() {
            if let Some(Knowledge::Chance(chance)) = *tile
                && best.is_none_or(|(_, lowest)| chance < lowest)
            {
                best = Some((index, chance));
            }
        }
        // Only proven mines left would mean an inconsistent view; uncover
        // the first covered tile rather than recommend nothing.
        let index = best
            .map(|(index, _)| index)
            .or_else(|| self.tiles.iter().position(Option::is_some))?;
        Some(Recommendation {
            pos: self.pos(index),
            guess: true,
            mark: false,
        })
    }

    /// The boss mark: the proven boss, or else the likeliest tile, as a
    /// guess.
    fn recommend_mark(&self) -> Option<Recommendation> {
        if let Some(pos) = self.boss() {
            return Some(Recommendation {
                pos,
                guess: false,
                mark: true,
            });
        }
        let mut best: Option<(usize, f64)> = None;
        for (index, chance) in self.boss.iter().enumerate() {
            if let Some(chance) = *chance
                && best.is_none_or(|(_, highest)| chance > highest)
            {
                best = Some((index, chance));
            }
        }
        best.map(|(index, _)| Recommendation {
            pos: self.pos(index),
            guess: true,
            mark: true,
        })
    }
}
