//! Boss board tests. Each spec scenario in `openspec/specs/boss-board` has a
//! test named after it.

use crate::{
    Action, Board, BoardConfig, BoardStatus, BoardView, GameEvent, MineHits, Pos, Rejection,
    TileView,
};

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y)
}

fn positions(width: u16, height: u16) -> impl Iterator<Item = Pos> {
    (0..height).flat_map(move |y| (0..width).map(move |x| p(x, y)))
}

fn neighbours(view: BoardView<'_>, pos: Pos) -> Vec<Pos> {
    positions(view.width(), view.height())
        .filter(|other| {
            *other != pos && other.x.abs_diff(pos.x) <= 1 && other.y.abs_diff(pos.y) <= 1
        })
        .collect()
}

/// A boss board 16 by 16 with 40 mines, first revealed in the middle.
fn roomy(seed: u64) -> Board {
    let config = BoardConfig::new(16, 16, 40);
    let mut board = Board::with_boss(config, seed, MineHits::Survive).unwrap();
    board.apply(Action::Reveal(p(8, 8))).unwrap();
    board
}

/// Reveals every safe tile still hidden.
fn clear(board: &mut Board) {
    let (width, height) = (board.config().width, board.config().height);
    for pos in positions(width, height) {
        if board.mine_at(pos) == Some(false) && board.view().tile(pos) == Some(TileView::Hidden) {
            board.apply(Action::Reveal(pos)).unwrap();
        }
    }
}

/// Applies an action that must be rejected and checks the board is unchanged.
fn assert_rejected(board: &mut Board, action: Action, expected: Rejection) {
    let before = board.clone();
    assert_eq!(board.apply(action), Err(expected));
    assert_eq!(*board, before, "a rejected action changed the board");
}

/// Four corner mines on a 5 by 5 board, the boss in the top-left corner.
fn corners(mine_hits: MineHits) -> Board {
    Board::boss_layout(
        5,
        5,
        &[p(0, 0), p(4, 0), p(0, 4), p(4, 4)],
        p(0, 0),
        mine_hits,
    )
}

/// `corners` with every safe tile revealed: it waits for the mark.
fn waiting() -> Board {
    let mut board = corners(MineHits::Lose);
    board.apply(Action::Reveal(p(2, 2))).unwrap();
    assert_eq!(board.status(), BoardStatus::AwaitingMark);
    board
}

#[test]
fn same_mines_as_the_ordinary_board() {
    let config = BoardConfig::new(16, 16, 40);
    for seed in 0..50 {
        let mut boss = Board::with_boss(config, seed, MineHits::Survive).unwrap();
        let mut plain = Board::new(config, seed).unwrap();
        boss.apply(Action::Reveal(p(3, 5))).unwrap();
        plain.apply(Action::Reveal(p(3, 5))).unwrap();
        for pos in positions(16, 16) {
            assert_eq!(
                boss.mine_at(pos),
                plain.mine_at(pos),
                "seed {seed} at {pos}"
            );
        }
    }
}

#[test]
fn one_boss() {
    for seed in 0..50 {
        let board = roomy(seed);
        let boss = board.boss_pos().expect("the first reveal places the boss");
        assert_eq!(board.mine_at(boss), Some(true));
        let mines = positions(16, 16)
            .filter(|&pos| board.mine_at(pos) == Some(true))
            .count();
        assert_eq!(mines, 40);
        assert_eq!(board.view().mine_count(), 40);
    }
}

#[test]
fn same_boss_every_time() {
    assert_eq!(roomy(42).boss_pos(), roomy(42).boss_pos());
    // Pinned: a change here moves every boss.
    assert_eq!(roomy(42).boss_pos(), Some(p(3, 12)));
}

#[test]
fn no_boss_before_the_first_reveal() {
    let config = BoardConfig::new(9, 9, 10);
    let board = Board::with_boss(config, 1, MineHits::Lose).unwrap();
    assert!(board.is_boss_board());
    assert!(board.view().is_boss_board());
    assert_eq!((board.boss_pos(), board.boss_findable()), (None, None));
    assert!(!Board::new(config, 1).unwrap().view().is_boss_board());
}

#[test]
fn findable_on_a_roomy_board() {
    for seed in 0..1_000 {
        assert_eq!(roomy(seed).boss_findable(), Some(true), "seed {seed}");
    }
}

#[test]
fn numbers_point_to_one_mine_at_the_end() {
    for seed in 0..1_000 {
        let mut board = roomy(seed);
        clear(&mut board);
        assert_eq!(board.status(), BoardStatus::AwaitingMark);
        let view = board.view();
        let excess = |pos: Pos| -> Option<u8> {
            let Some(TileView::Revealed(number)) = view.tile(pos) else {
                return None;
            };
            // Every covered tile is a mine once the board is cleared.
            let covered = neighbours(view, pos)
                .into_iter()
                .filter(|&n| board.mine_at(n) == Some(true))
                .count();
            Some(number - u8::try_from(covered).unwrap())
        };
        let over: Vec<Pos> = positions(16, 16)
            .filter(|&pos| excess(pos) == Some(1))
            .collect();
        let candidates: Vec<Pos> = positions(16, 16)
            .filter(|&pos| board.mine_at(pos) == Some(true))
            .filter(|&mine| {
                let numbers: Vec<Pos> = neighbours(view, mine)
                    .into_iter()
                    .filter(|&n| excess(n).is_some())
                    .collect();
                over.iter().all(|o| numbers.contains(o))
                    && numbers.iter().all(|&n| excess(n) == Some(1))
            })
            .collect();
        assert_eq!(candidates, vec![board.boss_pos().unwrap()], "seed {seed}");
    }
}

#[test]
fn nothing_findable() {
    // 8 mines around the first reveal: each has only the centre as a safe
    // neighbour.
    let config = BoardConfig::new(3, 3, 8);
    let mut board = Board::with_boss(config, 5, MineHits::Survive).unwrap();
    board.apply(Action::Reveal(p(1, 1))).unwrap();
    assert_eq!(board.boss_findable(), Some(false));
    assert_eq!(board.mine_at(board.boss_pos().unwrap()), Some(true));
}

#[test]
fn beside_the_boss() {
    // The boss at (0, 0) and a mine at (2, 0): (1, 1) touches both.
    let mut board = Board::boss_layout(5, 5, &[p(0, 0), p(2, 0)], p(0, 0), MineHits::Lose);
    let events = board.apply(Action::Reveal(p(1, 1))).unwrap();
    assert_eq!(
        events[0],
        GameEvent::TileRevealed {
            pos: p(1, 1),
            value: 3
        }
    );
}

#[test]
fn away_from_the_boss() {
    // (3, 1) touches the two mines at (2, 0) and (4, 0), not the boss.
    let mut board = Board::boss_layout(6, 5, &[p(0, 0), p(2, 0), p(4, 0)], p(0, 0), MineHits::Lose);
    let events = board.apply(Action::Reveal(p(3, 1))).unwrap();
    assert_eq!(
        events[0],
        GameEvent::TileRevealed {
            pos: p(3, 1),
            value: 2
        }
    );
}

#[test]
fn a_nine() {
    let ring = [
        p(0, 0),
        p(1, 0),
        p(2, 0),
        p(0, 1),
        p(2, 1),
        p(0, 2),
        p(1, 2),
        p(2, 2),
    ];
    let mut board = Board::boss_layout(3, 3, &ring, p(2, 1), MineHits::Lose);
    let events = board.apply(Action::Reveal(p(1, 1))).unwrap();
    assert_eq!(
        events,
        vec![
            GameEvent::TileRevealed {
                pos: p(1, 1),
                value: 9
            },
            GameEvent::AwaitingMark,
        ]
    );
}

#[test]
fn boss_on_a_board_that_survives_hits() {
    let mut board = corners(MineHits::Survive);
    let events = board.apply(Action::Reveal(p(0, 0))).unwrap();
    assert_eq!(
        events,
        vec![
            GameEvent::MineHit { pos: p(0, 0) },
            GameEvent::GameLost {
                mines: vec![p(0, 0), p(4, 0), p(0, 4), p(4, 4)],
                wrong_flags: vec![],
            },
        ]
    );
    assert_eq!(board.status(), BoardStatus::Lost);
    let details = board.view().game_over().unwrap().clone();
    assert_eq!(
        (details.hit, details.boss, details.mark),
        (Some(p(0, 0)), Some(p(0, 0)), None)
    );
}

#[test]
fn ordinary_mine_on_a_board_that_survives_hits() {
    let mut board = corners(MineHits::Survive);
    let events = board.apply(Action::Reveal(p(4, 4))).unwrap();
    assert_eq!(events, vec![GameEvent::MineHit { pos: p(4, 4) }]);
    assert_eq!(board.status(), BoardStatus::InProgress);
    assert_eq!(board.view().tile(p(4, 4)), Some(TileView::Detonated));
}

#[test]
fn chord_into_the_boss() {
    let mut board = corners(MineHits::Survive);
    board.apply(Action::Reveal(p(1, 1))).unwrap();
    // (1, 1) shows 2 for the boss alone: two flags elsewhere let it chord.
    board.apply(Action::ToggleFlag(p(1, 0))).unwrap();
    board.apply(Action::ToggleFlag(p(0, 1))).unwrap();
    let events = board.apply(Action::Chord(p(1, 1))).unwrap();
    assert!(events.contains(&GameEvent::MineHit { pos: p(0, 0) }));
    assert_eq!(board.status(), BoardStatus::Lost);
}

#[test]
fn last_safe_tile() {
    let mut board = corners(MineHits::Lose);
    let events = board.apply(Action::Reveal(p(2, 2))).unwrap();
    let (last, reveals) = events.split_last().unwrap();
    assert_eq!(*last, GameEvent::AwaitingMark);
    assert_eq!(reveals.len(), 21);
    assert!(!events.contains(&GameEvent::GameWon));
    assert_eq!(board.status(), BoardStatus::AwaitingMark);
    assert!(!board.status().is_finished());
    assert!(board.view().game_over().is_none());
}

#[test]
fn flag_while_waiting() {
    let mut board = waiting();
    for action in [
        Action::ToggleFlag(p(4, 4)),
        Action::Reveal(p(4, 4)),
        Action::Chord(p(1, 1)),
    ] {
        assert_rejected(&mut board, action, Rejection::AwaitingMark);
    }
}

#[test]
fn right_mark() {
    let mut board = waiting();
    let events = board.apply(Action::MarkBoss(p(0, 0))).unwrap();
    assert_eq!(
        events,
        vec![
            GameEvent::BossMarked {
                pos: p(0, 0),
                right: true
            },
            GameEvent::GameWon,
        ]
    );
    assert_eq!(board.status(), BoardStatus::Won);
}

#[test]
fn wrong_mark() {
    let mut board = waiting();
    let events = board.apply(Action::MarkBoss(p(4, 0))).unwrap();
    assert_eq!(
        events,
        vec![
            GameEvent::BossMarked {
                pos: p(4, 0),
                right: false
            },
            GameEvent::GameLost {
                mines: vec![p(0, 0), p(4, 0), p(0, 4), p(4, 4)],
                wrong_flags: vec![],
            },
        ]
    );
    assert_eq!(board.status(), BoardStatus::Lost);
    assert_rejected(&mut board, Action::MarkBoss(p(0, 0)), Rejection::GameOver);
}

#[test]
fn mark_on_a_flag() {
    let mut board = corners(MineHits::Lose);
    board.apply(Action::ToggleFlag(p(0, 0))).unwrap();
    board.apply(Action::Reveal(p(2, 2))).unwrap();
    let events = board.apply(Action::MarkBoss(p(0, 0))).unwrap();
    assert_eq!(events.last(), Some(&GameEvent::GameWon));
}

#[test]
fn too_early() {
    let mut board = corners(MineHits::Lose);
    assert_rejected(
        &mut board,
        Action::MarkBoss(p(0, 0)),
        Rejection::NotAwaitingMark,
    );
    board.apply(Action::Reveal(p(1, 1))).unwrap();
    assert_rejected(
        &mut board,
        Action::MarkBoss(p(0, 0)),
        Rejection::NotAwaitingMark,
    );
}

#[test]
fn mark_refused_on_an_ordinary_board_or_an_open_tile() {
    let mut plain = Board::from_layout(5, 5, &[p(0, 0)]);
    assert_rejected(
        &mut plain,
        Action::MarkBoss(p(0, 0)),
        Rejection::NotAwaitingMark,
    );
    let mut board = waiting();
    assert_rejected(
        &mut board,
        Action::MarkBoss(p(2, 2)),
        Rejection::AlreadyRevealed(p(2, 2)),
    );
    assert_rejected(
        &mut board,
        Action::MarkBoss(p(9, 9)),
        Rejection::OutOfBounds(p(9, 9)),
    );
}

#[test]
fn detonated_mine_cannot_be_marked() {
    let mut board = corners(MineHits::Survive);
    board.apply(Action::Reveal(p(4, 4))).unwrap();
    board.apply(Action::Reveal(p(2, 2))).unwrap();
    assert_eq!(board.status(), BoardStatus::AwaitingMark);
    assert_rejected(
        &mut board,
        Action::MarkBoss(p(4, 4)),
        Rejection::AlreadyRevealed(p(4, 4)),
    );
}

#[test]
fn hidden_while_playing() {
    // The same mines, the boss in opposite corners: (2, 3) touches neither.
    let mines = [p(0, 0), p(4, 4), p(1, 2), p(3, 2)];
    let mut a = Board::boss_layout(5, 5, &mines, p(0, 0), MineHits::Lose);
    let mut b = Board::boss_layout(5, 5, &mines, p(4, 4), MineHits::Lose);
    a.apply(Action::Reveal(p(2, 3))).unwrap();
    b.apply(Action::Reveal(p(2, 3))).unwrap();
    let seen = |board: &Board| {
        let view = board.view();
        (
            view.tiles().collect::<Vec<_>>(),
            view.status(),
            view.is_boss_board(),
            view.mine_count(),
            view.flags_placed(),
            view.mines_hit(),
            view.game_over().cloned(),
        )
    };
    assert_eq!(seen(&a), seen(&b));
}

#[test]
fn shown_at_the_end() {
    let mut board = waiting();
    board.apply(Action::MarkBoss(p(4, 4))).unwrap();
    let details = board.view().game_over().unwrap();
    assert_eq!(details.boss, Some(p(0, 0)));
    assert_eq!(details.mark, Some(p(4, 4)));
    assert_eq!(details.hit, None);
    assert_eq!(details.mines, vec![p(0, 0), p(4, 0), p(0, 4), p(4, 4)]);
}

#[test]
fn ordinary_boards_have_no_boss_details() {
    let mut board = Board::from_layout(2, 2, &[p(0, 0), p(1, 0), p(0, 1)]);
    board.apply(Action::Reveal(p(1, 1))).unwrap();
    let details = board.view().game_over().unwrap();
    assert_eq!((details.boss, details.mark), (None, None));
}

#[test]
fn replay_a_boss_game() {
    let play = || {
        let mut board = roomy(7);
        let mut events = Vec::new();
        let (width, height) = (16, 16);
        for pos in positions(width, height) {
            if board.mine_at(pos) == Some(false) && board.view().tile(pos) == Some(TileView::Hidden)
            {
                events.push(board.apply(Action::Reveal(pos)));
            }
        }
        let boss = board.boss_pos().unwrap();
        events.push(board.apply(Action::MarkBoss(boss)));
        (events, board)
    };
    let (first_events, first_board) = play();
    let (second_events, second_board) = play();
    assert_eq!(first_events, second_events);
    assert_eq!(first_board, second_board);
    assert_eq!(first_board.status(), BoardStatus::Won);
}

/// The owner's boss query: before the first reveal, off the board, on an
/// ordinary board, and on the boss tile.
#[test]
fn boss_at() {
    let config = BoardConfig::new(16, 16, 40);
    let fresh = Board::with_boss(config, 42, MineHits::Survive).unwrap();
    assert_eq!(fresh.boss_at(p(8, 8)), None);

    let board = roomy(42);
    assert_eq!(board.boss_at(p(16, 0)), None);
    let boss = board.boss_pos().unwrap();
    assert_eq!(board.boss_at(boss), Some(true));
    let others = board
        .view()
        .tiles()
        .filter(|&(pos, _)| pos != boss)
        .all(|(pos, _)| board.boss_at(pos) == Some(false));
    assert!(others);

    let mut ordinary = Board::new(config, 42).unwrap();
    ordinary.apply(Action::Reveal(p(8, 8))).unwrap();
    assert!(
        ordinary
            .view()
            .tiles()
            .all(|(pos, _)| ordinary.boss_at(pos) == Some(false))
    );
}
