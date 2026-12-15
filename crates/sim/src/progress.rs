//! Progress: one fresh profile played through a sequence of runs, each from
//! the content the profile has unlocked so far.

use std::fmt;

use mineswept_core::GameRng;
use mineswept_meta::{Milestone, Profile};
use mineswept_run::{Event, Loadout, Relic, RunSetup};

use crate::agents::AgentKind;
use crate::runs::{PathKind, RunOptions, loadout_name, play_run};

/// What [`progress`] found: when each milestone was earned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressReport {
    /// The board agent.
    pub agent: AgentKind,
    /// The path policy.
    pub path: PathKind,
    /// Runs played.
    pub runs: u32,
    /// The seed run seeds were drawn from.
    pub base_seed: u64,
    /// For each milestone, in [`Milestone::ALL`] order, the run that earned
    /// it, counted from 1, if any did.
    pub earned: [Option<u32>; Milestone::ALL.len()],
    /// Each run's setup, in play order.
    pub setups: Vec<RunSetup>,
    /// The profile after every run.
    pub profile: Profile,
}

impl ProgressReport {
    /// The run that earned `milestone`, counted from 1, if any did.
    #[must_use]
    pub fn earned(&self, milestone: Milestone) -> Option<u32> {
        let index = Milestone::ALL.iter().position(|&m| m == milestone)?;
        self.earned[index]
    }
}

/// Plays one new profile through `runs` runs with a board `agent` and a
/// `path` policy, without hints. Run `i` uses the `i`-th value drawn from
/// `GameRng::new(base_seed)` as its seed, as in
/// [`run_runs`](crate::run_runs), and the profile's Standard setup as it
/// stands after the runs before it; each run is recorded before the next.
///
/// # Panics
///
/// Never: a profile never refuses the Standard loadout at level 0.
#[must_use]
pub fn progress(agent: AgentKind, path: PathKind, runs: u32, base_seed: u64) -> ProgressReport {
    let mut seeds = GameRng::new(base_seed);
    let mut report = ProgressReport {
        agent,
        path,
        runs,
        base_seed,
        earned: [None; Milestone::ALL.len()],
        setups: Vec::new(),
        profile: Profile::new(),
    };
    for run in 1..=runs {
        let setup = report
            .profile
            .setup(Loadout::Standard, 0)
            .expect("Standard is never locked");
        let options = RunOptions {
            setup,
            ..RunOptions::default()
        };
        let record = play_run(seeds.next_u64(), agent, path, options);
        report.setups.push(setup);
        for milestone in report.profile.record(&record.summary) {
            if let Some(index) = Milestone::ALL.iter().position(|&m| m == milestone) {
                report.earned[index] = Some(run);
            }
        }
    }
    report
}

impl fmt::Display for ProgressReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "agent {}, path {}, {} runs from a new profile, base seed {}",
            self.agent, self.path, self.runs, self.base_seed
        )?;
        for (milestone, earned) in Milestone::ALL.into_iter().zip(self.earned) {
            let when = earned.map_or_else(|| "not earned".to_owned(), |run| format!("run {run}"));
            writeln!(f, "{:<14} {when}", milestone.name())?;
        }
        writeln!(f, "won        {:>6}", self.profile.wins)?;
        let lower = |names: Vec<&str>| names.join(",").to_lowercase();
        let relics = lower(self.profile.relic_pool().iter().map(Relic::name).collect());
        let events = lower(self.profile.event_pool().iter().map(Event::name).collect());
        let loadouts: Vec<String> = self
            .profile
            .loadouts()
            .into_iter()
            .map(loadout_name)
            .collect();
        writeln!(f, "relics     {relics}")?;
        writeln!(f, "events     {events}")?;
        writeln!(f, "loadouts   {}", loadouts.join(","))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pools_grow_with_the_profile() {
        let report = progress(AgentKind::Solver, PathKind::Cautious, 30, 0);
        let floor_3 = report.earned(Milestone::Floor3).expect("floor 3 earned");
        let index = usize::try_from(floor_3).unwrap();
        assert!(!report.setups[index - 1].relics.contains(Relic::Spyglass));
        assert!(report.setups[index].relics.contains(Relic::Spyglass));
        assert_eq!(report.setups.len(), 30);
        assert_eq!(report.profile.runs, 30);
        for setup in &report.setups {
            assert_eq!(setup.loadout, Loadout::Standard);
        }
    }

    #[test]
    fn same_arguments_same_report() {
        let a = progress(AgentKind::Solver, PathKind::Cautious, 20, 4);
        let b = progress(AgentKind::Solver, PathKind::Cautious, 20, 4);
        assert_eq!(a, b);
        assert_eq!(a.to_string(), b.to_string());
    }

    /// The progress target: from base seed 0, the solver with cautious
    /// paths earns every milestone within 200 runs. Also prints the
    /// fallible agent's progress, for the README. Run in release with
    /// `cargo test --release -p mineswept-sim -- --ignored progression`.
    #[test]
    #[ignore = "plays 400 runs: release builds only"]
    fn progression() {
        let solver = progress(AgentKind::Solver, PathKind::Cautious, 200, 0);
        let fallible = progress(AgentKind::Fallible, PathKind::Cautious, 200, 0);
        println!("{solver}\n{fallible}");
        let missed: Vec<&str> = Milestone::ALL
            .into_iter()
            .filter(|&milestone| solver.earned(milestone).is_none())
            .map(Milestone::name)
            .collect();
        assert!(missed.is_empty(), "not earned: {}", missed.join(", "));
    }
}
