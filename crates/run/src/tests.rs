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

fn start() -> MapPos {
    MapPos::new(0, START_COLUMN)
}

/// A random room reachable from the current one.
fn random_reachable(run: &Run, rng: &mut GameRng) -> RunAction {
    let rooms: Vec<MapPos> = run.view().map().reachable().collect();
    let pick = usize::try_from(rng.below(rooms.len() as u64)).unwrap();
    RunAction::Enter(rooms[pick].column)
}

/// The next move the solver would play: every proven-safe tile first, then
/// its recommended guess. The room must not be won yet.
fn next_actions(run: &Run) -> Vec<RunAction> {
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
    assert_eq!((view.floor(), view.floor_count()), (0, 6));
    assert_eq!(view.position(), MapPos::new(0, 2));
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
    let seeds: Vec<u64> = [start(), MapPos::new(1, 1), MapPos::new(5, 4)]
        .into_iter()
        .map(|room| room_seed(0, room))
        .collect();
    assert_eq!(seeds, PINNED_ROOM_SEEDS);
    assert_ne!(room_seed(1, start()), room_seed(2, start()));
    assert_ne!(
        room_seed(1, MapPos::new(1, 2)),
        room_seed(1, MapPos::new(2, 1))
    );
    assert_eq!(Run::new(5).board.seed(), room_seed(5, start()));
}

const PINNED_ROOM_SEEDS: [u64; 3] = [
    2_967_870_763_814_773_120,
    882_384_828_528_501_685,
    522_075_914_355_119_772,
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
        let entered_a = a.apply(RunAction::Enter(3)).unwrap();
        let entered_b = b.apply(RunAction::Enter(3)).unwrap();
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
    let mut board = room_board(3, &Map::generate(3), start());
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
        run.apply(RunAction::Enter(2)),
        Err(RunRejection::RoomNotCleared)
    );
    run.apply(reveal(centre(&run))).unwrap();
    let before = run.clone();
    assert_eq!(
        run.apply(RunAction::Enter(2)),
        Err(RunRejection::RoomNotCleared)
    );
    assert_eq!(run, before);

    run.health = u8::MAX; // never lose while the solver guesses
    let (_, events) = clear_room(&mut run);
    assert_eq!(
        events[events.len() - 2],
        RunEvent::RoomCleared { room: start() }
    );
    let entered = run.apply(RunAction::Enter(3)).unwrap();
    let room = MapPos::new(1, 3);
    let map = Map::generate(21);
    assert_eq!(
        entered,
        [RunEvent::RoomEntered {
            room,
            kind: map.kind(room),
            danger: map.danger(room),
            config: room_config(1, map.kind(room)),
            seed: room_seed(21, room)
        }]
    );
    assert_eq!(run.view().floor(), 1);
    assert_eq!(run.view().position(), room);
    assert_eq!(run.view().board().status(), BoardStatus::NotStarted);
}

/// A run with its current room cleared, on the first floor.
fn cleared_first_room(seed: u64) -> Run {
    let mut run = Run::new(seed);
    run.health = u8::MAX;
    clear_room(&mut run);
    run
}

#[test]
fn unreachable_rooms_are_refused() {
    let mut run = cleared_first_room(22);
    let before = run.clone();
    for column in [0, 4, MAP_WIDTH, usize::MAX] {
        assert_eq!(
            run.apply(RunAction::Enter(column)),
            Err(RunRejection::Unreachable),
            "column {column}"
        );
    }
    assert_eq!(run, before);
    for column in 1..=3 {
        assert!(run.clone().apply(RunAction::Enter(column)).is_ok());
    }
}

/// Moves `run` to `room` on the last floor, as if the path there was played.
fn jump_to(run: &mut Run, room: MapPos) {
    run.path.push(room);
    run.board = room_board(run.seed, &run.map, room);
}

#[test]
fn last_room_wins_the_run() {
    let mut run = Run::new(33);
    let last = MapPos::new(FLOOR_COUNT - 1, 1);
    jump_to(&mut run, last);
    run.health = u8::MAX;
    let (_, events) = clear_room(&mut run);
    let gold = room_gold(&run, last);
    assert_eq!(
        &events[events.len() - 3..],
        [
            RunEvent::RoomCleared { room: last },
            RunEvent::GoldEarned {
                amount: gold,
                total: gold
            },
            RunEvent::RunWon
        ]
    );
    assert_eq!(run.view().status(), RunStatus::Won);
    assert_eq!(run.view().map().reachable().count(), 0);
    assert_eq!(run.apply(RunAction::Enter(1)), Err(RunRejection::RunOver));
}

/// The gold `room` earns when cleared.
fn room_gold(run: &Run, room: MapPos) -> u32 {
    match run.map.kind(room) {
        RoomKind::Ordinary | RoomKind::Shop => ROOM_GOLD,
        RoomKind::Elite => ELITE_GOLD,
    }
}

#[test]
fn hints_spend_charges() {
    let mut run = Run::new(5);
    assert_eq!(run.view().hint_charges(), STARTING_HINTS);
    assert_eq!(STARTING_HINTS, 2);
    for left in (0..STARTING_HINTS).rev() {
        assert_eq!(
            run.apply(RunAction::Hint),
            Ok(vec![RunEvent::HintUsed { charges: left }])
        );
        assert_eq!(run.view().hint_charges(), left);
    }
    let before = run.clone();
    assert_eq!(run.apply(RunAction::Hint), Err(RunRejection::NoHintCharges));
    assert_eq!(run, before);
}

#[test]
fn no_hint_on_a_cleared_board() {
    let mut run = cleared_first_room(6);
    let before = run.clone();
    assert_eq!(run.apply(RunAction::Hint), Err(RunRejection::NothingToHint));
    assert_eq!(run, before);
    assert_eq!(run.view().hint_charges(), STARTING_HINTS);
}

#[test]
fn clearing_rooms_earns_gold() {
    assert_eq!((ROOM_GOLD, ELITE_GOLD), (10, 25));
    // Seed 0 has an elite above the start room (column 2 of floor 2).
    let mut run = Run::new(0);
    run.health = u8::MAX;
    assert_eq!(run.view().gold(), 0);
    let (_, events) = clear_room(&mut run);
    assert_eq!(
        events[events.len() - 2..],
        [
            RunEvent::RoomCleared { room: start() },
            RunEvent::GoldEarned {
                amount: 10,
                total: 10
            }
        ]
    );
    run.apply(RunAction::Enter(2)).unwrap();
    assert_eq!(run.map.kind(MapPos::new(1, 2)), RoomKind::Elite);
    let (_, events) = clear_room(&mut run);
    assert_eq!(
        events.last(),
        Some(&RunEvent::GoldEarned {
            amount: 25,
            total: 35
        })
    );
    assert_eq!(run.view().gold(), 35);
}

#[test]
fn a_lost_board_earns_nothing() {
    let (mut run, mine) = started_with_mine(12);
    run.health = 1;
    let events = run.apply(reveal(mine)).unwrap();
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, RunEvent::GoldEarned { .. }))
    );
    assert_eq!(run.view().gold(), 0);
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
        RunAction::Enter(2),
        RunAction::Hint,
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
    assert_eq!((view.floor(), view.health()), (0, 2));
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
        let mut rng = GameRng::new(seed ^ 0x9A7B);
        let (mut actions, mut events) = (Vec::new(), Vec::new());
        while run.view().status() == RunStatus::InProgress {
            if run.view().hint_charges() > 0 {
                actions.push(RunAction::Hint);
                events.extend(run.apply(RunAction::Hint).unwrap());
            }
            let (a, e) = clear_room(&mut run);
            actions.extend(a);
            events.extend(e);
            if run.view().status() == RunStatus::InProgress {
                let enter = random_reachable(&run, &mut rng);
                actions.push(enter);
                events.extend(run.apply(enter).unwrap());
            }
        }
        assert_replays(&run, &actions, &events);
        won += usize::from(run.view().status() == RunStatus::Won);
        deepest = deepest.max(run.view().floor());
    }
    assert!(
        won > 0 && deepest == FLOOR_COUNT - 1,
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
                random_reachable(&run, &mut rng)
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
    let actions = [reveal(pos(4, 4)), RunAction::Enter(2)];
    assert_eq!(
        Run::replay(1, &actions),
        Err((1, RunRejection::RoomNotCleared))
    );
}

#[test]
fn same_room_by_two_paths() {
    // Column 2 of the third floor, by way of columns 1 and 3 of the second.
    for seed in 0..10 {
        let target = MapPos::new(2, 2);
        let mut boards = Vec::new();
        for via in [1, 3] {
            let mut run = cleared_first_room(seed);
            run.apply(RunAction::Enter(via)).unwrap();
            clear_room(&mut run);
            let entered = run.apply(RunAction::Enter(2)).unwrap();
            let RunEvent::RoomEntered {
                room,
                seed: board_seed,
                ..
            } = entered[0]
            else {
                panic!("{entered:?}");
            };
            assert_eq!((room, board_seed), (target, room_seed(seed, target)));
            let first = centre(&run);
            run.apply(reveal(first)).unwrap();
            boards.push(run.board);
        }
        assert_eq!(boards[0], boards[1], "seed {seed}");
    }
}

#[test]
fn elite_rooms_get_elite_boards() {
    let mut seen = false;
    for seed in 0..20 {
        let mut run = cleared_first_room(seed);
        let map = Map::generate(seed);
        let Some(elite) = Map::reachable(start()).find(|&room| map.kind(room) == RoomKind::Elite)
        else {
            continue;
        };
        let entered = run.apply(RunAction::Enter(elite.column)).unwrap();
        let RunEvent::RoomEntered { kind, config, .. } = entered[0] else {
            panic!("{entered:?}");
        };
        assert_eq!((kind, config), (RoomKind::Elite, elite_config(1)));
        assert_eq!(run.board.config(), elite_config(1));
        seen = true;
    }
    assert!(seen, "no elite next to the start in 20 seeds");
}

#[test]
fn the_map_is_fogged() {
    let mut run = cleared_first_room(40);
    let map = Map::generate(40);
    let fogged_except = |run: &Run, entered: &[MapPos]| {
        let view = run.view().map();
        for floor in 0..view.floors() {
            for column in 0..view.width() {
                let at = MapPos::new(floor, column);
                // A shop shows within two floors above and two columns
                // either side of a room entered.
                let shop = map.kind(at) == RoomKind::Shop
                    && entered.iter().any(|room| {
                        room.floor < at.floor
                            && at.floor <= room.floor + 2
                            && room.column.abs_diff(at.column) <= 2
                    });
                let expected = if entered.contains(&at) {
                    MapTile::Entered {
                        kind: map.kind(at),
                        danger: map.danger(at),
                    }
                } else if entered.iter().any(|&room| map.scouted(room) == at) {
                    MapTile::Scouted {
                        danger: map.danger(at),
                        shop,
                    }
                } else {
                    MapTile::Fogged { shop }
                };
                assert_eq!(view.tile(at), expected, "{at:?}");
            }
        }
    };
    fogged_except(&run, &[start()]);
    assert_eq!(run.view().map().current(), start());
    assert!(run.view().map().reachable().eq(Map::reachable(start())));

    run.apply(RunAction::Enter(1)).unwrap();
    let second = MapPos::new(1, 1);
    fogged_except(&run, &[start(), second]);
    assert_eq!(run.view().map().current(), second);
    assert!(run.view().map().reachable().eq(Map::reachable(second)));
    assert_eq!(
        run.view().map().tile(MapPos::new(FLOOR_COUNT, 0)),
        MapTile::Fogged { shop: false }
    );
}

/// Entering a room scouts one neighbour on its floor: its danger number
/// shows and its kind does not; a scouted room that is also entered reads
/// as entered.
#[test]
fn entering_scouts_a_neighbour() {
    for seed in 0..20 {
        let map = Map::generate(seed);
        let mut run = Run::new(seed);
        let scouted = map.scouted(start());
        assert_eq!(scouted.floor, 0);
        assert_eq!(scouted.column.abs_diff(start().column), 1);
        assert_eq!(
            run.view().map().tile(scouted),
            MapTile::Scouted {
                danger: map.danger(scouted),
                shop: false,
            },
            "seed {seed}"
        );
        let other = MapPos::new(0, 2 * start().column - scouted.column);
        assert_eq!(
            run.view().map().tile(other),
            MapTile::Fogged { shop: false }
        );

        run.path.push(scouted);
        assert!(matches!(
            run.view().map().tile(scouted),
            MapTile::Entered { .. }
        ));
    }
}

mod map {
    use super::*;

    fn all_rooms() -> impl Iterator<Item = MapPos> {
        (0..FLOOR_COUNT)
            .flat_map(|floor| (0..MAP_WIDTH).map(move |column| MapPos::new(floor, column)))
    }

    fn elites_on(map: &Map, floor: usize) -> Vec<usize> {
        (0..MAP_WIDTH)
            .filter(|&column| map.kind(MapPos::new(floor, column)) == RoomKind::Elite)
            .collect()
    }

    #[test]
    fn size() {
        assert_eq!((FLOOR_COUNT, MAP_WIDTH), (FLOORS.len(), 5));
        assert_eq!(all_rooms().filter(|room| room.on_map()).count(), 30);
        assert!(!MapPos::new(FLOOR_COUNT, 0).on_map());
        assert!(!MapPos::new(0, MAP_WIDTH).on_map());
    }

    #[test]
    fn reachable_rooms() {
        let columns = |floor, column| -> Vec<(usize, usize)> {
            Map::reachable(MapPos::new(floor, column))
                .map(|room| (room.floor, room.column))
                .collect()
        };
        assert_eq!(columns(0, 2), [(1, 1), (1, 2), (1, 3)]);
        assert_eq!(columns(2, 0), [(3, 0), (3, 1)]);
        assert_eq!(columns(3, 4), [(4, 3), (4, 4)]);
        assert_eq!(columns(FLOOR_COUNT - 1, 2), []);
    }

    #[test]
    fn elites_per_floor() {
        let mut counts = [0_usize; 3];
        for seed in 0..1000 {
            let map = Map::generate(seed);
            assert!(elites_on(&map, 0).is_empty(), "seed {seed}");
            for floor in 1..FLOOR_COUNT {
                let count = elites_on(&map, floor).len();
                assert!((1..=2).contains(&count), "seed {seed} floor {floor}");
                counts[count] += 1;
            }
        }
        assert!(counts[1] > 1000 && counts[2] > 1000, "{counts:?}");
    }

    #[test]
    fn danger_counts_elite_neighbours() {
        for seed in 0..200 {
            let map = Map::generate(seed);
            for room in all_rooms() {
                let mut expected = 0;
                for other in all_rooms() {
                    let near = other.floor.abs_diff(room.floor) <= 1
                        && other.column.abs_diff(room.column) <= 1;
                    if near && other != room && map.kind(other) == RoomKind::Elite {
                        expected += 1;
                    }
                }
                assert_eq!(map.danger(room), expected, "seed {seed} {room:?}");
            }
        }
    }

    #[test]
    fn corners_count_three_neighbours() {
        // A map whose rooms are all elites counts every neighbour.
        let map = Map::from_elites([[true; MAP_WIDTH]; FLOOR_COUNT]);
        let last = FLOOR_COUNT - 1;
        for corner in [(0, 0), (0, 4), (last, 0), (last, 4)] {
            assert_eq!(map.danger(MapPos::new(corner.0, corner.1)), 3);
        }
        assert_eq!(map.danger(MapPos::new(0, 2)), 5);
        assert_eq!(map.danger(MapPos::new(2, 2)), 8);
    }

    #[test]
    fn same_seed_same_map() {
        assert_eq!(Map::generate(9), Map::generate(9));
        assert_eq!(Run::new(9).map, Map::generate(9));
        assert!((0..20).any(|seed| Map::generate(seed) != Map::generate(seed + 1)));
    }

    #[test]
    fn map_is_pinned() {
        let map = Map::generate(0);
        let elites: Vec<Vec<usize>> = (0..FLOOR_COUNT)
            .map(|floor| elites_on(&map, floor))
            .collect();
        assert_eq!(elites, PINNED_ELITES);
    }

    const PINNED_ELITES: [&[usize]; FLOOR_COUNT] = [&[], &[2], &[0, 2], &[0, 3], &[2], &[3, 4]];

    /// For seed 0, the column each room scouts, floor by floor.
    const PINNED_SCOUTS: [[usize; MAP_WIDTH]; FLOOR_COUNT] = [
        [1, 0, 3, 4, 3],
        [1, 2, 1, 4, 3],
        [1, 2, 3, 2, 3],
        [1, 0, 3, 4, 3],
        [1, 2, 3, 2, 3],
        [1, 0, 3, 2, 3],
    ];

    fn scouts_of(map: &Map) -> [[usize; MAP_WIDTH]; FLOOR_COUNT] {
        core::array::from_fn(|floor| {
            core::array::from_fn(|column| map.scouted(MapPos::new(floor, column)).column)
        })
    }

    /// For seed 0, each floor's shop column.
    const PINNED_SHOPS: [Option<usize>; FLOOR_COUNT] =
        [None, Some(4), Some(3), Some(1), Some(4), None];

    #[test]
    fn shops_are_pinned() {
        let map = Map::generate(0);
        let shops: Vec<Option<usize>> = (0..FLOOR_COUNT).map(|floor| map.shop(floor)).collect();
        assert_eq!(shops, PINNED_SHOPS);
    }

    #[test]
    fn one_shop_on_each_middle_floor() {
        for seed in 0..500 {
            let map = Map::generate(seed);
            for floor in 0..FLOOR_COUNT {
                let shops: Vec<usize> = (0..MAP_WIDTH)
                    .filter(|&c| map.kind(MapPos::new(floor, c)) == RoomKind::Shop)
                    .collect();
                let expected = usize::from(has_shop(floor));
                assert_eq!(shops.len(), expected, "seed {seed} floor {floor}");
                assert_eq!(map.shop(floor), shops.first().copied());
            }
        }
        assert!(!has_shop(0) && has_shop(1) && has_shop(4) && !has_shop(FLOOR_COUNT - 1));
    }

    #[test]
    fn shop_boards_are_ordinary() {
        for (floor, &config) in FLOORS.iter().enumerate() {
            assert_eq!(room_config(floor, RoomKind::Shop), config);
        }
    }

    #[test]
    fn scouts_are_pinned() {
        assert_eq!(scouts_of(&Map::generate(0)), PINNED_SCOUTS);
    }

    #[test]
    fn scouts_are_neighbours_and_edges_scout_inward() {
        let (mut left, mut right) = (0, 0);
        for seed in 0..200 {
            let map = Map::generate(seed);
            assert_eq!(map, Map::generate(seed));
            for floor in 0..FLOOR_COUNT {
                assert_eq!(map.scouted(MapPos::new(floor, 0)).column, 1);
                assert_eq!(
                    map.scouted(MapPos::new(floor, MAP_WIDTH - 1)).column,
                    MAP_WIDTH - 2
                );
                for column in 1..MAP_WIDTH - 1 {
                    let scouted = map.scouted(MapPos::new(floor, column));
                    assert_eq!(scouted.floor, floor);
                    if scouted.column + 1 == column {
                        left += 1;
                    } else {
                        assert_eq!(scouted.column, column + 1);
                        right += 1;
                    }
                }
            }
        }
        // 200 maps × 6 floors × 3 middle rooms, about half each way.
        assert!(
            (1_600..2_000).contains(&left) && left + right == 3_600,
            "{left} {right}"
        );
    }

    #[test]
    fn elite_configs() {
        let expected = [(10, 13), (13, 17), (27, 36), (49, 65), (55, 73), (106, 141)];
        for (floor, (ordinary, elite)) in expected.into_iter().enumerate() {
            let (o, e) = (FLOORS[floor], elite_config(floor));
            assert_eq!((o.mines, e.mines), (ordinary, elite), "floor {floor}");
            assert_eq!((e.width, e.height), (o.width, o.height));
            assert!(e.validate().is_ok(), "{e:?}");
            assert_eq!(room_config(floor, RoomKind::Ordinary), o);
            assert_eq!(room_config(floor, RoomKind::Elite), e);
        }
    }
}

/// Shop sight: two floors above, two columns either side of a room entered.
mod sight {
    use super::*;

    fn known(run: &Run) -> Vec<MapPos> {
        let map = run.view().map();
        (0..FLOOR_COUNT)
            .flat_map(|floor| (0..MAP_WIDTH).map(move |column| MapPos::new(floor, column)))
            .filter(|&pos| map.known_shop(pos))
            .collect()
    }

    #[test]
    fn a_new_run_sees_the_next_two_shops() {
        for seed in 0..50 {
            let run = Run::new(seed);
            let expected: Vec<MapPos> = [1, 2]
                .map(|floor| MapPos::new(floor, run.map.shop(floor).unwrap()))
                .to_vec();
            assert_eq!(known(&run), expected, "seed {seed}");
            for &shop in &expected {
                let tile = run.view().map().tile(shop);
                assert!(
                    matches!(
                        tile,
                        MapTile::Fogged { shop: true } | MapTile::Scouted { shop: true, .. }
                    ),
                    "{tile:?}"
                );
            }
        }
    }

    #[test]
    fn shops_out_of_sight_stay_unknown() {
        let mut checked = 0;
        for seed in 0..200 {
            let mut run = Run::new(seed);
            if run.map.shop(4) != Some(4) {
                continue;
            }
            for (floor, column) in [(1, 1), (2, 0), (3, 1)] {
                run.path.push(MapPos::new(floor, column));
            }
            assert!(
                !run.view().map().known_shop(MapPos::new(4, 4)),
                "seed {seed}"
            );
            assert!(!run.view().map().in_shop_sight(MapPos::new(4, 4)));
            assert!(run.view().map().in_shop_sight(MapPos::new(4, 3)));
            checked += 1;
        }
        assert!(checked > 10, "{checked}");
    }

    #[test]
    fn known_shops_stay_known() {
        for seed in 0..50 {
            let mut run = Run::new(seed);
            let mut seen = known(&run);
            for (floor, column) in [(1, 1), (2, 0), (3, 0), (4, 0)] {
                run.path.push(MapPos::new(floor, column));
                let now = known(&run);
                assert!(seen.iter().all(|shop| now.contains(shop)), "seed {seed}");
                seen = now;
            }
        }
    }
}

/// Shops: opening, buying and refusals.
mod shops {
    use super::*;

    /// A run on floor 2 in a shop room with its board won, and the run
    /// before that board was played. Plenty of health.
    fn at_open_shop() -> (Run, Run) {
        for seed in 0.. {
            let mut run = Run::new(seed);
            run.health = u8::MAX;
            let Some(column) = run.map.shop(1).filter(|c| (1..=3).contains(c)) else {
                continue;
            };
            clear_room(&mut run);
            run.apply(RunAction::Enter(column)).unwrap();
            let before = run.clone();
            clear_room(&mut run);
            run.health = 2;
            return (run, before);
        }
        unreachable!()
    }

    #[test]
    fn a_shop_opens_after_its_gold() {
        let (run, mut before) = at_open_shop();
        let room = run.view().position();
        // Play the shop room's board again to see the win's events.
        let (_, events) = clear_room(&mut before);
        assert_eq!(
            events[events.len() - 3..],
            [
                RunEvent::RoomCleared { room },
                RunEvent::GoldEarned {
                    amount: ROOM_GOLD,
                    total: before.gold
                },
                RunEvent::ShopOpened { stock: Stock::FULL },
            ]
        );
        assert_eq!(Stock::FULL, Stock { hints: 2, heals: 1 });
        assert_eq!(run.view().shop(), Some(Stock::FULL));
    }

    #[test]
    fn buying_a_hint_charge() {
        let (mut run, _) = at_open_shop();
        run.gold = 30;
        run.hint_charges = 1;
        let events = run.apply(RunAction::Buy(ShopItem::Hint)).unwrap();
        assert_eq!(
            events,
            [RunEvent::Bought {
                item: ShopItem::Hint,
                gold: 15,
                stock: Stock { hints: 1, heals: 1 }
            }]
        );
        assert_eq!((run.view().gold(), run.view().hint_charges()), (15, 2));
        assert_eq!(run.view().shop(), Some(Stock { hints: 1, heals: 1 }));
    }

    #[test]
    fn buying_healing() {
        let (mut run, _) = at_open_shop();
        run.gold = 25;
        run.apply(RunAction::Buy(ShopItem::Heal)).unwrap();
        assert_eq!((run.view().health(), run.view().gold()), (3, 0));
        assert_eq!(run.view().shop().unwrap().heals, 0);
    }

    fn refused(run: &mut Run, item: ShopItem, rejection: RunRejection) {
        let before = run.clone();
        assert_eq!(run.view().can_buy(item), Err(rejection));
        assert_eq!(run.apply(RunAction::Buy(item)), Err(rejection));
        assert_eq!(*run, before);
    }

    #[test]
    fn refusals() {
        // Not a shop: the first room.
        let mut run = cleared_first_room(0);
        run.gold = 100;
        refused(&mut run, ShopItem::Hint, RunRejection::NotAShop);

        // The shop room's board isn't won yet.
        let (mut run, mut before) = at_open_shop();
        before.gold = 100;
        refused(&mut before, ShopItem::Hint, RunRejection::ShopClosed);

        // Sold out, then full health, then too little gold.
        run.gold = 100;
        run.health = 3;
        run.apply(RunAction::Buy(ShopItem::Hint)).unwrap();
        run.apply(RunAction::Buy(ShopItem::Hint)).unwrap();
        refused(&mut run, ShopItem::Hint, RunRejection::SoldOut);
        refused(&mut run, ShopItem::Heal, RunRejection::FullHealth);
        run.health = 2;
        run.gold = HEAL_PRICE - 1;
        refused(&mut run, ShopItem::Heal, RunRejection::NotEnoughGold);
        // Sold out comes before too little gold.
        refused(&mut run, ShopItem::Hint, RunRejection::SoldOut);
    }

    #[test]
    fn leaving_closes_the_shop() {
        let (mut run, _) = at_open_shop();
        run.gold = 100;
        let column = run.view().map().reachable().next().unwrap().column;
        run.apply(RunAction::Enter(column)).unwrap();
        assert_eq!(run.view().shop(), None);
        // Floor 3's shop may be the room entered: then it is closed.
        let rejection = run.view().can_buy(ShopItem::Hint).unwrap_err();
        assert!(matches!(
            rejection,
            RunRejection::NotAShop | RunRejection::ShopClosed
        ));
    }

    #[test]
    fn the_next_shop_starts_full() {
        let (mut run, _) = at_open_shop();
        run.gold = 1_000;
        run.health = 2;
        run.apply(RunAction::Buy(ShopItem::Hint)).unwrap();
        run.apply(RunAction::Buy(ShopItem::Heal)).unwrap();
        // Walk on to floor 3's shop if it is reachable.
        let column = run.map.shop(2).unwrap();
        if run.apply(RunAction::Enter(column)).is_ok() {
            run.health = u8::MAX;
            clear_room(&mut run);
            assert_eq!(run.view().shop(), Some(Stock::FULL));
        }
    }

    /// Over random runs that buy whatever they can, `can_buy` agrees with
    /// `apply`, and replays reproduce every purchase.
    #[test]
    fn can_buy_agrees_and_replays() {
        let mut bought = 0;
        for seed in 0..30 {
            let mut rng = GameRng::new(seed);
            let mut run = Run::new(seed);
            run.health = u8::MAX;
            let mut actions = Vec::new();
            loop {
                let (played, _) = clear_room(&mut run);
                actions.extend(played);
                if run.view().status() != RunStatus::InProgress {
                    break;
                }
                for item in ShopItem::ALL {
                    for _ in 0..3 {
                        let expected = run.view().can_buy(item);
                        let result = run.apply(RunAction::Buy(item)).map(|_| ());
                        assert_eq!(result, expected);
                        if result.is_ok() {
                            actions.push(RunAction::Buy(item));
                            bought += 1;
                        }
                    }
                }
                let enter = random_reachable(&run, &mut rng);
                run.apply(enter).unwrap();
                actions.push(enter);
            }
            // The replay starts at 3 health: compare what purchases change.
            let mut replayed = Run::new(seed);
            replayed.health = u8::MAX;
            for &action in &actions {
                replayed.apply(action).unwrap();
            }
            assert_eq!(replayed, run, "seed {seed}");
        }
        assert!(bought > 0);
    }
}
