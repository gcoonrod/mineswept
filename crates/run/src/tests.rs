//! Tests of runs on real seeded boards. The solver (a dev-dependency) plays
//! where a test needs a room won.

use mineswept_core::{Action, BoardStatus, GameRng, Pos, Rejection, TileView};
use mineswept_solver::analyse;

use super::*;

fn pos(x: u16, y: u16) -> Pos {
    Pos::new(x, y)
}

fn reveal(at: Pos) -> RunAction {
    RunAction::Board(Action::Reveal(at))
}

fn centre(run: &Run) -> Pos {
    let board = run.view().board();
    pos(board.width() / 2, board.height() / 2)
}

/// Whether `at`, a hidden tile, holds a mine: probed on a copy.
fn is_mine(run: &Run, at: Pos) -> bool {
    let mut copy = run.clone();
    let events = copy.apply(reveal(at)).unwrap();
    events
        .iter()
        .any(|event| matches!(event, RunEvent::Board(GameEvent::MineHit { .. })))
}

fn hidden(run: &Run) -> Vec<Pos> {
    run.view()
        .board()
        .tiles()
        .filter(|&(_, tile)| tile == TileView::Hidden)
        .map(|(at, _)| at)
        .collect()
}

/// A run in progress with its first board started, and a hidden mine.
fn started_with_mine(seed: u64) -> (Run, Pos) {
    let mut run = Run::new(seed);
    run.apply(reveal(centre(&run))).unwrap();
    let mine = hidden(&run)
        .into_iter()
        .find(|&at| is_mine(&run, at))
        .unwrap();
    (run, mine)
}

/// The next move the solver would play: every proven-safe tile first, then
/// its recommended guess. Moves on when the room is cleared.
fn next_actions(run: &Run) -> Vec<RunAction> {
    if run.view().board().status() == BoardStatus::Won {
        return vec![RunAction::NextRoom];
    }
    let analysis = analyse(run.view().board());
    let safe: Vec<RunAction> = analysis
        .safe_tiles()
        .filter(|&at| run.view().board().tile(at) == Some(TileView::Hidden))
        .map(reveal)
        .collect();
    if safe.is_empty() {
        vec![reveal(analysis.recommend().unwrap().pos)]
    } else {
        safe
    }
}

/// Plays `run` with the solver until the current room is won or the run
/// ends. Returns the actions played and their events.
fn clear_room(run: &mut Run) -> (Vec<RunAction>, Vec<RunEvent>) {
    let (mut actions, mut events) = (Vec::new(), Vec::new());
    while run.view().status() == RunStatus::InProgress
        && run.view().board().status() != BoardStatus::Won
    {
        for action in next_actions(run) {
            if run.view().status() != RunStatus::InProgress {
                break;
            }
            // A flood fill may already have revealed a later proven tile.
            if let RunAction::Board(Action::Reveal(at)) = action
                && run.view().board().tile(at) != Some(TileView::Hidden)
            {
                continue;
            }
            events.extend(run.apply(action).unwrap());
            actions.push(action);
        }
    }
    (actions, events)
}

#[test]
fn new_run() {
    let run = Run::new(7);
    let view = run.view();
    assert_eq!(view.status(), RunStatus::InProgress);
    assert_eq!((view.room(), view.room_count()), (0, 6));
    assert_eq!(view.health(), STARTING_HEALTH);
    assert_eq!(view.board().status(), BoardStatus::NotStarted);
    assert_eq!(view.board().mines_hit(), 0);
    assert_eq!(run.board.mine_hits(), MineHits::Survive);
    assert_eq!(run.board.config(), FLOORS[0]);
}

#[test]
fn floors_never_get_easier() {
    for pair in FLOORS.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        assert!(b.tile_count() >= a.tile_count(), "{a:?} -> {b:?}");
        // b.mines / b.tiles >= a.mines / a.tiles, without division.
        assert!(
            u64::from(b.mines) * u64::from(a.tile_count())
                >= u64::from(a.mines) * u64::from(b.tile_count()),
            "{a:?} -> {b:?}"
        );
    }
    for config in FLOORS {
        assert!(config.validate().is_ok(), "{config:?}");
    }
}

#[test]
fn room_seeds_are_pinned() {
    let seeds: Vec<u64> = (0..3).map(|room| room_seed(0, room)).collect();
    assert_eq!(seeds, PINNED_ROOM_SEEDS);
    assert_ne!(room_seed(1, 0), room_seed(2, 0));
    assert_eq!(Run::new(5).board.seed(), room_seed(5, 0));
}

const PINNED_ROOM_SEEDS: [u64; 3] = [
    9_922_506_359_481_217_281,
    6_464_176_160_860_818_002,
    2_967_870_763_814_773_120,
];

#[test]
fn same_boards_however_played() {
    for seed in 0..20 {
        // One run clears room 0 the solver's way; the other first flags,
        // unflags and starts from a corner.
        let mut a = Run::new(seed);
        clear_room(&mut a);
        let mut b = Run::new(seed);
        b.apply(RunAction::Board(Action::ToggleFlag(pos(8, 8))))
            .unwrap();
        b.apply(RunAction::Board(Action::ToggleFlag(pos(8, 8))))
            .unwrap();
        b.apply(reveal(pos(0, 0))).unwrap();
        clear_room(&mut b);
        if a.view().status() != RunStatus::InProgress || b.view().status() != RunStatus::InProgress
        {
            continue;
        }
        let entered_a = a.apply(RunAction::NextRoom).unwrap();
        let entered_b = b.apply(RunAction::NextRoom).unwrap();
        assert_eq!(entered_a, entered_b, "seed {seed}");
        let first = centre(&a);
        a.apply(reveal(first)).unwrap();
        b.apply(reveal(first)).unwrap();
        assert_eq!(a.board, b.board, "seed {seed}");
    }
}

#[test]
fn reveals_report_board_events() {
    let mut run = Run::new(3);
    let mut board = room_board(3, 0);
    let expected: Vec<RunEvent> = board
        .apply(Action::Reveal(pos(4, 4)))
        .unwrap()
        .into_iter()
        .map(RunEvent::Board)
        .collect();
    assert_eq!(run.apply(reveal(pos(4, 4))).unwrap(), expected);
}

#[test]
fn refused_board_action() {
    let mut run = Run::new(3);
    run.apply(RunAction::Board(Action::ToggleFlag(pos(0, 0))))
        .unwrap();
    let before = run.clone();
    assert_eq!(
        run.apply(reveal(pos(0, 0))),
        Err(RunRejection::Board(Rejection::Flagged(pos(0, 0))))
    );
    assert_eq!(run, before);
}

#[test]
fn a_mine_costs_health() {
    let (mut run, mine) = started_with_mine(11);
    let events = run.apply(reveal(mine)).unwrap();
    assert_eq!(
        events,
        [
            RunEvent::Board(GameEvent::MineHit { pos: mine }),
            RunEvent::HealthLost { health: 2 }
        ]
    );
    assert_eq!(run.view().health(), 2);
    assert_eq!(run.view().status(), RunStatus::InProgress);
    assert_eq!(run.view().board().tile(mine), Some(TileView::Detonated));
}

#[test]
fn last_health() {
    let (mut run, mine) = started_with_mine(12);
    run.health = 1;
    let events = run.apply(reveal(mine)).unwrap();
    assert_eq!(
        &events[1..],
        [RunEvent::HealthLost { health: 0 }, RunEvent::RunLost]
    );
    assert_eq!(run.view().status(), RunStatus::Lost);
}

/// Finds a run where a chord would reveal two mines: a revealed number of at
/// least 2 whose mines are all hidden, with enough safe hidden neighbours
/// to flag. Returns the run with those flags placed, and the chord.
fn chord_into_two_mines() -> (Run, Pos) {
    for seed in 0..500 {
        let mut run = Run::new(seed);
        run.apply(reveal(centre(&run))).unwrap();
        let view = run.view().board();
        for (at, tile) in view.tiles() {
            let TileView::Revealed(number) = tile else {
                continue;
            };
            if number < 2 {
                continue;
            }
            let around: Vec<Pos> = hidden(&run)
                .into_iter()
                .filter(|h| h.x.abs_diff(at.x) <= 1 && h.y.abs_diff(at.y) <= 1)
                .collect();
            let (mines, safe): (Vec<Pos>, Vec<Pos>) =
                around.iter().partition(|&&h| is_mine(&run, h));
            if mines.len() == usize::from(number) && safe.len() >= usize::from(number) {
                let mut flagged = run.clone();
                for &s in &safe[..usize::from(number)] {
                    flagged
                        .apply(RunAction::Board(Action::ToggleFlag(s)))
                        .unwrap();
                }
                return (flagged, at);
            }
        }
    }
    panic!("no seed with a two-mine chord");
}

#[test]
fn two_mines_in_one_chord() {
    let (mut run, at) = chord_into_two_mines();
    let events = run.apply(RunAction::Board(Action::Chord(at))).unwrap();
    let health: Vec<&RunEvent> = events
        .iter()
        .filter(|e| matches!(e, RunEvent::HealthLost { .. }))
        .collect();
    let hits = events
        .iter()
        .filter(|e| matches!(e, RunEvent::Board(GameEvent::MineHit { .. })))
        .count();
    assert!(hits >= 2);
    assert_eq!(health[0], &RunEvent::HealthLost { health: 2 });
    assert_eq!(health[1], &RunEvent::HealthLost { health: 1 });
    // Each health event follows its mine hit.
    for (i, event) in events.iter().enumerate() {
        if matches!(event, RunEvent::HealthLost { .. }) {
            assert!(matches!(
                events[i - 1],
                RunEvent::Board(GameEvent::MineHit { .. })
            ));
        }
    }
}

#[test]
fn next_room() {
    let mut run = Run::new(21);
    assert_eq!(
        run.apply(RunAction::NextRoom),
        Err(RunRejection::RoomNotCleared)
    );
    run.apply(reveal(centre(&run))).unwrap();
    let before = run.clone();
    assert_eq!(
        run.apply(RunAction::NextRoom),
        Err(RunRejection::RoomNotCleared)
    );
    assert_eq!(run, before);

    run.health = u8::MAX; // never lose while the solver guesses
    let (_, events) = clear_room(&mut run);
    assert_eq!(events.last(), Some(&RunEvent::RoomCleared { room: 0 }));
    let entered = run.apply(RunAction::NextRoom).unwrap();
    assert_eq!(
        entered,
        [RunEvent::RoomEntered {
            room: 1,
            config: FLOORS[1],
            seed: room_seed(21, 1)
        }]
    );
    assert_eq!(run.view().room(), 1);
    assert_eq!(run.view().board().status(), BoardStatus::NotStarted);
}

#[test]
fn last_room_wins_the_run() {
    let mut run = Run::new(33);
    run.room = FLOORS.len() - 1;
    run.board = room_board(33, run.room);
    run.health = u8::MAX;
    let (_, events) = clear_room(&mut run);
    assert_eq!(
        &events[events.len() - 2..],
        [
            RunEvent::RoomCleared {
                room: FLOORS.len() - 1
            },
            RunEvent::RunWon
        ]
    );
    assert_eq!(run.view().status(), RunStatus::Won);
    assert_eq!(run.apply(RunAction::NextRoom), Err(RunRejection::RunOver));
}

#[test]
fn finished_runs_refuse_everything() {
    let (mut run, mine) = started_with_mine(12);
    run.health = 1;
    run.apply(reveal(mine)).unwrap();
    let before = run.clone();
    for action in [
        reveal(pos(0, 0)),
        RunAction::Board(Action::ToggleFlag(pos(0, 0))),
        RunAction::NextRoom,
    ] {
        assert_eq!(run.apply(action), Err(RunRejection::RunOver));
    }
    assert_eq!(run, before);
}

#[test]
fn view() {
    let (mut run, mine) = started_with_mine(14);
    run.apply(reveal(mine)).unwrap();
    let view = run.view();
    assert_eq!((view.room(), view.health()), (0, 2));
    assert_eq!(view.board().mines_hit(), 1);
    // Hidden tiles stay hidden: no other mine is readable.
    let detonated = view
        .board()
        .tiles()
        .filter(|&(_, t)| t == TileView::Detonated)
        .count();
    assert_eq!(detonated, 1);
}

/// Replays `run`'s actions from its seed and checks the same events and
/// the same final run come out.
fn assert_replays(run: &Run, actions: &[RunAction], events: &[RunEvent]) {
    let seed = run.seed();
    let (replayed, replayed_events) = Run::replay(seed, actions).unwrap();
    assert_eq!(replayed_events, events, "seed {seed}");
    assert_eq!(&replayed, run, "seed {seed}");
}

/// Whole runs played by the solver, which reach the deep rooms, replay
/// exactly. (150 runs: the solver is slow in unoptimised test builds.)
#[test]
fn solver_runs_replay() {
    let (mut won, mut deepest) = (0, 0);
    for seed in 0..150 {
        let mut run = Run::new(seed);
        let (mut actions, mut events) = (Vec::new(), Vec::new());
        while run.view().status() == RunStatus::InProgress {
            let (a, e) = clear_room(&mut run);
            actions.extend(a);
            events.extend(e);
            if run.view().status() == RunStatus::InProgress {
                actions.push(RunAction::NextRoom);
                events.extend(run.apply(RunAction::NextRoom).unwrap());
            }
        }
        assert_replays(&run, &actions, &events);
        won += usize::from(run.view().status() == RunStatus::Won);
        deepest = deepest.max(run.view().room());
    }
    assert!(
        won > 0 && deepest == FLOORS.len() - 1,
        "won {won}, deepest {deepest}"
    );
}

/// Runs played by random reveals, flags and chords, which hit mines and
/// lose, replay exactly. Refused actions are not recorded.
#[test]
fn random_runs_replay() {
    let mut lost = 0;
    for seed in 0..1000 {
        let mut run = Run::new(seed);
        let mut rng = GameRng::new(seed ^ 0x7A11);
        let (mut actions, mut events) = (Vec::new(), Vec::new());
        while run.view().status() == RunStatus::InProgress {
            let action = if run.view().board().status() == BoardStatus::Won {
                RunAction::NextRoom
            } else {
                let board = run.view().board();
                let at = pos(
                    u16::try_from(rng.below(u64::from(board.width()))).unwrap(),
                    u16::try_from(rng.below(u64::from(board.height()))).unwrap(),
                );
                match rng.below(10) {
                    0 => RunAction::Board(Action::ToggleFlag(at)),
                    1 => RunAction::Board(Action::Chord(at)),
                    _ => reveal(at),
                }
            };
            if let Ok(new) = run.apply(action) {
                actions.push(action);
                events.extend(new);
            }
        }
        assert_replays(&run, &actions, &events);
        lost += usize::from(run.view().status() == RunStatus::Lost);
    }
    assert!(lost > 900, "only {lost} random runs lost");
}

#[test]
fn replay_reports_the_refused_action() {
    let actions = [reveal(pos(4, 4)), RunAction::NextRoom];
    assert_eq!(
        Run::replay(1, &actions),
        Err((1, RunRejection::RoomNotCleared))
    );
}
