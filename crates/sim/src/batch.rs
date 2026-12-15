//! Playing many seeded games and summarising them.

use std::fmt;

use mineswept_core::{BoardConfig, ConfigError, GameRng};

use crate::agents::AgentKind;
use crate::board_spec;
use crate::game::{Boards, Outcome, play_boards};

/// How many losing seeds a [`BatchReport`] keeps for replaying.
pub const KEPT_LOSSES: usize = 5;

/// The z value of a two-sided 95% confidence interval.
const Z_95: f64 = 1.96;

/// What happened over a batch of games.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchReport {
    /// The agent that played.
    pub agent: AgentKind,
    /// The board size.
    pub config: BoardConfig,
    /// The seed the games' seeds were drawn from.
    pub base_seed: u64,
    /// Games played.
    pub games: u32,
    /// Games won.
    pub won: u32,
    /// Games lost.
    pub lost: u32,
    /// Games abandoned.
    pub abandoned: u32,
    /// Actions over all games.
    pub actions: u64,
    /// Guesses over all games.
    pub guesses: u64,
    /// The sum, over lost games, of the share of safe tiles uncovered.
    pub uncovered_at_loss: f64,
    /// The seeds of the first [`KEPT_LOSSES`] lost games, in play order.
    /// For no-guess boards these are the games' seeds, which `play
    /// --no-guess --seed` takes.
    pub first_losses: Vec<u64>,
    /// Which boards were played.
    pub boards: Boards,
    /// No-guess boards found.
    pub no_guess_found: u32,
    /// Games for which no no-guess board was found.
    pub no_guess_missing: u32,
    /// Seeds tried for no-guess boards, over all games.
    pub no_guess_attempts: u64,
    /// Boss boards: games lost by revealing the boss mine.
    pub boss_revealed: u32,
    /// Boss boards: games lost by marking the wrong tile.
    pub wrong_marks: u32,
    /// Boss boards: boards whose boss the numbers couldn't tell apart.
    pub boss_not_findable: u32,
}

impl BatchReport {
    /// Seeds tried per no-guess board, over every game that asked for one.
    #[must_use]
    pub fn mean_no_guess_attempts(&self) -> f64 {
        let boards = self.no_guess_found + self.no_guess_missing;
        #[allow(clippy::cast_precision_loss)]
        let attempts = self.no_guess_attempts as f64;
        attempts / f64::from(boards.max(1))
    }

    /// The share of games won, from 0 to 1.
    #[must_use]
    pub fn win_rate(&self) -> f64 {
        f64::from(self.won) / f64::from(self.games.max(1))
    }

    /// The 95% Wilson score interval of the win rate.
    #[must_use]
    pub fn win_interval(&self) -> (f64, f64) {
        wilson_interval(self.won, self.games)
    }

    /// Mean actions per game.
    #[must_use]
    pub fn mean_actions(&self) -> f64 {
        per_game(self.actions, self.games)
    }

    /// Mean guesses per game.
    #[must_use]
    pub fn mean_guesses(&self) -> f64 {
        per_game(self.guesses, self.games)
    }

    /// Mean share of safe tiles uncovered in lost games, if any were lost.
    #[must_use]
    pub fn mean_uncovered_at_loss(&self) -> Option<f64> {
        (self.lost > 0).then(|| self.uncovered_at_loss / f64::from(self.lost))
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "totals stay far below 2^52 in any batch that finishes"
)]
fn per_game(total: u64, games: u32) -> f64 {
    total as f64 / f64::from(games.max(1))
}

/// The 95% Wilson score interval for `successes` out of `trials`, as
/// fractions from 0 to 1. With no trials it is the whole range.
#[must_use]
pub fn wilson_interval(successes: u32, trials: u32) -> (f64, f64) {
    if trials == 0 {
        return (0.0, 1.0);
    }
    let n = f64::from(trials);
    let p = f64::from(successes) / n;
    let z2 = Z_95 * Z_95;
    let denominator = 1.0 + z2 / n;
    let centre = (p + z2 / (2.0 * n)) / denominator;
    let half = Z_95 * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt() / denominator;
    ((centre - half).max(0.0), (centre + half).min(1.0))
}

/// Plays `games` games of `config` with fresh agents of `kind`. Game `i`
/// uses the `i`-th value drawn from `GameRng::new(base_seed)` as its seed.
///
/// # Errors
///
/// Returns a [`ConfigError`] when `config` is not a playable board.
pub fn run_batch(
    kind: AgentKind,
    config: BoardConfig,
    games: u32,
    base_seed: u64,
    boards: Boards,
) -> Result<BatchReport, ConfigError> {
    config.validate()?;
    let mut seeds = GameRng::new(base_seed);
    let mut report = BatchReport {
        agent: kind,
        config,
        base_seed,
        games,
        won: 0,
        lost: 0,
        abandoned: 0,
        actions: 0,
        guesses: 0,
        uncovered_at_loss: 0.0,
        first_losses: Vec::new(),
        boards,
        no_guess_found: 0,
        no_guess_missing: 0,
        no_guess_attempts: 0,
        boss_revealed: 0,
        wrong_marks: 0,
        boss_not_findable: 0,
    };
    for _ in 0..games {
        let seed = seeds.next_u64();
        let record = play_boards(config, seed, kind.build(seed).as_mut(), boards)?;
        if let Some(no_guess) = record.no_guess {
            if no_guess.found {
                report.no_guess_found += 1;
            } else {
                report.no_guess_missing += 1;
            }
            report.no_guess_attempts += u64::from(no_guess.attempts);
        }
        if let Some(boss) = record.boss {
            report.boss_revealed += u32::from(boss.revealed);
            report.wrong_marks += u32::from(boss.wrong_mark);
            report.boss_not_findable += u32::from(boss.findable == Some(false));
        }
        report.actions += u64::try_from(record.moves.len()).unwrap_or(u64::MAX);
        report.guesses += u64::try_from(record.guesses()).unwrap_or(u64::MAX);
        match record.outcome {
            Outcome::Won => report.won += 1,
            Outcome::Lost => {
                report.lost += 1;
                report.uncovered_at_loss += record.uncovered_share();
                if report.first_losses.len() < KEPT_LOSSES {
                    report.first_losses.push(seed);
                }
            }
            Outcome::Abandoned(_) => report.abandoned += 1,
        }
    }
    Ok(report)
}

fn percent(fraction: f64) -> String {
    format!("{:.1}%", fraction * 100.0)
}

impl fmt::Display for BatchReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (low, high) = self.win_interval();
        writeln!(
            f,
            "agent {}, board {}, {} games, base seed {}",
            self.agent,
            board_spec(self.config),
            self.games,
            self.base_seed
        )?;
        writeln!(
            f,
            "won        {:>6}  {}  (95% CI {} to {})",
            self.won,
            percent(self.win_rate()),
            percent(low),
            percent(high)
        )?;
        writeln!(f, "lost       {:>6}", self.lost)?;
        writeln!(f, "abandoned  {:>6}", self.abandoned)?;
        writeln!(f, "actions per game   {:>7.1}", self.mean_actions())?;
        writeln!(f, "guesses per game   {:>7.1}", self.mean_guesses())?;
        match self.mean_uncovered_at_loss() {
            Some(share) => writeln!(f, "uncovered at loss  {:>7}", percent(share))?,
            None => writeln!(f, "uncovered at loss        -")?,
        }
        if self.boards == Boards::NoGuess {
            writeln!(
                f,
                "no-guess boards    {} found, {} not found, {:.1} attempts per board",
                self.no_guess_found,
                self.no_guess_missing,
                self.mean_no_guess_attempts()
            )?;
        }
        if self.boards == Boards::Boss {
            writeln!(f, "lost on the boss   {:>7}", self.boss_revealed)?;
            writeln!(f, "wrong marks        {:>7}", self.wrong_marks)?;
            writeln!(f, "boss not findable  {:>7}", self.boss_not_findable)?;
        }
        if !self.first_losses.is_empty() {
            let seeds: Vec<String> = self.first_losses.iter().map(u64::to_string).collect();
            writeln!(f, "first losses (game seeds): {}", seeds.join(", "))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: BoardConfig = BoardConfig::new(9, 9, 10);

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn counts_add_up() {
        let report = run_batch(AgentKind::Rules, SMALL, 300, 7, Boards::Ordinary).unwrap();
        assert_eq!(report.games, 300);
        assert_eq!(report.won + report.lost + report.abandoned, 300);
        assert_eq!(report.abandoned, 0);
        assert!(report.first_losses.len() <= KEPT_LOSSES);
        assert_eq!(
            report.first_losses.len(),
            (report.lost as usize).min(KEPT_LOSSES)
        );
        let (low, high) = report.win_interval();
        assert!(low <= report.win_rate() && report.win_rate() <= high);
    }

    #[test]
    fn same_batch_twice() {
        let first = run_batch(AgentKind::Random, SMALL, 200, 3, Boards::Ordinary).unwrap();
        let second = run_batch(AgentKind::Random, SMALL, 200, 3, Boards::Ordinary).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.to_string(), second.to_string());
        assert_ne!(
            first,
            run_batch(AgentKind::Random, SMALL, 200, 4, Boards::Ordinary).unwrap()
        );
    }

    /// Known values: 81 of 100 gives 72.2% to 87.5%; 0 of 10 gives 0 to
    /// 27.8%; 10 of 10 gives 72.2% to 100%.
    #[test]
    fn wilson_interval_known_values() {
        let (low, high) = wilson_interval(81, 100);
        assert!(close(low, 0.722_2) && close(high, 0.874_9), "{low} {high}");
        let (low, high) = wilson_interval(0, 10);
        assert!(close(low, 0.0) && close(high, 0.277_5), "{low} {high}");
        let (low, high) = wilson_interval(10, 10);
        assert!(close(low, 0.722_5) && close(high, 1.0), "{low} {high}");
        assert_eq!(wilson_interval(0, 0), (0.0, 1.0));
    }

    /// Rules agent beats random over the same 1,000 boards.
    #[test]
    fn rules_agent_beats_random() {
        let random = run_batch(AgentKind::Random, SMALL, 1000, 0, Boards::Ordinary).unwrap();
        let rules = run_batch(AgentKind::Rules, SMALL, 1000, 0, Boards::Ordinary).unwrap();
        assert!(
            rules.win_rate() > random.win_rate(),
            "rules {} vs random {}",
            rules.win_rate(),
            random.win_rate()
        );
    }

    /// Solver agent beats rules over the same 1,000 boards.
    #[test]
    fn solver_agent_beats_rules() {
        let rules = run_batch(AgentKind::Rules, SMALL, 1000, 0, Boards::Ordinary).unwrap();
        let solver = run_batch(AgentKind::Solver, SMALL, 1000, 0, Boards::Ordinary).unwrap();
        assert!(
            solver.win_rate() > rules.win_rate(),
            "solver {} vs rules {}",
            solver.win_rate(),
            rules.win_rate()
        );
    }

    /// The fallible agent sits between the rules and solver agents over
    /// the same 1,000 boards.
    #[test]
    fn fallible_agent_is_between_rules_and_solver() {
        let [rules, fallible, solver] = [AgentKind::Rules, AgentKind::Fallible, AgentKind::Solver]
            .map(|kind| {
                run_batch(kind, SMALL, 1000, 0, Boards::Ordinary)
                    .unwrap()
                    .win_rate()
            });
        assert!(
            rules < fallible && fallible < solver,
            "rules {rules}, fallible {fallible}, solver {solver}"
        );
    }

    /// The solver wins every no-guess board, without guessing.
    #[test]
    fn solver_wins_every_no_guess_board() {
        let report = run_batch(AgentKind::Solver, SMALL, 1000, 0, Boards::NoGuess).unwrap();
        assert_eq!(report.no_guess_found + report.no_guess_missing, 1000);
        assert_eq!(report.no_guess_missing, 0);
        assert_eq!(report.won, 1000, "{report}");
        assert_eq!(report.guesses, 0, "{report}");
        let text = report.to_string();
        assert!(
            text.contains("no-guess boards    1000 found, 0 not found, "),
            "{text}"
        );
        assert_eq!(
            report,
            run_batch(AgentKind::Solver, SMALL, 1000, 0, Boards::NoGuess).unwrap()
        );
    }

    #[test]
    fn ordinary_reports_have_no_no_guess_line() {
        let report = run_batch(AgentKind::Rules, SMALL, 100, 0, Boards::Ordinary).unwrap();
        assert_eq!(report.no_guess_found + report.no_guess_missing, 0);
        assert!(!report.to_string().contains("no-guess"));
    }

    /// The solver never marks wrong, and every game reaches the mark or is
    /// lost on a mine.
    #[test]
    fn solver_on_small_boss_boards() {
        let report = run_batch(AgentKind::Solver, SMALL, 300, 0, Boards::Boss).unwrap();
        assert_eq!(report.wrong_marks, 0, "{report}");
        assert_eq!(report.abandoned, 0, "{report}");
        assert!(report.won > 150, "{report}");
        let text = report.to_string();
        for line in [
            "lost on the boss",
            "wrong marks        ",
            "boss not findable",
        ] {
            assert!(text.contains(line), "{text}");
        }
        assert!(
            !run_batch(AgentKind::Solver, SMALL, 10, 0, Boards::Ordinary)
                .unwrap()
                .to_string()
                .contains("boss")
        );
    }

    /// Release target: the solver on 1,000 boss boards 16 by 16 with 40
    /// mines never marks wrong, and every game reaches the mark or is lost
    /// on a mine. Prints the win rates the boss room is tuned from.
    #[test]
    #[ignore = "slow in debug: run with --release -- --ignored"]
    fn solver_on_boss_boards() {
        let config = BoardConfig::new(16, 16, 40);
        let report = run_batch(AgentKind::Solver, config, 1000, 0, Boards::Boss).unwrap();
        assert_eq!(report.wrong_marks, 0, "{report}");
        assert_eq!(report.abandoned, 0, "{report}");
        for (kind, config) in [
            (AgentKind::Solver, BoardConfig::new(16, 16, 40)),
            (AgentKind::Fallible, BoardConfig::new(16, 16, 40)),
            (AgentKind::Solver, BoardConfig::new(30, 16, 99)),
            (AgentKind::Fallible, BoardConfig::new(30, 16, 99)),
        ] {
            let boss = run_batch(kind, config, 1000, 0, Boards::Boss).unwrap();
            let plain = run_batch(kind, config, 1000, 0, Boards::Ordinary).unwrap();
            println!(
                "{kind} {}: boss {} (ordinary {})\n{boss}",
                board_spec(config),
                percent(boss.win_rate()),
                percent(plain.win_rate())
            );
        }
    }

    #[test]
    fn report_text() {
        let text = run_batch(AgentKind::Rules, SMALL, 50, 1, Boards::Ordinary)
            .unwrap()
            .to_string();
        assert!(text.starts_with("agent rules, board 9,9,10, 50 games, base seed 1\n"));
        assert!(text.contains("95% CI"));
    }
}
