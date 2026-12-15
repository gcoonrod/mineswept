//! What is being played: a run (the game), or a single board (a developer
//! option). The [`Game`] resource is the only source of truth; everything
//! on screen is a view of it.
//!
//! A run started from the profile screen is recorded: [`Game`] tallies its
//! events as they are produced, and gives its summary when it ends
//! ([`Game::finished`]) or is left ([`Game::abandon`]).

use bevy::prelude::*;
use mineswept_core::{Action, Board, BoardConfig, BoardView};
use mineswept_meta::{RunSummary, Tally};
use mineswept_run::{Relic, Run, RunAction, RunEvent, RunRejection, RunSetup, RunView, ShopItem};

/// A run, or a single board.
#[derive(Debug, Clone)]
pub enum Play {
    /// Boxed: a run is several times the size of a board.
    Run(Box<Run>),
    Board(Board),
}

/// A run being recorded for the profile.
#[derive(Debug, Clone, Copy)]
struct Recording {
    tally: Tally,
    /// Whether the run accepted an action.
    acted: bool,
    /// Whether the run was won or lost.
    ended: bool,
    /// Whether its summary was given.
    given: bool,
}

/// The single source of truth.
#[derive(Resource, Debug, Clone)]
pub struct Game {
    pub play: Play,
    /// The recording of a run started from the profile screen.
    recording: Option<Recording>,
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
        Self {
            play,
            recording: None,
        }
    }

    /// A new run seeded with `seed` from `setup`, recorded for the profile.
    pub fn recorded(setup: RunSetup, seed: u64) -> Self {
        Self {
            recording: Some(Recording {
                tally: Tally::with_setup(setup),
                acted: false,
                ended: false,
                given: false,
            }),
            ..Self::with_setup(None, setup, seed)
        }
    }

    /// The summary of a recorded run that was just won or lost, once.
    pub fn finished(&mut self) -> Option<RunSummary> {
        let recording = self.recording.as_mut()?;
        if !recording.ended || recording.given {
            return None;
        }
        recording.given = true;
        Some(recording.tally.summary())
    }

    /// Stops recording the run, which is being left: its summary, as
    /// abandoned, if it accepted an action and didn't end.
    pub fn abandon(&mut self) -> Option<RunSummary> {
        let recording = self.recording.take()?;
        (recording.acted && !recording.ended).then(|| recording.tally.summary())
    }

    /// Applies `action` to the run, tallying its events when recorded.
    fn apply(&mut self, action: RunAction) -> Result<Vec<RunEvent>, String> {
        let Play::Run(run) = &mut self.play else {
            unreachable!("only runs take run actions");
        };
        let events = run
            .apply(action)
            .map_err(|rejection| format!("{rejection:?}"))?;
        if let Some(recording) = &mut self.recording {
            recording.acted = true;
            for event in &events {
                recording.tally.observe(event);
                if matches!(event, RunEvent::RunWon | RunEvent::RunLost) {
                    recording.ended = true;
                }
            }
        }
        Ok(events)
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
            Play::Run(_) => self.apply(RunAction::Board(action)),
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
            Play::Run(_) => self.apply(RunAction::Enter(column)),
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
            Play::Run(_) => self.apply(RunAction::Buy(item)),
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
            Play::Run(_) => self.apply(RunAction::TakeRelic(relic)),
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
            Play::Run(_) => self.apply(RunAction::Choose(index)),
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
            Play::Run(run) => {
                let events = run.apply(RunAction::Hint)?;
                if let Some(recording) = &mut self.recording {
                    recording.acted = true;
                    for event in &events {
                        recording.tally.observe(event);
                    }
                }
                Ok(())
            }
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

    mod recording {
        use mineswept_meta::Ending;

        use super::*;

        /// Loses a recorded run by revealing the mines the solver finds,
        /// and returns the losing action's events.
        fn lose(game: &mut Game) -> Vec<RunEvent> {
            for _ in 0..1_000 {
                let view = game.board_view().unwrap();
                if view.status() == BoardStatus::Won {
                    let column = (0..5).find(|&column| game.enter(column).is_ok());
                    assert!(column.is_some(), "no room to enter");
                    continue;
                }
                let analysis = analyse(view);
                let at = analysis
                    .mines()
                    .find(|&at| view.tile(at) == Some(TileView::Hidden))
                    .or_else(|| analysis.recommend().map(|best| best.pos))
                    .unwrap();
                let events = game.act(Action::Reveal(at)).unwrap();
                if events.contains(&RunEvent::RunLost) {
                    return events;
                }
            }
            panic!("the run wasn't lost");
        }

        #[test]
        fn lost_run_summary_once() {
            let mut game = Game::recorded(RunSetup::DEFAULT.at_level(1), 4);
            assert_eq!(game.finished(), None);
            lose(&mut game);
            let summary = game.finished().unwrap();
            assert_eq!((summary.ending, summary.level), (Ending::Lost, 1));
            assert_eq!(game.finished(), None);
            assert_eq!(game.abandon(), None, "an ended run isn't abandoned");
        }

        #[test]
        fn leaving_a_played_run() {
            let mut game = Game::recorded(RunSetup::DEFAULT, 4);
            game.act(Action::ToggleFlag(Pos::new(0, 0))).unwrap();
            let summary = game.abandon().unwrap();
            assert_eq!((summary.ending, summary.floor), (Ending::Abandoned, 1));
            assert_eq!(game.abandon(), None);
        }

        #[test]
        fn leaving_an_untouched_run() {
            let mut game = Game::recorded(RunSetup::DEFAULT, 4);
            assert!(game.act(Action::Chord(Pos::new(0, 0))).is_err());
            assert_eq!(game.abandon(), None);
        }

        #[test]
        fn hints_count_as_actions() {
            let mut game = Game::recorded(RunSetup::DEFAULT, 4);
            game.use_hint().unwrap();
            assert!(game.abandon().is_some());
        }

        #[test]
        fn unrecorded_games_give_nothing() {
            let mut run = Game::with_setup(None, RunSetup::DEFAULT, 4);
            run.act(Action::ToggleFlag(Pos::new(0, 0))).unwrap();
            assert_eq!((run.abandon(), run.finished()), (None, None));
            let mut board = Game::new(Some(BoardConfig::new(5, 4, 3)), 8);
            board.act(Action::ToggleFlag(Pos::new(0, 0))).unwrap();
            assert_eq!((board.abandon(), board.finished()), (None, None));
        }
    }
}
