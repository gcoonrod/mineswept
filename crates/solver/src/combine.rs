//! Combines the groups' layouts through the board's mine count into proofs
//! and chances for every covered tile.
//!
//! Proofs come from exact booleans, never from floating point, so rounding
//! can't make a false proof. Chances use floats scaled so they neither
//! overflow nor depend on anything but `+ − × ÷` in a fixed order.

use crate::Knowledge;
use crate::constraints::Problem;
use crate::float;
use crate::search::{Group, Outcome, Solved};

/// The exact analysis, or `None` if the view has no consistent layout.
/// Every group must be solved.
pub(crate) fn exact(problem: &Problem, outcomes: &[Outcome]) -> Option<Vec<Knowledge>> {
    let groups: Vec<&Solved> = outcomes
        .iter()
        .map(|outcome| match outcome {
            Outcome::Solved(solved) => solved,
            Outcome::Unsolved(_) => unreachable!("exact() needs every group solved"),
        })
        .collect();
    let mines = problem.mines as usize;
    let interior = problem.interior.len();
    let frontier: usize = groups.iter().map(|g| g.counts.len() - 1).sum();

    // The interior's weight for each total `s` of frontier mines: it holds
    // the other `mines - s` among its tiles.
    let low = mines.saturating_sub(frontier);
    let high = interior.min(mines);
    if low > high {
        return None;
    }
    let binomials = binomial_weights(interior, low, high);
    let mut rest_weight = vec![0.0; frontier + 1];
    let mut rest_ok = vec![false; frontier + 1];
    for s in 0..=frontier {
        if let Some(r) = mines.checked_sub(s)
            && r <= interior
        {
            rest_weight[s] = binomials[r - low];
            rest_ok[s] = true;
        }
    }

    // prefix[i]: frontier mines in groups before i. suffix[i](s): the weight
    // of groups i.. and the interior, given `s` mines already placed.
    let mut prefix = vec![(vec![1.0], vec![true])];
    for group in &groups {
        let (weights, ok) = prefix.last().expect("starts with one entry");
        prefix.push((
            normalised(convolve(weights, &group.counts)),
            convolve_bool(ok, &group.exists),
        ));
    }
    let mut suffix = vec![(rest_weight, rest_ok)];
    for group in groups.iter().rev() {
        let (weights, ok) = suffix.last().expect("starts with one entry");
        suffix.push(shift_combine(weights, ok, group, frontier));
    }
    suffix.reverse();

    let mut knowledge = vec![Knowledge::Chance(0.0); problem.covered.len()];
    for (index, group) in groups.iter().enumerate() {
        let (before, before_ok) = &prefix[index];
        let (after, after_ok) = &suffix[index + 1];
        let ks = group.counts.len();
        let mut weight = vec![0.0; ks];
        let mut feasible = vec![false; ks];
        for k in 0..ks {
            for s in 0..before.len() {
                if s + k > frontier {
                    break;
                }
                weight[k] += before[s] * after[s + k];
                feasible[k] |= before_ok[s] && after_ok[s + k];
            }
            feasible[k] &= group.exists[k];
        }
        if !feasible.iter().any(|&f| f) {
            return None;
        }
        write_group(&mut knowledge, group, &weight, &feasible);
    }

    // Interior tiles.
    let (total, total_ok) = prefix.last().expect("at least one entry");
    let (rest_weight, _) = &suffix[groups.len()];
    let feasible: Vec<usize> = (0..total.len())
        .filter(|&s| total_ok[s] && mines >= s && mines - s <= interior)
        .collect();
    if feasible.is_empty() {
        return None;
    }
    if interior > 0 {
        let tile = if feasible.iter().all(|&s| mines - s == 0) {
            Knowledge::Safe
        } else if feasible.iter().all(|&s| mines - s == interior) {
            Knowledge::Mine
        } else {
            let mut numerator = 0.0;
            let mut denominator = 0.0;
            for &s in &feasible {
                let w = total[s] * rest_weight_at(rest_weight, s);
                numerator += w * float(mines - s);
                denominator += w;
            }
            if denominator > 0.0 {
                chance(numerator / (denominator * float(interior)))
            } else {
                let sum: usize = feasible.iter().map(|&s| mines - s).sum();
                chance(float(sum) / (float(feasible.len()) * float(interior)))
            }
        };
        for &var in &problem.interior {
            knowledge[var] = tile;
        }
    }
    Some(knowledge)
}

fn rest_weight_at(weights: &[f64], s: usize) -> f64 {
    weights.get(s).copied().unwrap_or(0.0)
}

/// Proofs and chances for one solved group, given the weight of the rest of
/// the board for each of its mine counts `k`, and which `k` are possible.
fn write_group(knowledge: &mut [Knowledge], group: &Solved, weight: &[f64], feasible: &[bool]) {
    let mut total: f64 = (0..weight.len())
        .filter(|&k| feasible[k])
        .map(|k| group.counts[k] * weight[k])
        .sum();
    // Should the weights underflow, count each possible `k` equally.
    let uniform = total <= 0.0;
    if uniform {
        total = (0..weight.len())
            .filter(|&k| feasible[k])
            .map(|k| group.counts[k])
            .sum();
    }
    for (class, vars) in group.group.classes.iter().enumerate() {
        let possible = (0..weight.len()).filter(|&k| feasible[k]);
        let tile = if possible.clone().all(|k| !group.can_mine[k][class]) {
            Knowledge::Safe
        } else if possible.clone().all(|k| !group.can_safe[k][class]) {
            Knowledge::Mine
        } else {
            let share: f64 = possible
                .map(|k| group.mine_weight[k][class] * if uniform { 1.0 } else { weight[k] })
                .sum();
            chance(share / total)
        };
        for &var in vars {
            knowledge[var] = tile;
        }
    }
}

/// An estimate when the search budget ran out, or the view has no
/// consistent layout. Every proof it reports is still correct.
pub(crate) fn estimate(problem: &Problem, outcomes: &[Outcome]) -> Vec<Knowledge> {
    let mines = f64::from(problem.mines);
    let interior = problem.interior.len();
    let mut knowledge = vec![Knowledge::Chance(0.0); problem.covered.len()];

    let expected: Vec<Option<f64>> = outcomes
        .iter()
        .map(|outcome| match outcome {
            Outcome::Solved(solved) => expected_mines(solved),
            Outcome::Unsolved(_) => None,
        })
        .collect();

    let mut unsolved_tiles = 0;
    let mut unsolved_mines = 0.0;
    for outcome in outcomes {
        if let Outcome::Unsolved(group) = outcome {
            unsolved_tiles += group.tiles();
            unsolved_mines += local_rules(problem, group, &mut knowledge);
        }
    }

    let pool = interior + unsolved_tiles;
    let known: f64 = expected.iter().flatten().sum();
    for (index, outcome) in outcomes.iter().enumerate() {
        let Outcome::Solved(solved) = outcome else {
            continue;
        };
        let others = known - expected[index].unwrap_or(0.0);
        let left = rounded_count(mines - others);
        let weight = pool_weights(solved, pool, left);
        write_group(&mut knowledge, solved, &weight, &solved.exists);
    }

    if interior > 0 {
        let left = mines - known - unsolved_mines;
        let tile = chance(left / float(interior));
        for &var in &problem.interior {
            knowledge[var] = tile;
        }
    }
    knowledge
}

/// The mean number of mines in a solved group, counting its layouts alone.
fn expected_mines(solved: &Solved) -> Option<f64> {
    let total: f64 = solved.counts.iter().sum();
    (total > 0.0).then(|| {
        let sum: f64 = solved
            .counts
            .iter()
            .enumerate()
            .map(|(k, &count)| float(k) * count)
            .sum();
        sum / total
    })
}

/// For a solved group when the mine count can't be used exactly: weights
/// each `k` by the ways to place the remaining `left - k` mines among `pool`
/// other tiles, or equally if none fit.
fn pool_weights(solved: &Solved, pool: usize, left: usize) -> Vec<f64> {
    let ks = solved.counts.len();
    let low = left.saturating_sub(ks - 1);
    let high = pool.min(left);
    if low > high {
        return vec![1.0; ks];
    }
    let binomials = binomial_weights(pool, low, high);
    (0..ks)
        .map(|k| match left.checked_sub(k) {
            Some(r) if (low..=high).contains(&r) => binomials[r - low],
            _ => 0.0,
        })
        .collect()
}

/// `value` rounded to a whole, non-negative count.
fn rounded_count(value: f64) -> usize {
    let rounded = value.round().max(0.0);
    // Mine counts fit in u32, and `rounded` is a whole number in range.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = rounded.min(f64::from(u32::MAX)) as u32;
    count as usize
}

/// Applies single-number and subset rules to an unsolved group until they
/// prove nothing more, writes the results, and returns the group's
/// estimated number of mines.
fn local_rules(problem: &Problem, group: &Group, knowledge: &mut [Knowledge]) -> f64 {
    // None: unknown; Some(true): mine; Some(false): safe.
    let mut state: Vec<Option<bool>> = vec![None; problem.covered.len()];
    loop {
        let open: Vec<(Vec<usize>, i64)> = group
            .constraints
            .iter()
            .map(|&c| open_part(problem, c, &state))
            .collect();
        let mut changed = false;
        let mut settle = |vars: &[usize], mine: bool, state: &mut Vec<Option<bool>>| {
            for &var in vars {
                if state[var].is_none() {
                    state[var] = Some(mine);
                    changed = true;
                }
            }
        };
        for (vars, left) in &open {
            if vars.is_empty() {
                continue;
            }
            if *left == 0 {
                settle(vars, false, &mut state);
            } else if usize::try_from(*left) == Ok(vars.len()) {
                settle(vars, true, &mut state);
            }
        }
        // Subset rule: if A's open tiles lie within B's, B's other tiles
        // hold exactly B's left-over mines minus A's.
        for (a, (vars_a, left_a)) in open.iter().enumerate() {
            if vars_a.is_empty() {
                continue;
            }
            for (b, (vars_b, left_b)) in open.iter().enumerate() {
                if a == b || vars_b.len() <= vars_a.len() {
                    continue;
                }
                if !vars_a.iter().all(|v| vars_b.binary_search(v).is_ok()) {
                    continue;
                }
                let rest: Vec<usize> = vars_b
                    .iter()
                    .copied()
                    .filter(|v| vars_a.binary_search(v).is_err())
                    .collect();
                let difference = left_b - left_a;
                if difference == 0 {
                    settle(&rest, false, &mut state);
                } else if usize::try_from(difference) == Ok(rest.len()) {
                    settle(&rest, true, &mut state);
                }
            }
        }
        if !changed {
            break;
        }
    }

    let mut estimate = 0.0;
    for var in group.classes.iter().flatten().copied() {
        let tile = match state[var] {
            Some(true) => Knowledge::Mine,
            Some(false) => Knowledge::Safe,
            None => {
                let local = problem.var_constraints[var]
                    .iter()
                    .filter_map(|&c| {
                        let (vars, left) = open_part(problem, c, &state);
                        let left = u32::try_from(left).ok()?;
                        (!vars.is_empty()).then(|| f64::from(left) / float(vars.len()))
                    })
                    .fold(0.0, f64::max);
                chance(local)
            }
        };
        estimate += match tile {
            Knowledge::Mine => 1.0,
            Knowledge::Safe => 0.0,
            Knowledge::Chance(p) => p,
        };
        knowledge[var] = tile;
    }
    estimate
}

/// A constraint's unsettled variables, and how many of its mines they must
/// still hold.
fn open_part(problem: &Problem, constraint: usize, state: &[Option<bool>]) -> (Vec<usize>, i64) {
    let constraint = &problem.constraints[constraint];
    let mut left = i64::from(constraint.mines);
    let mut vars = Vec::new();
    for &var in &constraint.vars {
        match state[var] {
            Some(true) => left -= 1,
            Some(false) => {}
            None => vars.push(var),
        }
    }
    (vars, left)
}

/// `C(n, r)` for every `r` from `low` to `high`, scaled so the largest is 1.
/// Built from neighbouring ratios outward from the largest term, so no
/// value overflows.
pub(crate) fn binomial_weights(n: usize, low: usize, high: usize) -> Vec<f64> {
    assert!(low <= high && high <= n, "0 <= low <= high <= n");
    let peak = (n / 2).clamp(low, high);
    let mut weights = vec![0.0; high - low + 1];
    weights[peak - low] = 1.0;
    for r in peak + 1..=high {
        weights[r - low] = weights[r - 1 - low] * float(n - r + 1) / float(r);
    }
    for r in (low..peak).rev() {
        weights[r - low] = weights[r + 1 - low] * float(r + 1) / float(n - r);
    }
    weights
}

/// A mine chance strictly as computed, kept within 0 and 1.
pub(crate) fn chance(value: f64) -> Knowledge {
    Knowledge::Chance(value.clamp(0.0, 1.0))
}

pub(crate) fn convolve(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        if x == 0.0 {
            continue;
        }
        for (j, &y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

pub(crate) fn convolve_bool(a: &[bool], b: &[bool]) -> Vec<bool> {
    let mut out = vec![false; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        if !x {
            continue;
        }
        for (j, &y) in b.iter().enumerate() {
            out[i + j] |= y;
        }
    }
    out
}

/// One step of the suffix: the weight of `group` and everything after it,
/// given `s` mines already placed, for every `s` up to `frontier`.
fn shift_combine(
    weights: &[f64],
    ok: &[bool],
    group: &Solved,
    frontier: usize,
) -> (Vec<f64>, Vec<bool>) {
    let mut out = vec![0.0; frontier + 1];
    let mut out_ok = vec![false; frontier + 1];
    for s in 0..=frontier {
        for (k, &count) in group.counts.iter().enumerate() {
            if s + k > frontier {
                break;
            }
            out[s] += count * weights[s + k];
            out_ok[s] |= group.exists[k] && ok[s + k];
        }
    }
    (normalised(out), out_ok)
}

/// `values` divided by their largest, unless they are all zero.
fn normalised(mut values: Vec<f64>) -> Vec<f64> {
    let largest = values.iter().copied().fold(0.0, f64::max);
    if largest > 0.0 {
        for value in &mut values {
            *value /= largest;
        }
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binomial_weights_match_ratios() {
        // C(6, r) = 1, 6, 15, 20, 15, 6, 1, scaled by 20.
        let weights = binomial_weights(6, 0, 6);
        let expected = [1.0, 6.0, 15.0, 20.0, 15.0, 6.0, 1.0].map(|c| c / 20.0);
        for (w, e) in weights.iter().zip(expected) {
            assert!((w - e).abs() < 1e-15, "{weights:?}");
        }
        // A range away from the middle is scaled to its own largest term.
        assert_eq!(binomial_weights(6, 0, 1), [1.0 / 6.0, 1.0]);
        assert_eq!(binomial_weights(0, 0, 0), [1.0]);
    }

    #[test]
    fn huge_binomials_stay_finite() {
        let weights = binomial_weights(100_000, 0, 100_000);
        assert!(weights.iter().all(|w| w.is_finite() && *w >= 0.0));
        assert_eq!(weights[50_000], 1.0);
    }

    #[test]
    fn rounding_counts() {
        assert_eq!(rounded_count(-3.2), 0);
        assert_eq!(rounded_count(2.5), 3);
        assert_eq!(rounded_count(7.0), 7);
    }
}
