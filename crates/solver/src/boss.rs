//! The boss analysis: what a view of a boss board implies, when one of the
//! board's mines is the boss and counts 2 in the numbers around it.
//!
//! A layout is the board's mines and which of them is the boss. The solver
//! supposes the boss is on each covered tile in turn: under that
//! supposition its neighbours' numbers drop by 2 and the rest is an ordinary
//! problem. Tiles in the same class (touching exactly the same numbers) are
//! interchangeable as the boss, so one search covers a class, and the
//! supposition only changes the boss's own group: every other group's
//! search is shared.
//!
//! Each group's layouts are then split in two, those with the boss among its
//! tiles and those without, both on the group's own scale ([`Solved::largest`]).
//! The board is combined as in [`crate::combine::exact`], carrying the pair
//! through: a layout has exactly one boss, in one group or the interior.
//!
//! Proofs come from booleans, never from floating point.

use crate::combine::{binomial_weights, chance, convolve, convolve_bool};
use crate::constraints::Problem;
use crate::search::{Group, Solved, groups, solve};
use crate::{Knowledge, float};

/// The boss analysis of one view, by solver variable.
pub(crate) struct BossKnowledge {
    /// Mine knowledge, as for an ordinary board.
    pub mines: Vec<Knowledge>,
    /// Each variable's share of the layouts that make it the boss.
    pub boss: Vec<f64>,
    /// The variable every consistent layout makes the boss, if there is one.
    pub proven: Option<usize>,
}

/// One group's layouts, split by whether the boss is among its tiles. Both
/// halves are on one scale. Every `[k]` counts all the group's mines, the
/// boss included.
struct Split {
    classes: Vec<Vec<usize>>,
    /// Without the boss: the group's ordinary layouts.
    none: Half,
    /// With the boss on one of the group's tiles.
    boss: Half,
    /// `[k][class]`: one tile's weight of layouts making it the boss.
    boss_weight: Vec<Vec<f64>>,
    /// `[k][class]`: whether a layout makes a tile of the class the boss.
    can_boss: Vec<Vec<bool>>,
    /// `[k][class]`: whether a layout has a tile of the class not the boss.
    can_other: Vec<Vec<bool>>,
}

/// Layouts by mine count `k`, as in [`Solved`].
struct Half {
    counts: Vec<f64>,
    exists: Vec<bool>,
    mine_weight: Vec<Vec<f64>>,
    can_mine: Vec<Vec<bool>>,
    can_safe: Vec<Vec<bool>>,
}

impl Half {
    fn empty(ks: usize, classes: usize) -> Self {
        Self {
            counts: vec![0.0; ks],
            exists: vec![false; ks],
            mine_weight: vec![vec![0.0; classes]; ks],
            can_mine: vec![vec![false; classes]; ks],
            can_safe: vec![vec![false; classes]; ks],
        }
    }

    fn scale(&mut self, by: f64) {
        for count in &mut self.counts {
            *count *= by;
        }
        for row in &mut self.mine_weight {
            for weight in row {
                *weight *= by;
            }
        }
    }

    fn largest(&self) -> f64 {
        self.counts.iter().copied().fold(0.0, f64::max)
    }
}

/// Polynomials over a number of mines, without and with the boss among them.
#[derive(Clone)]
struct Pair {
    none: Vec<f64>,
    boss: Vec<f64>,
    none_ok: Vec<bool>,
    boss_ok: Vec<bool>,
}

impl Pair {
    /// Divides both halves by the largest value of either.
    fn normalised(mut self) -> Self {
        let largest = self
            .none
            .iter()
            .chain(&self.boss)
            .copied()
            .fold(0.0, f64::max);
        if largest > 0.0 {
            for value in self.none.iter_mut().chain(self.boss.iter_mut()) {
                *value /= largest;
            }
        }
        self
    }
}

/// The boss analysis, or `None` when the budget ran out or the view has no
/// consistent layout; the caller then estimates.
pub(crate) fn analyse(problem: &Problem, budget: u64) -> Option<BossKnowledge> {
    let groups = groups(problem);
    let mut remaining = budget;

    // Every group without the boss, smallest first, as the ordinary search.
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by_key(|&index| (groups[index].tiles(), index));
    let mut plain: Vec<Option<Solved>> = vec![None; groups.len()];
    for &index in &order {
        plain[index] = Some(solve(problem, &groups[index], &mut remaining)?);
    }
    // Then each group with the boss on each of its classes.
    let mut working = problem.clone();
    let mut splits: Vec<Option<Split>> = (0..groups.len()).map(|_| None).collect();
    for &index in &order {
        let solved = plain[index].take().expect("solved above");
        splits[index] = Some(split(
            &mut working,
            &groups[index],
            &solved,
            &mut remaining,
        )?);
    }
    let splits: Vec<Split> = splits
        .into_iter()
        .map(|s| s.expect("every group"))
        .collect();
    combine(problem, &splits)
}

/// The layouts of `group` without and with the boss on one of its tiles.
fn split(working: &mut Problem, group: &Group, plain: &Solved, budget: &mut u64) -> Option<Split> {
    let classes = group.classes.len();
    let ks = group.tiles() + 1;
    let mut none = Half {
        counts: plain.counts.clone(),
        exists: plain.exists.clone(),
        mine_weight: plain.mine_weight.clone(),
        can_mine: plain.can_mine.clone(),
        can_safe: plain.can_safe.clone(),
    };
    none.scale(plain.largest);
    let mut boss = Half::empty(ks, classes);
    let mut boss_weight = vec![vec![0.0; classes]; ks];
    let mut can_boss = vec![vec![false; classes]; ks];
    let mut can_other = vec![vec![false; classes]; ks];

    for (class, tiles) in group.classes.iter().enumerate() {
        let Some((solved, map)) = suppose(working, group, class, budget)? else {
            continue;
        };
        let size = float(tiles.len());
        for k in 0..solved.counts.len() {
            if !solved.exists[k] {
                continue;
            }
            // The boss is one more mine.
            let kk = k + 1;
            let count = solved.counts[k] * solved.largest;
            boss.counts[kk] += count * size;
            boss.exists[kk] = true;
            boss_weight[kk][class] += count;
            can_boss[kk][class] = true;
            for other in 0..classes {
                let mapped = map[other];
                if other == class {
                    // A tile of the boss's class: the boss in one of `size`
                    // choices, otherwise like the class's other tiles.
                    let rest = mapped.map_or(0.0, |c| {
                        solved.mine_weight[k][c] * solved.largest * (size - 1.0)
                    });
                    boss.mine_weight[kk][class] += count + rest;
                    boss.can_mine[kk][class] = true;
                    if let Some(c) = mapped {
                        boss.can_safe[kk][class] |= solved.can_safe[k][c];
                        can_other[kk][class] = true;
                    }
                } else {
                    let c = mapped.expect("other classes are kept");
                    boss.mine_weight[kk][other] += solved.mine_weight[k][c] * solved.largest * size;
                    boss.can_mine[kk][other] |= solved.can_mine[k][c];
                    boss.can_safe[kk][other] |= solved.can_safe[k][c];
                    can_other[kk][other] = true;
                }
            }
        }
    }

    // One scale for both halves.
    let largest = none.largest().max(boss.largest());
    if largest > 0.0 {
        none.scale(1.0 / largest);
        boss.scale(1.0 / largest);
        for row in &mut boss_weight {
            for weight in row {
                *weight /= largest;
            }
        }
    }
    Some(Split {
        classes: group.classes.clone(),
        none,
        boss,
        boss_weight,
        can_boss,
        can_other,
    })
}

/// The group's layouts when the first tile of `class` is the boss: that tile
/// leaves the group, and each of its numbers needs 2 fewer mines. `working`
/// is a copy of the problem whose mine counts are changed for the search and
/// restored after it. Returns `None` when the budget ran out, `Some(None)`
/// when no layout fits, and otherwise the solved group and, for each original
/// class, its index in the solved group (`None` for the boss's class when the
/// boss was its only tile).
#[allow(clippy::option_option)]
fn suppose(
    working: &mut Problem,
    group: &Group,
    class: usize,
    budget: &mut u64,
) -> Option<Option<(Solved, Vec<Option<usize>>)>> {
    let boss = group.classes[class][0];
    let touched = working.var_constraints[boss].clone();
    // Numbers beside the boss: 2 fewer mines among their other tiles.
    let mut fits = true;
    let mut emptied = Vec::new();
    let mut lowered = Vec::new();
    for &constraint in &touched {
        let rule = &working.constraints[constraint];
        match rule.mines.checked_sub(2) {
            Some(left) if rule.vars.len() > 1 => {
                working.constraints[constraint].mines = left;
                lowered.push(constraint);
            }
            Some(0) => emptied.push(constraint),
            _ => fits = false,
        }
    }
    let mut map = Vec::with_capacity(group.classes.len());
    let mut classes = Vec::with_capacity(group.classes.len());
    for tiles in &group.classes {
        let kept: Vec<usize> = tiles.iter().copied().filter(|&var| var != boss).collect();
        if kept.is_empty() {
            map.push(None);
        } else {
            map.push(Some(classes.len()));
            classes.push(kept);
        }
    }
    let constraints: Vec<usize> = group
        .constraints
        .iter()
        .copied()
        .filter(|c| !emptied.contains(c))
        .collect();
    let result = if !fits {
        Some(None)
    } else if classes.is_empty() {
        // The boss was the group's only tile, and fits every number.
        Some(Some((
            Solved {
                group: Group {
                    classes: Vec::new(),
                    constraints: Vec::new(),
                },
                counts: vec![1.0],
                exists: vec![true],
                mine_weight: vec![Vec::new()],
                can_mine: vec![Vec::new()],
                can_safe: vec![Vec::new()],
                largest: 1.0,
            },
            map,
        )))
    } else {
        let reduced = Group {
            classes,
            constraints,
        };
        solve(working, &reduced, budget)
            .map(|solved| solved.exists.iter().any(|&e| e).then_some((solved, map)))
    };
    for constraint in lowered {
        working.constraints[constraint].mines += 2;
    }
    result
}

/// Combines the groups and the interior through the board's mine count, as
/// [`crate::combine::exact`] does, with a layout's single boss in one group
/// or in the interior.
#[allow(clippy::too_many_lines)]
fn combine(problem: &Problem, splits: &[Split]) -> Option<BossKnowledge> {
    let mines = problem.mines as usize;
    let interior = problem.interior.len();
    let frontier: usize = splits.iter().map(|s| s.none.counts.len() - 1).sum();
    if mines == 0 {
        return None;
    }

    // The interior for each total `s` of frontier mines: `r = mines - s`
    // mines among its tiles, without the boss or with it among them.
    let low = mines.saturating_sub(frontier);
    let high = interior.min(mines);
    if low > high {
        return None;
    }
    let binomials = binomial_weights(interior, low, high);
    let mut rest = Pair {
        none: vec![0.0; frontier + 1],
        boss: vec![0.0; frontier + 1],
        none_ok: vec![false; frontier + 1],
        boss_ok: vec![false; frontier + 1],
    };
    for s in 0..=frontier {
        if let Some(r) = mines.checked_sub(s)
            && (low..=high).contains(&r)
        {
            let ways = binomials[r - low];
            rest.none[s] = ways;
            rest.none_ok[s] = true;
            rest.boss[s] = ways * float(r);
            rest.boss_ok[s] = r >= 1;
        }
    }

    // prefix[i]: the groups before i, by their mines. suffix[i](s): the
    // groups from i and the interior, given `s` mines already placed.
    let mut prefix = vec![Pair {
        none: vec![1.0],
        boss: vec![0.0],
        none_ok: vec![true],
        boss_ok: vec![false],
    }];
    for split in splits {
        let before = prefix.last().expect("starts with one entry").clone();
        let boss = add(
            &convolve(&before.none, &split.boss.counts),
            &convolve(&before.boss, &split.none.counts),
        );
        let boss_ok = or(
            &convolve_bool(&before.none_ok, &split.boss.exists),
            &convolve_bool(&before.boss_ok, &split.none.exists),
        );
        prefix.push(
            Pair {
                none: convolve(&before.none, &split.none.counts),
                boss,
                none_ok: convolve_bool(&before.none_ok, &split.none.exists),
                boss_ok,
            }
            .normalised(),
        );
    }
    let mut suffix = vec![rest];
    for split in splits.iter().rev() {
        let after = suffix.last().expect("starts with one entry");
        let mut out = Pair {
            none: vec![0.0; frontier + 1],
            boss: vec![0.0; frontier + 1],
            none_ok: vec![false; frontier + 1],
            boss_ok: vec![false; frontier + 1],
        };
        for s in 0..=frontier {
            for k in 0..split.none.counts.len() {
                if s + k > frontier {
                    break;
                }
                let (n, b) = (split.none.counts[k], split.boss.counts[k]);
                out.none[s] += n * after.none[s + k];
                out.boss[s] += n * after.boss[s + k] + b * after.none[s + k];
                out.none_ok[s] |= split.none.exists[k] && after.none_ok[s + k];
                out.boss_ok[s] |= (split.none.exists[k] && after.boss_ok[s + k])
                    || (split.boss.exists[k] && after.none_ok[s + k]);
            }
        }
        suffix.push(out.normalised());
    }
    suffix.reverse();

    let vars = problem.covered.len();
    let mut knowledge = vec![Knowledge::Chance(0.0); vars];
    let mut boss = vec![0.0; vars];
    let mut can_be_boss = vec![false; vars];
    let mut can_be_other = vec![false; vars];

    for (index, split) in splits.iter().enumerate() {
        let before = &prefix[index];
        let after = &suffix[index + 1];
        let ks = split.none.counts.len();
        // The weight of everything else for each `k` of this group: with the
        // boss elsewhere (`none`), or with it here (`boss`).
        let mut none = vec![0.0; ks];
        let mut none_ok = vec![false; ks];
        let mut here = vec![0.0; ks];
        let mut here_ok = vec![false; ks];
        for k in 0..ks {
            for s in 0..before.none.len() {
                if s + k > frontier {
                    break;
                }
                none[k] += before.none[s] * after.boss[s + k] + before.boss[s] * after.none[s + k];
                none_ok[k] |= (before.none_ok[s] && after.boss_ok[s + k])
                    || (before.boss_ok[s] && after.none_ok[s + k]);
                here[k] += before.none[s] * after.none[s + k];
                here_ok[k] |= before.none_ok[s] && after.none_ok[s + k];
            }
            none_ok[k] &= split.none.exists[k];
            here_ok[k] &= split.boss.exists[k];
        }
        if !none_ok.iter().chain(&here_ok).any(|&ok| ok) {
            return None;
        }
        let total: f64 = (0..ks)
            .map(|k| {
                let n = if none_ok[k] {
                    split.none.counts[k] * none[k]
                } else {
                    0.0
                };
                let b = if here_ok[k] {
                    split.boss.counts[k] * here[k]
                } else {
                    0.0
                };
                n + b
            })
            .sum();
        if total <= 0.0 {
            return None;
        }
        for (class, tiles) in split.classes.iter().enumerate() {
            let (mut can_mine, mut can_safe, mut can_boss, mut can_other) =
                (false, false, false, false);
            let (mut mine_weight, mut boss_weight) = (0.0, 0.0);
            for k in 0..ks {
                if none_ok[k] {
                    can_mine |= split.none.can_mine[k][class];
                    can_safe |= split.none.can_safe[k][class];
                    can_other = true;
                    mine_weight += split.none.mine_weight[k][class] * none[k];
                }
                if here_ok[k] {
                    can_mine |= split.boss.can_mine[k][class];
                    can_safe |= split.boss.can_safe[k][class];
                    can_boss |= split.can_boss[k][class];
                    can_other |= split.can_other[k][class];
                    mine_weight += split.boss.mine_weight[k][class] * here[k];
                    boss_weight += split.boss_weight[k][class] * here[k];
                }
            }
            let tile = if !can_mine {
                Knowledge::Safe
            } else if !can_safe {
                Knowledge::Mine
            } else {
                chance(mine_weight / total)
            };
            for &var in tiles {
                knowledge[var] = tile;
                boss[var] = boss_weight / total;
                can_be_boss[var] = can_boss;
                can_be_other[var] = can_other;
            }
        }
    }

    // Interior tiles.
    if interior > 0 {
        let all = prefix.last().expect("at least one entry");
        let (mut total, mut mine_weight, mut boss_weight) = (0.0, 0.0, 0.0);
        let (mut can_mine, mut can_safe, mut can_boss, mut can_other) =
            (false, false, false, false);
        let mut feasible = false;
        for s in 0..all.none.len() {
            let Some(r) = mines.checked_sub(s).filter(|&r| (low..=high).contains(&r)) else {
                continue;
            };
            let ways = binomials[r - low];
            let share = float(r) / float(interior);
            if all.boss_ok[s] {
                // The boss in a group; `r` ordinary mines here.
                feasible = true;
                let w = all.boss[s] * ways;
                total += w;
                mine_weight += w * share;
                can_mine |= r > 0;
                can_safe |= r < interior;
                can_other = true;
            }
            if all.none_ok[s] && r >= 1 {
                // The boss is one of the `r` mines here.
                feasible = true;
                let w = all.none[s] * ways * float(r);
                total += w;
                mine_weight += w * share;
                boss_weight += w / float(interior);
                can_mine = true;
                can_safe |= r < interior;
                can_boss = true;
                can_other |= interior > 1;
            }
        }
        if !feasible || total <= 0.0 {
            return None;
        }
        let tile = if !can_mine {
            Knowledge::Safe
        } else if !can_safe {
            Knowledge::Mine
        } else {
            chance(mine_weight / total)
        };
        for &var in &problem.interior {
            knowledge[var] = tile;
            boss[var] = boss_weight / total;
            can_be_boss[var] = can_boss;
            can_be_other[var] = can_other;
        }
    }

    // Boss chances from proofs where there are any.
    let mut proven = None;
    for var in 0..vars {
        if !can_be_boss[var] {
            boss[var] = 0.0;
        } else if !can_be_other[var] {
            boss[var] = 1.0;
            proven = Some(var);
        } else {
            boss[var] = boss[var].clamp(0.0, 1.0);
        }
    }
    Some(BossKnowledge {
        mines: knowledge,
        boss,
        proven,
    })
}

fn add(a: &[f64], b: &[f64]) -> Vec<f64> {
    debug_assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

fn or(a: &[bool], b: &[bool]) -> Vec<bool> {
    debug_assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| *x || *y).collect()
}
