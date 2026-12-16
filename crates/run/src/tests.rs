//! Tests of runs on real seeded boards. The solver (a dev-dependency) plays
//! where a test needs a room won.

use mineswept_core::{Action, BoardConfig, BoardStatus, GameRng, Pos, Rejection, TileView};
use mineswept_solver::analyse;

use super::*;

fn pos(x: u16, y: u16) -> Pos {
    Pos::new(x, y)
}

fn reveal(at: Pos) -> RunAction {
    RunAction::Board(Action::Reveal(at))
}

fn centre(run: &Run) -> Pos {
    let board = run.view().board().unwrap();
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
        .unwrap()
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
    let analysis = analyse(run.view().board().unwrap());
    let safe: Vec<RunAction> = analysis
        .safe_tiles()
        .filter(|&at| run.view().board().unwrap().tile(at) == Some(TileView::Hidden))
        .map(reveal)
        .collect();
    if safe.is_empty() {
        // The solver counts flags as covered, so it may pick a flagged tile
        // (Detector's): unflag it first.
        let recommended = analysis.recommend().unwrap();
        let next = recommended.pos;
        if recommended.mark {
            vec![RunAction::Board(Action::MarkBoss(next))]
        } else if run.view().board().unwrap().tile(next) == Some(TileView::Flagged) {
            vec![RunAction::Board(Action::ToggleFlag(next))]
        } else {
            vec![reveal(next)]
        }
    } else {
        safe
    }
}

/// Plays `run` with the solver until the current room is won or the run
/// ends. Returns the actions played and their events.
fn clear_room(run: &mut Run) -> (Vec<RunAction>, Vec<RunEvent>) {
    let (mut actions, mut events) = (Vec::new(), Vec::new());
    while run.view().status() == RunStatus::InProgress && !run.cleared() {
        for action in next_actions(run) {
            // A puzzle is cleared by its first reveal.
            if run.view().status() != RunStatus::InProgress || run.cleared() {
                break;
            }
            // A flood fill may already have revealed a later proven tile.
            if let RunAction::Board(Action::Reveal(at)) = action
                && run.view().board().unwrap().tile(at) != Some(TileView::Hidden)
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
    // Seven floors: the map's six and the boss floor.
    assert_eq!((view.floor(), view.floor_count()), (0, 7));
    assert_eq!(view.position(), MapPos::new(0, 2));
    assert_eq!(view.health(), STARTING_HEALTH);
    assert_eq!(view.board().unwrap().status(), BoardStatus::NotStarted);
    assert_eq!(view.board().unwrap().mines_hit(), 0);
    assert_eq!(run.board.as_ref().unwrap().mine_hits(), MineHits::Survive);
    assert_eq!(run.board.as_ref().unwrap().config(), FLOORS[0]);
}

#[test]
fn floors_never_get_easier() {
    for level in 0..=MAX_LEVEL {
        let floors: Vec<_> = (0..FLOOR_COUNT).map(|f| floor_config(f, level)).collect();
        floors_harder_with_depth(&floors);
    }
    assert_eq!(
        (0..FLOOR_COUNT)
            .map(|f| floor_config(f, 0))
            .collect::<Vec<_>>(),
        FLOORS
    );
}

fn floors_harder_with_depth(floors: &[BoardConfig]) {
    for pair in floors.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        assert!(b.tile_count() >= a.tile_count(), "{a:?} -> {b:?}");
        // b.mines / b.tiles >= a.mines / a.tiles, without division.
        assert!(
            u64::from(b.mines) * u64::from(a.tile_count())
                >= u64::from(a.mines) * u64::from(b.tile_count()),
            "{a:?} -> {b:?}"
        );
    }
    for config in floors {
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
    assert_eq!(Run::new(5).board.unwrap().seed(), room_seed(5, start()));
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
        if a.board.is_none() {
            continue; // an encounter room: nothing to compare
        }
        let first = centre(&a);
        a.apply(reveal(first)).unwrap();
        b.apply(reveal(first)).unwrap();
        assert_eq!(a.board, b.board, "seed {seed}");
    }
}

#[test]
fn reveals_report_board_events() {
    let mut run = Run::new(3);
    let mut board = room_board(3, start(), RoomKind::Ordinary, 0).unwrap();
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
    assert_eq!(
        run.view().board().unwrap().tile(mine),
        Some(TileView::Detonated)
    );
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
        let view = run.view().board().unwrap();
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
    let map = Map::generate(21);
    // A room with a board: see `entering_an_encounter_room` for the others.
    let room = Map::reachable(start())
        .find(|&room| map.kind(room).has_board())
        .unwrap();
    let entered = run.apply(RunAction::Enter(room.column)).unwrap();
    assert_eq!(
        entered,
        [RunEvent::RoomEntered {
            room,
            kind: map.kind(room),
            danger: map.danger(room),
            board: room_config(1, map.kind(room), 0).map(|config| (config, room_seed(21, room))),
        }]
    );
    assert_eq!(run.view().floor(), 1);
    assert_eq!(run.view().position(), room);
    assert_eq!(
        run.view().board().unwrap().status(),
        BoardStatus::NotStarted
    );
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

/// Moves `run` to `room`, as if the path there was played.
fn jump_to(run: &mut Run, room: MapPos) {
    run.path.push(room);
    run.board = room_board(run.seed, room, run.map.kind(room), run.setup.level);
}

/// Before the boss floor, clearing the map's last floor won the run; now
/// the run goes on, and the boss room is the only way on.
#[test]
fn last_room_goes_on_to_the_boss() {
    let mut run = Run::new(33);
    let last = MapPos::new(FLOOR_COUNT - 1, 1);
    jump_to(&mut run, last);
    run.health = u8::MAX;
    let (_, events) = clear_room(&mut run);
    let gold = room_gold(&run, last);
    assert!(
        events.ends_with(&[
            RunEvent::RoomCleared { room: last },
            RunEvent::GoldEarned {
                amount: gold,
                total: gold
            },
        ]) || run.map.kind(last) == RoomKind::Elite,
        "{events:?}"
    );
    assert!(!events.contains(&RunEvent::RunWon));
    assert_eq!(run.view().status(), RunStatus::InProgress);
    assert!(run.view().map().reachable().eq([BOSS_ROOM]));
}

/// The gold `room` earns when cleared.
fn room_gold(run: &Run, room: MapPos) -> u32 {
    match run.map.kind(room) {
        RoomKind::Ordinary | RoomKind::Shop => ROOM_GOLD,
        RoomKind::Elite => ELITE_GOLD,
        RoomKind::Encounter(_) | RoomKind::Boss => 0,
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
    assert_eq!((ROOM_GOLD, ELITE_GOLD), (18, 18));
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
                amount: 18,
                total: 18
            }
        ]
    );
    run.apply(RunAction::Enter(2)).unwrap();
    assert_eq!(run.map.kind(MapPos::new(1, 2)), RoomKind::Elite);
    let (_, events) = clear_room(&mut run);
    // The elite's gold comes before its relic offer.
    assert_eq!(
        events[events.len() - 2],
        RunEvent::GoldEarned {
            amount: 18,
            total: 36
        }
    );
    assert!(matches!(
        events.last(),
        Some(RunEvent::RelicsOffered { .. })
    ));
    assert_eq!(run.view().gold(), 36);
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
    assert_eq!(view.board().unwrap().mines_hit(), 1);
    // Hidden tiles stay hidden: no other mine is readable.
    let detonated = view
        .board()
        .unwrap()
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

/// Whole runs played by the solver, which reach the boss room and win
/// there, replay exactly. (150 runs: the solver is slow in unoptimised test builds.)
#[test]
fn solver_runs_replay() {
    let (mut won, mut deepest, mut chosen, mut puzzles) = (0, 0, 0, 0);
    for seed in 0..150 {
        let mut run = Run::new(seed);
        let mut rng = GameRng::new(seed ^ 0x9A7B);
        let (mut actions, mut events) = (Vec::new(), Vec::new());
        while run.view().status() == RunStatus::InProgress {
            puzzles += usize::from(run.view().puzzle().is_some());
            if run.view().hint_charges() > 0 && !run.cleared() && run.view().puzzle().is_none() {
                actions.push(RunAction::Hint);
                events.extend(run.apply(RunAction::Hint).unwrap());
            }
            if run.view().can_choose(0).is_ok() {
                chosen += 1;
                actions.push(RunAction::Choose(0));
                events.extend(run.apply(RunAction::Choose(0)).unwrap());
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
        won > 0 && deepest == BOSS_FLOOR && chosen > 0 && puzzles > 0,
        "won {won}, deepest {deepest}, encounter options chosen {chosen}, puzzles {puzzles}"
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
            let action = if run.cleared() {
                random_reachable(&run, &mut rng)
            } else {
                let board = run.view().board().unwrap();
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
    let mut compared = 0;
    for seed in 0..10 {
        let target = MapPos::new(2, 2);
        if !Map::generate(seed).kind(target).has_board() {
            continue;
        }
        compared += 1;
        let mut boards = Vec::new();
        for via in [1, 3] {
            let mut run = cleared_first_room(seed);
            run.apply(RunAction::Enter(via)).unwrap();
            clear_room(&mut run);
            let entered = run.apply(RunAction::Enter(2)).unwrap();
            let RunEvent::RoomEntered {
                room,
                board: Some((_, board_seed)),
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
    assert!(compared > 0);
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
        let RunEvent::RoomEntered {
            kind,
            board: Some((config, _)),
            ..
        } = entered[0]
        else {
            panic!("{entered:?}");
        };
        assert_eq!((kind, config), (RoomKind::Elite, elite_config(1, 0)));
        assert_eq!(run.board.as_ref().unwrap().config(), elite_config(1, 0));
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
        // From the grid's last floor, only the boss room, from any column;
        // nothing from the boss room.
        for column in 0..MAP_WIDTH {
            assert_eq!(columns(FLOOR_COUNT - 1, column), [(BOSS_FLOOR, 2)]);
        }
        assert_eq!(columns(BOSS_FLOOR, 2), []);
        assert_eq!(BOSS_ROOM, MapPos::new(6, 2));
        assert!(!BOSS_ROOM.on_map() && BOSS_ROOM.is_boss_room());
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
            assert_eq!(room_config(floor, RoomKind::Shop, 0), Some(config));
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
        let expected = [(10, 15), (14, 21), (28, 42), (51, 76), (57, 85), (108, 162)];
        for (floor, (ordinary, elite)) in expected.into_iter().enumerate() {
            let (o, e) = (FLOORS[floor], elite_config(floor, 0));
            assert_eq!((o.mines, e.mines), (ordinary, elite), "floor {floor}");
            assert_eq!((e.width, e.height), (o.width, o.height));
            assert!(e.validate().is_ok(), "{e:?}");
            assert_eq!(room_config(floor, RoomKind::Ordinary, 0), Some(o));
            assert_eq!(room_config(floor, RoomKind::Elite, 0), Some(e));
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
    pub(super) fn at_open_shop() -> (Run, Run) {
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
                RunEvent::ShopOpened {
                    stock: run.view().shop().unwrap()
                },
            ]
        );
        let full = Stock::FULL;
        assert_eq!((full.hints, full.heals, full.relics), (2, 1, 0));
        let stock = run.view().shop().unwrap();
        assert_eq!((stock.hints, stock.heals), (2, 1));
        assert_eq!(stock.relics, u8::from(stock.relic.is_some()));
    }

    #[test]
    fn buying_a_hint_charge() {
        let (mut run, _) = at_open_shop();
        run.gold = 30;
        run.hint_charges = 1;
        let opened = run.view().shop().unwrap();
        let events = run.apply(RunAction::Buy(ShopItem::Hint)).unwrap();
        assert_eq!(
            events,
            [RunEvent::Bought {
                item: ShopItem::Hint,
                gold: 15,
                stock: Stock { hints: 1, ..opened }
            }]
        );
        assert_eq!((run.view().gold(), run.view().hint_charges()), (15, 2));
        assert_eq!(run.view().shop(), Some(Stock { hints: 1, ..opened }));
    }

    #[test]
    fn buying_healing() {
        // Healing restores full health, however hurt.
        let (mut run, _) = at_open_shop();
        run.health = 1;
        run.gold = 20;
        run.apply(RunAction::Buy(ShopItem::Heal)).unwrap();
        assert_eq!((run.view().health(), run.view().gold()), (3, 0));
        assert_eq!(run.view().shop().unwrap().heals, 0);
    }

    #[test]
    fn healing_with_heart() {
        let (mut run, _) = at_open_shop();
        run.take_relic(Relic::Heart);
        run.health = 2;
        run.gold = 20;
        run.apply(RunAction::Buy(ShopItem::Heal)).unwrap();
        assert_eq!((run.view().health(), run.view().max_health()), (4, 4));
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
            let stock = run.view().shop().unwrap();
            assert_eq!((stock.hints, stock.heals), (2, 1));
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

/// Relics: offers, taking, and each relic's effect.
mod relic_effects {
    use mineswept_core::{BoardConfig, MineHits};

    use super::*;
    use crate::relics::{self, Draw};

    /// A run whose current room is an elite on floor 2 with its board won,
    /// its offer open. Plenty of health.
    fn at_offer() -> Run {
        for seed in 0.. {
            let mut run = Run::new(seed);
            run.health = 100;
            let Some(column) =
                (1..=3).find(|&c| run.map.kind(MapPos::new(1, c)) == RoomKind::Elite)
            else {
                continue;
            };
            clear_room(&mut run);
            run.apply(RunAction::Enter(column)).unwrap();
            clear_room(&mut run);
            return run;
        }
        unreachable!()
    }

    fn refused(run: &mut Run, action: RunAction, rejection: RunRejection) {
        let before = run.clone();
        assert_eq!(run.apply(action), Err(rejection));
        assert_eq!(*run, before);
    }

    #[test]
    fn an_elite_offers_three_relics() {
        let run = at_offer();
        let offer = run.view().offer().unwrap();
        assert_eq!(offer.len(), OFFER_SIZE);
        assert!(
            offer
                .iter()
                .all(|r| offer.iter().filter(|&o| o == r).count() == 1)
        );
        let room = run.view().position();
        assert_eq!(offer, relics::offer(run.seed, room, RelicPool::FULL, &[]));
        // Different rooms and seeds draw differently.
        let other = relics::offer(run.seed + 1, room, RelicPool::FULL, &[]);
        let elsewhere = relics::offer(run.seed, MapPos::new(2, room.column), RelicPool::FULL, &[]);
        assert!(other != offer || elsewhere != offer);
    }

    #[test]
    fn taking_and_refusals() {
        let mut run = at_offer();
        let offer = run.view().offer().unwrap().to_vec();
        let missing = Relic::ALL.into_iter().find(|r| !offer.contains(r)).unwrap();
        refused(
            &mut run,
            RunAction::TakeRelic(missing),
            RunRejection::NotOffered,
        );
        let events = run.apply(RunAction::TakeRelic(offer[1])).unwrap();
        assert_eq!(events, [RunEvent::RelicTaken { relic: offer[1] }]);
        assert_eq!(run.view().relics(), [offer[1]]);
        assert_eq!(run.view().offer(), None);
        refused(
            &mut run,
            RunAction::TakeRelic(offer[0]),
            RunRejection::NoOffer,
        );
        // No offer in an ordinary room.
        let mut first = cleared_first_room(3);
        refused(
            &mut first,
            RunAction::TakeRelic(Relic::Heart),
            RunRejection::NoOffer,
        );
    }

    #[test]
    fn moving_on_closes_the_offer() {
        let mut run = at_offer();
        let column = run.view().map().reachable().next().unwrap().column;
        run.apply(RunAction::Enter(column)).unwrap();
        assert_eq!(run.view().offer(), None);
        assert_eq!(run.view().relics(), []);
    }

    #[test]
    fn offers_shrink_as_relics_run_out() {
        let room = MapPos::new(1, 2);
        let six = &Relic::ALL[..6];
        let offer = relics::offer(5, room, RelicPool::FULL, six);
        assert_eq!(offer.len(), 2);
        assert!(offer.iter().all(|r| !six.contains(r)));
        assert_eq!(
            relics::offer(5, room, RelicPool::FULL, &Relic::ALL),
            Vec::new()
        );
        // With every relic owned, an elite offers nothing.
        let mut run = Run::new(0);
        run.health = 100;
        run.relics = Relic::ALL.to_vec();
        run.relics
            .retain(|&r| r != Relic::Heart && r != Relic::Lantern && r != Relic::Detector);
        run.relics
            .extend([Relic::Heart, Relic::Lantern, Relic::Detector]);
        clear_room(&mut run);
        run.apply(RunAction::Enter(2)).unwrap();
        assert_eq!(run.map.kind(MapPos::new(1, 2)), RoomKind::Elite);
        let (_, events) = clear_room(&mut run);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, RunEvent::RelicsOffered { .. }))
        );
        assert_eq!(run.view().offer(), None);
    }

    /// A floor-6 elite used to win the run and offer nothing; the run now
    /// goes on to the boss, so it offers relics like any other elite.
    #[test]
    fn a_last_floor_elite_offers_relics() {
        let mut checked = 0;
        for seed in 0..20 {
            let mut run = Run::new(seed);
            run.health = 100;
            let Some(column) = (0..MAP_WIDTH)
                .find(|&c| run.map.kind(MapPos::new(FLOOR_COUNT - 1, c)) == RoomKind::Elite)
            else {
                continue;
            };
            let room = MapPos::new(FLOOR_COUNT - 1, column);
            run.path.push(room);
            run.board = room_board(run.seed, room, run.map.kind(room), run.setup.level);
            let (_, events) = clear_room(&mut run);
            assert!(!events.contains(&RunEvent::RunWon));
            assert!(
                events
                    .iter()
                    .any(|e| matches!(e, RunEvent::RelicsOffered { .. }))
            );
            checked += 1;
        }
        assert!(checked > 0);
    }

    #[test]
    fn heart() {
        let (mut run, _) = shops::at_open_shop();
        run.health = 2;
        assert_eq!(
            run.take_relic(Relic::Heart),
            RunEvent::RelicTaken {
                relic: Relic::Heart
            }
        );
        assert_eq!((run.view().health(), run.view().max_health()), (3, 4));
        run.health = 4;
        run.gold = 100;
        refused(
            &mut run,
            RunAction::Buy(ShopItem::Heal),
            RunRejection::FullHealth,
        );
        run.health = 3;
        run.apply(RunAction::Buy(ShopItem::Heal)).unwrap();
        assert_eq!(run.view().health(), 4);
    }

    #[test]
    fn purse() {
        // Seed 0: the start, then the elite above it.
        let mut run = Run::new(0);
        run.health = 100;
        run.relics = vec![Relic::Purse];
        let (_, events) = clear_room(&mut run);
        assert!(events.contains(&RunEvent::GoldEarned {
            amount: 23,
            total: 23
        }));
        run.apply(RunAction::Enter(2)).unwrap();
        let (_, events) = clear_room(&mut run);
        assert!(events.contains(&RunEvent::GoldEarned {
            amount: 23,
            total: 46
        }));
    }

    #[test]
    fn satchel() {
        let mut run = Run::new(1);
        run.hint_charges = 1;
        run.take_relic(Relic::Satchel);
        assert_eq!(run.view().hint_charges(), 3);
    }

    /// Reveals hidden mines on the current board, returning the events of
    /// each reveal.
    fn hit_mines(run: &mut Run, count: usize) -> Vec<Vec<RunEvent>> {
        let mines: Vec<Pos> = hidden(run)
            .into_iter()
            .filter(|&at| is_mine(run, at))
            .take(count)
            .collect();
        mines
            .into_iter()
            .map(|at| run.apply(reveal(at)).unwrap())
            .collect()
    }

    #[test]
    fn charm() {
        let (mut run, _) = started_with_mine(4);
        run.relics = vec![Relic::Charm];
        let health = run.view().health();
        let hits = hit_mines(&mut run, 2);
        assert!(hits[0].contains(&RunEvent::RelicUsed {
            relic: Relic::Charm
        }));
        assert!(
            !hits[0]
                .iter()
                .any(|e| matches!(e, RunEvent::HealthLost { .. }))
        );
        assert!(hits[1].contains(&RunEvent::HealthLost { health: health - 1 }));
        // The next board absorbs one again.
        run.health = 100;
        clear_room(&mut run);
        let column = run.view().map().reachable().next().unwrap().column;
        run.apply(RunAction::Enter(column)).unwrap();
        run.apply(reveal(centre(&run))).unwrap();
        let hits = hit_mines(&mut run, 1);
        assert!(hits[0].contains(&RunEvent::RelicUsed {
            relic: Relic::Charm
        }));
        assert_eq!(run.view().health(), 100);
    }

    /// For each seed: the run with `owned`, and the same first reveal on a
    /// run without relics.
    fn first_reveals(seed: u64, owned: &[Relic]) -> (Run, Vec<RunEvent>, Run) {
        let mut plain = Run::new(seed);
        plain.apply(reveal(centre(&plain))).unwrap();
        let mut run = Run::new(seed);
        run.relics = owned.to_vec();
        let events = run.apply(reveal(centre(&run))).unwrap();
        (run, events, plain)
    }

    #[test]
    fn lantern() {
        for seed in 0..30 {
            let (run, events, plain) = first_reveals(seed, &[Relic::Lantern]);
            let room = run.view().position();
            let tile = relics::lantern_tile(
                plain.board.as_ref().unwrap(),
                relics::draw_rng(seed, room, Draw::Lantern),
            )
            .unwrap();
            assert_eq!(plain.board.as_ref().unwrap().mine_at(tile), Some(false));
            assert_eq!(
                plain.view().board().unwrap().tile(tile),
                Some(TileView::Hidden)
            );
            assert!(matches!(
                run.view().board().unwrap().tile(tile),
                Some(TileView::Revealed(_))
            ));
            // A tile with no mines around it, when the board has one hidden.
            let zero_hidden = hidden(&plain)
                .into_iter()
                .any(|at| !is_mine(&plain, at) && plain_value(&plain, at) == 0);
            if zero_hidden {
                assert_eq!(plain_value(&plain, tile), 0, "seed {seed}");
            }
            let used = events.iter().position(|e| {
                *e == RunEvent::RelicUsed {
                    relic: Relic::Lantern,
                }
            });
            let used = used.expect("Lantern acts");
            assert!(matches!(
                events[used + 1],
                RunEvent::Board(GameEvent::TileRevealed { .. })
            ));
        }
    }

    /// How many mines are around `at`, from the owner's query.
    fn plain_value(run: &Run, at: Pos) -> usize {
        let (x, y) = (i32::from(at.x), i32::from(at.y));
        (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
            .filter(|&(nx, ny)| (nx, ny) != (x, y))
            .filter_map(|(nx, ny)| Some(Pos::new(u16::try_from(nx).ok()?, u16::try_from(ny).ok()?)))
            .filter(|&near| run.board.as_ref().unwrap().mine_at(near) == Some(true))
            .count()
    }

    #[test]
    fn detector() {
        for seed in 0..30 {
            let (run, events, plain) = first_reveals(seed, &[Relic::Detector]);
            let room = run.view().position();
            let tile = relics::detector_tile(
                plain.board.as_ref().unwrap(),
                relics::draw_rng(seed, room, Draw::Detector),
            )
            .unwrap();
            assert_eq!(plain.board.as_ref().unwrap().mine_at(tile), Some(true));
            assert_eq!(
                run.view().board().unwrap().tile(tile),
                Some(TileView::Flagged)
            );
            assert!(events.contains(&RunEvent::RelicUsed {
                relic: Relic::Detector
            }));
        }
    }

    #[test]
    fn setup_only_on_the_first_reveal_in_order() {
        let (mut run, events, _) = first_reveals(6, &[Relic::Lantern, Relic::Detector]);
        let at = |relic| {
            events
                .iter()
                .position(|e| *e == RunEvent::RelicUsed { relic })
                .unwrap()
        };
        assert!(at(Relic::Lantern) < at(Relic::Detector));
        let next = hidden(&run)
            .into_iter()
            .find(|&p| !is_mine(&run, p))
            .unwrap();
        let events = run.apply(reveal(next)).unwrap();
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, RunEvent::RelicUsed { .. }))
        );
        // Same seed, same tiles.
        let (again, _, _) = first_reveals(6, &[Relic::Lantern, Relic::Detector]);
        assert_eq!(
            again.board,
            first_reveals(6, &[Relic::Lantern, Relic::Detector]).0.board
        );
    }

    #[test]
    fn lantern_can_win_a_board() {
        // Two safe tiles on a 3x3 board: the first reveal takes one, and
        // Lantern the other.
        let mut run = Run::new(0);
        run.relics = vec![Relic::Lantern];
        run.board =
            Some(Board::with_mine_hits(BoardConfig::new(3, 3, 7), 1, MineHits::Survive).unwrap());
        let events = run.apply(reveal(pos(1, 1))).unwrap();
        assert!(
            events.contains(&RunEvent::RelicUsed {
                relic: Relic::Lantern
            }),
            "{events:?}"
        );
        assert!(
            events.contains(&RunEvent::RoomCleared { room: start() }),
            "{events:?}"
        );
    }

    #[test]
    fn shops_stock_relics_at_each_floors_chance() {
        let mut stocked = [0_u32; FLOOR_COUNT];
        let seeds: u32 = 4_000;
        for seed in 0..u64::from(seeds) {
            let map = Map::generate(seed);
            for floor in (1..FLOOR_COUNT).filter(|&f| has_shop(f)) {
                let room = MapPos::new(floor, map.shop(floor).unwrap());
                let relic = relics::shop_relic(seed, room, RelicPool::FULL, &[]);
                stocked[floor] += u32::from(relic.is_some());
                // Whether it has one doesn't depend on what is owned.
                let owned = &Relic::ALL[..7];
                let other = relics::shop_relic(seed, room, RelicPool::FULL, owned);
                assert_eq!(other.is_some(), relic.is_some());
                assert!(other.is_none_or(|r| !owned.contains(&r)));
                assert_eq!(
                    relics::shop_relic(seed, room, RelicPool::FULL, &Relic::ALL),
                    None
                );
            }
        }
        assert_eq!(relics::SHOP_RELIC_CHANCE[0], 0);
        assert_eq!(relics::SHOP_RELIC_CHANCE[FLOOR_COUNT - 1], 0);
        for (floor, (&count, &chance)) in stocked
            .iter()
            .zip(&relics::SHOP_RELIC_CHANCE)
            .enumerate()
            .filter(|&(floor, _)| has_shop(floor))
        {
            let expected = u64::from(seeds) * chance / 100;
            let count = u64::from(count);
            assert!(
                count.abs_diff(expected) * 100 < expected * 10,
                "floor {floor}: {count}"
            );
        }
    }

    #[test]
    fn buying_a_relic() {
        let (mut run, _) = shops::at_open_shop();
        run.gold = 40;
        run.shop = Some(Stock::with_relic(Some(Relic::Lantern)));
        let events = run.apply(RunAction::Buy(ShopItem::Relic)).unwrap();
        assert_eq!(
            events,
            [
                RunEvent::Bought {
                    item: ShopItem::Relic,
                    gold: 10,
                    stock: Stock {
                        relics: 0,
                        ..Stock::with_relic(Some(Relic::Lantern))
                    }
                },
                RunEvent::RelicTaken {
                    relic: Relic::Lantern
                },
            ]
        );
        assert_eq!(run.view().relics(), [Relic::Lantern]);
        run.gold = 100;
        refused(
            &mut run,
            RunAction::Buy(ShopItem::Relic),
            RunRejection::SoldOut,
        );
        run.shop = Some(Stock::with_relic(None));
        refused(
            &mut run,
            RunAction::Buy(ShopItem::Relic),
            RunRejection::SoldOut,
        );
        run.shop = Some(Stock::with_relic(Some(Relic::Heart)));
        run.gold = RELIC_PRICE - 1;
        refused(
            &mut run,
            RunAction::Buy(ShopItem::Relic),
            RunRejection::NotEnoughGold,
        );
    }

    #[test]
    fn spyglass_scouts_both_sides() {
        let mut run = Run::new(9);
        run.relics = vec![Relic::Spyglass];
        let map = run.view().map();
        for column in [1, 3] {
            assert!(
                matches!(map.tile(MapPos::new(0, column)), MapTile::Scouted { .. }),
                "column {column}"
            );
        }
    }

    #[test]
    fn compass_sees_three_floors() {
        for seed in 0..20 {
            let mut run = Run::new(seed);
            run.relics = vec![Relic::Compass];
            let known: Vec<usize> = (0..FLOOR_COUNT)
                .filter(|&f| (0..MAP_WIDTH).any(|c| run.view().map().known_shop(MapPos::new(f, c))))
                .collect();
            assert_eq!(known, [1, 2, 3], "seed {seed}");
        }
    }

    /// Random runs that take the first relic offered and buy whatever they
    /// can replay exactly, relics included.
    #[test]
    fn runs_with_relics_replay() {
        let mut taken = 0;
        for seed in 0..30 {
            let mut rng = GameRng::new(seed);
            let mut run = Run::new(seed);
            run.health = 100;
            let mut actions = Vec::new();
            loop {
                let (played, _) = clear_room(&mut run);
                actions.extend(played);
                if run.view().status() != RunStatus::InProgress {
                    break;
                }
                if let Some(&relic) = run.view().offer().and_then(<[Relic]>::first) {
                    run.apply(RunAction::TakeRelic(relic)).unwrap();
                    actions.push(RunAction::TakeRelic(relic));
                }
                for item in ShopItem::ALL {
                    if run.apply(RunAction::Buy(item)).is_ok() {
                        actions.push(RunAction::Buy(item));
                    }
                }
                let enter = random_reachable(&run, &mut rng);
                run.apply(enter).unwrap();
                actions.push(enter);
            }
            let mut replayed = Run::new(seed);
            replayed.health = 100;
            for &action in &actions {
                replayed.apply(action).unwrap();
            }
            assert_eq!(replayed, run, "seed {seed}");
            taken += run.relics.len();
        }
        assert!(taken > 0);
    }
}

mod encounter_map {
    use super::*;
    use crate::encounters::{ENCOUNTER_WEIGHTS, EVENT_COUNT};
    use crate::map::{ENCOUNTER_CHANCE, ENCOUNTER_KINDS, EncounterTables};

    fn encounters_on(map: &Map, floor: usize) -> Vec<(usize, Encounter)> {
        (0..MAP_WIDTH)
            .filter_map(|column| match map.kind(MapPos::new(floor, column)) {
                RoomKind::Encounter(kind) => Some((column, kind)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn one_encounter_on_each_middle_floor() {
        for seed in 0..500 {
            let map = Map::generate(seed);
            for floor in 0..FLOOR_COUNT {
                let found = encounters_on(&map, floor);
                let expected = usize::from(floor > 0 && floor + 1 < FLOOR_COUNT);
                assert_eq!(found.len(), expected, "seed {seed} floor {floor}");
                assert_eq!(map.encounter(floor), found.first().copied());
            }
        }
        assert_eq!(ENCOUNTER_CHANCE[0], 0, "the run starts on a board");
        assert_eq!(ENCOUNTER_CHANCE[FLOOR_COUNT - 1], 0);
    }

    #[test]
    fn encounters_take_uniform_free_columns() {
        // Among the columns with neither an elite nor the shop, left to
        // right, each place holds the encounter about equally often.
        let mut by_free = [[0_u32; MAP_WIDTH]; MAP_WIDTH + 1];
        for seed in 0..4_000 {
            let map = Map::generate(seed);
            for floor in 1..FLOOR_COUNT - 1 {
                let free: Vec<usize> = (0..MAP_WIDTH)
                    .filter(|&c| {
                        let kind = map.kind(MapPos::new(floor, c));
                        kind != RoomKind::Elite && kind != RoomKind::Shop
                    })
                    .collect();
                let (column, _) = map.encounter(floor).unwrap();
                let place = free.iter().position(|&c| c == column).unwrap();
                by_free[free.len()][place] += 1;
            }
        }
        for free in [2, 3] {
            let counts = &by_free[free][..free];
            let total: u32 = counts.iter().sum();
            let expected = total / u32::try_from(free).unwrap();
            for &count in counts {
                assert!(
                    count.abs_diff(expected) * 100 < expected * 10,
                    "{free} free: {counts:?}"
                );
            }
        }
    }

    #[test]
    fn kinds_by_weight() {
        // Weights 1, 1, 2 and 1: a fifth rests, a fifth treasures, two
        // fifths events and a fifth puzzles.
        let (mut rests, mut treasures, mut events, mut puzzles) = (0_u32, 0_u32, 0_u32, 0_u32);
        for seed in 0..4_000 {
            let map = Map::generate(seed);
            for floor in 1..FLOOR_COUNT - 1 {
                match map.encounter(floor).unwrap().1 {
                    Encounter::Rest => rests += 1,
                    Encounter::Treasure => treasures += 1,
                    Encounter::Event(_) => events += 1,
                    Encounter::Puzzle => puzzles += 1,
                }
            }
        }
        let total = rests + treasures + events + puzzles;
        let near = |count: u32, expected: u32| count.abs_diff(expected) * 100 < expected * 5;
        assert!(near(rests, total / 5), "{rests} rests of {total}");
        assert!(
            near(treasures, total / 5),
            "{treasures} treasures of {total}"
        );
        assert!(near(events, total * 2 / 5), "{events} events of {total}");
        assert!(near(puzzles, total / 5), "{puzzles} puzzles of {total}");
        assert_eq!(ENCOUNTER_WEIGHTS[1].len(), ENCOUNTER_KINDS);
    }

    #[test]
    fn events_never_repeat() {
        let mut counts = [0_u32; EVENT_COUNT];
        for seed in 0..4_000 {
            let map = Map::generate(seed);
            let mut seen = Vec::new();
            for floor in 0..FLOOR_COUNT {
                if let Some((_, Encounter::Event(event))) = map.encounter(floor) {
                    assert!(!seen.contains(&event), "seed {seed}: {event:?} twice");
                    seen.push(event);
                    let index = Event::ALL.iter().position(|&e| e == event).unwrap();
                    counts[index] += 1;
                }
            }
        }
        // Every event appears, about equally often.
        let total: u32 = counts.iter().sum();
        let expected = total / u32::try_from(EVENT_COUNT).unwrap();
        for &count in &counts {
            assert!(count.abs_diff(expected) * 100 < expected * 10, "{counts:?}");
        }
    }

    #[test]
    fn encounters_are_hidden_until_entered() {
        let mut run = cleared_first_room(3);
        for floor in 1..FLOOR_COUNT {
            let Some((column, _)) = run.map.encounter(floor) else {
                continue;
            };
            let tile = run.view().map().tile(MapPos::new(floor, column));
            assert!(
                !matches!(
                    tile,
                    MapTile::Entered { .. } | MapTile::Fogged { shop: true }
                ),
                "floor {floor}: {tile:?}"
            );
        }
        // Once entered, the kind shows.
        let (column, kind) = run.map.encounter(1).unwrap();
        if Map::reachable(start()).any(|room| room.column == column) {
            run.apply(RunAction::Enter(column)).unwrap();
            assert_eq!(
                run.view().map().tile(MapPos::new(1, column)),
                MapTile::Entered {
                    kind: RoomKind::Encounter(kind),
                    danger: run.map.danger(MapPos::new(1, column)),
                }
            );
        }
    }

    #[test]
    fn danger_counts_no_encounters() {
        for seed in 0..100 {
            let map = Map::generate(seed);
            for floor in 0..FLOOR_COUNT {
                for column in 0..MAP_WIDTH {
                    let pos = MapPos::new(floor, column);
                    let elites = (floor.saturating_sub(1)..=(floor + 1).min(FLOOR_COUNT - 1))
                        .flat_map(|f| {
                            (column.saturating_sub(1)..=(column + 1).min(MAP_WIDTH - 1))
                                .map(move |c| MapPos::new(f, c))
                        })
                        .filter(|&n| n != pos && map.kind(n) == RoomKind::Elite)
                        .count();
                    assert_eq!(usize::from(map.danger(pos)), elites);
                }
            }
        }
    }

    /// For seed 0, each floor's encounter room. The columns are those
    /// recorded before events and puzzles were added; only the kinds moved.
    const PINNED_ENCOUNTERS: [Option<(usize, Encounter)>; FLOOR_COUNT] = [
        None,
        Some((0, Encounter::Puzzle)),
        Some((1, Encounter::Puzzle)),
        Some((4, Encounter::Event(Event::Prospector))),
        Some((1, Encounter::Puzzle)),
        None,
    ];

    #[test]
    fn encounters_are_pinned() {
        let map = Map::generate(0);
        let encounters: Vec<_> = (0..FLOOR_COUNT).map(|floor| map.encounter(floor)).collect();
        assert_eq!(encounters, PINNED_ENCOUNTERS);
    }

    #[test]
    fn tables_dont_move_the_map() {
        for seed in 0..200 {
            let plain = Map::generate(seed);
            for floor in 0..FLOOR_COUNT {
                let mut tables = EncounterTables::DEFAULT;
                tables.chance[floor] = 0;
                let mut weighted = EncounterTables::DEFAULT;
                weighted.weights[floor] = [5, 1, 0, 0];
                for (changed, tables) in [(true, tables), (false, weighted)] {
                    let map = Map::generate_with(seed, tables, EventPool::FULL, 0);
                    for f in 0..FLOOR_COUNT {
                        assert_eq!(map.shop(f), plain.shop(f));
                        for c in 0..MAP_WIDTH {
                            let pos = MapPos::new(f, c);
                            assert_eq!(map.scouted(pos), plain.scouted(pos));
                            assert_eq!(
                                map.kind(pos) == RoomKind::Elite,
                                plain.kind(pos) == RoomKind::Elite
                            );
                        }
                        if f == floor && changed {
                            assert_eq!(map.encounter(f), None);
                        } else if f == floor {
                            // Other weights may change the kind, never the column.
                            assert_eq!(
                                map.encounter(f).map(|(c, _)| c),
                                plain.encounter(f).map(|(c, _)| c)
                            );
                        } else {
                            assert_eq!(map.encounter(f), plain.encounter(f), "seed {seed}");
                        }
                    }
                }
            }
        }
    }
}

mod encounter_rooms {
    use super::*;
    use crate::encounters::{REST_HEAL, TREASURE_GOLD};

    /// A run whose first room is cleared, with 3 health and no gold, and the
    /// seed of a map with an encounter of `kind` reachable from it.
    fn before(kind: Encounter) -> (Run, usize) {
        for seed in 0..3_000 {
            let map = Map::generate(seed);
            let Some((column, found)) = map.encounter(1) else {
                continue;
            };
            if found != kind || !Map::reachable(start()).any(|room| room.column == column) {
                continue;
            }
            let mut run = cleared_first_room(seed);
            run.health = 3;
            run.gold = 0;
            return (run, column);
        }
        panic!("no {kind:?} next to the start in 3,000 seeds");
    }

    /// A run just entered into an encounter of `kind` on floor 2.
    fn at(kind: Encounter) -> Run {
        let (mut run, column) = before(kind);
        run.apply(RunAction::Enter(column)).unwrap();
        run
    }

    #[test]
    fn entering_an_encounter_room() {
        let (mut run, column) = before(Encounter::Rest);
        let room = MapPos::new(1, column);
        let events = run.apply(RunAction::Enter(column)).unwrap();
        assert_eq!(
            events,
            [
                RunEvent::RoomEntered {
                    room,
                    kind: RoomKind::Encounter(Encounter::Rest),
                    danger: run.map.danger(room),
                    board: None,
                },
                RunEvent::RoomCleared { room },
                RunEvent::EncounterOpened {
                    encounter: Encounter::Rest,
                    relic: None,
                },
            ]
        );
        assert!(run.view().board().is_none());
        assert_eq!(run.view().encounter(), Some(Encounter::Rest));
        // Moving straight on.
        let next = run.view().map().reachable().next().unwrap();
        let events = run.apply(RunAction::Enter(next.column)).unwrap();
        assert!(matches!(events[0], RunEvent::RoomEntered { room, .. } if room == next));
        assert_eq!(run.view().encounter(), None);
    }

    #[test]
    fn no_board_to_play() {
        let mut run = at(Encounter::Treasure);
        let before = run.clone();
        for action in [reveal(pos(0, 0)), RunAction::Hint] {
            assert_eq!(run.apply(action), Err(RunRejection::NoBoard));
        }
        assert_eq!(run, before);
    }

    #[test]
    fn rest_heals_up_to_the_maximum() {
        for (health, healed) in [(1, 3), (2, 3)] {
            let mut run = at(Encounter::Rest);
            run.health = health;
            let events = run.apply(RunAction::Choose(0)).unwrap();
            assert_eq!(
                events,
                [
                    RunEvent::EncounterChosen {
                        index: 0,
                        option: Encounter::Rest.options()[0]
                    },
                    RunEvent::Healed { health: healed },
                ]
            );
            assert_eq!(run.view().health(), healed);
            assert_eq!(run.view().encounter(), None);
        }
    }

    #[test]
    fn treasure_gives_gold() {
        let mut run = at(Encounter::Treasure);
        run.gold = 10;
        let events = run.apply(RunAction::Choose(0)).unwrap();
        assert_eq!(
            events[1],
            RunEvent::GoldGained {
                amount: TREASURE_GOLD,
                total: 40
            }
        );
        assert_eq!(run.view().gold(), 40);
        // One choice per encounter.
        assert_eq!(
            run.apply(RunAction::Choose(0)),
            Err(RunRejection::NoEncounter)
        );
    }

    #[test]
    fn refusals() {
        // Resting at full health.
        let mut run = at(Encounter::Rest);
        let before = run.clone();
        assert_eq!(run.view().can_choose(0), Err(RunRejection::FullHealth));
        assert_eq!(
            run.apply(RunAction::Choose(0)),
            Err(RunRejection::FullHealth)
        );
        assert_eq!(run.view().encounter(), Some(Encounter::Rest));
        // No such option.
        assert_eq!(
            run.apply(RunAction::Choose(1)),
            Err(RunRejection::NoSuchOption)
        );
        assert_eq!(run, before);
        // No encounter in a board room.
        let mut run = Run::new(1);
        assert_eq!(
            run.apply(RunAction::Choose(0)),
            Err(RunRejection::NoEncounter)
        );
    }

    #[test]
    fn leaving_an_encounter_behind() {
        let mut run = at(Encounter::Treasure);
        let next = run
            .view()
            .map()
            .reachable()
            .find(|&room| run.map.kind(room).has_board())
            .unwrap();
        run.apply(RunAction::Enter(next.column)).unwrap();
        assert_eq!(run.view().gold(), 0);
        assert_eq!(
            run.apply(RunAction::Choose(0)),
            Err(RunRejection::NoEncounter)
        );
    }

    #[test]
    fn encounter_rooms_earn_no_room_gold() {
        let (mut run, column) = before(Encounter::Rest);
        run.relics.push(Relic::Purse);
        let events = run.apply(RunAction::Enter(column)).unwrap();
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, RunEvent::GoldEarned { .. } | RunEvent::GoldGained { .. }))
        );
        assert_eq!(run.view().gold(), 0);
    }

    #[test]
    fn reading_an_encounter() {
        let run = at(Encounter::Rest);
        let view = run.view();
        assert!(view.board().is_none());
        assert_eq!(view.encounter(), Some(Encounter::Rest));
        assert_eq!(
            Encounter::Rest.options(),
            [EncounterOption {
                label: "Rest",
                cost: Cost::None,
                gain: Gain::Heal(REST_HEAL)
            }]
        );
        assert_eq!(view.can_choose(0), Err(RunRejection::FullHealth));
    }

    #[test]
    fn same_seed_same_encounters() {
        // Two runs of a seed reach floor 3's encounter by different paths.
        let mut met = 0;
        for seed in 0..30 {
            let Some((column, kind)) = Map::generate(seed).encounter(2) else {
                continue;
            };
            let vias: Vec<usize> = Map::reachable(start())
                .map(|room| room.column)
                .filter(|via| via.abs_diff(column) <= 1)
                .collect();
            if vias.len() < 2 {
                continue;
            }
            let mut seen = Vec::new();
            for via in &vias[..2] {
                let mut run = cleared_first_room(seed);
                run.apply(RunAction::Enter(*via)).unwrap();
                clear_room(&mut run);
                if run.view().status() != RunStatus::InProgress {
                    break;
                }
                run.apply(RunAction::Enter(column)).unwrap();
                let view = run.view();
                let tiles = view.board().map(|b| b.tiles().collect::<Vec<_>>());
                seen.push((view.encounter(), view.puzzle(), tiles));
            }
            if seen.len() == 2 {
                assert_eq!(seen[0], seen[1], "seed {seed}");
                if kind == Encounter::Puzzle {
                    assert!(seen[0].0.is_none() && seen[0].1.is_some(), "seed {seed}");
                } else {
                    assert_eq!(seen[0].0, Some(kind), "seed {seed}");
                }
                met += 1;
            }
        }
        assert!(met > 0);
    }

    const SAPPER: Encounter = Encounter::Event(Event::Sapper);
    const PROSPECTOR: Encounter = Encounter::Event(Event::Prospector);
    const HERBALIST: Encounter = Encounter::Event(Event::Herbalist);
    const SHRINE: Encounter = Encounter::Event(Event::Shrine);

    #[test]
    fn paying_gold() {
        let mut run = at(SAPPER);
        run.gold = 30;
        run.hint_charges = 2;
        let events = run.apply(RunAction::Choose(0)).unwrap();
        assert_eq!(
            events,
            [
                RunEvent::EncounterChosen {
                    index: 0,
                    option: SAPPER.options()[0]
                },
                RunEvent::GoldSpent {
                    amount: 20,
                    total: 10
                },
                RunEvent::HintChargesChanged { charges: 4 },
            ]
        );
        assert_eq!((run.view().gold(), run.view().hint_charges()), (10, 4));
    }

    #[test]
    fn paying_health() {
        let mut run = at(PROSPECTOR);
        run.gold = 10;
        let events = run.apply(RunAction::Choose(0)).unwrap();
        assert_eq!(
            events[1..],
            [
                RunEvent::HealthLost { health: 2 },
                RunEvent::GoldGained {
                    amount: 45,
                    total: 55
                },
            ]
        );
        assert_eq!((run.view().health(), run.view().gold()), (2, 55));
    }

    #[test]
    fn not_the_last_health() {
        let mut run = at(PROSPECTOR);
        run.health = 1;
        let before = run.clone();
        assert_eq!(run.apply(RunAction::Choose(0)), Err(RunRejection::TooHurt));
        assert_eq!(run, before);
        assert_eq!(run.view().encounter(), Some(PROSPECTOR));
    }

    #[test]
    fn cost_refusals() {
        let mut run = at(SAPPER);
        run.gold = 10;
        run.hint_charges = 0;
        let before = run.clone();
        assert_eq!(
            run.apply(RunAction::Choose(0)),
            Err(RunRejection::NotEnoughGold)
        );
        assert_eq!(
            run.apply(RunAction::Choose(1)),
            Err(RunRejection::NoHintCharges)
        );
        assert_eq!(run, before);
    }

    #[test]
    fn sapper_options() {
        let labels: Vec<_> = SAPPER
            .options()
            .iter()
            .map(|o| (o.label, o.cost, o.gain))
            .collect();
        assert_eq!(
            labels,
            [
                ("Buy lessons", Cost::Gold(20), Gain::HintCharges(2)),
                ("Sell notes", Cost::HintCharge, Gain::Gold(20)),
            ]
        );
        assert_eq!(SAPPER.name(), "Sapper");
    }

    #[test]
    fn herbalist_at_full_health() {
        let mut run = at(HERBALIST);
        run.gold = 50;
        run.hint_charges = 2;
        for index in 0..2 {
            assert_eq!(run.view().can_choose(index), Err(RunRejection::FullHealth));
        }
    }

    #[test]
    fn walking_away() {
        let mut run = at(PROSPECTOR);
        let next = run
            .view()
            .map()
            .reachable()
            .find(|&room| run.map.kind(room).has_board())
            .unwrap();
        run.apply(RunAction::Enter(next.column)).unwrap();
        assert_eq!((run.view().health(), run.view().gold()), (3, 0));
    }

    #[test]
    fn shrine_relic() {
        let (mut run, column) = before(SHRINE);
        let events = run.apply(RunAction::Enter(column)).unwrap();
        let relic = run.view().encounter_relic().unwrap();
        assert_eq!(
            events.last(),
            Some(&RunEvent::EncounterOpened {
                encounter: SHRINE,
                relic: Some(relic)
            })
        );
        let events = run.apply(RunAction::Choose(0)).unwrap();
        assert_eq!(
            events[1..],
            [
                RunEvent::HealthLost { health: 2 },
                RunEvent::RelicTaken { relic }
            ]
        );
        assert!(run.view().relics().contains(&relic));
        assert_eq!(run.view().encounter_relic(), None);
    }

    #[test]
    fn shrine_heart() {
        // The cost is paid first, then Heart raises both healths.
        let mut run = at(SHRINE);
        run.encounter_relic = Some(Relic::Heart);
        run.apply(RunAction::Choose(0)).unwrap();
        assert_eq!((run.view().health(), run.view().max_health()), (3, 4));
    }

    #[test]
    fn same_seed_same_relic() {
        let (run, column) = before(SHRINE);
        let named: Vec<_> = (0..2)
            .map(|_| {
                let mut run = run.clone();
                run.apply(RunAction::Enter(column)).unwrap();
                run.view().encounter_relic()
            })
            .collect();
        assert_eq!(named[0], named[1]);
        assert_eq!(
            named[0],
            relics::event_relic(
                run.seed,
                MapPos::new(1, column),
                RelicPool::FULL,
                &run.relics
            )
        );
    }

    #[test]
    fn every_relic_owned() {
        let (mut run, column) = before(SHRINE);
        run.relics = Relic::ALL.to_vec();
        run.health = 3;
        run.apply(RunAction::Enter(column)).unwrap();
        assert_eq!(run.view().encounter_relic(), None);
        assert_eq!(
            run.apply(RunAction::Choose(0)),
            Err(RunRejection::NoRelicLeft)
        );
    }

    #[test]
    fn no_relic_for_other_kinds() {
        for kind in [Encounter::Rest, Encounter::Treasure, SAPPER, PROSPECTOR] {
            assert_eq!(at(kind).view().encounter_relic(), None, "{kind:?}");
        }
    }

    /// An encounter on the grid's last floor used to win the run; it now
    /// opens as anywhere else, and the boss room comes after it.
    #[test]
    fn an_encounter_on_the_last_floor_goes_on() {
        // Not with the default tables: a tuned map with one there.
        let mut tables = crate::map::EncounterTables::DEFAULT;
        let last = FLOOR_COUNT - 1;
        tables.chance[last] = 100;
        tables.weights[last] = [1, 1, 0, 0];
        let mut run = Run::new(5);
        run.map = Map::generate_with(5, tables, EventPool::FULL, 0);
        let (column, kind) = run.map.encounter(last).unwrap();
        run.path.push(MapPos::new(last - 1, column));
        run.board = None;
        let events = run.apply(RunAction::Enter(column)).unwrap();
        let room = MapPos::new(last, column);
        assert_eq!(
            events[0],
            RunEvent::RoomEntered {
                room,
                kind: RoomKind::Encounter(kind),
                danger: run.map.danger(room),
                board: None,
            }
        );
        assert_eq!(events[1], RunEvent::RoomCleared { room });
        assert!(matches!(events[2], RunEvent::EncounterOpened { .. }));
        assert_eq!(run.view().status(), RunStatus::InProgress);
        assert!(run.view().map().reachable().eq([BOSS_ROOM]));
    }
}

mod puzzles {
    use super::*;
    use crate::puzzles::{PUZZLE_ATTEMPTS, PUZZLE_GOLD, PUZZLE_HINTS, Puzzle};
    use mineswept_solver::Knowledge;

    fn covered(board: BoardView<'_>) -> Vec<Pos> {
        board
            .tiles()
            .filter(|(_, tile)| matches!(tile, TileView::Hidden | TileView::Flagged))
            .map(|(at, _)| at)
            .collect()
    }

    #[test]
    fn puzzle_board() {
        let puzzle = Puzzle::generate(1, MapPos::new(2, 1), RelicPool::FULL, &[]);
        let board = puzzle.board().view();
        assert_eq!(
            (board.width(), board.height(), board.mine_count()),
            (6, 6, 8)
        );
        assert_eq!(covered(board).len(), 11);
        assert_eq!(board.flags_placed(), 0);
        assert_eq!(board.status(), BoardStatus::InProgress);
        assert!(!puzzle.answered());
    }

    /// Every puzzle of every encounter floor proves a covered tile safe,
    /// exactly, well within the attempt limit.
    #[test]
    fn a_safe_tile_is_proven() {
        let mut most = 0;
        for seed in 0..10_000_u64 {
            for floor in 1..=4 {
                #[allow(clippy::cast_possible_truncation)] // below 5
                let room = MapPos::new(floor, (seed % 5) as usize);
                let puzzle = Puzzle::generate(seed, room, RelicPool::FULL, &[]);
                let analysis = analyse(puzzle.board().view());
                assert!(analysis.is_exact(), "seed {seed}, {room:?}");
                assert!(
                    covered(puzzle.board().view())
                        .into_iter()
                        .any(|at| matches!(analysis.tile(at), Some(Knowledge::Safe))),
                    "seed {seed}, {room:?}"
                );
                most = most.max(puzzle.attempts());
            }
        }
        println!("most attempts: {most}");
        assert!(most * 4 <= PUZZLE_ATTEMPTS, "most attempts {most}");
    }

    #[test]
    fn same_seed_same_puzzle() {
        let room = MapPos::new(3, 4);
        let a = Puzzle::generate(77, room, RelicPool::FULL, &[]);
        let b = Puzzle::generate(77, room, RelicPool::FULL, &[]);
        assert_eq!(a, b);
        assert_ne!(
            a.board(),
            Puzzle::generate(78, room, RelicPool::FULL, &[]).board()
        );
    }

    /// The first seed whose puzzle in `room` would reward a relic.
    fn relic_seed(room: MapPos) -> u64 {
        (0..1_000)
            .find(|&seed| {
                Puzzle::generate(seed, room, RelicPool::FULL, &[])
                    .view()
                    .reward
                    == Gain::Relic
            })
            .expect("a relic reward within 1,000 seeds")
    }

    #[test]
    fn rewards() {
        let room = MapPos::new(1, 0);
        let rewards: Vec<Gain> = (0..300)
            .map(|seed| {
                Puzzle::generate(seed, room, RelicPool::FULL, &[])
                    .view()
                    .reward
            })
            .collect();
        for reward in [
            Gain::Gold(PUZZLE_GOLD),
            Gain::HintCharges(PUZZLE_HINTS),
            Gain::Relic,
        ] {
            let count = rewards.iter().filter(|&&r| r == reward).count();
            assert!((70..=130).contains(&count), "{reward:?}: {count}");
        }
    }

    #[test]
    fn relic_reward_named() {
        let room = MapPos::new(1, 0);
        let seed = relic_seed(room);
        let view = Puzzle::generate(seed, room, RelicPool::FULL, &[]).view();
        assert!(view.relic.is_some());
        let owned = [view.relic.unwrap()];
        let again = Puzzle::generate(seed, room, RelicPool::FULL, &owned).view();
        assert_eq!(again.reward, Gain::Relic);
        assert_ne!(again.relic, view.relic);
    }

    #[test]
    fn no_relic_left() {
        let room = MapPos::new(1, 0);
        let seed = relic_seed(room);
        let view = Puzzle::generate(seed, room, RelicPool::FULL, &Relic::ALL).view();
        assert_eq!(view.reward, Gain::Gold(PUZZLE_GOLD));
        assert_eq!(view.relic, None);
    }
}

mod puzzle_rooms {
    use super::*;
    use crate::puzzles::{PUZZLE_CONFIG, PUZZLE_GOLD, PUZZLE_HINTS};

    /// A run just entered into a puzzle on floor 2 whose reward satisfies
    /// `wanted`, with 3 health and no gold, and the puzzle's column.
    fn at(wanted: impl Fn(Gain) -> bool) -> (Run, usize) {
        for seed in 0..3_000 {
            let Some((column, Encounter::Puzzle)) = Map::generate(seed).encounter(1) else {
                continue;
            };
            if !Map::reachable(start()).any(|room| room.column == column) {
                continue;
            }
            let mut run = cleared_first_room(seed);
            run.health = 3;
            run.gold = 0;
            run.apply(RunAction::Enter(column)).unwrap();
            if wanted(run.view().puzzle().unwrap().reward) {
                return (run, column);
            }
        }
        panic!("no such puzzle next to the start in 3,000 seeds");
    }

    fn any_reward(_: Gain) -> bool {
        true
    }

    fn gold_reward(reward: Gain) -> bool {
        reward == Gain::Gold(PUZZLE_GOLD)
    }

    /// The puzzle's covered tiles that are safe, and those that are mines.
    fn covered(run: &Run) -> (Vec<Pos>, Vec<Pos>) {
        let board = run.puzzle.as_ref().unwrap().board();
        board
            .view()
            .tiles()
            .filter(|(_, tile)| matches!(tile, TileView::Hidden | TileView::Flagged))
            .map(|(at, _)| at)
            .partition(|&at| board.mine_at(at) == Some(false))
    }

    /// A covered tile the solver proves safe.
    fn proven_safe(run: &Run) -> Pos {
        analyse(run.view().board().unwrap())
            .safe_tiles()
            .next()
            .expect("a puzzle proves a tile safe")
    }

    #[test]
    fn entering_a_puzzle() {
        let (mut run, column) = at(any_reward);
        run.path.pop();
        run.puzzle = None;
        let events = run.apply(RunAction::Enter(column)).unwrap();
        let room = MapPos::new(1, column);
        let view = run.view();
        let puzzle = view.puzzle().unwrap();
        let board = view.board().unwrap();
        assert_eq!(
            events,
            [
                RunEvent::RoomEntered {
                    room,
                    kind: RoomKind::Encounter(Encounter::Puzzle),
                    danger: run.map.danger(room),
                    board: Some((PUZZLE_CONFIG, run.puzzle.as_ref().unwrap().board().seed())),
                },
                RunEvent::PuzzleOpened {
                    reward: puzzle.reward,
                    relic: puzzle.relic,
                },
            ]
        );
        // Reading a puzzle.
        assert_eq!(board.status(), BoardStatus::InProgress);
        assert_eq!(covered(&run).0.len() + covered(&run).1.len(), 11);
        assert_eq!(puzzle.answer, None);
        assert_eq!(view.encounter(), None);
        assert!(!run.cleared());
    }

    #[test]
    fn puzzle_has_no_options() {
        let (mut run, _) = at(any_reward);
        let before = run.clone();
        assert_eq!(
            run.apply(RunAction::Choose(0)),
            Err(RunRejection::NoEncounter)
        );
        assert_eq!(run, before);
    }

    #[test]
    fn answer_before_moving_on() {
        let (mut run, column) = at(any_reward);
        let before = run.clone();
        assert_eq!(
            run.apply(RunAction::Enter(column)),
            Err(RunRejection::RoomNotCleared)
        );
        assert_eq!(run, before);
    }

    #[test]
    fn solving_a_puzzle() {
        let (mut run, column) = at(gold_reward);
        run.gold = 10;
        let answer = proven_safe(&run);
        let events = run.apply(reveal(answer)).unwrap();
        let room = MapPos::new(1, column);
        let tail = &events[events.len() - 3..];
        assert_eq!(
            tail,
            [
                RunEvent::PuzzleAnswered {
                    pos: answer,
                    solved: true
                },
                RunEvent::GoldGained {
                    amount: PUZZLE_GOLD,
                    total: 10 + PUZZLE_GOLD
                },
                RunEvent::RoomCleared { room },
            ]
        );
        assert!(
            events[..events.len() - 3]
                .iter()
                .all(|event| matches!(event, RunEvent::Board(GameEvent::TileRevealed { .. })))
        );
        // Reading an answered puzzle.
        let view = run.view();
        assert_eq!(
            view.puzzle().unwrap().answer,
            Some(PuzzleAnswer {
                pos: answer,
                solved: true
            })
        );
        assert!(matches!(
            view.board().unwrap().tile(answer),
            Some(TileView::Revealed(_))
        ));
        assert!(run.cleared());
        let next = run.view().map().reachable().next().unwrap().column;
        assert!(run.apply(RunAction::Enter(next)).is_ok());
        assert_eq!(run.view().puzzle(), None);
    }

    #[test]
    fn failing_a_puzzle() {
        let (mut run, column) = at(any_reward);
        run.health = 2;
        run.relics.push(Relic::Charm);
        let (gold, charges) = (run.gold, run.hint_charges);
        let mine = covered(&run).1[0];
        let events = run.apply(reveal(mine)).unwrap();
        assert_eq!(
            events,
            [
                RunEvent::Board(GameEvent::MineHit { pos: mine }),
                RunEvent::PuzzleAnswered {
                    pos: mine,
                    solved: false
                },
                RunEvent::RoomCleared {
                    room: MapPos::new(1, column)
                },
            ]
        );
        assert_eq!((run.health, run.gold, run.hint_charges), (2, gold, charges));
        assert!(run.charm_ready);
        assert_eq!(run.relics, [Relic::Charm]);
    }

    #[test]
    fn flags_before_answering() {
        let (mut run, _) = at(any_reward);
        let (safe, mines) = covered(&run);
        let flag = mines[0];
        let events = run
            .apply(RunAction::Board(Action::ToggleFlag(flag)))
            .unwrap();
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], RunEvent::Board(_)));
        assert_eq!(
            run.view().board().unwrap().tile(flag),
            Some(TileView::Flagged)
        );
        assert_eq!(run.view().puzzle().unwrap().answer, None);
        run.apply(reveal(safe[0])).unwrap();
        assert_eq!(run.view().puzzle().unwrap().answer.unwrap().pos, safe[0]);
    }

    #[test]
    fn no_chords_or_hints() {
        let (mut run, _) = at(any_reward);
        let before = run.clone();
        let number = run
            .view()
            .board()
            .unwrap()
            .tiles()
            .find(|(_, tile)| matches!(tile, TileView::Revealed(n) if *n > 0))
            .unwrap()
            .0;
        assert_eq!(
            run.apply(RunAction::Board(Action::Chord(number))),
            Err(RunRejection::PuzzleChord)
        );
        assert_eq!(
            run.apply(RunAction::Hint),
            Err(RunRejection::NoHintsInPuzzles)
        );
        assert_eq!(run, before);
    }

    #[test]
    fn one_answer() {
        let (mut run, _) = at(any_reward);
        let (safe, _) = covered(&run);
        run.apply(reveal(safe[0])).unwrap();
        let before = run.clone();
        assert_eq!(
            run.apply(reveal(safe[1])),
            Err(RunRejection::PuzzleAnswered)
        );
        assert_eq!(
            run.apply(RunAction::Board(Action::ToggleFlag(safe[1]))),
            Err(RunRejection::PuzzleAnswered)
        );
        assert_eq!(run, before);
    }

    #[test]
    fn hint_charge_reward() {
        let (mut run, _) = at(|reward| reward == Gain::HintCharges(PUZZLE_HINTS));
        let charges = run.hint_charges;
        let events = run.apply(reveal(proven_safe(&run))).unwrap();
        assert!(events.contains(&RunEvent::HintChargesChanged {
            charges: charges + PUZZLE_HINTS
        }));
        assert_eq!(run.hint_charges, charges + PUZZLE_HINTS);
    }

    #[test]
    fn relic_reward() {
        let (mut run, _) = at(|reward| reward == Gain::Relic);
        let relic = run.view().puzzle().unwrap().relic.unwrap();
        let events = run.apply(reveal(proven_safe(&run))).unwrap();
        assert!(events.contains(&RunEvent::RelicTaken { relic }));
        assert!(run.relics.contains(&relic));
    }
}

mod setups {
    use super::*;
    use crate::map::EncounterTables;
    use crate::relics::{OFFER_SIZE, SHOP_RELIC_CHANCE, draw_rng};

    const FOUR: [Relic; 4] = [Relic::Heart, Relic::Purse, Relic::Satchel, Relic::Charm];

    fn four() -> RelicPool {
        FOUR.into_iter().collect()
    }

    #[test]
    fn default_setup() {
        let setup = RunSetup::default();
        assert_eq!(setup.relics, RelicPool::FULL);
        assert_eq!(setup.events, EventPool::FULL);
        assert_eq!(setup.loadout, Loadout::Standard);
        for seed in 0..100 {
            assert_eq!(Run::new(seed), Run::with_setup(seed, setup), "seed {seed}");
        }
    }

    #[test]
    fn setup_shown() {
        let setup = RunSetup {
            relics: four(),
            ..RunSetup::with_loadout(Loadout::Scout)
        };
        let run = Run::with_setup(3, setup);
        assert_eq!(run.view().setup(), setup);
        assert_eq!(run.view().setup().loadout, Loadout::Scout);
        assert_eq!(run.view().setup().relics.iter().collect::<Vec<_>>(), FOUR);
    }

    #[test]
    fn pools_round_trip() {
        assert_eq!(RelicPool::FULL.iter().collect::<Vec<_>>(), Relic::ALL);
        assert_eq!(EventPool::FULL.iter().collect::<Vec<_>>(), Event::ALL);
        assert_eq!(RelicPool::EMPTY.iter().count(), 0);
        for mask in 0..(1u16 << Relic::ALL.len()) {
            let relics: Vec<Relic> = Relic::ALL
                .into_iter()
                .enumerate()
                .filter(|&(index, _)| mask & (1 << index) != 0)
                .map(|(_, relic)| relic)
                .collect();
            let pool: RelicPool = relics.iter().copied().collect();
            assert_eq!(pool.iter().collect::<Vec<_>>(), relics);
            assert!(relics.iter().all(|&relic| pool.contains(relic)));
            assert_eq!(pool.iter().collect::<RelicPool>(), pool);
        }
        for mask in 0..(1u16 << Event::ALL.len()) {
            let events: Vec<Event> = Event::ALL
                .into_iter()
                .enumerate()
                .filter(|&(index, _)| mask & (1 << index) != 0)
                .map(|(_, event)| event)
                .collect();
            let pool: EventPool = events.iter().copied().collect();
            assert_eq!(pool.iter().collect::<Vec<_>>(), events);
        }
    }

    /// Plays a run with the solver, entering a random reachable room each
    /// floor, taking the first relic offered, buying what it can and
    /// choosing a random option. Calls `check` after every action.
    fn play(run: &mut Run, rng: &mut GameRng, check: &mut dyn FnMut(&Run)) -> Vec<RunAction> {
        let mut actions = Vec::new();
        check(run);
        while run.view().status() == RunStatus::InProgress {
            let (played, _) = clear_room(run);
            actions.extend(played);
            check(run);
            if run.view().status() != RunStatus::InProgress {
                break;
            }
            let mut extra = Vec::new();
            if let Some(&relic) = run.view().offer().and_then(<[Relic]>::first) {
                extra.push(RunAction::TakeRelic(relic));
            }
            for item in [ShopItem::Relic, ShopItem::Heal, ShopItem::Hint] {
                if run.view().can_buy(item).is_ok() {
                    extra.push(RunAction::Buy(item));
                }
            }
            if let Some(encounter) = run.view().encounter() {
                let count = encounter.options().len() as u64;
                let pick = usize::try_from(rng.below(count)).unwrap();
                if run.view().can_choose(pick).is_ok() {
                    extra.push(RunAction::Choose(pick));
                }
            }
            for action in extra {
                if run.apply(action).is_ok() {
                    actions.push(action);
                    check(run);
                }
            }
            let next = random_reachable(run, rng);
            run.apply(next).unwrap();
            actions.push(next);
            check(run);
        }
        actions
    }

    #[test]
    fn replay_with_a_setup() {
        let setup = RunSetup {
            relics: four(),
            events: [Event::Herbalist, Event::Tinker].into_iter().collect(),
            loadout: Loadout::Hoarder,
            level: MAX_LEVEL,
        };
        for seed in 0..10 {
            let mut run = Run::with_setup(seed, setup);
            let mut rng = GameRng::new(seed);
            let actions = play(&mut run, &mut rng, &mut |_| {});
            let (replayed, _) = Run::replay_with(seed, setup, &actions).unwrap();
            assert_eq!(replayed, run, "seed {seed}");
            let mut again = Run::with_setup(seed, setup);
            let mut events = Vec::new();
            for &action in &actions {
                events.extend(again.apply(action).unwrap());
            }
            let (_, replayed_events) = Run::replay_with(seed, setup, &actions).unwrap();
            assert_eq!(replayed_events, events, "seed {seed}");
        }
    }

    /// The relic draws as they were before pools: from the relics not owned.
    mod before_pools {
        use super::*;

        fn unowned(owned: &[Relic]) -> Vec<Relic> {
            Relic::ALL
                .into_iter()
                .filter(|relic| !owned.contains(relic))
                .collect()
        }

        pub(super) fn offer(run_seed: u64, room: MapPos, owned: &[Relic]) -> Vec<Relic> {
            let mut left = unowned(owned);
            let count = left.len().min(OFFER_SIZE);
            draw_rng(run_seed, room, relics::Draw::Offer).partial_shuffle(&mut left, count);
            left.truncate(count);
            left
        }

        pub(super) fn shop_relic(run_seed: u64, room: MapPos, owned: &[Relic]) -> Option<Relic> {
            let mut rng = draw_rng(run_seed, room, relics::Draw::Shop);
            let chance = SHOP_RELIC_CHANCE.get(room.floor).copied().unwrap_or(0);
            if rng.below(100) >= chance {
                return None;
            }
            let left = unowned(owned);
            let count = u64::try_from(left.len()).ok().filter(|&n| n > 0)?;
            left.get(usize::try_from(rng.below(count)).ok()?).copied()
        }

        pub(super) fn event_relic(run_seed: u64, room: MapPos, owned: &[Relic]) -> Option<Relic> {
            let left = unowned(owned);
            let count = u64::try_from(left.len()).ok().filter(|&n| n > 0)?;
            let rng = draw_rng(run_seed, room, relics::Draw::Event).below(count);
            left.get(usize::try_from(rng).ok()?).copied()
        }
    }

    #[test]
    fn full_relic_pool_unchanged() {
        let owned_sets: [&[Relic]; 4] = [
            &[],
            &[Relic::Spyglass],
            &[Relic::Heart, Relic::Charm, Relic::Lantern],
            &Relic::ALL,
        ];
        let full = RelicPool::FULL;
        for seed in 0..1_000 {
            for floor in 0..FLOOR_COUNT {
                for column in 0..MAP_WIDTH {
                    let room = MapPos::new(floor, column);
                    for owned in owned_sets {
                        assert_eq!(
                            relics::offer(seed, room, full, owned),
                            before_pools::offer(seed, room, owned)
                        );
                        assert_eq!(
                            relics::shop_relic(seed, room, full, owned),
                            before_pools::shop_relic(seed, room, owned)
                        );
                        assert_eq!(
                            relics::event_relic(seed, room, full, owned),
                            before_pools::event_relic(seed, room, owned)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn only_pooled_relics() {
        let setup = RunSetup {
            relics: four(),
            ..RunSetup::default()
        };
        let (mut offers, mut stocked, mut named) = (0, 0, 0);
        for seed in 0..60 {
            let mut run = Run::with_setup(seed, setup);
            let mut rng = GameRng::new(seed ^ 0xF00D);
            play(&mut run, &mut rng, &mut |run| {
                let view = run.view();
                let mut seen: Vec<Relic> = view.relics().to_vec();
                if let Some(offer) = view.offer() {
                    offers += usize::from(!offer.is_empty());
                    seen.extend_from_slice(offer);
                }
                if let Some(relic) = view.shop().and_then(|stock| stock.relic) {
                    stocked += 1;
                    seen.push(relic);
                }
                if let Some(relic) = view.encounter_relic() {
                    named += 1;
                    seen.push(relic);
                }
                if let Some(relic) = view.puzzle().and_then(|puzzle| puzzle.relic) {
                    named += 1;
                    seen.push(relic);
                }
                assert!(
                    seen.iter().all(|relic| FOUR.contains(relic)),
                    "seed {seed}: {seen:?}"
                );
            });
        }
        assert!(
            offers > 0 && stocked > 0 && named > 0,
            "{offers} {stocked} {named}"
        );
    }

    #[test]
    fn relic_pool_used_up() {
        let pool = four();
        let room = MapPos::new(2, 1);
        for seed in 0..200 {
            assert_eq!(relics::offer(seed, room, pool, &FOUR), Vec::new());
            assert_eq!(relics::shop_relic(seed, room, pool, &FOUR), None);
            assert_eq!(relics::event_relic(seed, room, pool, &FOUR), None);
            assert_eq!(relics::offer(seed, room, RelicPool::EMPTY, &[]), Vec::new());
        }
        // And in a run: an elite won with the pool owned offers nothing.
        let (seed, elite) = (0..5_000)
            .find_map(|seed| {
                let map = Map::generate(seed);
                Map::reachable(start())
                    .find(|&room| map.kind(room) == RoomKind::Elite)
                    .map(|room| (seed, room))
            })
            .unwrap();
        let setup = RunSetup {
            relics: pool,
            ..RunSetup::default()
        };
        let mut run = Run::with_setup(seed, setup);
        clear_room(&mut run);
        run.relics = FOUR.to_vec();
        run.health = 9;
        run.apply(RunAction::Enter(elite.column)).unwrap();
        clear_room(&mut run);
        assert_eq!(run.view().status(), RunStatus::InProgress);
        assert!(run.cleared());
        assert_eq!(
            run.view().offer(),
            None,
            "no offer opens, as with every relic owned"
        );
    }

    fn event_rooms(map: &Map) -> Vec<Option<Event>> {
        (0..FLOOR_COUNT)
            .filter_map(|floor| match map.encounter(floor) {
                Some((_, Encounter::Event(event))) => Some(Some(event)),
                _ => None,
            })
            .collect()
    }

    fn same_layout(map: &Map, plain: &Map) {
        for floor in 0..FLOOR_COUNT {
            assert_eq!(map.shop(floor), plain.shop(floor));
            assert_eq!(
                map.encounter(floor).map(|(column, _)| column),
                plain.encounter(floor).map(|(column, _)| column)
            );
            for column in 0..MAP_WIDTH {
                let pos = MapPos::new(floor, column);
                assert_eq!(map.scouted(pos), plain.scouted(pos));
                assert_eq!(
                    map.kind(pos) == RoomKind::Elite,
                    plain.kind(pos) == RoomKind::Elite
                );
            }
        }
    }

    #[test]
    fn only_pooled_events() {
        let three = [Event::Herbalist, Event::Prospector, Event::Tinker];
        let pool: EventPool = three.into_iter().collect();
        let mut placed = 0;
        for seed in 0..10_000 {
            let map = Map::generate_with(seed, EncounterTables::DEFAULT, pool, 0);
            let mut seen = Vec::new();
            for floor in 0..FLOOR_COUNT {
                if let Some((_, Encounter::Event(event))) = map.encounter(floor) {
                    assert!(three.contains(&event), "seed {seed}: {event:?}");
                    assert!(!seen.contains(&event), "seed {seed}: {event:?} twice");
                    seen.push(event);
                }
            }
            placed += seen.len();
        }
        assert!(placed > 0);
    }

    /// A seed whose map has two event rooms: found by searching, kept here
    /// so the test needs no search.
    const TWO_EVENT_SEED: u64 = 1;

    #[test]
    fn event_pool_used_up() {
        let plain = Map::generate(TWO_EVENT_SEED);
        let events = event_rooms(&plain);
        assert_eq!(events.len(), 2, "seed {TWO_EVENT_SEED} has {events:?}");
        let pool = EventPool::EMPTY.with(Event::Idol);
        let map = Map::generate_with(TWO_EVENT_SEED, EncounterTables::DEFAULT, pool, 0);
        let kinds: Vec<Encounter> = (0..FLOOR_COUNT)
            .filter(|&floor| matches!(plain.encounter(floor), Some((_, Encounter::Event(_)))))
            .map(|floor| map.encounter(floor).unwrap().1)
            .collect();
        assert_eq!(kinds, [Encounter::Event(Event::Idol), Encounter::Treasure]);
        same_layout(&map, &plain);
    }

    #[test]
    fn full_event_pool_unchanged() {
        for seed in 0..1_000 {
            let map = Map::generate_with(seed, EncounterTables::DEFAULT, EventPool::FULL, 0);
            assert_eq!(map, Map::generate(seed));
            assert_eq!(Run::new(seed).map, map);
        }
    }

    #[test]
    fn pools_dont_move_the_map() {
        let pools = [
            EventPool::EMPTY,
            EventPool::EMPTY.with(Event::Shrine),
            [Event::Herbalist, Event::Prospector, Event::Tinker]
                .into_iter()
                .collect(),
            EventPool::FULL,
        ];
        for seed in 0..500 {
            let plain = Map::generate(seed);
            for pool in pools {
                let map = Map::generate_with(seed, EncounterTables::DEFAULT, pool, 0);
                same_layout(&map, &plain);
                for floor in 0..FLOOR_COUNT {
                    // Only event rooms may change, and only their event.
                    match plain.encounter(floor) {
                        Some((_, Encounter::Event(_))) => assert!(matches!(
                            map.encounter(floor),
                            Some((_, Encounter::Event(_) | Encounter::Treasure))
                        )),
                        other => assert_eq!(map.encounter(floor), other),
                    }
                }
            }
        }
    }

    #[test]
    fn standard_has_no_relics() {
        let run = Run::with_setup(4, RunSetup::with_loadout(Loadout::Standard));
        assert_eq!(run.view().relics(), []);
        assert_eq!(run.view().health(), STARTING_HEALTH);
        assert_eq!(run.view().hint_charges(), STARTING_HINTS);
        assert_eq!(run.view().gold(), 0);
    }

    #[test]
    fn scout() {
        for seed in 0..20 {
            let run = Run::with_setup(seed, RunSetup::with_loadout(Loadout::Scout));
            assert_eq!(run.view().relics(), [Relic::Compass]);
            assert_eq!(run.view().hint_charges(), 0);
            assert_eq!(run.view().health(), STARTING_HEALTH);
            assert_eq!(run.view().gold(), 0);
            // Compass acts from the first room: shops three floors ahead.
            let known: Vec<usize> = (0..FLOOR_COUNT)
                .filter(|&f| (0..MAP_WIDTH).any(|c| run.view().map().known_shop(MapPos::new(f, c))))
                .collect();
            assert_eq!(known, [1, 2, 3], "seed {seed}");
        }
    }

    #[test]
    fn hoarder() {
        let run = Run::with_setup(4, RunSetup::with_loadout(Loadout::Hoarder));
        assert_eq!(run.view().gold(), HOARDER_GOLD);
        assert_eq!(HOARDER_GOLD, 60);
        assert_eq!(run.view().hint_charges(), 0);
        assert_eq!(run.view().health(), STARTING_HEALTH);
        assert_eq!(run.view().max_health(), BASE_MAX_HEALTH);
        assert_eq!(run.view().relics(), []);
    }

    #[test]
    fn starting_relic_outside_the_pool() {
        let setup = RunSetup {
            relics: four(),
            ..RunSetup::with_loadout(Loadout::Scout)
        };
        assert!(!setup.relics.contains(Relic::Compass));
        let run = Run::with_setup(2, setup);
        assert_eq!(run.view().relics(), [Relic::Compass]);
    }

    /// A Scout run's draws never name its Compass, whatever room.
    #[test]
    fn scout_never_offered_compass() {
        let setup = RunSetup::with_loadout(Loadout::Scout);
        for seed in 0..1_000 {
            let run = Run::with_setup(seed, setup);
            for floor in 0..FLOOR_COUNT {
                for column in 0..MAP_WIDTH {
                    let room = MapPos::new(floor, column);
                    let (pool, owned) = (run.setup.relics, run.view().relics());
                    assert!(!relics::offer(seed, room, pool, owned).contains(&Relic::Compass));
                    assert_ne!(
                        relics::shop_relic(seed, room, pool, owned),
                        Some(Relic::Compass)
                    );
                    assert_ne!(
                        relics::event_relic(seed, room, pool, owned),
                        Some(Relic::Compass)
                    );
                }
            }
        }
    }
}

mod ladder_rules {
    use super::*;
    use crate::ladder;

    fn at_level(seed: u64, loadout: Loadout, level: u8) -> Run {
        Run::with_setup(seed, RunSetup::with_loadout(loadout).at_level(level))
    }

    #[test]
    fn frail_health() {
        for level in ladder::FRAIL..=MAX_LEVEL {
            let mut run = at_level(3, Loadout::Standard, level);
            assert_eq!((run.view().health(), run.view().max_health()), (2, 2));
            run.take_relic(Relic::Heart);
            assert_eq!((run.view().health(), run.view().max_health()), (3, 3));
        }
        let run = at_level(3, Loadout::Standard, ladder::FRAIL - 1);
        assert_eq!(run.view().max_health(), STARTING_HEALTH);
    }

    #[test]
    fn healing_caps_at_the_levels_maximum() {
        let (mut run, _) = shops::at_open_shop();
        run.setup.level = ladder::FRAIL;
        run.take_relic(Relic::Heart);
        run.health = 1;
        run.gold = 100;
        run.apply(RunAction::Buy(ShopItem::Heal)).unwrap();
        assert_eq!((run.view().health(), run.view().max_health()), (3, 3));
        assert_eq!(
            run.view().can_buy(ShopItem::Heal),
            Err(RunRejection::SoldOut)
        );
    }

    #[test]
    fn level_3_elite_board() {
        assert_eq!(elite_config(3, ladder::DENSE), BoardConfig::new(16, 16, 85));
        assert_eq!(elite_config(3, 2), elite_config(3, 0));
        // A run at level 3 plays it in its floor 4 elite rooms.
        for seed in 0..200 {
            let mut run = at_level(seed, Loadout::Standard, ladder::DENSE);
            let Some(column) =
                (0..MAP_WIDTH).find(|&c| run.map.kind(MapPos::new(3, c)) == RoomKind::Elite)
            else {
                continue;
            };
            run.health = u8::MAX;
            jump_to(&mut run, MapPos::new(3, column));
            assert_eq!(
                run.board.as_ref().unwrap().config(),
                BoardConfig::new(16, 16, 85)
            );
            return;
        }
        panic!("no floor 4 elite in 200 seeds");
    }

    #[test]
    fn no_starting_hints() {
        let top = ladder::NO_HINTS;
        for loadout in Loadout::ALL {
            assert_eq!(
                at_level(1, loadout, top).view().hint_charges(),
                0,
                "{loadout:?}"
            );
            assert_eq!(
                at_level(1, loadout, top - 1).view().hint_charges(),
                loadout.hint_charges(),
                "{loadout:?}"
            );
        }
    }

    fn elites_on(map: &Map, floor: usize) -> usize {
        (0..MAP_WIDTH)
            .filter(|&c| map.kind(MapPos::new(floor, c)) == RoomKind::Elite)
            .count()
    }

    #[test]
    fn more_elites_up_the_ladder() {
        let mut counts = [0; 4];
        for seed in 0..500 {
            let map = at_level(seed, Loadout::Standard, ladder::CROWDED).map;
            assert_eq!(elites_on(&map, 0), 0, "seed {seed}");
            for floor in 1..FLOOR_COUNT {
                let elites = elites_on(&map, floor);
                assert!((2..=3).contains(&elites), "seed {seed} floor {floor}");
                counts[elites] += 1;
                if has_shop(floor) {
                    let shop = map.shop(floor).expect("a shop column is free");
                    assert_ne!(map.kind(MapPos::new(floor, shop)), RoomKind::Elite);
                }
            }
        }
        assert!(counts[2] > 0 && counts[3] > 0, "{counts:?}");
    }

    #[test]
    fn levels_0_and_1_share_maps() {
        for seed in 0..200 {
            let map = Map::generate(seed);
            for level in 0..ladder::CROWDED {
                assert_eq!(at_level(seed, Loadout::Standard, level).map, map);
            }
        }
    }

    #[test]
    fn pricier_shops() {
        let (mut run, _) = shops::at_open_shop();
        let prices = |run: &Run| ShopItem::ALL.map(|item| run.view().price(item));
        assert_eq!(prices(&run), [HINT_PRICE, HEAL_PRICE, RELIC_PRICE]);
        assert_eq!(prices(&run), [15, 20, 30]);
        run.setup.level = ladder::PRICEY;
        assert_eq!(prices(&run), [19, 25, 38]);
        run.gold = 40;
        let charges = run.view().hint_charges();
        run.apply(RunAction::Buy(ShopItem::Hint)).unwrap();
        assert_eq!(run.view().gold(), 21);
        assert_eq!(run.view().hint_charges(), charges + 1);
        // 19 gold buys a hint charge up the ladder, and 18 doesn't.
        run.gold = 18;
        let before = run.clone();
        assert_eq!(
            run.apply(RunAction::Buy(ShopItem::Hint)),
            Err(RunRejection::NotEnoughGold)
        );
        assert_eq!(run, before);
    }

    #[test]
    fn level_shown() {
        let run = at_level(2, Loadout::Standard, 2);
        assert_eq!(run.view().setup().level, 2);
        assert_eq!(run.view().map().level(), 2);
        assert_eq!(
            RunSetup::with_loadout(Loadout::Standard).at_level(0),
            RunSetup::DEFAULT
        );
        assert_eq!(
            Run::with_setup(7, RunSetup::DEFAULT.at_level(0)),
            Run::new(7)
        );
    }
}

/// The boss room at the end of the run: the `boss-room` scenarios.
mod boss_room {
    use super::*;

    /// A run of `seed` that has cleared a room in `column` of the grid's
    /// last floor, with health to spare, ready to move on.
    fn on_last_floor(seed: u64, column: usize) -> Run {
        let mut run = Run::new(seed);
        run.health = 100;
        jump_to(&mut run, MapPos::new(FLOOR_COUNT - 1, column));
        if run.board.is_some() {
            clear_room(&mut run);
        }
        run.offer = None;
        assert_eq!(run.view().status(), RunStatus::InProgress);
        run
    }

    /// A run of `seed` standing in the boss room, its board not started.
    fn at_boss(seed: u64) -> Run {
        let mut run = on_last_floor(seed, 2);
        run.apply(RunAction::Enter(2)).unwrap();
        run
    }

    fn boss_board(run: &Run) -> &Board {
        run.board.as_ref().unwrap()
    }

    /// The boss mine's tile, once the board is started.
    fn boss_tile(run: &Run) -> Pos {
        let board = boss_board(run);
        board
            .view()
            .tiles()
            .map(|(at, _)| at)
            .find(|&at| board.boss_at(at) == Some(true))
            .unwrap()
    }

    /// Reveals every hidden safe tile, as the board's owner.
    fn reveal_every_safe_tile(run: &mut Run) {
        let safe: Vec<Pos> = hidden(run)
            .into_iter()
            .filter(|&at| boss_board(run).mine_at(at) == Some(false))
            .collect();
        for at in safe {
            if run.view().board().unwrap().tile(at) == Some(TileView::Hidden) {
                run.apply(reveal(at)).unwrap();
            }
        }
    }

    #[test]
    fn entering_the_boss_room() {
        for column in [0, 2, 4] {
            let mut run = on_last_floor(4, column);
            for refused in (0..MAP_WIDTH).filter(|&c| c != 2) {
                assert_eq!(
                    run.clone().apply(RunAction::Enter(refused)),
                    Err(RunRejection::Unreachable)
                );
            }
            let events = run.apply(RunAction::Enter(2)).unwrap();
            assert_eq!(
                events,
                [RunEvent::RoomEntered {
                    room: BOSS_ROOM,
                    kind: RoomKind::Boss,
                    danger: 0,
                    board: Some((BOSS_BOARD, room_seed(4, BOSS_ROOM))),
                }]
            );
            assert!(boss_board(&run).is_boss_board());
            assert_eq!(run.view().floor(), BOSS_FLOOR);
            assert_eq!(run.view().map().tile(BOSS_ROOM), MapTile::Boss);
            assert_eq!(run.view().map().reachable().count(), 0);
        }
    }

    #[test]
    fn the_boss_is_shown_from_the_start() {
        let run = Run::new(3);
        assert_eq!(run.view().map().tile(BOSS_ROOM), MapTile::Boss);
        assert_eq!(run.view().map().floors(), FLOOR_COUNT);
    }

    #[test]
    fn same_boss_every_time() {
        let mut first = at_boss(9);
        // A different path to the boss: from column 4.
        let mut second = on_last_floor(9, 4);
        second.apply(RunAction::Enter(2)).unwrap();
        for run in [&mut first, &mut second] {
            run.apply(reveal(centre(run))).unwrap();
        }
        assert_eq!(boss_tile(&first), boss_tile(&second));
        let mines = |run: &Run| -> Vec<Pos> {
            hidden(run)
                .into_iter()
                .filter(|&at| boss_board(run).mine_at(at) == Some(true))
                .collect()
        };
        assert_eq!(mines(&first), mines(&second));
    }

    #[test]
    fn ordinary_mines_cost_health() {
        let mut run = at_boss(11);
        run.apply(reveal(centre(&run))).unwrap();
        let mine = hidden(&run)
            .into_iter()
            .find(|&at| {
                boss_board(&run).mine_at(at) == Some(true)
                    && boss_board(&run).boss_at(at) == Some(false)
            })
            .unwrap();
        let health = run.view().health();
        let events = run.apply(reveal(mine)).unwrap();
        assert!(events.contains(&RunEvent::HealthLost { health: health - 1 }));
        assert_eq!(run.view().status(), RunStatus::InProgress);
    }

    #[test]
    fn the_right_mark() {
        for seed in 0..10 {
            let mut run = at_boss(seed);
            run.relics.push(Relic::Purse);
            let gold = run.view().gold();
            let (actions, events) = clear_room(&mut run);
            assert!(
                matches!(actions.last(), Some(RunAction::Board(Action::MarkBoss(_)))),
                "seed {seed}"
            );
            assert_eq!(
                events[events.len() - 2..],
                [RunEvent::RoomCleared { room: BOSS_ROOM }, RunEvent::RunWon],
                "seed {seed}"
            );
            assert!(
                !events
                    .iter()
                    .any(|e| matches!(e, RunEvent::GoldEarned { .. })),
                "seed {seed}: the boss earns no gold"
            );
            assert_eq!(run.view().gold(), gold);
            assert_eq!(run.view().status(), RunStatus::Won);
        }
    }

    #[test]
    fn a_wrong_mark() {
        let mut run = at_boss(5);
        run.apply(reveal(centre(&run))).unwrap();
        reveal_every_safe_tile(&mut run);
        assert_eq!(boss_board(&run).status(), BoardStatus::AwaitingMark);
        let boss = boss_tile(&run);
        let wrong = hidden(&run).into_iter().find(|&at| at != boss).unwrap();
        let health = run.view().health();
        let events = run
            .apply(RunAction::Board(Action::MarkBoss(wrong)))
            .unwrap();
        assert_eq!(events.last(), Some(&RunEvent::RunLost));
        assert!(events.contains(&RunEvent::Board(GameEvent::BossMarked {
            pos: wrong,
            right: false
        })));
        assert_eq!(run.view().health(), health);
        assert_eq!(run.view().status(), RunStatus::Lost);
    }

    #[test]
    fn revealing_the_boss() {
        let mut run = at_boss(6);
        run.health = 3;
        run.apply(reveal(centre(&run))).unwrap();
        let boss = boss_tile(&run);
        let events = run.apply(reveal(boss)).unwrap();
        assert_eq!(events.last(), Some(&RunEvent::RunLost));
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, RunEvent::HealthLost { .. }))
        );
        assert_eq!(run.view().health(), 3);
        assert_eq!(run.view().status(), RunStatus::Lost);
    }

    /// A chord can hit ordinary mines and the boss in one move: each
    /// ordinary hit still costs health, and only the boss's is free.
    #[test]
    fn a_chord_onto_the_boss() {
        let size = i32::from(crate::BOSS_BOARD.width);
        let neighbours = |at: Pos| -> Vec<Pos> {
            let (x, y) = (i32::from(at.x), i32::from(at.y));
            (-1..=1)
                .flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
                .filter(|&(nx, ny)| {
                    (nx, ny) != (x, y) && (0..size).contains(&nx) && (0..size).contains(&ny)
                })
                .map(|(nx, ny)| Pos::new(u16::try_from(nx).unwrap(), u16::try_from(ny).unwrap()))
                .collect()
        };
        let (mut charged_hits, mut chords) = (0, 0);
        for seed in 0..400 {
            let mut run = at_boss(seed);
            run.health = 10;
            run.apply(reveal(centre(&run))).unwrap();
            let boss = boss_tile(&run);
            let board = boss_board(&run);
            // A hidden safe tile beside the boss and an ordinary mine, with
            // enough hidden safe neighbours to flag wrongly.
            let found = neighbours(boss).into_iter().find_map(|at| {
                if board.mine_at(at) != Some(false)
                    || run.view().board().unwrap().tile(at) != Some(TileView::Hidden)
                {
                    return None;
                }
                let around = neighbours(at);
                let mines = around
                    .iter()
                    .filter(|&&n| board.mine_at(n) == Some(true))
                    .count();
                let hidden_safe: Vec<Pos> = around
                    .iter()
                    .copied()
                    .filter(|&n| {
                        board.mine_at(n) == Some(false)
                            && run.view().board().unwrap().tile(n) == Some(TileView::Hidden)
                    })
                    .collect();
                // The number counts the boss twice: with every ordinary
                // mine flagged but one, it takes 3 wrong flags.
                let wrong = 3;
                (mines >= 2 && hidden_safe.len() >= wrong).then_some((
                    at,
                    around,
                    hidden_safe,
                    wrong,
                ))
            });
            let Some((at, around, hidden_safe, wrong)) = found else {
                continue;
            };
            run.apply(reveal(at)).unwrap();
            let board = boss_board(&run);
            let mut ordinary: Vec<Pos> = around
                .iter()
                .copied()
                .filter(|&n| board.mine_at(n) == Some(true) && n != boss)
                .collect();
            ordinary.pop(); // left unflagged, for the chord to hit
            let flags: Vec<Pos> = ordinary
                .into_iter()
                .chain(hidden_safe.into_iter().take(wrong))
                .collect();
            for &flag in &flags {
                if run.view().board().unwrap().tile(flag) == Some(TileView::Hidden) {
                    run.apply(RunAction::Board(Action::ToggleFlag(flag)))
                        .unwrap();
                }
            }
            let health = run.view().health();
            let Ok(events) = run.apply(RunAction::Board(Action::Chord(at))) else {
                continue; // a flood fill uncovered a tile meant for a flag
            };
            let hits: Vec<Pos> = events
                .iter()
                .filter_map(|event| match event {
                    RunEvent::Board(GameEvent::MineHit { pos }) => Some(*pos),
                    _ => None,
                })
                .collect();
            if !hits.contains(&boss) {
                continue;
            }
            let lost = events
                .iter()
                .filter(|e| matches!(e, RunEvent::HealthLost { .. }))
                .count();
            let ordinary_hits = hits.iter().filter(|&&hit| hit != boss).count();
            assert_eq!(lost, ordinary_hits, "seed {seed}: {events:?}");
            assert_eq!(usize::from(health - run.view().health()), ordinary_hits);
            assert_eq!(run.view().status(), RunStatus::Lost);
            charged_hits += ordinary_hits;
            chords += 1;
            if chords == 5 {
                break;
            }
        }
        assert!(
            charged_hits > 0,
            "no chord hit an ordinary mine before the boss"
        );
    }

    #[test]
    fn charm_and_the_boss() {
        let mut run = at_boss(7);
        run.relics.push(Relic::Charm);
        run.apply(reveal(centre(&run))).unwrap();
        let boss = boss_tile(&run);
        let events = run.apply(reveal(boss)).unwrap();
        assert!(!events.contains(&RunEvent::RelicUsed {
            relic: Relic::Charm
        }));
        assert_eq!(run.view().status(), RunStatus::Lost);
    }

    #[test]
    fn no_hint_while_waiting() {
        let mut run = at_boss(8);
        run.apply(reveal(centre(&run))).unwrap();
        reveal_every_safe_tile(&mut run);
        assert_eq!(boss_board(&run).status(), BoardStatus::AwaitingMark);
        assert!(run.view().hint_charges() > 0);
        let before = run.clone();
        assert_eq!(run.apply(RunAction::Hint), Err(RunRejection::NothingToHint));
        assert_eq!(run, before);
    }

    #[test]
    fn detector_skips_the_boss() {
        let mut checked = 0;
        for seed in 0..200 {
            let mut run = at_boss(seed);
            run.relics.push(Relic::Detector);
            run.apply(reveal(centre(&run))).unwrap();
            if boss_board(&run).status() != BoardStatus::InProgress {
                continue;
            }
            let boss = boss_tile(&run);
            let flagged: Vec<Pos> = run
                .view()
                .board()
                .unwrap()
                .tiles()
                .filter(|&(_, tile)| tile == TileView::Flagged)
                .map(|(at, _)| at)
                .collect();
            assert_eq!(flagged.len(), 1, "seed {seed}");
            assert_ne!(flagged[0], boss, "seed {seed}");
            assert_eq!(boss_board(&run).mine_at(flagged[0]), Some(true));
            checked += 1;
        }
        assert!(checked > 100, "only {checked} boss boards checked");
    }

    /// On ordinary rooms Detector picks what it picked before the boss
    /// filter: the same draw over every hidden mine.
    #[test]
    fn detector_unchanged_on_ordinary_rooms() {
        for seed in 0..100 {
            let mut plain = Run::new(seed);
            plain.apply(reveal(centre(&plain))).unwrap();
            let board = plain.board.as_ref().unwrap();
            if board.status() != BoardStatus::InProgress {
                continue;
            }
            let room = plain.view().position();
            let mines: Vec<Pos> = hidden(&plain)
                .into_iter()
                .filter(|&at| board.mine_at(at) == Some(true))
                .collect();
            let mut rng = relics::draw_rng(seed, room, relics::Draw::Detector);
            let before = mines[usize::try_from(rng.below(mines.len() as u64)).unwrap()];
            let now =
                relics::detector_tile(board, relics::draw_rng(seed, room, relics::Draw::Detector));
            assert_eq!(now, Some(before), "seed {seed}");
        }
    }
}
