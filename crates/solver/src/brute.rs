//! A reference for tests: counts every placement of the board's mines among
//! the covered tiles and keeps those consistent with the numbers.

use crate::constraints::{Problem, Snapshot};

/// For each covered tile (variable), how many consistent layouts put a mine
/// on it, and the number of consistent layouts.
pub(crate) fn brute(snapshot: &Snapshot) -> (Vec<u64>, u64) {
    let problem = Problem::new(snapshot);
    let vars = problem.covered.len();
    let mines = problem.mines as usize;
    let mut mine_layouts = vec![0_u64; vars];
    let mut layouts = 0_u64;
    if mines > vars {
        return (mine_layouts, 0);
    }
    // Combinations of `mines` variables, in lexicographic order.
    let mut chosen: Vec<usize> = (0..mines).collect();
    let mut is_mine = vec![false; vars];
    loop {
        is_mine.fill(false);
        for &var in &chosen {
            is_mine[var] = true;
        }
        let consistent = problem.constraints.iter().all(|constraint| {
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
    (mine_layouts, layouts)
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
}
