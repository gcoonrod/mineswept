//! The timing spike for the boss analysis (boss-board, task 3.1): the naive
//! method, one whole ordinary analysis per class of candidate boss tiles,
//! timed on boss boards. It only measures cost; its results aren't combined.

use std::time::{Duration, Instant};

use mineswept_core::{Action, Board, BoardConfig, MineHits, Pos, TileView};

use crate::analyse_snapshot;
use crate::constraints::{Cell, Snapshot};

/// The classes of candidate boss tiles: covered tiles grouped by the numbers
/// they touch; the tiles touching none form one class.
pub(crate) fn classes(snapshot: &Snapshot) -> Vec<Vec<usize>> {
    let mut keyed: Vec<(Vec<usize>, usize)> = (0..snapshot.cells.len())
        .filter(|&index| snapshot.cells[index] == Cell::Covered)
        .map(|index| {
            let numbers: Vec<usize> = snapshot
                .neighbours(index)
                .filter(|&n| matches!(snapshot.cells[n], Cell::Number(_)))
                .collect();
            (numbers, index)
        })
        .collect();
    keyed.sort();
    let mut classes: Vec<Vec<usize>> = Vec::new();
    let mut last: Option<&Vec<usize>> = None;
    for (numbers, index) in &keyed {
        if last == Some(numbers) {
            classes.last_mut().expect("a class is open").push(*index);
        } else {
            classes.push(vec![*index]);
            last = Some(numbers);
        }
    }
    classes
}

/// The naive boss analysis: an ordinary analysis per class, with the class's
/// first tile supposed to be the boss. Returns how many cases it analysed.
pub(crate) fn naive(snapshot: &Snapshot) -> usize {
    let classes = classes(snapshot);
    for class in &classes {
        let mut supposed = snapshot.clone();
        supposed.cells[class[0]] = Cell::Boss;
        std::hint::black_box(analyse_snapshot(&supposed, crate::SEARCH_BUDGET));
    }
    classes.len()
}

/// A boss board with `config` and `seed`, with `share` of its safe tiles
/// revealed in a fixed order from the middle.
fn at_stage(config: BoardConfig, seed: u64, share: f64) -> Board {
    let mut board = Board::with_boss(config, seed, MineHits::Survive).unwrap();
    let middle = Pos::new(config.width / 2, config.height / 2);
    board.apply(Action::Reveal(middle)).unwrap();
    let safe = config.tile_count() - config.mines;
    let target = (f64::from(safe) * share).round();
    let mut order: Vec<Pos> = (0..config.height)
        .flat_map(|y| (0..config.width).map(move |x| Pos::new(x, y)))
        .collect();
    let distance = |pos: &Pos| pos.x.abs_diff(middle.x).max(pos.y.abs_diff(middle.y));
    order.sort_by_key(distance);
    for pos in order {
        let revealed = board
            .view()
            .tiles()
            .filter(|(_, tile)| matches!(tile, TileView::Revealed(_)))
            .count();
        if f64::from(u32::try_from(revealed).unwrap()) >= target {
            break;
        }
        if board.mine_at(pos) == Some(false) && board.view().tile(pos) == Some(TileView::Hidden) {
            board.apply(Action::Reveal(pos)).unwrap();
        }
    }
    board
}

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

/// Times the naive analysis and one ordinary analysis on boss boards. Run
/// with `cargo test --release -p mineswept-solver boss_spike -- --ignored
/// --nocapture`.
#[test]
#[ignore = "timing spike: run in release"]
fn boss_spike() {
    for config in [BoardConfig::new(16, 16, 40), BoardConfig::new(30, 16, 99)] {
        for (stage, share) in [("first", 0.0), ("mid", 0.5), ("late", 0.9)] {
            let mut naive_times = Vec::new();
            let mut plain_times = Vec::new();
            let mut boss_times = Vec::new();
            let mut cases = Vec::new();
            for seed in 0..20 {
                let board = at_stage(config, seed, share);
                // The naive analysis and the ordinary timing read the board as
                // an ordinary one.
                let snapshot = Snapshot {
                    boss: false,
                    ..Snapshot::from_view(board.view()).unwrap()
                };
                let start = Instant::now();
                cases.push(naive(&snapshot));
                naive_times.push(start.elapsed());
                let start = Instant::now();
                std::hint::black_box(analyse_snapshot(&snapshot, crate::SEARCH_BUDGET));
                plain_times.push(start.elapsed());
                let boss = Snapshot {
                    boss: true,
                    ..snapshot.clone()
                };
                let start = Instant::now();
                let analysis = std::hint::black_box(analyse_snapshot(&boss, crate::SEARCH_BUDGET));
                boss_times.push(start.elapsed());
                assert!(analysis.is_exact());
            }
            cases.sort_unstable();
            println!(
                "{}x{}x{} {stage:>5}: naive median {:?} max {:?}, boss median {:?} max {:?}, ordinary median {:?}, cases median {} max {}",
                config.width,
                config.height,
                config.mines,
                median(naive_times.clone()),
                naive_times.iter().max().unwrap(),
                median(boss_times.clone()),
                boss_times.iter().max().unwrap(),
                median(plain_times),
                cases[cases.len() / 2],
                cases[cases.len() - 1],
            );
        }
    }
}
