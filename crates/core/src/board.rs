//! A single minesweeper board and its rules.

use std::collections::VecDeque;

use crate::view::BoardView;
use crate::{Action, BoardConfig, ConfigError, GameEvent, GameRng, Pos, Rejection};

/// Where a board is in its lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardStatus {
    /// No tile has been revealed yet, so no mines are placed.
    NotStarted,
    /// Mines are placed and the game is being played.
    InProgress,
    /// A boss board whose every safe tile is revealed: it waits for the
    /// boss mark ([`Action::MarkBoss`]), which wins or loses it.
    AwaitingMark,
    /// Every safe tile was revealed.
    Won,
    /// A mine was revealed.
    Lost,
}

impl BoardStatus {
    /// Whether the board is won or lost.
    #[must_use]
    pub const fn is_finished(self) -> bool {
        matches!(self, Self::Won | Self::Lost)
    }
}

/// What revealing a mine does to a board.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum MineHits {
    /// The board is lost: the classic rule, and the default.
    #[default]
    Lose,
    /// The mine is detonated and play goes on. The board is still won by
    /// revealing every safe tile. Used by runs, where a mine costs health.
    Survive,
}

/// The details of a finished board: every mine and every misplaced flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOver {
    /// The mine that was revealed, if the board was lost.
    pub hit: Option<Pos>,
    /// Every mine on the board, in row-major order.
    pub mines: Vec<Pos>,
    /// Every flag on a safe tile, in row-major order.
    pub wrong_flags: Vec<Pos>,
    /// On a boss board, the boss mine.
    pub boss: Option<Pos>,
    /// On a boss board that was marked, the tile marked.
    pub mark: Option<Pos>,
}

/// Mixed into a boss board's seed to draw its boss mine, so the draw can
/// never move the mines.
const BOSS_SALT: u64 = 0x424F_5353_5F4D_494E;

/// The boss of a boss board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Boss {
    /// The boss mine's tile index, once the first reveal has placed it.
    tile: Option<usize>,
    /// Whether it was drawn from the findable mines.
    findable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cover {
    Hidden,
    Flagged,
    Revealed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tile {
    pub(crate) mine: bool,
    pub(crate) cover: Cover,
    pub(crate) adjacent: u8,
}

/// A minesweeper board.
///
/// All play goes through [`Board::apply`]; what the player may see goes
/// through [`Board::view`]. Mines are placed by the first reveal, so the
/// first revealed tile is always safe.
///
/// ```
/// use mineswept_core::{Action, Board, BoardConfig, BoardStatus, GameEvent, Pos};
///
/// let mut board = Board::new(BoardConfig::new(9, 9, 10), 42).unwrap();
/// let events = board.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
///
/// // The first reveal is safe and, on a roomy board, opens a region.
/// assert!(matches!(events[0], GameEvent::TileRevealed { value: 0, .. }));
/// assert_eq!(board.status(), BoardStatus::InProgress);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    config: BoardConfig,
    seed: u64,
    tiles: Vec<Tile>,
    status: BoardStatus,
    flags: u32,
    revealed_safe: u32,
    mine_hits: MineHits,
    mines_hit: u32,
    game_over: Option<GameOver>,
    boss: Option<Boss>,
}

impl Board {
    /// Creates a board with every tile hidden. Mines are placed later, by the
    /// first reveal, using `seed`.
    ///
    /// ```
    /// use mineswept_core::{Board, BoardConfig, BoardStatus};
    ///
    /// let board = Board::new(BoardConfig::new(9, 9, 10), 7).unwrap();
    /// assert_eq!(board.status(), BoardStatus::NotStarted);
    /// assert!(Board::new(BoardConfig::new(3, 3, 9), 7).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] when `config` is not a playable board; see
    /// [`BoardConfig::validate`].
    pub fn new(config: BoardConfig, seed: u64) -> Result<Self, ConfigError> {
        Self::with_mine_hits(config, seed, MineHits::Lose)
    }

    /// Creates a board like [`Board::new`], choosing what revealing a mine
    /// does.
    ///
    /// ```
    /// use mineswept_core::{Action, Board, BoardConfig, BoardStatus, MineHits, Pos, TileView};
    ///
    /// let config = BoardConfig::new(9, 9, 10);
    /// let mut board = Board::with_mine_hits(config, 42, MineHits::Survive).unwrap();
    /// board.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
    ///
    /// // Reveal hidden tiles until one is a mine: the board goes on.
    /// while board.view().mines_hit() == 0 {
    ///     let (pos, _) = board.view().tiles().find(|&(_, t)| t == TileView::Hidden).unwrap();
    ///     board.apply(Action::Reveal(pos)).unwrap();
    /// }
    /// assert!(board.view().tiles().any(|(_, t)| t == TileView::Detonated));
    /// assert_ne!(board.status(), BoardStatus::Lost);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] when `config` is not a playable board.
    pub fn with_mine_hits(
        config: BoardConfig,
        seed: u64,
        mine_hits: MineHits,
    ) -> Result<Self, ConfigError> {
        config.validate()?;
        let hidden = Tile {
            mine: false,
            cover: Cover::Hidden,
            adjacent: 0,
        };
        Ok(Self {
            config,
            seed,
            tiles: vec![hidden; to_usize(config.tile_count())],
            status: BoardStatus::NotStarted,
            flags: 0,
            revealed_safe: 0,
            mine_hits,
            mines_hit: 0,
            game_over: None,
            boss: None,
        })
    }

    /// Creates a boss board: an ordinary board, with the same mines for the
    /// same seed and first reveal, one of which the first reveal makes the
    /// boss mine.
    ///
    /// The boss mine counts 2 in its neighbours' numbers, and revealing it
    /// loses the board even when mine hits are survived. Revealing the last
    /// safe tile doesn't win the board: it waits for the boss mark
    /// ([`BoardStatus::AwaitingMark`]), and [`Action::MarkBoss`] then wins
    /// it on the boss mine and loses it anywhere else.
    ///
    /// The boss is drawn from the mines that can be told apart once every
    /// safe tile is revealed: those with at least one safe neighbour, and
    /// safe neighbours that no other mine has. See
    /// [`Board::boss_findable`].
    ///
    /// ```
    /// use mineswept_core::{Action, Board, BoardConfig, BoardStatus, MineHits, Pos};
    ///
    /// let config = BoardConfig::new(9, 9, 10);
    /// let mut boss = Board::with_boss(config, 42, MineHits::Survive).unwrap();
    /// let mut plain = Board::new(config, 42).unwrap();
    /// boss.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
    /// plain.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
    ///
    /// // The same mines as the ordinary board.
    /// for (pos, _) in plain.view().tiles() {
    ///     assert_eq!(boss.mine_at(pos), plain.mine_at(pos));
    /// }
    /// assert!(boss.view().is_boss_board());
    /// assert_eq!(boss.boss_findable(), Some(true));
    /// // The mark is refused until every safe tile is revealed.
    /// assert!(boss.apply(Action::MarkBoss(Pos::new(0, 0))).is_err());
    /// # let _ = BoardStatus::AwaitingMark;
    /// ```
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] when `config` is not a playable board.
    pub fn with_boss(
        config: BoardConfig,
        seed: u64,
        mine_hits: MineHits,
    ) -> Result<Self, ConfigError> {
        let mut board = Self::with_mine_hits(config, seed, mine_hits)?;
        board.boss = Some(Boss {
            tile: None,
            findable: false,
        });
        Ok(board)
    }

    /// The configuration this board was created with.
    #[must_use]
    pub const fn config(&self) -> BoardConfig {
        self.config
    }

    /// The seed mines are placed with.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// What revealing a mine does to this board.
    #[must_use]
    pub const fn mine_hits(&self) -> MineHits {
        self.mine_hits
    }

    /// Where the board is in its lifecycle.
    #[must_use]
    pub const fn status(&self) -> BoardStatus {
        self.status
    }

    /// Whether this is a boss board ([`Board::with_boss`]).
    #[must_use]
    pub const fn is_boss_board(&self) -> bool {
        self.boss.is_some()
    }

    /// On a boss board whose mines are placed, whether its boss mine was
    /// drawn from the findable mines: those that the numbers single out once
    /// every safe tile is revealed. `None` on an ordinary board, and before
    /// the first reveal.
    #[must_use]
    pub fn boss_findable(&self) -> Option<bool> {
        self.boss
            .filter(|boss| boss.tile.is_some())
            .map(|boss| boss.findable)
    }

    /// Whether `pos` holds a mine, for the code that owns the board, such as
    /// a run applying a relic. `None` before the first reveal places the
    /// mines, and for positions off the board.
    ///
    /// Players and agents get only [`Board::view`], which never offers this.
    ///
    /// ```
    /// use mineswept_core::{Action, Board, BoardConfig, Pos};
    ///
    /// let mut board = Board::new(BoardConfig::new(9, 9, 10), 42).unwrap();
    /// assert_eq!(board.mine_at(Pos::new(4, 4)), None);
    /// board.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
    /// assert_eq!(board.mine_at(Pos::new(4, 4)), Some(false));
    /// assert_eq!(board.mine_at(Pos::new(9, 0)), None);
    /// ```
    #[must_use]
    pub fn mine_at(&self, pos: Pos) -> Option<bool> {
        if self.status == BoardStatus::NotStarted {
            return None;
        }
        let index = self.index(pos).ok()?;
        Some(self.tiles[index].mine)
    }

    /// Whether `pos` holds the boss mine, for the code that owns the board,
    /// as [`Board::mine_at`]: `Some(false)` everywhere on an ordinary board,
    /// and `None` before the first reveal places the mines, and for
    /// positions off the board.
    ///
    /// ```
    /// use mineswept_core::{Action, Board, BoardConfig, MineHits, Pos};
    ///
    /// let config = BoardConfig::new(9, 9, 10);
    /// let mut boss = Board::with_boss(config, 42, MineHits::Survive).unwrap();
    /// assert_eq!(boss.boss_at(Pos::new(4, 4)), None);
    /// boss.apply(Action::Reveal(Pos::new(4, 4))).unwrap();
    /// let bosses = boss.view().tiles().filter(|&(p, _)| boss.boss_at(p) == Some(true)).count();
    /// assert_eq!(bosses, 1);
    /// ```
    #[must_use]
    pub fn boss_at(&self, pos: Pos) -> Option<bool> {
        self.mine_at(pos)?;
        let index = self.index(pos).ok()?;
        Some(self.boss_tile() == Some(index))
    }

    /// What the player may see. Hidden mines stay hidden until the game ends.
    ///
    /// ```
    /// use mineswept_core::{Action, Board, BoardConfig, Pos, TileView};
    ///
    /// let mut board = Board::new(BoardConfig::new(9, 9, 10), 42).unwrap();
    /// board.apply(Action::ToggleFlag(Pos::new(0, 0))).unwrap();
    ///
    /// let view = board.view();
    /// assert_eq!(view.tile(Pos::new(0, 0)), Some(TileView::Flagged));
    /// assert_eq!(view.tile(Pos::new(1, 0)), Some(TileView::Hidden));
    /// assert_eq!(view.flags_placed(), 1);
    /// ```
    #[must_use]
    pub const fn view(&self) -> BoardView<'_> {
        BoardView::new(self)
    }

    /// Plays one action. Returns the events it caused, in order, or the
    /// reason it was refused.
    ///
    /// ```
    /// use mineswept_core::{Action, Board, BoardConfig, GameEvent, Pos, Rejection};
    ///
    /// let mut board = Board::new(BoardConfig::new(9, 9, 10), 42).unwrap();
    /// let corner = Pos::new(0, 0);
    ///
    /// let events = board.apply(Action::ToggleFlag(corner)).unwrap();
    /// assert_eq!(events, vec![GameEvent::FlagChanged { pos: corner, flagged: true }]);
    ///
    /// // A flagged tile cannot be revealed, and a refusal changes nothing.
    /// let before = board.clone();
    /// assert_eq!(board.apply(Action::Reveal(corner)), Err(Rejection::Flagged(corner)));
    /// assert_eq!(board, before);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns a [`Rejection`] when the action is not allowed. A refused
    /// action leaves the board exactly as it was.
    pub fn apply(&mut self, action: Action) -> Result<Vec<GameEvent>, Rejection> {
        if self.status.is_finished() {
            return Err(Rejection::GameOver);
        }
        if self.status == BoardStatus::AwaitingMark {
            return match action {
                Action::MarkBoss(pos) => self.mark_boss(pos),
                Action::Reveal(_) | Action::ToggleFlag(_) | Action::Chord(_) => {
                    Err(Rejection::AwaitingMark)
                }
            };
        }
        match action {
            Action::Reveal(pos) => self.reveal(pos),
            Action::ToggleFlag(pos) => self.toggle_flag(pos),
            Action::Chord(pos) => self.chord(pos),
            Action::MarkBoss(_) => Err(Rejection::NotAwaitingMark),
        }
    }

    pub(crate) fn tile_at(&self, pos: Pos) -> Option<Tile> {
        self.index(pos).ok().map(|i| self.tiles[i])
    }

    pub(crate) const fn flags_placed(&self) -> u32 {
        self.flags
    }

    pub(crate) const fn mines_hit(&self) -> u32 {
        self.mines_hit
    }

    pub(crate) const fn game_over(&self) -> Option<&GameOver> {
        self.game_over.as_ref()
    }

    fn reveal(&mut self, pos: Pos) -> Result<Vec<GameEvent>, Rejection> {
        let index = self.index(pos)?;
        match self.tiles[index].cover {
            Cover::Revealed => return Err(Rejection::AlreadyRevealed(pos)),
            Cover::Flagged => return Err(Rejection::Flagged(pos)),
            Cover::Hidden => {}
        }
        if self.status == BoardStatus::NotStarted {
            self.place_mines(pos);
            self.status = BoardStatus::InProgress;
        }
        let mut events = Vec::new();
        self.uncover(pos, &mut events);
        self.check_win(&mut events);
        Ok(events)
    }

    fn toggle_flag(&mut self, pos: Pos) -> Result<Vec<GameEvent>, Rejection> {
        let index = self.index(pos)?;
        let tile = &mut self.tiles[index];
        let flagged = match tile.cover {
            Cover::Revealed => return Err(Rejection::AlreadyRevealed(pos)),
            Cover::Hidden => {
                tile.cover = Cover::Flagged;
                self.flags += 1;
                true
            }
            Cover::Flagged => {
                tile.cover = Cover::Hidden;
                self.flags -= 1;
                false
            }
        };
        Ok(vec![GameEvent::FlagChanged { pos, flagged }])
    }

    fn chord(&mut self, pos: Pos) -> Result<Vec<GameEvent>, Rejection> {
        let index = self.index(pos)?;
        let tile = self.tiles[index];
        if tile.cover != Cover::Revealed {
            return Err(Rejection::NotRevealed(pos));
        }
        // Flags, and mines already detonated on a board that survives them.
        let mut flags = 0_u8;
        for neighbour in self.neighbours(pos) {
            let other = self.tiles[self.index_unchecked(neighbour)];
            if other.cover == Cover::Flagged || (other.cover == Cover::Revealed && other.mine) {
                flags += 1;
            }
        }
        if flags != tile.adjacent {
            return Err(Rejection::ChordMismatch {
                pos,
                number: tile.adjacent,
                flags,
            });
        }
        let mut events = Vec::new();
        let neighbours: Vec<Pos> = self.neighbours(pos).collect();
        for neighbour in neighbours {
            if self.status.is_finished() {
                break;
            }
            // An earlier neighbour's flood fill may already have uncovered it.
            if self.tiles[self.index_unchecked(neighbour)].cover == Cover::Hidden {
                self.uncover(neighbour, &mut events);
            }
        }
        self.check_win(&mut events);
        Ok(events)
    }

    /// Uncovers a hidden tile: a mine loses the game or, on a board that
    /// survives mine hits, is detonated; a safe tile is revealed and, if it
    /// shows 0, flood-fills breadth-first.
    fn uncover(&mut self, start: Pos, events: &mut Vec<GameEvent>) {
        let start_index = self.index_unchecked(start);
        if self.tiles[start_index].mine {
            self.tiles[start_index].cover = Cover::Revealed;
            let boss = self.boss_tile() == Some(start_index);
            match self.mine_hits {
                // The boss mine loses the board, whatever mine hits do.
                _ if boss => self.lose(start, events),
                MineHits::Lose => self.lose(start, events),
                MineHits::Survive => {
                    self.mines_hit += 1;
                    events.push(GameEvent::MineHit { pos: start });
                }
            }
            return;
        }
        let mut queue = VecDeque::new();
        self.reveal_safe(start, events);
        queue.push_back(start);
        while let Some(pos) = queue.pop_front() {
            if self.tiles[self.index_unchecked(pos)].adjacent != 0 {
                continue;
            }
            let neighbours: Vec<Pos> = self.neighbours(pos).collect();
            for neighbour in neighbours {
                if self.tiles[self.index_unchecked(neighbour)].cover == Cover::Hidden {
                    self.reveal_safe(neighbour, events);
                    queue.push_back(neighbour);
                }
            }
        }
    }

    fn reveal_safe(&mut self, pos: Pos, events: &mut Vec<GameEvent>) {
        let index = self.index_unchecked(pos);
        let tile = &mut self.tiles[index];
        debug_assert!(!tile.mine, "reveal_safe called on a mine");
        tile.cover = Cover::Revealed;
        self.revealed_safe += 1;
        events.push(GameEvent::TileRevealed {
            pos,
            value: tile.adjacent,
        });
    }

    fn lose(&mut self, hit: Pos, events: &mut Vec<GameEvent>) {
        self.status = BoardStatus::Lost;
        let details = self.finish(Some(hit), None);
        events.push(GameEvent::MineHit { pos: hit });
        events.push(GameEvent::GameLost {
            mines: details.mines.clone(),
            wrong_flags: details.wrong_flags.clone(),
        });
        self.game_over = Some(details);
    }

    fn check_win(&mut self, events: &mut Vec<GameEvent>) {
        if self.status == BoardStatus::InProgress
            && self.revealed_safe == self.config.tile_count() - self.config.mines
        {
            if self.boss.is_some() {
                self.status = BoardStatus::AwaitingMark;
                events.push(GameEvent::AwaitingMark);
            } else {
                self.status = BoardStatus::Won;
                self.game_over = Some(self.finish(None, None));
                events.push(GameEvent::GameWon);
            }
        }
    }

    /// The boss mark, on a boss board waiting for it.
    fn mark_boss(&mut self, pos: Pos) -> Result<Vec<GameEvent>, Rejection> {
        let index = self.index(pos)?;
        if self.tiles[index].cover == Cover::Revealed {
            return Err(Rejection::AlreadyRevealed(pos));
        }
        let right = self.boss_tile() == Some(index);
        let details = self.finish(None, Some(pos));
        let mut events = vec![GameEvent::BossMarked { pos, right }];
        if right {
            self.status = BoardStatus::Won;
            events.push(GameEvent::GameWon);
        } else {
            self.status = BoardStatus::Lost;
            events.push(GameEvent::GameLost {
                mines: details.mines.clone(),
                wrong_flags: details.wrong_flags.clone(),
            });
        }
        self.game_over = Some(details);
        Ok(events)
    }

    fn boss_tile(&self) -> Option<usize> {
        self.boss.and_then(|boss| boss.tile)
    }

    fn finish(&self, hit: Option<Pos>, mark: Option<Pos>) -> GameOver {
        let mut mines = Vec::new();
        let mut wrong_flags = Vec::new();
        for (index, tile) in self.tiles.iter().enumerate() {
            let pos = self.pos_of(index);
            if tile.mine {
                mines.push(pos);
            } else if tile.cover == Cover::Flagged {
                wrong_flags.push(pos);
            }
        }
        GameOver {
            hit,
            mines,
            wrong_flags,
            boss: self.boss_tile().map(|index| self.pos_of(index)),
            mark,
        }
    }

    /// Places mines for a first reveal at `first`: never on `first`, and not
    /// on its neighbours either while enough other tiles remain.
    fn place_mines(&mut self, first: Pos) {
        let mut excluded: Vec<usize> = self
            .neighbours(first)
            .map(|pos| self.index_unchecked(pos))
            .collect();
        excluded.push(self.index_unchecked(first));
        let mine_count = to_usize(self.config.mines);
        if mine_count > self.tiles.len() - excluded.len() {
            excluded = vec![self.index_unchecked(first)];
        }
        let mut candidates: Vec<usize> = (0..self.tiles.len())
            .filter(|index| !excluded.contains(index))
            .collect();
        let mut rng = GameRng::new(self.seed);
        rng.partial_shuffle(&mut candidates, mine_count);
        for &index in &candidates[..mine_count] {
            self.tiles[index].mine = true;
        }
        self.compute_adjacency();
        if self.boss.is_some() {
            self.draw_boss();
        }
    }

    /// Makes one mine the boss mine, and counts it twice in its neighbours'
    /// numbers. It is drawn from the findable mines when there are any: a
    /// mine is findable when it has a safe neighbour, and no other mine has
    /// the same safe neighbours. Once every safe tile is revealed, a number
    /// exceeds its count of covered neighbours exactly when it touches the
    /// boss, so a findable boss is the only mine touching just those numbers.
    fn draw_boss(&mut self) {
        let mines: Vec<usize> = (0..self.tiles.len())
            .filter(|&index| self.tiles[index].mine)
            .collect();
        let safe_neighbours: Vec<Vec<usize>> = mines
            .iter()
            .map(|&mine| {
                self.neighbours(self.pos_of(mine))
                    .map(|pos| self.index_unchecked(pos))
                    .filter(|&index| !self.tiles[index].mine)
                    .collect()
            })
            .collect();
        let findable: Vec<usize> = (0..mines.len())
            .filter(|&i| {
                !safe_neighbours[i].is_empty()
                    && safe_neighbours
                        .iter()
                        .enumerate()
                        .all(|(j, other)| j == i || *other != safe_neighbours[i])
            })
            .map(|i| mines[i])
            .collect();
        let found = !findable.is_empty();
        let pool = if found { findable } else { mines };
        let mut rng = GameRng::new(self.seed ^ BOSS_SALT);
        let len = u64::try_from(pool.len()).expect("tile count fits in u64");
        let drawn = usize::try_from(rng.below(len)).expect("drawn below a usize");
        let boss = pool[drawn];
        let neighbours: Vec<Pos> = self.neighbours(self.pos_of(boss)).collect();
        for pos in neighbours {
            let index = self.index_unchecked(pos);
            self.tiles[index].adjacent += 1;
        }
        self.boss = Some(Boss {
            tile: Some(boss),
            findable: found,
        });
    }

    fn compute_adjacency(&mut self) {
        for index in 0..self.tiles.len() {
            let pos = self.pos_of(index);
            let mut count = 0_u8;
            for neighbour in self.neighbours(pos) {
                if self.tiles[self.index_unchecked(neighbour)].mine {
                    count += 1;
                }
            }
            self.tiles[index].adjacent = count;
        }
    }

    /// In-bounds neighbours of `pos`, in row-major order.
    fn neighbours(&self, pos: Pos) -> impl Iterator<Item = Pos> + use<> {
        let (width, height) = (i32::from(self.config.width), i32::from(self.config.height));
        let (x, y) = (i32::from(pos.x), i32::from(pos.y));
        (-1..=1)
            .flat_map(move |dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
            .filter(move |&(nx, ny)| {
                (nx, ny) != (x, y) && (0..width).contains(&nx) && (0..height).contains(&ny)
            })
            .map(|(nx, ny)| {
                Pos::new(
                    u16::try_from(nx).expect("checked in bounds"),
                    u16::try_from(ny).expect("checked in bounds"),
                )
            })
    }

    fn index(&self, pos: Pos) -> Result<usize, Rejection> {
        if pos.x < self.config.width && pos.y < self.config.height {
            Ok(self.index_unchecked(pos))
        } else {
            Err(Rejection::OutOfBounds(pos))
        }
    }

    fn index_unchecked(&self, pos: Pos) -> usize {
        usize::from(pos.y) * usize::from(self.config.width) + usize::from(pos.x)
    }

    fn pos_of(&self, index: usize) -> Pos {
        let width = usize::from(self.config.width);
        Pos::new(
            u16::try_from(index % width).expect("column fits in u16"),
            u16::try_from(index / width).expect("row fits in u16"),
        )
    }

    /// Test-only: a started board with mines exactly at `mines`.
    #[cfg(test)]
    pub(crate) fn from_layout(width: u16, height: u16, mines: &[Pos]) -> Self {
        let mine_count = u32::try_from(mines.len()).expect("mine count fits in u32");
        let mut board = Self::new(BoardConfig::new(width, height, mine_count), 0)
            .expect("test layout is a valid configuration");
        for &pos in mines {
            let index = board.index(pos).expect("test mine is in bounds");
            board.tiles[index].mine = true;
        }
        board.compute_adjacency();
        board.status = BoardStatus::InProgress;
        board
    }

    /// Test-only: like [`Board::from_layout`], surviving mine hits.
    #[cfg(test)]
    pub(crate) fn surviving_layout(width: u16, height: u16, mines: &[Pos]) -> Self {
        let mut board = Self::from_layout(width, height, mines);
        board.mine_hits = MineHits::Survive;
        board
    }

    /// Test-only: whether `pos` holds a mine.
    /// A boss board with mines at `mines`, the boss at `boss` (one of
    /// them), in progress.
    #[cfg(test)]
    pub(crate) fn boss_layout(
        width: u16,
        height: u16,
        mines: &[Pos],
        boss: Pos,
        mine_hits: MineHits,
    ) -> Self {
        let mut board = Self::from_layout(width, height, mines);
        board.mine_hits = mine_hits;
        let index = board.index(boss).expect("the boss is in bounds");
        assert!(board.tiles[index].mine, "the boss must be one of the mines");
        let neighbours: Vec<Pos> = board.neighbours(boss).collect();
        for pos in neighbours {
            let other = board.index_unchecked(pos);
            board.tiles[other].adjacent += 1;
        }
        board.boss = Some(Boss {
            tile: Some(index),
            findable: true,
        });
        board
    }

    #[cfg(test)]
    pub(crate) fn boss_pos(&self) -> Option<Pos> {
        self.boss_tile().map(|index| self.pos_of(index))
    }

    #[cfg(test)]
    pub(crate) fn is_mine(&self, pos: Pos) -> bool {
        self.tiles[self.index_unchecked(pos)].mine
    }
}

fn to_usize(value: u32) -> usize {
    usize::try_from(value).expect("u32 fits in usize on supported platforms")
}
