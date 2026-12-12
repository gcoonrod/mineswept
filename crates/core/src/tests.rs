//! Rule tests. Each spec scenario in `openspec/specs/board` has a test named
//! after it.

use crate::{
    Action, Board, BoardConfig, BoardStatus, ConfigError, GameEvent, Pos, Rejection, TileView,
};

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y)
}

fn all_positions(board: &Board) -> impl Iterator<Item = Pos> + use<> {
    let BoardConfig { width, height, .. } = board.config();
    (0..height).flat_map(move |y| (0..width).map(move |x| p(x, y)))
}

fn mine_layout(board: &Board) -> Vec<Pos> {
    all_positions(board)
        .filter(|&pos| board.is_mine(pos))
        .collect()
}

fn started(config: BoardConfig, seed: u64, first: Pos) -> Board {
    let mut board = Board::new(config, seed).expect("valid config");
    board.apply(Action::Reveal(first)).expect("first reveal");
    board
}

/// Applies an action that must be rejected and checks the board is unchanged.
fn assert_rejected(board: &mut Board, action: Action, expected: Rejection) {
    let before = board.clone();
    assert_eq!(board.apply(action), Err(expected));
    assert_eq!(*board, before, "a rejected action changed the board");
}

mod configuration {
    use super::*;

    #[test]
    fn valid_configuration() {
        let board = Board::new(BoardConfig::new(9, 9, 10), 123).unwrap();
        assert_eq!(board.status(), BoardStatus::NotStarted);
        let view = board.view();
        assert_eq!(view.tiles().count(), 81);
        assert!(view.tiles().all(|(_, tile)| tile == TileView::Hidden));
    }

    #[test]
    fn too_many_mines() {
        assert_eq!(
            Board::new(BoardConfig::new(3, 3, 9), 0),
            Err(ConfigError::TooManyMines { mines: 9, tiles: 9 })
        );
    }

    #[test]
    fn too_small() {
        assert!(matches!(
            Board::new(BoardConfig::new(1, 5, 1), 0),
            Err(ConfigError::TooSmall { .. })
        ));
    }
}

mod generation {
    use super::*;

    #[test]
    fn first_reveal_opens_a_region() {
        for seed in 0..200 {
            let board = started(BoardConfig::new(9, 9, 10), seed, p(4, 4));
            for y in 3..=5 {
                for x in 3..=5 {
                    assert!(!board.is_mine(p(x, y)), "seed {seed}: mine at ({x}, {y})");
                }
            }
            assert_eq!(board.view().tile(p(4, 4)), Some(TileView::Revealed(0)));
            assert_eq!(mine_layout(&board).len(), 10);
        }
    }

    #[test]
    fn first_reveal_in_a_corner_opens_a_region() {
        for seed in 0..50 {
            let board = started(BoardConfig::new(9, 9, 10), seed, p(0, 0));
            assert_eq!(board.view().tile(p(0, 0)), Some(TileView::Revealed(0)));
        }
    }

    #[test]
    fn crowded_board_still_safe() {
        for seed in 0..50 {
            let board = started(BoardConfig::new(3, 3, 8), seed, p(0, 0));
            assert!(!board.is_mine(p(0, 0)));
            assert_eq!(board.status(), BoardStatus::Won);
        }
    }

    #[test]
    fn same_seed_same_board() {
        let config = BoardConfig::new(16, 16, 40);
        let a = started(config, 99, p(8, 8));
        let b = started(config, 99, p(8, 8));
        assert_eq!(mine_layout(&a), mine_layout(&b));
    }

    #[test]
    fn different_seed_different_board() {
        let config = BoardConfig::new(16, 16, 40);
        let a = started(config, 1, p(8, 8));
        let b = started(config, 2, p(8, 8));
        assert_ne!(mine_layout(&a), mine_layout(&b));
    }

    struct GoldenCase {
        config: BoardConfig,
        seed: u64,
        first: Pos,
        mines: &'static [(u16, u16)],
    }

    /// Golden layouts: if these change, every seed produces a different board
    /// and recorded replays break. Change them only deliberately.
    #[test]
    fn golden_layouts() {
        let cases = [
            GoldenCase {
                config: BoardConfig::new(9, 9, 10),
                seed: 1,
                first: p(4, 4),
                mines: GOLDEN_9X9_SEED_1,
            },
            GoldenCase {
                config: BoardConfig::new(16, 16, 40),
                seed: 2,
                first: p(0, 0),
                mines: GOLDEN_16X16_SEED_2,
            },
            GoldenCase {
                config: BoardConfig::new(30, 16, 99),
                seed: 3,
                first: p(15, 8),
                mines: GOLDEN_30X16_SEED_3,
            },
        ];
        for case in cases {
            let board = started(case.config, case.seed, case.first);
            let actual: Vec<(u16, u16)> = mine_layout(&board)
                .iter()
                .map(|pos| (pos.x, pos.y))
                .collect();
            assert_eq!(actual, case.mines, "layout changed for seed {}", case.seed);
        }
    }

    #[rustfmt::skip]
    const GOLDEN_9X9_SEED_1: &[(u16, u16)] = &[
        (1, 0), (5, 0), (2, 1), (5, 2), (7, 3), (1, 4), (0, 5), (8, 7), (4, 8), (5, 8),
    ];

    #[rustfmt::skip]
    const GOLDEN_16X16_SEED_2: &[(u16, u16)] = &[
        (8, 0), (9, 0), (12, 0), (14, 0), (10, 1), (11, 1), (4, 2), (7, 3), (8, 3), (10, 3),
        (1, 4), (9, 4), (5, 5), (10, 5), (12, 5), (0, 6), (12, 6), (15, 6), (8, 7), (11, 7),
        (15, 7), (3, 8), (7, 8), (15, 8), (1, 9), (6, 10), (9, 10), (11, 10), (1, 12), (9, 12),
        (12, 12), (13, 12), (12, 13), (0, 14), (3, 14), (2, 15), (4, 15), (7, 15), (9, 15),
        (13, 15),
    ];

    #[rustfmt::skip]
    const GOLDEN_30X16_SEED_3: &[(u16, u16)] = &[
        (4, 0), (15, 0), (19, 0), (21, 0), (23, 0), (24, 0), (27, 0), (3, 1), (5, 1), (11, 1),
        (14, 1), (15, 1), (21, 1), (1, 2), (10, 2), (11, 2), (14, 2), (15, 2), (26, 2), (27, 2),
        (29, 2), (0, 3), (7, 3), (10, 3), (14, 3), (15, 3), (21, 3), (22, 3), (4, 4), (6, 4),
        (11, 4), (16, 4), (19, 4), (22, 4), (25, 4), (28, 4), (1, 5), (6, 5), (11, 5), (12, 5),
        (19, 5), (0, 6), (3, 6), (14, 6), (25, 6), (28, 6), (1, 7), (6, 7), (22, 7), (2, 8),
        (5, 8), (8, 8), (9, 8), (18, 8), (20, 8), (22, 8), (26, 8), (2, 9), (10, 9), (12, 9),
        (19, 9), (1, 10), (3, 10), (6, 10), (12, 10), (13, 10), (14, 10), (16, 10), (18, 10),
        (29, 10), (8, 11), (11, 11), (18, 11), (26, 11), (28, 11), (6, 12), (11, 12), (19, 12),
        (21, 12), (22, 12), (25, 12), (27, 12), (29, 12), (1, 13), (9, 13), (15, 13), (17, 13),
        (18, 13), (2, 14), (4, 14), (5, 14), (20, 14), (24, 14), (29, 14), (5, 15), (26, 15),
        (27, 15), (28, 15), (29, 15),
    ];
}

mod numbers {
    use super::*;

    #[test]
    fn number_shown_on_reveal() {
        let mut board = Board::from_layout(5, 5, &[p(0, 0), p(1, 0), p(2, 0)]);
        let events = board.apply(Action::Reveal(p(1, 1))).unwrap();
        assert_eq!(
            events,
            vec![GameEvent::TileRevealed {
                pos: p(1, 1),
                value: 3
            }]
        );
    }

    #[test]
    fn edge_tile() {
        let mut board = Board::from_layout(4, 4, &[p(1, 0), p(0, 1), p(1, 1)]);
        board.apply(Action::Reveal(p(0, 0))).unwrap();
        assert_eq!(board.view().tile(p(0, 0)), Some(TileView::Revealed(3)));
    }
}

mod reveal {
    use super::*;

    #[test]
    fn reveal_a_hidden_tile() {
        let mut board = Board::from_layout(5, 5, &[p(0, 0), p(2, 0)]);
        let events = board.apply(Action::Reveal(p(1, 1))).unwrap();
        assert_eq!(
            events,
            vec![GameEvent::TileRevealed {
                pos: p(1, 1),
                value: 2
            }]
        );
        assert_eq!(board.view().tile(p(1, 1)), Some(TileView::Revealed(2)));
    }

    #[test]
    fn reveal_a_flagged_tile() {
        let mut board = Board::from_layout(5, 5, &[p(0, 0)]);
        board.apply(Action::ToggleFlag(p(3, 3))).unwrap();
        assert_rejected(
            &mut board,
            Action::Reveal(p(3, 3)),
            Rejection::Flagged(p(3, 3)),
        );
    }

    #[test]
    fn reveal_a_revealed_tile() {
        let mut board = Board::from_layout(5, 5, &[p(0, 0), p(2, 0)]);
        board.apply(Action::Reveal(p(1, 1))).unwrap();
        assert_rejected(
            &mut board,
            Action::Reveal(p(1, 1)),
            Rejection::AlreadyRevealed(p(1, 1)),
        );
    }

    #[test]
    fn reveal_out_of_bounds() {
        let mut board = Board::new(BoardConfig::new(5, 5, 3), 0).unwrap();
        assert_rejected(
            &mut board,
            Action::Reveal(p(5, 0)),
            Rejection::OutOfBounds(p(5, 0)),
        );
        assert_rejected(
            &mut board,
            Action::Reveal(p(0, 5)),
            Rejection::OutOfBounds(p(0, 5)),
        );
    }
}

mod flood_fill {
    use super::*;

    /// 6x5 board with a wall of mines in column 3.
    fn walled() -> Board {
        Board::from_layout(6, 5, &[p(3, 0), p(3, 1), p(3, 2), p(3, 3), p(3, 4)])
    }

    #[test]
    fn zero_opens_a_region() {
        let mut board = walled();
        let events = board.apply(Action::Reveal(p(0, 0))).unwrap();

        let revealed: Vec<Pos> = events
            .iter()
            .map(|event| match event {
                GameEvent::TileRevealed { pos, .. } => *pos,
                other => panic!("unexpected event {other:?}"),
            })
            .collect();
        // Columns 0-2 (15 tiles), each exactly once, starting at the click.
        assert_eq!(revealed.len(), 15);
        assert_eq!(revealed[0], p(0, 0));
        let mut unique = revealed.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), 15);
        assert!(revealed.iter().all(|pos| pos.x <= 2));
        // The far side of the wall stays hidden.
        assert_eq!(board.view().tile(p(4, 2)), Some(TileView::Hidden));
        assert_eq!(board.view().tile(p(2, 2)), Some(TileView::Revealed(3)));
    }

    #[test]
    fn flood_fill_is_breadth_first() {
        let mut board = Board::from_layout(5, 5, &[p(4, 4)]);
        let events = board.apply(Action::Reveal(p(0, 0))).unwrap();
        let distance = |event: &GameEvent| match event {
            GameEvent::TileRevealed { pos, .. } => Some(pos.x.max(pos.y)),
            _ => None,
        };
        let distances: Vec<u16> = events.iter().filter_map(distance).collect();
        assert!(
            distances.is_sorted(),
            "reveals are not in ripple order: {distances:?}"
        );
    }

    #[test]
    fn flags_stop_the_fill() {
        let mut board = walled();
        board.apply(Action::ToggleFlag(p(1, 2))).unwrap();
        board.apply(Action::Reveal(p(0, 0))).unwrap();
        assert_eq!(board.view().tile(p(1, 2)), Some(TileView::Flagged));
        assert_eq!(board.view().tile(p(1, 3)), Some(TileView::Revealed(0)));
    }
}

mod flags {
    use super::*;

    #[test]
    fn place_and_remove_a_flag() {
        let mut board = Board::new(BoardConfig::new(9, 9, 10), 5).unwrap();
        let pos = p(2, 3);
        assert_eq!(
            board.apply(Action::ToggleFlag(pos)).unwrap(),
            vec![GameEvent::FlagChanged { pos, flagged: true }]
        );
        assert_eq!(board.view().tile(pos), Some(TileView::Flagged));
        assert_eq!(board.view().flags_placed(), 1);
        assert_eq!(
            board.apply(Action::ToggleFlag(pos)).unwrap(),
            vec![GameEvent::FlagChanged {
                pos,
                flagged: false
            }]
        );
        assert_eq!(board.view().tile(pos), Some(TileView::Hidden));
        assert_eq!(board.view().flags_placed(), 0);
    }

    #[test]
    fn flag_a_revealed_tile() {
        let mut board = Board::from_layout(5, 5, &[p(0, 0), p(2, 0)]);
        board.apply(Action::Reveal(p(1, 1))).unwrap();
        assert_rejected(
            &mut board,
            Action::ToggleFlag(p(1, 1)),
            Rejection::AlreadyRevealed(p(1, 1)),
        );
    }

    #[test]
    fn flagging_does_not_start_the_board() {
        let mut board = Board::new(BoardConfig::new(9, 9, 10), 5).unwrap();
        board.apply(Action::ToggleFlag(p(0, 0))).unwrap();
        assert_eq!(board.status(), BoardStatus::NotStarted);
    }
}

mod chording {
    use super::*;

    #[test]
    fn correct_chord() {
        let mut board = Board::from_layout(4, 4, &[p(0, 0), p(3, 3)]);
        board.apply(Action::Reveal(p(1, 1))).unwrap();
        board.apply(Action::ToggleFlag(p(0, 0))).unwrap();
        let events = board.apply(Action::Chord(p(1, 1))).unwrap();
        // Every other neighbour is revealed, then flood fill finishes the board.
        for pos in [
            p(1, 0),
            p(2, 0),
            p(0, 1),
            p(2, 1),
            p(0, 2),
            p(1, 2),
            p(2, 2),
        ] {
            assert!(matches!(
                board.view().tile(pos),
                Some(TileView::Revealed(_))
            ));
        }
        assert_eq!(board.view().tile(p(0, 0)), Some(TileView::Flagged));
        assert_eq!(events.last(), Some(&GameEvent::GameWon));
    }

    #[test]
    fn wrong_flag() {
        let mut board = Board::from_layout(4, 4, &[p(0, 0), p(3, 3)]);
        board.apply(Action::Reveal(p(1, 1))).unwrap();
        board.apply(Action::ToggleFlag(p(1, 0))).unwrap();
        let events = board.apply(Action::Chord(p(1, 1))).unwrap();
        assert_eq!(
            events,
            vec![
                GameEvent::MineHit { pos: p(0, 0) },
                GameEvent::GameLost {
                    mines: vec![p(0, 0), p(3, 3)],
                    wrong_flags: vec![p(1, 0)],
                },
            ]
        );
        assert_eq!(board.status(), BoardStatus::Lost);
    }

    #[test]
    fn flag_count_mismatch() {
        let mut board = Board::from_layout(5, 5, &[p(0, 0), p(2, 0)]);
        board.apply(Action::Reveal(p(1, 1))).unwrap();
        board.apply(Action::ToggleFlag(p(0, 0))).unwrap();
        assert_rejected(
            &mut board,
            Action::Chord(p(1, 1)),
            Rejection::ChordMismatch {
                pos: p(1, 1),
                number: 2,
                flags: 1,
            },
        );
    }

    #[test]
    fn chord_a_hidden_tile() {
        let mut board = Board::from_layout(5, 5, &[p(0, 0)]);
        assert_rejected(
            &mut board,
            Action::Chord(p(2, 2)),
            Rejection::NotRevealed(p(2, 2)),
        );
    }

    #[test]
    fn chord_before_first_reveal() {
        let mut board = Board::new(BoardConfig::new(9, 9, 10), 5).unwrap();
        assert_rejected(
            &mut board,
            Action::Chord(p(4, 4)),
            Rejection::NotRevealed(p(4, 4)),
        );
    }
}

mod ending {
    use super::*;

    #[test]
    fn hit_a_mine() {
        let mut board = Board::from_layout(5, 5, &[p(0, 0), p(4, 4)]);
        board.apply(Action::ToggleFlag(p(2, 2))).unwrap();
        let events = board.apply(Action::Reveal(p(0, 0))).unwrap();
        assert_eq!(
            events,
            vec![
                GameEvent::MineHit { pos: p(0, 0) },
                GameEvent::GameLost {
                    mines: vec![p(0, 0), p(4, 4)],
                    wrong_flags: vec![p(2, 2)],
                },
            ]
        );
        assert_eq!(board.status(), BoardStatus::Lost);
        let view = board.view();
        assert_eq!(view.tile(p(0, 0)), Some(TileView::Detonated));
        let details = view.game_over().expect("game over details");
        assert_eq!(details.hit, Some(p(0, 0)));
        assert_eq!(details.mines, vec![p(0, 0), p(4, 4)]);
        assert_eq!(details.wrong_flags, vec![p(2, 2)]);
    }

    #[test]
    fn last_safe_tile() {
        let mut board = Board::from_layout(2, 2, &[p(0, 0), p(1, 0), p(0, 1)]);
        let events = board.apply(Action::Reveal(p(1, 1))).unwrap();
        assert_eq!(
            events,
            vec![
                GameEvent::TileRevealed {
                    pos: p(1, 1),
                    value: 3
                },
                GameEvent::GameWon,
            ]
        );
        assert_eq!(board.status(), BoardStatus::Won);
        assert_eq!(board.view().game_over().unwrap().hit, None);
    }

    #[test]
    fn act_after_losing() {
        let mut board = Board::from_layout(5, 5, &[p(0, 0), p(4, 4)]);
        board.apply(Action::Reveal(p(0, 0))).unwrap();
        for action in [
            Action::Reveal(p(2, 2)),
            Action::ToggleFlag(p(2, 2)),
            Action::Chord(p(2, 2)),
        ] {
            assert_rejected(&mut board, action, Rejection::GameOver);
        }
    }

    #[test]
    fn act_after_winning() {
        let mut board = Board::from_layout(2, 2, &[p(0, 0), p(1, 0), p(0, 1)]);
        board.apply(Action::Reveal(p(1, 1))).unwrap();
        assert_rejected(&mut board, Action::ToggleFlag(p(0, 0)), Rejection::GameOver);
    }
}

mod interface {
    use super::*;

    #[test]
    fn ordered_events() {
        let mut board = Board::from_layout(5, 5, &[p(4, 4)]);
        let events = board.apply(Action::Reveal(p(0, 0))).unwrap();
        let (last, reveals) = events.split_last().unwrap();
        assert_eq!(*last, GameEvent::GameWon);
        assert_eq!(reveals.len(), 24);
        assert!(
            reveals
                .iter()
                .all(|event| matches!(event, GameEvent::TileRevealed { .. }))
        );
    }

    #[test]
    fn replay_a_recorded_game() {
        let config = BoardConfig::new(9, 9, 10);
        let actions = [
            Action::Reveal(p(4, 4)),
            Action::ToggleFlag(p(0, 0)),
            Action::Reveal(p(8, 8)),
            Action::Reveal(p(0, 8)),
            Action::Chord(p(4, 4)),
        ];
        let play = || {
            let mut board = Board::new(config, 2024).unwrap();
            let results: Vec<_> = actions.iter().map(|&a| board.apply(a)).collect();
            (results, board)
        };
        let (first_results, first_board) = play();
        let (second_results, second_board) = play();
        assert_eq!(first_results, second_results);
        assert_eq!(first_board, second_board);
    }

    #[test]
    fn view_during_play() {
        let board = started(BoardConfig::new(9, 9, 10), 11, p(4, 4));
        let view = board.view();
        let hidden: Vec<Pos> = view
            .tiles()
            .filter(|(_, tile)| *tile == TileView::Hidden)
            .map(|(pos, _)| pos)
            .collect();
        // Both mines and safe tiles are among the hidden tiles...
        assert!(hidden.iter().any(|&pos| board.is_mine(pos)));
        assert!(hidden.iter().any(|&pos| !board.is_mine(pos)));
        // ...and the view reports them identically, with no details yet.
        assert!(
            hidden
                .iter()
                .all(|&pos| view.tile(pos) == Some(TileView::Hidden))
        );
        assert!(view.game_over().is_none());
    }
}

mod properties {
    use proptest::prelude::*;

    use super::*;

    #[derive(Debug, Clone)]
    struct Game {
        config: BoardConfig,
        seed: u64,
        first: Pos,
        actions: Vec<Action>,
    }

    fn game() -> impl Strategy<Value = Game> {
        (2_u16..=12, 2_u16..=12)
            .prop_flat_map(|(width, height)| {
                let tiles = u32::from(width) * u32::from(height);
                (
                    Just((width, height)),
                    1..tiles,
                    any::<u64>(),
                    (0..width, 0..height),
                    // Coordinates may fall one past the edge, to cover rejections.
                    prop::collection::vec((0_u8..3, 0..=width, 0..=height), 0..60),
                )
            })
            .prop_map(|((width, height), mines, seed, (fx, fy), raw)| Game {
                config: BoardConfig::new(width, height, mines),
                seed,
                first: p(fx, fy),
                actions: raw
                    .into_iter()
                    .map(|(kind, x, y)| match kind {
                        0 => Action::Reveal(p(x, y)),
                        1 => Action::ToggleFlag(p(x, y)),
                        _ => Action::Chord(p(x, y)),
                    })
                    .collect(),
            })
    }

    type Outcome = Vec<Result<Vec<GameEvent>, Rejection>>;

    /// Plays the first reveal and then every action, checking after each
    /// action that a rejection left the board identical.
    fn play(game: &Game) -> (Outcome, Board) {
        let mut board = Board::new(game.config, game.seed).unwrap();
        let mut outcome = vec![board.apply(Action::Reveal(game.first))];
        for &action in &game.actions {
            let before = board.clone();
            let result = board.apply(action);
            if result.is_err() {
                assert_eq!(board, before, "rejected {action:?} changed the board");
            }
            outcome.push(result);
        }
        (outcome, board)
    }

    proptest! {
        #[test]
        fn first_reveal_never_hits_a_mine(game in game()) {
            let mut board = Board::new(game.config, game.seed).unwrap();
            let events = board.apply(Action::Reveal(game.first)).unwrap();
            prop_assert!(!board.is_mine(game.first));
            let is_first_reveal = matches!(
                events.first(),
                Some(GameEvent::TileRevealed { pos, .. }) if *pos == game.first
            );
            prop_assert!(is_first_reveal);
            prop_assert_eq!(mine_layout(&board).len(), game.config.mines as usize);
        }

        #[test]
        fn revealed_numbers_match_neighbour_counts(game in game()) {
            let (_, board) = play(&game);
            let view = board.view();
            for (pos, tile) in view.tiles() {
                if let TileView::Revealed(value) = tile {
                    prop_assert!(!board.is_mine(pos));
                    let mut count = 0;
                    for dy in -1_i32..=1 {
                        for dx in -1_i32..=1 {
                            let (x, y) = (i32::from(pos.x) + dx, i32::from(pos.y) + dy);
                            if (dx, dy) != (0, 0)
                                && let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y))
                                && x < view.width()
                                && y < view.height()
                                && board.is_mine(p(x, y))
                            {
                                count += 1;
                            }
                        }
                    }
                    prop_assert_eq!(value, count);
                }
            }
        }

        #[test]
        fn rejected_actions_leave_the_board_identical(game in game()) {
            // `play` asserts this after every action.
            let _ = play(&game);
        }

        #[test]
        fn replay_reproduces_events_and_status(game in game()) {
            let (first_outcome, first_board) = play(&game);
            let (second_outcome, second_board) = play(&game);
            prop_assert_eq!(first_outcome, second_outcome);
            prop_assert_eq!(first_board.status(), second_board.status());
            prop_assert_eq!(first_board, second_board);
        }

        #[test]
        fn finished_boards_reject_everything(game in game()) {
            let (outcome, board) = play(&game);
            let finished_at = outcome.iter().position(|result| {
                result.as_ref().is_ok_and(|events| {
                    events.iter().any(|e| matches!(e, GameEvent::GameWon | GameEvent::GameLost { .. }))
                })
            });
            if let Some(index) = finished_at {
                prop_assert!(board.status().is_finished());
                for result in &outcome[index + 1..] {
                    prop_assert_eq!(result, &Err(Rejection::GameOver));
                }
            }
        }
    }
}

mod surviving_mine_hits {
    use super::*;
    use crate::MineHits;

    #[test]
    fn survive_a_mine() {
        let mut board = Board::surviving_layout(4, 4, &[p(0, 0), p(3, 3)]);
        let events = board.apply(Action::Reveal(p(0, 0))).unwrap();
        assert_eq!(events, vec![GameEvent::MineHit { pos: p(0, 0) }]);
        assert_eq!(board.view().tile(p(0, 0)), Some(TileView::Detonated));
        assert_eq!(board.status(), BoardStatus::InProgress);
        assert_eq!(board.view().mines_hit(), 1);
        assert!(board.view().game_over().is_none());
    }

    #[test]
    fn detonated_mine_cannot_be_flagged_or_revealed() {
        let mut board = Board::surviving_layout(4, 4, &[p(0, 0)]);
        board.apply(Action::Reveal(p(0, 0))).unwrap();
        assert_rejected(
            &mut board,
            Action::ToggleFlag(p(0, 0)),
            Rejection::AlreadyRevealed(p(0, 0)),
        );
        assert_rejected(
            &mut board,
            Action::Reveal(p(0, 0)),
            Rejection::AlreadyRevealed(p(0, 0)),
        );
    }

    #[test]
    fn chord_beside_a_detonated_mine() {
        // . . .     (1,1) shows 1: its only mine is (0,0), detonated.
        // . 1 .
        let mut board = Board::surviving_layout(4, 4, &[p(0, 0)]);
        board.apply(Action::Reveal(p(0, 0))).unwrap();
        board.apply(Action::Reveal(p(1, 1))).unwrap();
        let events = board.apply(Action::Chord(p(1, 1))).unwrap();
        assert!(events.contains(&GameEvent::TileRevealed {
            pos: p(2, 2),
            value: 0
        }));
        assert_eq!(board.status(), BoardStatus::Won);
    }

    #[test]
    fn chord_into_two_mines() {
        // Mines at (0,0) and (2,0); (1,1) shows 2. Flags on the safe (0,1)
        // and (2,1): the chord reveals both mines.
        let mut board = Board::surviving_layout(5, 5, &[p(0, 0), p(2, 0)]);
        board.apply(Action::Reveal(p(1, 1))).unwrap();
        board.apply(Action::ToggleFlag(p(0, 1))).unwrap();
        board.apply(Action::ToggleFlag(p(2, 1))).unwrap();
        let events = board.apply(Action::Chord(p(1, 1))).unwrap();
        let hits: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, GameEvent::MineHit { .. }))
            .collect();
        assert_eq!(
            hits,
            [
                &GameEvent::MineHit { pos: p(0, 0) },
                &GameEvent::MineHit { pos: p(2, 0) }
            ]
        );
        assert!(events.contains(&GameEvent::TileRevealed {
            pos: p(1, 0),
            value: 2
        }));
        assert_eq!(board.status(), BoardStatus::InProgress);
        assert_eq!(board.view().mines_hit(), 2);
    }

    #[test]
    fn win_with_mines_hit() {
        let mut board = Board::surviving_layout(5, 5, &[p(0, 0), p(4, 0), p(4, 4)]);
        board.apply(Action::Reveal(p(0, 0))).unwrap();
        board.apply(Action::Reveal(p(4, 0))).unwrap();
        let events = board.apply(Action::Reveal(p(2, 2))).unwrap();
        assert_eq!(events.last(), Some(&GameEvent::GameWon));
        assert_eq!(board.status(), BoardStatus::Won);
        assert_eq!(board.view().mines_hit(), 2);
    }

    #[test]
    fn ordinary_boards_still_lose() {
        let board = Board::new(BoardConfig::new(9, 9, 10), 1).unwrap();
        assert_eq!(board.mine_hits(), MineHits::Lose);
        let mut board = Board::from_layout(4, 4, &[p(0, 0)]);
        let events = board.apply(Action::Reveal(p(0, 0))).unwrap();
        assert!(matches!(events[1], GameEvent::GameLost { .. }));
        assert_eq!(board.status(), BoardStatus::Lost);
        assert_eq!(board.view().mines_hit(), 0);
    }

    #[test]
    fn same_mines_either_way() {
        let config = BoardConfig::new(16, 16, 40);
        for seed in 0..50 {
            let ordinary = started(config, seed, p(8, 8));
            let mut surviving = Board::with_mine_hits(config, seed, MineHits::Survive).unwrap();
            surviving.apply(Action::Reveal(p(8, 8))).unwrap();
            assert_eq!(mine_layout(&ordinary), mine_layout(&surviving));
        }
    }
}

#[test]
fn owners_can_ask_where_mines_are() {
    for seed in 0..50 {
        let config = BoardConfig::new(9, 9, 10);
        let mut board = Board::new(config, seed).unwrap();
        let all: Vec<Pos> = (0..9).flat_map(|y| (0..9).map(move |x| p(x, y))).collect();
        assert!(all.iter().all(|&pos| board.mine_at(pos).is_none()));
        board.apply(Action::Reveal(p(4, 4))).unwrap();
        let mines: Vec<Pos> = all
            .iter()
            .copied()
            .filter(|&pos| board.mine_at(pos) == Some(true))
            .collect();
        assert_eq!(mines.len(), 10, "seed {seed}");
        assert_eq!(board.mine_at(p(4, 4)), Some(false));
        assert_eq!(board.mine_at(p(9, 0)), None);
        // Revealing one of them loses the board.
        let events = board.apply(Action::Reveal(mines[0])).unwrap();
        assert!(
            events
                .iter()
                .any(|e| matches!(e, GameEvent::GameLost { .. })),
            "seed {seed}"
        );
    }
}
