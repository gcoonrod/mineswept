//! Tests of the whole analysis against the brute-force reference, hand-built
//! patterns and real boards.

use mineswept_core::{Action, Board, BoardConfig, BoardStatus, GameRng, Pos, TileView};

use crate::brute::brute;
use crate::constraints::{Problem, Snapshot};
use crate::{Analysis, Knowledge, SEARCH_BUDGET, analyse, analyse_snapshot};

fn pos(x: u16, y: u16) -> Pos {
    Pos::new(x, y)
}

/// Checks every covered tile of `snapshot` against the brute force.
fn check_against_brute(snapshot: &Snapshot, label: &str) {
    let analysis = analyse_snapshot(snapshot, SEARCH_BUDGET);
    let (mine_layouts, layouts) = brute(snapshot);
    assert!(layouts > 0, "{label}: no consistent layout");
    assert!(analysis.is_exact(), "{label}: not exact");
    let problem = Problem::new(snapshot);
    for (var, &cell) in problem.covered.iter().enumerate() {
        let got = analysis.tiles[cell].expect("covered tiles have a result");
        let mines = mine_layouts[var];
        let expected = if mines == 0 {
            Knowledge::Safe
        } else if mines == layouts {
            Knowledge::Mine
        } else {
            #[allow(clippy::cast_precision_loss)]
            let share = mines as f64 / layouts as f64;
            let Knowledge::Chance(chance) = got else {
                panic!("{label}: tile {cell}: got {got:?}, expected chance {share}");
            };
            assert!(
                (chance - share).abs() < 1e-9,
                "{label}: tile {cell}: chance {chance}, expected {share}"
            );
            continue;
        };
        assert_eq!(got, expected, "{label}: tile {cell}");
    }
}

/// Views of seeded boards played part-way: the centre first, then random
/// covered tiles, stopping before a move that would lose.
fn views_of(config: BoardConfig, seeds: std::ops::Range<u64>) -> Vec<(String, Snapshot)> {
    let mut views = Vec::new();
    for seed in seeds {
        let mut board = Board::new(config, seed).unwrap();
        let mut rng = GameRng::new(seed ^ 0x5eed);
        board
            .apply(Action::Reveal(pos(config.width / 2, config.height / 2)))
            .unwrap();
        let mut step = 0;
        while board.status() == BoardStatus::InProgress {
            views.push((
                format!("seed {seed} step {step}"),
                Snapshot::from_view(board.view()).unwrap(),
            ));
            let hidden: Vec<Pos> = board
                .view()
                .tiles()
                .filter(|&(_, tile)| tile == TileView::Hidden)
                .map(|(p, _)| p)
                .collect();
            let pick = hidden[usize::try_from(rng.below(hidden.len() as u64)).unwrap()];
            let mut next = board.clone();
            next.apply(Action::Reveal(pick)).unwrap();
            if next.status() == BoardStatus::Lost {
                break;
            }
            board = next;
            step += 1;
        }
    }
    views
}

#[test]
fn matches_brute_force_on_small_boards() {
    let mut checked = 0;
    for (config, seeds) in [
        (BoardConfig::new(5, 5, 5), 0..500),
        (BoardConfig::new(4, 4, 3), 0..200),
        (BoardConfig::new(6, 4, 6), 0..200),
    ] {
        for (label, snapshot) in views_of(config, seeds) {
            check_against_brute(&snapshot, &label);
            checked += 1;
        }
    }
    assert!(checked > 1000, "only {checked} views");
}

#[test]
fn one_two_one() {
    // Mines on (1,0) and (3,0); the row below reads 1 1 2 1 1.
    let snapshot = Snapshot::from_layout("#####\n.....\n.....", &[(1, 0), (3, 0)]);
    let analysis = analyse_snapshot(&snapshot, SEARCH_BUDGET);
    for x in [0, 2, 4] {
        assert_eq!(analysis.tile(pos(x, 0)), Some(Knowledge::Safe), "x {x}");
    }
    for x in [1, 3] {
        assert_eq!(analysis.tile(pos(x, 0)), Some(Knowledge::Mine), "x {x}");
    }
    check_against_brute(&snapshot, "1-2-1");
}

#[test]
fn one_one_against_a_wall() {
    // Mines on (0,0) and (3,0); the row below reads 1 1 1 1. The 1 1 at the
    // left wall clears (2,0); the one at the right wall clears (1,0).
    let snapshot = Snapshot::from_layout("####\n....", &[(0, 0), (3, 0)]);
    let analysis = analyse_snapshot(&snapshot, SEARCH_BUDGET);
    assert_eq!(analysis.tile(pos(1, 0)), Some(Knowledge::Safe));
    assert_eq!(analysis.tile(pos(2, 0)), Some(Knowledge::Safe));
    assert_eq!(analysis.tile(pos(0, 0)), Some(Knowledge::Mine));
    assert_eq!(analysis.tile(pos(3, 0)), Some(Knowledge::Mine));
    check_against_brute(&snapshot, "1-1");
}

#[test]
fn mine_count_decides() {
    // A 1 in the corner: its three covered neighbours hold one mine. With
    // one mine on the board the five other tiles are proven safe.
    let one = Snapshot::parse("1##\n###\n###", 1);
    let analysis = analyse_snapshot(&one, SEARCH_BUDGET);
    assert_eq!(analysis.tile(pos(2, 2)), Some(Knowledge::Safe));
    assert_eq!(analysis.tile(pos(2, 0)), Some(Knowledge::Safe));
    let Some(Knowledge::Chance(near)) = analysis.tile(pos(1, 0)) else {
        panic!("{analysis:?}");
    };
    assert!((near - 1.0 / 3.0).abs() < 1e-12);
    check_against_brute(&one, "one mine");

    // With two mines, the second is among the five others.
    let two = Snapshot::parse("1##\n###\n###", 2);
    let analysis = analyse_snapshot(&two, SEARCH_BUDGET);
    let Some(Knowledge::Chance(far)) = analysis.tile(pos(2, 2)) else {
        panic!("{analysis:?}");
    };
    assert!((far - 0.2).abs() < 1e-12);
    check_against_brute(&two, "two mines");

    // A region that could hold one or two mines locally, with one mine left
    // on the board: only the one-mine layouts count.
    let tight = Snapshot::parse("###\n#2#\n###", 1);
    assert!(brute(&tight).1 == 0, "no layout: the 2 needs two mines");
    let tight = Snapshot::parse("###\n121\n###", 2);
    let analysis = analyse_snapshot(&tight, SEARCH_BUDGET);
    check_against_brute(&tight, "tight");
    assert!(analysis.is_exact());
}

#[test]
fn no_numbers_on_the_frontier() {
    let snapshot = Snapshot::parse("####\n####", 3);
    let analysis = analyse_snapshot(&snapshot, SEARCH_BUDGET);
    for tile in analysis.tiles.iter().flatten() {
        assert_eq!(*tile, Knowledge::Chance(3.0 / 8.0));
    }
    check_against_brute(&snapshot, "no numbers");
}

#[test]
fn wrong_flag_is_ignored() {
    for seed in 0..50 {
        let mut board = Board::new(BoardConfig::new(9, 9, 10), seed).unwrap();
        board.apply(Action::Reveal(pos(4, 4))).unwrap();
        let before = analyse(board.view());
        let Some(safe) = before.safe_tiles().next() else {
            continue;
        };
        board.apply(Action::ToggleFlag(safe)).unwrap();
        let after = analyse(board.view());
        assert_eq!(after.tile(safe), Some(Knowledge::Safe), "seed {seed}");
        assert_eq!(after, before, "seed {seed}");
        return;
    }
    panic!("no seed gave a proven-safe tile");
}

#[test]
fn finished_and_unstarted_boards() {
    let config = BoardConfig::new(9, 9, 10);
    let board = Board::new(config, 5).unwrap();
    let fresh = analyse(board.view());
    assert_eq!(fresh.safe_tiles().count(), 0);
    assert_eq!(fresh.tile(pos(0, 0)), None);

    // Lose a board, then win one.
    let mut lost = None;
    let mut won = None;
    for seed in 0..200 {
        let mut board = Board::new(config, seed).unwrap();
        while let Some(next) = analyse(board.view()).recommend() {
            board.apply(Action::Reveal(next.pos)).unwrap();
        }
        match board.status() {
            BoardStatus::Lost => lost.get_or_insert(board),
            _ => won.get_or_insert(board),
        };
        if lost.is_some() && won.is_some() {
            break;
        }
    }
    for board in [lost.unwrap(), won.unwrap()] {
        let analysis = analyse(board.view());
        assert!(analysis.tiles.iter().all(Option::is_none));
        assert_eq!(analysis.recommend(), None);
    }
}

#[test]
fn same_view_same_bits() {
    for (label, snapshot) in views_of(BoardConfig::new(9, 9, 10), 0..50) {
        let a = analyse_snapshot(&snapshot, SEARCH_BUDGET);
        let b = analyse_snapshot(&snapshot, SEARCH_BUDGET);
        let bits = |analysis: &Analysis| -> Vec<Option<u64>> {
            analysis
                .tiles
                .iter()
                .map(|tile| match tile {
                    Some(Knowledge::Chance(c)) => Some(c.to_bits()),
                    Some(Knowledge::Safe) => Some(0),
                    Some(Knowledge::Mine) => Some(u64::MAX),
                    None => None,
                })
                .collect()
        };
        assert_eq!(bits(&a), bits(&b), "{label}");
    }
}

/// Proofs checked against the real board: a proven-safe tile never loses,
/// and a proven mine always does.
fn check_proofs(board: &Board, analysis: &Analysis, label: &str) {
    for safe in analysis.safe_tiles() {
        let mut copy = board.clone();
        copy.apply(Action::Reveal(safe)).unwrap();
        assert_ne!(copy.status(), BoardStatus::Lost, "{label}: {safe} not safe");
    }
    for mine in analysis.mines() {
        let mut copy = board.clone();
        copy.apply(Action::Reveal(mine)).unwrap();
        assert_eq!(
            copy.status(),
            BoardStatus::Lost,
            "{label}: {mine} not a mine"
        );
    }
}

#[test]
fn tiny_budget_stays_sound() {
    let config = BoardConfig::new(16, 16, 40);
    let mut inexact = 0;
    for seed in 0..40 {
        let mut board = Board::new(config, seed).unwrap();
        board.apply(Action::Reveal(pos(8, 8))).unwrap();
        while board.status() == BoardStatus::InProgress {
            let snapshot = Snapshot::from_view(board.view()).unwrap();
            let small = analyse_snapshot(&snapshot, 20);
            if !small.is_exact() {
                inexact += 1;
            }
            check_proofs(&board, &small, &format!("seed {seed}"));
            let next = analyse(board.view()).recommend().unwrap();
            board.apply(Action::Reveal(next.pos)).unwrap();
        }
    }
    assert!(inexact > 0, "the tiny budget never ran out");
}

#[test]
fn recommendations() {
    // A proven-safe tile is preferred, and isn't a guess.
    let snapshot = Snapshot::from_layout("#####\n.....\n.....", &[(1, 0), (3, 0)]);
    let next = analyse_snapshot(&snapshot, SEARCH_BUDGET)
        .recommend()
        .unwrap();
    assert_eq!((next.pos, next.guess), (pos(0, 0), false));

    // With nothing proven, the lowest chance: the corner 1's neighbours have
    // a third each, the far tiles a fifth.
    let snapshot = Snapshot::parse("1##\n###\n###", 2);
    let next = analyse_snapshot(&snapshot, SEARCH_BUDGET)
        .recommend()
        .unwrap();
    assert_eq!((next.pos, next.guess), (pos(2, 0), true));

    // Ties go to the first tile in row-major order.
    let snapshot = Snapshot::parse("####\n####", 3);
    let next = analyse_snapshot(&snapshot, SEARCH_BUDGET)
        .recommend()
        .unwrap();
    assert_eq!((next.pos, next.guess), (pos(0, 0), true));
}

#[test]
fn expert_boards_with_a_small_budget_stay_sound() {
    let config = BoardConfig::new(30, 16, 99);
    let mut seeds = GameRng::new(99);
    let (mut analyses, mut inexact) = (0, 0);
    for game in 0..200 {
        let mut board = Board::new(config, seeds.next_u64()).unwrap();
        board.apply(Action::Reveal(pos(15, 8))).unwrap();
        while board.status() == BoardStatus::InProgress {
            let snapshot = Snapshot::from_view(board.view()).unwrap();
            let small = analyse_snapshot(&snapshot, 500);
            analyses += 1;
            if !small.is_exact() {
                inexact += 1;
                check_proofs(&board, &small, &format!("game {game}"));
            }
            // Play on with the budget-limited analysis itself: every proven
            // safe tile, as the agent does, or else its recommended guess.
            let safe: Vec<Pos> = small.safe_tiles().collect();
            if safe.is_empty() {
                board
                    .apply(Action::Reveal(small.recommend().unwrap().pos))
                    .unwrap();
            }
            for pos in safe {
                if board.view().tile(pos) == Some(TileView::Hidden) {
                    board.apply(Action::Reveal(pos)).unwrap();
                }
            }
        }
    }
    // About two thirds run out of budget, so the fallback is well exercised.
    assert!(inexact * 4 > analyses, "{inexact} of {analyses} not exact");
}

#[test]
fn chances_are_pinned() {
    // Bit patterns of a few chances from a fixed view, so a change in the
    // order of operations shows up.
    let (_, snapshot) = views_of(BoardConfig::new(16, 16, 40), 7..8).remove(0);
    let analysis = analyse_snapshot(&snapshot, SEARCH_BUDGET);
    let mut chances: Vec<u64> = Vec::new();
    for tile in &analysis.tiles {
        if let Some(Knowledge::Chance(c)) = tile
            && !chances.contains(&c.to_bits())
        {
            chances.push(c.to_bits());
        }
    }
    chances.truncate(4);
    assert_eq!(chances, PINNED);
}

const PINNED: [u64; 4] = [
    0x3fbf_8f01_c3f8_f01c,
    0x3fbf_8f01_c3f8_f01e,
    0x3fec_0e1f_c780_e1fb,
    0x3fbc_3f8f_01c3_f8f0,
];

mod detonated_mines {
    use mineswept_core::MineHits;

    use super::*;
    use crate::{HintKind, hint};

    #[test]
    fn one_beside_a_detonated_mine() {
        // The 1's only mine is detonated, so its other neighbour is safe.
        let snapshot = Snapshot::from_layout("*.#\n...\n###", &[(0, 0)]);
        let analysis = analyse_snapshot(&snapshot, SEARCH_BUDGET);
        assert!(analysis.is_exact());
        assert_eq!(analysis.tile(pos(0, 0)), None);
        assert_eq!(analysis.tile(pos(2, 0)), Some(Knowledge::Safe));
        for x in 0..3 {
            assert_eq!(analysis.tile(pos(x, 2)), Some(Knowledge::Safe));
        }
        check_against_brute(&snapshot, "1 beside *");
    }

    /// Views of surviving boards played by random reveals, mines included.
    fn surviving_views(
        config: BoardConfig,
        seeds: std::ops::Range<u64>,
    ) -> Vec<(String, Snapshot)> {
        let mut views = Vec::new();
        for seed in seeds {
            let mut board = Board::with_mine_hits(config, seed, MineHits::Survive).unwrap();
            let mut rng = GameRng::new(seed ^ 0xb00b);
            board
                .apply(Action::Reveal(pos(config.width / 2, config.height / 2)))
                .unwrap();
            let mut step = 0;
            while board.status() == BoardStatus::InProgress {
                views.push((
                    format!("seed {seed} step {step}"),
                    Snapshot::from_view(board.view()).unwrap(),
                ));
                let hidden: Vec<Pos> = board
                    .view()
                    .tiles()
                    .filter(|&(_, tile)| tile == TileView::Hidden)
                    .map(|(p, _)| p)
                    .collect();
                let pick = hidden[usize::try_from(rng.below(hidden.len() as u64)).unwrap()];
                board.apply(Action::Reveal(pick)).unwrap();
                step += 1;
            }
        }
        views
    }

    #[test]
    fn matches_brute_force_with_detonated_mines() {
        let mut with_mines = 0;
        for (config, seeds) in [
            (BoardConfig::new(5, 5, 5), 0..300),
            (BoardConfig::new(6, 4, 6), 0..200),
        ] {
            for (label, snapshot) in surviving_views(config, seeds) {
                check_against_brute(&snapshot, &label);
                let analysis = analyse_snapshot(&snapshot, SEARCH_BUDGET);
                for (index, cell) in snapshot.cells.iter().enumerate() {
                    if *cell == crate::constraints::Cell::Mine {
                        assert_eq!(analysis.tiles[index], None, "{label}");
                    }
                }
                if snapshot.cells.contains(&crate::constraints::Cell::Mine) {
                    with_mines += 1;
                }
            }
        }
        assert!(
            with_mines > 300,
            "only {with_mines} views with detonated mines"
        );
    }

    /// Plays surviving 9×9 boards by proven moves and recommended guesses.
    /// Every proof holds, and neither recommendations nor hints point at a
    /// detonated tile.
    #[test]
    fn sound_on_surviving_boards() {
        let config = BoardConfig::new(9, 9, 10);
        let mut hits = 0;
        for seed in 0..1000 {
            let mut board = Board::with_mine_hits(config, seed, MineHits::Survive).unwrap();
            while let Some(next) = analyse(board.view()).recommend() {
                let analysis = analyse(board.view());
                for safe in analysis.safe_tiles() {
                    let mut copy = board.clone();
                    copy.apply(Action::Reveal(safe)).unwrap();
                    assert_eq!(
                        copy.view().mines_hit(),
                        board.view().mines_hit(),
                        "seed {seed}: {safe}"
                    );
                }
                for mine in analysis.mines() {
                    let mut copy = board.clone();
                    copy.apply(Action::Reveal(mine)).unwrap();
                    assert_eq!(
                        copy.view().mines_hit(),
                        board.view().mines_hit() + 1,
                        "seed {seed}: {mine}"
                    );
                }
                assert_ne!(board.view().tile(next.pos), Some(TileView::Detonated));
                if let Some(given) = hint(board.view()) {
                    assert_ne!(board.view().tile(given.pos), Some(TileView::Detonated));
                    if given.kind == HintKind::Safe {
                        let mut copy = board.clone();
                        copy.apply(Action::Reveal(given.pos)).unwrap();
                        assert_eq!(copy.view().mines_hit(), board.view().mines_hit());
                    }
                }
                board.apply(Action::Reveal(next.pos)).unwrap();
            }
            assert_eq!(board.status(), BoardStatus::Won, "seed {seed}");
            hits += board.view().mines_hit();
        }
        assert!(hits > 20, "only {hits} mines hit");
    }
}
