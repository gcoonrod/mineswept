//! What is being played: a run (the game), or a single board (a developer
//! option). The [`Game`] resource is the only source of truth; everything
//! on screen is a view of it.

use bevy::prelude::*;
use mineswept_core::{Action, Board, BoardConfig, BoardView};
use mineswept_run::{Relic, Run, RunAction, RunEvent, RunRejection, RunSetup, RunView, ShopItem};

/// A run, or a single board.
#[derive(Debug, Clone)]
pub enum Play {
    /// Boxed: a run is several times the size of a board.
    Run(Box<Run>),
    Board(Board),
}

/// The single source of truth.
#[derive(Resource, Debug, Clone)]
pub struct Game {
    pub play: Play,
}

impl Game {
    /// A new run seeded with `seed` with the default setup, or a single
    /// board of `single_board`'s size when one is given.
    #[cfg(test)]
    pub fn new(single_board: Option<BoardConfig>, seed: u64) -> Self {
        Self::with_setup(single_board, RunSetup::DEFAULT, seed)
    }

    /// A new run seeded with `seed` from `setup`, or a single board of
    /// `single_board`'s size when one is given.
    pub fn with_setup(single_board: Option<BoardConfig>, setup: RunSetup, seed: u64) -> Self {
        let play = match single_board {
            None => Play::Run(Box::new(Run::with_setup(seed, setup))),
            Some(config) => {
                Play::Board(Board::new(config, seed).expect("board settings are validated"))
            }
        };
        Self { play }
    }

    /// The board being played: the current room's, or the single board.
    /// `None` in a run's room without a board.
    pub fn board_view(&self) -> Option<BoardView<'_>> {
        match &self.play {
            Play::Run(run) => run.view().board(),
            Play::Board(board) => Some(board.view()),
        }
    }

    /// The run, if this is one.
    pub fn run_view(&self) -> Option<RunView<'_>> {
        match &self.play {
            Play::Run(run) => Some(run.view()),
            Play::Board(_) => None,
        }
    }

    /// Plays a board action. A single board's events come wrapped in
    /// [`RunEvent::Board`], so playback has one kind of event either way.
    ///
    /// # Errors
    ///
    /// Why the action was refused.
    pub fn act(&mut self, action: Action) -> Result<Vec<RunEvent>, String> {
        match &mut self.play {
            Play::Run(run) => run
                .apply(RunAction::Board(action))
                .map_err(|rejection| format!("{rejection:?}")),
            Play::Board(board) => board
                .apply(action)
                .map(|events| events.into_iter().map(RunEvent::Board).collect())
                .map_err(|rejection| rejection.to_string()),
        }
    }

    /// Enters the room in `column` on the next floor.
    ///
    /// # Errors
    ///
    /// Why the run refused it, or that a single board has no rooms.
    pub fn enter(&mut self, column: usize) -> Result<Vec<RunEvent>, String> {
        match &mut self.play {
            Play::Run(run) => run
                .apply(RunAction::Enter(column))
                .map_err(|rejection| format!("{rejection:?}")),
            Play::Board(_) => Err("a single board has no rooms".into()),
        }
    }

    /// Buys `item` in the run's open shop.
    ///
    /// # Errors
    ///
    /// Why the run refused it, or that a single board has no shops.
    pub fn buy(&mut self, item: ShopItem) -> Result<Vec<RunEvent>, String> {
        match &mut self.play {
            Play::Run(run) => run
                .apply(RunAction::Buy(item))
                .map_err(|rejection| format!("{rejection:?}")),
            Play::Board(_) => Err("a single board has no shops".into()),
        }
    }

    /// Takes `relic` from the run's open offer.
    ///
    /// # Errors
    ///
    /// Why the run refused it, or that a single board has no relics.
    pub fn take_relic(&mut self, relic: Relic) -> Result<Vec<RunEvent>, String> {
        match &mut self.play {
            Play::Run(run) => run
                .apply(RunAction::TakeRelic(relic))
                .map_err(|rejection| format!("{rejection:?}")),
            Play::Board(_) => Err("a single board has no relics".into()),
        }
    }

    /// Chooses the option at `index` in the run's open encounter.
    ///
    /// # Errors
    ///
    /// Why the run refused it, or that a single board has no encounters.
    pub fn choose(&mut self, index: usize) -> Result<Vec<RunEvent>, String> {
        match &mut self.play {
            Play::Run(run) => run
                .apply(RunAction::Choose(index))
                .map_err(|rejection| format!("{rejection:?}")),
            Play::Board(_) => Err("a single board has no encounters".into()),
        }
    }

    /// Spends a hint charge in a run. Single boards have free hints.
    ///
    /// # Errors
    ///
    /// Why the run refused it: no charges left, or nothing to hint.
    pub fn use_hint(&mut self) -> Result<(), RunRejection> {
        match &mut self.play {
            Play::Run(run) => run.apply(RunAction::Hint).map(drop),
            Play::Board(_) => Ok(()),
        }
    }

    /// The seed of the run, or of the single board.
    pub fn seed(&self) -> u64 {
        match &self.play {
            Play::Run(run) => run.seed(),
            Play::Board(board) => board.seed(),
        }
    }
}

/// A game in a run just entered into a puzzle on floor 2: the first seed
/// with one next to the start whose first room the solver clears.
#[cfg(test)]
pub fn in_puzzle() -> Game {
    use mineswept_core::{BoardStatus, TileView};
    use mineswept_run::Encounter;
    use mineswept_solver::analyse;

    for seed in 0..3_000 {
        let map = mineswept_run::Map::generate(seed);
        let Some((column, Encounter::Puzzle)) = map.encounter(1) else {
            continue;
        };
        if column.abs_diff(mineswept_run::START_COLUMN) > 1 {
            continue;
        }
        let mut game = Game::new(None, seed);
        while let Some(view) = game.board_view()
            && view.status() != BoardStatus::Won
        {
            let analysis = analyse(view);
            let next = analysis
                .safe_tiles()
                .find(|&at| view.tile(at) == Some(TileView::Hidden))
                .unwrap_or_else(|| analysis.recommend().unwrap().pos);
            if game.act(Action::Reveal(next)).is_err() {
                break; // the run is over
            }
        }
        if game.enter(column).is_ok() {
            return game;
        }
    }
    panic!("no puzzle next to the start in 3,000 seeds");
}

#[cfg(test)]
mod tests {
    use mineswept_core::{BoardStatus, GameEvent, Pos, TileView};
    use mineswept_run::{MapPos, RunStatus};

    use mineswept_solver::analyse;

    use super::*;

    /// Plays the solver's moves until the current board is won or the run
    /// is lost. Returns whether the board was won.
    fn solve(game: &mut Game) -> bool {
        loop {
            let view = game.board_view().unwrap();
            if view.status() == BoardStatus::Won {
                return true;
            }
            let analysis = analyse(view);
            let next = analysis
                .safe_tiles()
                .find(|&at| view.tile(at) == Some(TileView::Hidden))
                .unwrap_or_else(|| analysis.recommend().unwrap().pos);
            if game.act(Action::Reveal(next)).is_err() {
                return false; // the run is over
            }
        }
    }

    #[test]
    fn a_new_game_is_a_run() {
        let game = Game::new(None, 5);
        let run = game.run_view().unwrap();
        assert_eq!((run.floor(), run.status()), (0, RunStatus::InProgress));
        assert_eq!(game.seed(), 5);
        assert_eq!(
            (
                game.board_view().unwrap().width(),
                game.board_view().unwrap().height()
            ),
            (9, 9)
        );
    }

    #[test]
    fn single_boards_wrap_their_events() {
        let mut game = Game::new(Some(BoardConfig::new(5, 4, 3)), 8);
        assert!(game.run_view().is_none());
        assert_eq!(game.seed(), 8);
        assert_eq!(game.board_view().unwrap().width(), 5);
        let events = game.act(Action::ToggleFlag(Pos::new(0, 0))).unwrap();
        assert_eq!(
            events,
            [RunEvent::Board(GameEvent::FlagChanged {
                pos: Pos::new(0, 0),
                flagged: true
            })]
        );
        assert!(game.act(Action::Reveal(Pos::new(0, 0))).is_err());
        assert!(game.enter(2).is_err());
    }

    #[test]
    fn entering_a_room() {
        let mut game = Game::new(None, 3);
        assert!(game.enter(2).is_err(), "the room is not cleared");
        // The first seed whose first room the solver clears.
        let mut seed = 3;
        while !solve(&mut game) {
            seed += 1;
            game = Game::new(None, seed);
        }
        assert!(game.enter(0).is_err(), "column 0 is out of reach");
        let events = game.enter(3).unwrap();
        assert!(matches!(events[0], RunEvent::RoomEntered { .. }));
        assert_eq!(game.run_view().unwrap().position(), MapPos::new(1, 3));
        assert_eq!(game.board_view().unwrap().status(), BoardStatus::NotStarted);
    }

    #[test]
    fn hints_spend_charges_only_in_runs() {
        let mut run = Game::new(None, 3);
        assert_eq!(run.use_hint(), Ok(()));
        assert_eq!(run.use_hint(), Ok(()));
        assert_eq!(run.use_hint(), Err(RunRejection::NoHintCharges));
        assert_eq!(run.run_view().unwrap().hint_charges(), 0);

        let mut board = Game::new(Some(mineswept_core::BoardConfig::new(9, 9, 10)), 3);
        for _ in 0..5 {
            assert_eq!(board.use_hint(), Ok(()));
        }
    }
}
