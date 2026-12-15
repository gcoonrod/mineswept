//! Splits the covered tiles next to numbers into independent groups, and
//! counts every mine layout of each group by exhaustive search.
//!
//! Tiles that appear in exactly the same constraints are interchangeable, so
//! the search works on these classes of tiles and chooses how many mines
//! each class holds, weighting each choice by the number of ways to place
//! them.

use std::collections::{BTreeMap, VecDeque};

use crate::constraints::Problem;

/// Covered tiles linked through shared numbers, and the numbers on them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Group {
    /// Classes of interchangeable variables, in search order.
    pub classes: Vec<Vec<usize>>,
    /// The constraints on this group, ascending.
    pub constraints: Vec<usize>,
}

impl Group {
    pub fn tiles(&self) -> usize {
        self.classes.iter().map(Vec::len).sum()
    }
}

/// Every mine layout of one group, counted by its number of mines `k`.
///
/// Weights are scaled so the largest count is 1; only their ratios matter.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Solved {
    pub group: Group,
    /// The weight of the layouts with `k` mines.
    pub counts: Vec<f64>,
    /// Whether any layout has `k` mines.
    pub exists: Vec<bool>,
    /// `[k][class]`: the weight of the layouts with `k` mines, times the
    /// share of the class's tiles that hold a mine in them. Divided by the
    /// class size it is one tile's weight.
    pub mine_weight: Vec<Vec<f64>>,
    /// `[k][class]`: whether a layout with `k` mines puts a mine in the class.
    pub can_mine: Vec<Vec<bool>>,
    /// `[k][class]`: whether a layout with `k` mines leaves a tile of the
    /// class safe.
    pub can_safe: Vec<Vec<bool>>,
    /// What the counts and mine weights were divided by: times this, they
    /// are the layouts' true weights. The boss analysis uses it to put a
    /// group's layouts with and without the boss on one scale.
    pub largest: f64,
}

/// A group, solved or given up on when the budget ran out.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Outcome {
    Solved(Solved),
    Unsolved(Group),
}

/// The groups of `problem`, ordered by their lowest variable.
pub(crate) fn groups(problem: &Problem) -> Vec<Group> {
    let vars = problem.covered.len();
    let mut parent: Vec<usize> = (0..vars).collect();
    for constraint in &problem.constraints {
        let first = constraint.vars[0];
        for &var in &constraint.vars[1..] {
            union(&mut parent, first, var);
        }
    }

    let mut group_of_root = vec![usize::MAX; vars];
    let mut members: Vec<Vec<usize>> = Vec::new();
    for (var, constraints) in problem.var_constraints.iter().enumerate() {
        if constraints.is_empty() {
            continue;
        }
        let root = find(&mut parent, var);
        if group_of_root[root] == usize::MAX {
            group_of_root[root] = members.len();
            members.push(Vec::new());
        }
        members[group_of_root[root]].push(var);
    }

    members
        .into_iter()
        .map(|vars| group_from_members(problem, &vars))
        .collect()
}

fn group_from_members(problem: &Problem, vars: &[usize]) -> Group {
    // Classes: variables with identical constraint lists.
    let mut by_key: BTreeMap<&[usize], Vec<usize>> = BTreeMap::new();
    for &var in vars {
        by_key
            .entry(problem.var_constraints[var].as_slice())
            .or_default()
            .push(var);
    }
    let keys: Vec<&[usize]> = by_key.keys().copied().collect();
    let mut constraints: Vec<usize> = keys.iter().flat_map(|key| key.iter().copied()).collect();
    constraints.sort_unstable();
    constraints.dedup();

    // Breadth-first order through shared constraints, so constraints fill up
    // and prune early.
    let mut classes_of_constraint: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (class, key) in keys.iter().enumerate() {
        for &constraint in *key {
            classes_of_constraint
                .entry(constraint)
                .or_default()
                .push(class);
        }
    }
    let mut order = Vec::with_capacity(keys.len());
    let mut seen = vec![false; keys.len()];
    let mut queue = VecDeque::from([0]);
    seen[0] = true;
    while let Some(class) = queue.pop_front() {
        order.push(class);
        for constraint in keys[class] {
            for &next in &classes_of_constraint[constraint] {
                if !seen[next] {
                    seen[next] = true;
                    queue.push_back(next);
                }
            }
        }
    }
    debug_assert_eq!(order.len(), keys.len(), "a group is connected");

    Group {
        classes: order
            .into_iter()
            .map(|class| by_key.remove(keys[class]).expect("each class once"))
            .collect(),
        constraints,
    }
}

fn find(parent: &mut [usize], mut var: usize) -> usize {
    while parent[var] != var {
        parent[var] = parent[parent[var]];
        var = parent[var];
    }
    var
}

fn union(parent: &mut [usize], a: usize, b: usize) {
    let (a, b) = (find(parent, a), find(parent, b));
    // The lower root wins, so roots don't depend on union order.
    if a < b {
        parent[b] = a;
    } else if b < a {
        parent[a] = b;
    }
}

/// Solves every group, smallest first, from one shared budget of search
/// steps. Outcomes are returned in the groups' order.
pub(crate) fn solve_all(problem: &Problem, groups: &[Group], budget: u64) -> Vec<Outcome> {
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by_key(|&index| (groups[index].tiles(), index));
    let mut remaining = budget;
    let mut outcomes: Vec<Option<Outcome>> = vec![None; groups.len()];
    for index in order {
        let group = &groups[index];
        outcomes[index] = Some(match solve(problem, group, &mut remaining) {
            Some(solved) => Outcome::Solved(solved),
            None => Outcome::Unsolved(group.clone()),
        });
    }
    outcomes
        .into_iter()
        .map(|o| o.expect("every group"))
        .collect()
}

/// Counts every layout of `group`, or `None` if that takes more than
/// `budget` steps. Spends the steps it takes either way.
pub(crate) fn solve(problem: &Problem, group: &Group, budget: &mut u64) -> Option<Solved> {
    let mut local = BTreeMap::new();
    for (index, &constraint) in group.constraints.iter().enumerate() {
        local.insert(constraint, index);
    }
    let class_constraints: Vec<Vec<usize>> = group
        .classes
        .iter()
        .map(|class| {
            problem.var_constraints[class[0]]
                .iter()
                .map(|constraint| local[constraint])
                .collect()
        })
        .collect();
    let sizes: Vec<u32> = group
        .classes
        .iter()
        .map(|class| u32::try_from(class.len()).expect("a class fits in u32"))
        .collect();
    let mut remaining = vec![0_u32; group.constraints.len()];
    for (class, constraints) in class_constraints.iter().enumerate() {
        for &constraint in constraints {
            remaining[constraint] += sizes[class];
        }
    }
    let binomials = sizes.iter().map(|&size| binomial_row(size)).collect();
    let tiles = group.tiles();
    let classes = group.classes.len();

    let mut search = Search {
        sizes,
        binomials,
        class_constraints,
        need: group
            .constraints
            .iter()
            .map(|&constraint| problem.constraints[constraint].mines)
            .collect(),
        assigned: vec![0; group.constraints.len()],
        remaining,
        choice: vec![0; classes],
        budget,
        counts: vec![0.0; tiles + 1],
        exists: vec![false; tiles + 1],
        mine_weight: vec![vec![0.0; classes]; tiles + 1],
        can_mine: vec![vec![false; classes]; tiles + 1],
        can_safe: vec![vec![false; classes]; tiles + 1],
    };
    if !search.run(0, 0, 1.0) {
        return None;
    }

    let mut solved = Solved {
        group: group.clone(),
        counts: search.counts,
        exists: search.exists,
        mine_weight: search.mine_weight,
        can_mine: search.can_mine,
        can_safe: search.can_safe,
        largest: 1.0,
    };
    let largest = solved.counts.iter().copied().fold(0.0, f64::max);
    if largest > 0.0 {
        solved.largest = largest;
        for count in &mut solved.counts {
            *count /= largest;
        }
        for row in &mut solved.mine_weight {
            for weight in row {
                *weight /= largest;
            }
        }
    }
    Some(solved)
}

/// `C(size, m)` for every `m` from 0 to `size`, as floats.
fn binomial_row(size: u32) -> Vec<f64> {
    let mut row = vec![1.0];
    let mut value = 1.0;
    for m in 1..=size {
        value = value * f64::from(size - m + 1) / f64::from(m);
        row.push(value);
    }
    row
}

struct Search<'a> {
    sizes: Vec<u32>,
    binomials: Vec<Vec<f64>>,
    class_constraints: Vec<Vec<usize>>,
    need: Vec<u32>,
    assigned: Vec<u32>,
    /// Tiles not yet assigned, per constraint.
    remaining: Vec<u32>,
    choice: Vec<u32>,
    budget: &'a mut u64,
    counts: Vec<f64>,
    exists: Vec<bool>,
    mine_weight: Vec<Vec<f64>>,
    can_mine: Vec<Vec<bool>>,
    can_safe: Vec<Vec<bool>>,
}

impl Search<'_> {
    /// Tries every mine count for class `depth` and the classes after it.
    /// Returns `false` if the budget ran out.
    fn run(&mut self, depth: usize, mines: u32, weight: f64) -> bool {
        if depth == self.sizes.len() {
            self.record(mines, weight);
            return true;
        }
        let size = self.sizes[depth];
        for &constraint in &self.class_constraints[depth] {
            self.remaining[constraint] -= size;
        }
        let mut finished = true;
        for m in 0..=size {
            if *self.budget == 0 {
                finished = false;
                break;
            }
            *self.budget -= 1;
            let constraints = &self.class_constraints[depth];
            if constraints
                .iter()
                .any(|&c| self.assigned[c] + m > self.need[c])
            {
                // More mines only overshoot further.
                break;
            }
            if constraints
                .iter()
                .any(|&c| self.assigned[c] + m + self.remaining[c] < self.need[c])
            {
                continue;
            }
            for &c in &self.class_constraints[depth] {
                self.assigned[c] += m;
            }
            self.choice[depth] = m;
            let ok = self.run(
                depth + 1,
                mines + m,
                weight * self.binomials[depth][m as usize],
            );
            for &c in &self.class_constraints[depth] {
                self.assigned[c] -= m;
            }
            if !ok {
                finished = false;
                break;
            }
        }
        for &constraint in &self.class_constraints[depth] {
            self.remaining[constraint] += size;
        }
        finished
    }

    fn record(&mut self, mines: u32, weight: f64) {
        let k = mines as usize;
        self.counts[k] += weight;
        self.exists[k] = true;
        for (class, (&m, &size)) in self.choice.iter().zip(&self.sizes).enumerate() {
            if m > 0 {
                self.mine_weight[k][class] += weight * f64::from(m) / f64::from(size);
                self.can_mine[k][class] = true;
            }
            if m < size {
                self.can_safe[k][class] = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constraints::Snapshot;

    #[test]
    fn independent_regions_are_separate_groups() {
        // Two numbers far apart, each with its own covered tiles.
        let snapshot = Snapshot::parse("#1000\n11000\n00011\n0001#", 2);
        let problem = Problem::new(&snapshot);
        let groups = groups(&problem);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].classes, [vec![0]]);
        assert_eq!(groups[1].classes, [vec![1]]);
    }

    #[test]
    fn interchangeable_tiles_share_a_class() {
        // A 1 in a corner with three covered neighbours that touch nothing
        // else, and a covered tile beyond them that touches no number.
        let snapshot = Snapshot::parse("1##\n###\n###", 1);
        let problem = Problem::new(&snapshot);
        let groups = groups(&problem);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].classes, [vec![0, 2, 3]]);
        assert_eq!(problem.interior.len(), 5);
    }

    #[test]
    fn counts_layouts_by_mines() {
        // 1 1 1 under three covered tiles: only a mine in the middle fits.
        let snapshot = Snapshot::parse("###\n111", 1);
        let problem = Problem::new(&snapshot);
        let groups = groups(&problem);
        let mut budget = 100;
        let solved = solve(&problem, &groups[0], &mut budget).unwrap();
        assert!(budget < 100);
        assert_eq!(solved.exists, [false, true, false, false]);
        assert_eq!(solved.counts, [0.0, 1.0, 0.0, 0.0]);
        let middle = solved.group.classes.iter().position(|c| c == &[1]).unwrap();
        assert!(solved.can_mine[1][middle]);
        assert!(!solved.can_safe[1][middle]);
    }

    #[test]
    fn budget_runs_out() {
        let snapshot = Snapshot::parse("#####\n11111", 2);
        let problem = Problem::new(&snapshot);
        let groups = groups(&problem);
        let mut budget = 3;
        assert!(solve(&problem, &groups[0], &mut budget).is_none());
        assert_eq!(budget, 0);
    }

    #[test]
    fn binomials() {
        assert_eq!(binomial_row(4), [1.0, 4.0, 6.0, 4.0, 1.0]);
    }
}
