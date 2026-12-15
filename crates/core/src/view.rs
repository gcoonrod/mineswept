//! The player's view of a board.

use crate::board::{Board, Cover, GameOver};
use crate::{BoardStatus, Pos};

/// What the player sees on one tile.
///
/// During play a hidden mine and a hidden safe tile both read as
/// [`TileView::Hidden`]. Once the game ends, [`BoardView::game_over`] lists
/// every mine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TileView {
    /// Not uncovered and not flagged.
    Hidden,
    /// Not uncovered and flagged.
    Flagged,
    /// An uncovered safe tile showing its count of neighbouring mines.
    Revealed(u8),
    /// An uncovered mine: the one that lost the game or, on a board that
    /// survives mine hits, any mine revealed so far.
    Detonated,
}

/// A read-only view of a board that exposes only what the player may see.
#[derive(Debug, Clone, Copy)]
pub struct BoardView<'a> {
    board: &'a Board,
}

impl<'a> BoardView<'a> {
    pub(crate) const fn new(board: &'a Board) -> Self {
        Self { board }
    }

    /// Number of columns.
    #[must_use]
    pub const fn width(&self) -> u16 {
        self.board.config().width
    }

    /// Number of rows.
    #[must_use]
    pub const fn height(&self) -> u16 {
        self.board.config().height
    }

    /// Whether this is a boss board, whose boss mine counts 2 in the
    /// numbers. Which mine is the boss stays hidden until the board ends
    /// ([`GameOver::boss`]).
    #[must_use]
    pub const fn is_boss_board(&self) -> bool {
        self.board.is_boss_board()
    }

    /// Number of mines on the board, the boss mine included.
    #[must_use]
    pub const fn mine_count(&self) -> u32 {
        self.board.config().mines
    }

    /// Number of flags currently placed, correct or not.
    #[must_use]
    pub const fn flags_placed(&self) -> u32 {
        self.board.flags_placed()
    }

    /// Where the board is in its lifecycle.
    #[must_use]
    pub const fn status(&self) -> BoardStatus {
        self.board.status()
    }

    /// Number of mines detonated so far on a board that survives mine hits;
    /// always 0 on an ordinary board.
    #[must_use]
    pub const fn mines_hit(&self) -> u32 {
        self.board.mines_hit()
    }

    /// What the player sees at `pos`, or `None` if it is off the board.
    #[must_use]
    pub fn tile(&self, pos: Pos) -> Option<TileView> {
        self.board.tile_at(pos).map(|tile| match tile.cover {
            Cover::Hidden => TileView::Hidden,
            Cover::Flagged => TileView::Flagged,
            Cover::Revealed if tile.mine => TileView::Detonated,
            Cover::Revealed => TileView::Revealed(tile.adjacent),
        })
    }

    /// Every tile with its position, in row-major order.
    pub fn tiles(&self) -> impl Iterator<Item = (Pos, TileView)> + 'a {
        let view = *self;
        (0..self.height()).flat_map(move |y| {
            (0..view.width()).filter_map(move |x| {
                let pos = Pos::new(x, y);
                view.tile(pos).map(|tile| (pos, tile))
            })
        })
    }

    /// Every mine and misplaced flag, once the game is won or lost.
    #[must_use]
    pub const fn game_over(&self) -> Option<&'a GameOver> {
        self.board.game_over()
    }
}
