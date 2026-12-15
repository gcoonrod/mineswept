//! Boss board analysis tests: the solver's `boss-board` scenarios, checked
//! against an exhaustive count of every placement of the mines and the boss.

use mineswept_core::{Action, Board, BoardConfig, BoardStatus, GameRng, MineHits, Pos, TileView};

use crate::brute::brute_boss;
use crate::constraints::{Problem, Snapshot};
use crate::{HintKind, Knowledge, SEARCH_BUDGET, analyse, analyse_snapshot, hint};

fn pos(x: u16, y: u16) -> Pos {
    Pos::new(x, y)
}

/// Views of surviving boss boards played by random reveals that never hit
/// the boss, ordinary mines included, until they wait for the mark (that
/// view included).
pub(crate) fn boss_views(
    config: BoardConfig,
    seeds: std::ops::Range<u64>,
) -> Vec<(String, Snapshot)> {
    let mut views = Vec::new();
    for seed in seeds {
        let mut board = Board::with_boss(config, seed, MineHits::Survive).unwrap();
        let mut rng = GameRng::new(seed ^ 0xb055);
        board
            .apply(Action::Reveal(pos(config.width / 2, config.height / 2)))
            .unwrap();
        let mut step = 0;
        loop {
            views.push((
                format!("seed {seed} step {step}"),
                Snapshot::from_view(board.view()).unwrap(),
            ));
            if board.status() != BoardStatus::InProgress {
                break;
            }
            let boss = boss_of(&board);
            let hidden: Vec<Pos> = board
                .view()
                .tiles()
                .filter(|&(p, tile)| tile == TileView::Hidden && Some(p) != boss)
                .map(|(p, _)| p)
                .collect();
            let pick = hidden[usize::try_from(rng.below(hidden.len() as u64)).unwrap()];
            board.apply(Action::Reveal(pick)).unwrap();
            step += 1;
        }
        assert_eq!(board.status(), BoardStatus::AwaitingMark, "seed {seed}");
    }
    views
}

/// The boss mine of a board in progress, found by the board's owner: the
/// only hidden mine whose reveal loses a board that survives mine hits.
fn boss_of(board: &Board) -> Option<Pos> {
    board.view().tiles().map(|(p, _)| p).find(|&p| {
        let mut copy = board.clone();
        board.mine_at(p) == Some(true)
            && board.view().tile(p) == Some(TileView::Hidden)
            && copy.apply(Action::Reveal(p)).is_ok()
            && copy.status() == BoardStatus::Lost
    })
}

#[allow(clippy::cast_precision_loss)]
fn check_boss_against_brute(snapshot: &Snapshot, label: &str) {
    let analysis = analyse_snapshot(snapshot, SEARCH_BUDGET);
    let (mine_layouts, boss_layouts, layouts) = brute_boss(snapshot);
    assert!(layouts > 0, "{label}: no consistent layout");
    assert!(analysis.is_exact(), "{label}: not exact");
    let problem = Problem::new(snapshot);
    let mut boss_total = 0.0;
    for (var, &cell) in problem.covered.iter().enumerate() {
        let got = analysis.tiles[cell].expect("covered tiles have a result");
        let mines = mine_layouts[var];
        let expected = if mines == 0 {
            Knowledge::Safe
        } else if mines == layouts {
            Knowledge::Mine
        } else {
            let share = mines as f64 / layouts as f64;
            let Knowledge::Chance(chance) = got else {
                panic!("{label}: tile {cell}: got {got:?}, expected chance {share}");
            };
            assert!(
                (chance - share).abs() < 1e-9,
                "{label}: tile {cell}: chance {chance}, expected {share}"
            );
            Knowledge::Chance(chance)
        };
        assert_eq!(got, expected, "{label}: tile {cell}");

        let boss = analysis.boss[cell].expect("covered tiles have a boss chance");
        let share = boss_layouts[var] as f64 / layouts as f64;
        assert!(
            (boss - share).abs() < 1e-9,
            "{label}: tile {cell}: boss chance {boss}, expected {share}"
        );
        if boss_layouts[var] == 0 {
            assert_eq!(boss.to_bits(), 0.0_f64.to_bits(), "{label}: tile {cell}");
        }
        let proven = boss_layouts[var] == layouts;
        assert_eq!(
            analysis.proven_boss == Some(cell),
            proven,
            "{label}: tile {cell}"
        );
        boss_total += boss;
    }
    assert!(
        (boss_total - 1.0).abs() < 1e-9,
        "{label}: boss chances add up to {boss_total}"
    );
}

#[test]
fn boss_layouts_match_exhaustive_counting() {
    let mut with_mines = 0;
    let mut waiting = 0;
    for (config, seeds) in [
        (BoardConfig::new(5, 5, 5), 0..100),
        (BoardConfig::new(6, 4, 6), 0..60),
        (BoardConfig::new(4, 4, 3), 0..200),
    ] {
        for (label, snapshot) in boss_views(config, seeds) {
            check_boss_against_brute(&snapshot, &format!("{config:?} {label}"));
            if snapshot.cells.contains(&crate::constraints::Cell::Mine) {
                with_mines += 1;
            }
            let covered = snapshot
                .cells
                .iter()
                .filter(|&&c| c == crate::constraints::Cell::Covered)
                .count();
            let detonated = snapshot
                .cells
                .iter()
                .filter(|&&c| c == crate::constraints::Cell::Mine)
                .count();
            if covered + detonated == snapshot.mines as usize {
                waiting += 1;
            }
        }
    }
    assert!(
        with_mines > 100,
        "only {with_mines} views with detonated mines"
    );
    assert_eq!(waiting, 360, "one view waiting for the mark per board");
}

#[test]
fn a_number_too_big_for_its_covered_neighbours() {
    // The 3s each touch two covered tiles: both are mines, one the boss.
    let mut snapshot = Snapshot::parse("#30\n#30", 2);
    snapshot.boss = true;
    let analysis = analyse_snapshot(&snapshot, SEARCH_BUDGET);
    assert!(analysis.is_exact());
    for cell in [0, 3] {
        assert_eq!(analysis.tiles[cell], Some(Knowledge::Mine));
        assert_eq!(analysis.boss[cell], Some(0.5));
    }
    assert_eq!(analysis.proven_boss, None);
}

#[test]
fn a_proven_boss() {
    // 2s beside one covered tile, with one mine: it is the boss.
    let mut snapshot = Snapshot::parse("#2\n22", 1);
    snapshot.boss = true;
    let analysis = analyse_snapshot(&snapshot, SEARCH_BUDGET);
    assert_eq!(analysis.tiles[0], Some(Knowledge::Mine));
    assert_eq!(analysis.boss[0], Some(1.0));
    assert_eq!(analysis.proven_boss, Some(0));
}

#[test]
fn proven_safe_is_never_the_boss() {
    for (label, snapshot) in boss_views(BoardConfig::new(9, 9, 10), 0..100) {
        let analysis = analyse_snapshot(&snapshot, SEARCH_BUDGET);
        for (index, tile) in analysis.tiles.iter().enumerate() {
            if *tile == Some(Knowledge::Safe) {
                assert_eq!(analysis.boss[index], Some(0.0), "{label}: {index}");
            }
        }
    }
}

#[test]
fn boss_chances_add_up() {
    let mut checked = 0;
    for (label, snapshot) in boss_views(BoardConfig::new(16, 16, 40), 0..20) {
        let analysis = analyse_snapshot(&snapshot, SEARCH_BUDGET);
        if !analysis.is_exact() {
            continue;
        }
        let total: f64 = analysis.boss.iter().flatten().sum();
        assert!((total - 1.0).abs() < 1e-9, "{label}: {total}");
        checked += 1;
    }
    assert!(checked > 100, "only {checked} exact views");
}

#[test]
fn ordinary_board() {
    let mut board = Board::new(BoardConfig::new(9, 9, 10), 4).unwrap();
    board.apply(Action::Reveal(pos(4, 4))).unwrap();
    let analysis = analyse(board.view());
    assert_eq!(analysis.boss, []);
    assert_eq!(analysis.boss(), None);
    for (p, _) in board.view().tiles() {
        assert_eq!(analysis.boss_chance(p), None);
    }
}

#[test]
fn proven_mark_when_cleared() {
    // Every findable boss is proven once the board waits for the mark.
    for seed in 0..200 {
        let config = BoardConfig::new(16, 16, 40);
        let mut board = Board::with_boss(config, seed, MineHits::Survive).unwrap();
        board.apply(Action::Reveal(pos(8, 8))).unwrap();
        let tiles: Vec<Pos> = board.view().tiles().map(|(p, _)| p).collect();
        for p in tiles {
            if board.view().tile(p) == Some(TileView::Hidden) && board.mine_at(p) == Some(false) {
                board.apply(Action::Reveal(p)).unwrap();
            }
        }
        assert_eq!(board.status(), BoardStatus::AwaitingMark);
        let analysis = analyse(board.view());
        assert!(analysis.is_exact(), "seed {seed}");
        assert_eq!(analysis.status(), BoardStatus::AwaitingMark);
        let boss = analysis.boss().expect("a findable boss is proven");
        let next = analysis.recommend().expect("a mark to recommend");
        assert_eq!(
            (next.pos, next.mark, next.guess),
            (boss, true, false),
            "seed {seed}"
        );
        assert_eq!(
            hint(board.view()),
            None,
            "seed {seed}: no hint while waiting"
        );
        let mut marked = board.clone();
        marked.apply(Action::MarkBoss(boss)).unwrap();
        assert_eq!(marked.status(), BoardStatus::Won, "seed {seed}");
    }
}

/// Plays boss boards by hints alone: no safe hint is a mine or the boss, and
/// a board that survives to the mark wins on the recommended mark.
#[test]
fn following_hints() {
    let config = BoardConfig::new(9, 9, 10);
    let mut won = 0;
    for seed in 0..300 {
        let mut board = Board::with_boss(config, seed, MineHits::Survive).unwrap();
        while board.status() == BoardStatus::InProgress || board.status() == BoardStatus::NotStarted
        {
            let given = hint(board.view()).expect("a hint in progress");
            let next = analyse(board.view())
                .recommend()
                .expect("a move in progress");
            assert!(!next.mark, "seed {seed}");
            if given.kind == HintKind::Safe {
                assert_ne!(
                    board.mine_at(given.pos),
                    Some(true),
                    "seed {seed}: {}",
                    given.pos
                );
            }
            board.apply(Action::Reveal(given.pos)).unwrap();
        }
        if board.status() == BoardStatus::AwaitingMark {
            let next = analyse(board.view()).recommend().unwrap();
            assert!(next.mark, "seed {seed}");
            board.apply(Action::MarkBoss(next.pos)).unwrap();
            if board.status() == BoardStatus::Won {
                won += 1;
            }
        }
    }
    assert!(won > 200, "only {won} of 300 won");
}

#[test]
fn ordinary_recommendations_never_mark() {
    let mut board = Board::new(BoardConfig::new(9, 9, 10), 4).unwrap();
    while let Some(next) = analyse(board.view()).recommend() {
        assert!(!next.mark);
        board.apply(Action::Reveal(next.pos)).unwrap();
    }
}

#[test]
fn oversized_boss_view() {
    let mut views = boss_views(BoardConfig::new(16, 16, 40), 0..3);
    let (label, snapshot) = views.swap_remove(1);
    let analysis = analyse_snapshot(&snapshot, 5);
    assert!(!analysis.is_exact(), "{label}");
    assert_eq!(analysis.proven_boss, None);
    for tile in analysis.tiles.iter().flatten() {
        assert!(matches!(tile, Knowledge::Chance(_)), "{label}: {tile:?}");
    }
    assert!(analysis.boss.iter().flatten().all(|&b| b > 0.0 && b < 1.0));
}

#[test]
fn repeat_boss_analysis() {
    for (label, snapshot) in boss_views(BoardConfig::new(16, 16, 40), 0..5) {
        let first = analyse_snapshot(&snapshot, SEARCH_BUDGET);
        let second = analyse_snapshot(&snapshot, SEARCH_BUDGET);
        let bits = |a: &crate::Analysis| {
            a.boss
                .iter()
                .map(|b| b.map(f64::to_bits))
                .collect::<Vec<_>>()
        };
        assert_eq!(first, second, "{label}");
        assert_eq!(bits(&first), bits(&second), "{label}");
    }
}
