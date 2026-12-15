//! A reference for tests: counts every placement of the board's mines among
//! the covered tiles and keeps those consistent with the numbers.

use crate::constraints::{Cell, Problem, Snapshot};

/// For each covered tile (variable), how many consistent layouts put a mine
/// on it, and the number of consistent layouts.
///
/// Detonated mines are handled independently of the solver's own reduction:
/// they are counted as covered tiles, and only layouts with a mine on each
/// of them are kept.
pub(crate) fn brute(snapshot: &Snapshot) -> (Vec<u64>, u64) {
    let known: Vec<usize> = (0..snapshot.cells.len())
        .filter(|&i| snapshot.cells[i] == Cell::Mine)
        .collect();
    let mut open = snapshot.clone();
    for &index in &known {
        open.cells[index] = Cell::Covered;
    }
    let problem = Problem::new(&open);
    let known_vars: Vec<usize> = known
        .iter()
        .map(|i| problem.covered.binary_search(i).expect("covered"))
        .collect();
    let vars = problem.covered.len();
    let mines = problem.mines as usize;
    let mut mine_layouts = vec![0_u64; vars];
    let mut layouts = 0_u64;
    if mines <= vars {
        // Combinations of `mines` variables, in lexicographic order.
        let mut chosen: Vec<usize> = (0..mines).collect();
        let mut is_mine = vec![false; vars];
        loop {
            is_mine.fill(false);
            for &var in &chosen {
                is_mine[var] = true;
            }
            let consistent = known_vars.iter().all(|&v| is_mine[v])
                && problem.constraints.iter().all(|constraint| {
                    let count = constraint.vars.iter().filter(|&&v| is_mine[v]).count();
                    count == constraint.mines as usize
                });
            if consistent {
                layouts += 1;
                for &var in &chosen {
                    mine_layouts[var] += 1;
                }
            }
            // Next combination.
            let Some(i) = (0..mines).rev().find(|&i| chosen[i] < vars - mines + i) else {
                break;
            };
            chosen[i] += 1;
            for j in i + 1..mines {
                chosen[j] = chosen[j - 1] + 1;
            }
        }
    }
    // Back to the solver's variables: covered tiles, without detonated ones.
    let counts = problem
        .covered
        .iter()
        .zip(mine_layouts)
        .filter(|(index, _)| !known.contains(index))
        .map(|(_, count)| count)
        .collect();
    (counts, layouts)
}

/// The boss board reference: for each covered tile, how many consistent
/// layouts put a mine on it and how many make it the boss, and the number of
/// consistent layouts. A layout is a placement of the board's mines and a
/// choice of one of them as the boss, which counts 2 in the numbers. As in
/// [`brute`], detonated mines are covered tiles that must hold a mine, and
/// are never the boss (revealing the boss ends the board).
pub(crate) fn brute_boss(snapshot: &Snapshot) -> (Vec<u64>, Vec<u64>, u64) {
    let cells = &snapshot.cells;
    let covered: Vec<usize> = (0..cells.len())
        .filter(|&i| matches!(cells[i], Cell::Covered | Cell::Mine))
        .collect();
    let numbers: Vec<(usize, u32)> = (0..cells.len())
        .filter_map(|i| match cells[i] {
            Cell::Number(n) => Some((i, u32::from(n))),
            _ => None,
        })
        .collect();
    let vars = covered.len();
    let mines = snapshot.mines as usize;
    let mut mine_layouts = vec![0_u64; vars];
    let mut boss_layouts = vec![0_u64; vars];
    let mut layouts = 0_u64;
    if mines >= 1 && mines <= vars {
        let mut chosen: Vec<usize> = (0..mines).collect();
        let mut weight = vec![0_u32; cells.len()];
        loop {
            let detonated_ok = covered
                .iter()
                .enumerate()
                .all(|(var, &i)| cells[i] != Cell::Mine || chosen.contains(&var));
            if detonated_ok {
                for &boss in &chosen {
                    if cells[covered[boss]] == Cell::Mine {
                        continue;
                    }
                    weight.fill(0);
                    for &var in &chosen {
                        weight[covered[var]] = if var == boss { 2 } else { 1 };
                    }
                    let consistent = numbers.iter().all(|&(index, number)| {
                        snapshot.neighbours(index).map(|n| weight[n]).sum::<u32>() == number
                    });
                    if consistent {
                        layouts += 1;
                        boss_layouts[boss] += 1;
                        for &var in &chosen {
                            mine_layouts[var] += 1;
                        }
                    }
                }
            }
            let Some(i) = (0..mines).rev().find(|&i| chosen[i] < vars - mines + i) else {
                break;
            };
            chosen[i] += 1;
            for j in i + 1..mines {
                chosen[j] = chosen[j - 1] + 1;
            }
        }
    }
    // Back to the solver's variables: covered tiles, without detonated ones.
    let keep = |(var, count): (usize, u64)| (cells[covered[var]] == Cell::Covered).then_some(count);
    (
        mine_layouts
            .into_iter()
            .enumerate()
            .filter_map(keep)
            .collect(),
        boss_layouts
            .into_iter()
            .enumerate()
            .filter_map(keep)
            .collect(),
        layouts,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_a_corner_one() {
        // A 1 in the corner of a 3×3: one mine among its three covered
        // neighbours, none among the five other tiles.
        let snapshot = Snapshot::parse("1##\n###\n###", 1);
        let (mine_layouts, layouts) = brute(&snapshot);
        assert_eq!(layouts, 3);
        assert_eq!(mine_layouts, [1, 0, 1, 1, 0, 0, 0, 0]);
    }

    #[test]
    fn two_mines_corner_one() {
        // With two mines: one beside the 1 (3 ways) and one among the five
        // others (5 ways).
        let snapshot = Snapshot::parse("1##\n###\n###", 2);
        let (mine_layouts, layouts) = brute(&snapshot);
        assert_eq!(layouts, 15);
        assert_eq!(mine_layouts, [5, 3, 5, 5, 3, 3, 3, 3]);
    }

    #[test]
    fn boss_counts_a_corner_two() {
        // A 2 in the corner of a 3×3 with one mine: the boss alone, beside
        // it (3 ways), and the boss is that mine.
        let snapshot = Snapshot::parse("2##\n###\n###", 1);
        let (mine_layouts, boss_layouts, layouts) = brute_boss(&snapshot);
        assert_eq!(layouts, 3);
        assert_eq!(mine_layouts, [1, 0, 1, 1, 0, 0, 0, 0]);
        assert_eq!(boss_layouts, mine_layouts);
    }

    #[test]
    fn boss_counts_a_corner_one() {
        // A 1 in the corner with two mines: an ordinary mine beside it (3
        // ways) and the boss among the five tiles away from it (5 ways).
        let snapshot = Snapshot::parse("1##\n###\n###", 2);
        let (mine_layouts, boss_layouts, layouts) = brute_boss(&snapshot);
        assert_eq!(layouts, 15);
        assert_eq!(mine_layouts, [5, 3, 5, 5, 3, 3, 3, 3]);
        assert_eq!(boss_layouts, [0, 3, 0, 0, 3, 3, 3, 3]);
    }
}
