//! Board configuration and its validation.

use std::error::Error;
use std::fmt;

/// The shape and difficulty of a board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BoardConfig {
    /// Number of columns. Must be at least [`BoardConfig::MIN_SIDE`].
    pub width: u16,
    /// Number of rows. Must be at least [`BoardConfig::MIN_SIDE`].
    pub height: u16,
    /// Number of mines. Must be at least 1 and less than the number of tiles.
    pub mines: u32,
}

impl BoardConfig {
    /// The smallest allowed width or height.
    pub const MIN_SIDE: u16 = 2;

    /// Creates a configuration. It is validated when a board is created.
    #[must_use]
    pub const fn new(width: u16, height: u16, mines: u32) -> Self {
        Self {
            width,
            height,
            mines,
        }
    }

    /// The total number of tiles on the board.
    #[must_use]
    pub fn tile_count(&self) -> u32 {
        u32::from(self.width) * u32::from(self.height)
    }

    /// Checks that the configuration describes a playable board.
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] when a side is shorter than
    /// [`BoardConfig::MIN_SIDE`], when there are no mines, or when there are
    /// as many mines as tiles or more.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.width < Self::MIN_SIDE || self.height < Self::MIN_SIDE {
            return Err(ConfigError::TooSmall {
                width: self.width,
                height: self.height,
            });
        }
        if self.mines == 0 {
            return Err(ConfigError::NoMines);
        }
        let tiles = self.tile_count();
        if self.mines >= tiles {
            return Err(ConfigError::TooManyMines {
                mines: self.mines,
                tiles,
            });
        }
        Ok(())
    }
}

/// Why a [`BoardConfig`] was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    /// The width or height is below [`BoardConfig::MIN_SIDE`].
    TooSmall {
        /// The requested width.
        width: u16,
        /// The requested height.
        height: u16,
    },
    /// The mine count is zero.
    NoMines,
    /// The mine count is not less than the number of tiles.
    TooManyMines {
        /// The requested mine count.
        mines: u32,
        /// The number of tiles on the board.
        tiles: u32,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooSmall { width, height } => write!(
                f,
                "board {width}x{height} is too small; each side must be at least {}",
                BoardConfig::MIN_SIDE
            ),
            Self::NoMines => write!(f, "a board needs at least one mine"),
            Self::TooManyMines { mines, tiles } => write!(
                f,
                "{mines} mines do not fit on {tiles} tiles; at least one tile must be safe"
            ),
        }
    }
}

impl Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    // Spec scenario: "Valid configuration" (board-level part is in board tests).
    #[test]
    fn valid_configuration() {
        assert_eq!(BoardConfig::new(9, 9, 10).validate(), Ok(()));
    }

    // Spec scenario: "Too many mines".
    #[test]
    fn too_many_mines() {
        assert_eq!(
            BoardConfig::new(3, 3, 9).validate(),
            Err(ConfigError::TooManyMines { mines: 9, tiles: 9 })
        );
    }

    // Spec scenario: "Too small".
    #[test]
    fn too_small() {
        assert_eq!(
            BoardConfig::new(1, 9, 1).validate(),
            Err(ConfigError::TooSmall {
                width: 1,
                height: 9
            })
        );
        assert!(BoardConfig::new(9, 1, 1).validate().is_err());
    }

    #[test]
    fn no_mines() {
        assert_eq!(
            BoardConfig::new(9, 9, 0).validate(),
            Err(ConfigError::NoMines)
        );
    }

    #[test]
    fn smallest_valid_board() {
        assert_eq!(BoardConfig::new(2, 2, 3).validate(), Ok(()));
    }
}
