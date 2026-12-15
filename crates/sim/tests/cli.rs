//! Runs the built `mineswept-sim` binary, one test per command-line scenario.

use std::path::PathBuf;
use std::process::{Command, Output};

fn sim(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mineswept-sim"))
        .args(args)
        .output()
        .expect("the binary runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// A path in the temp directory, unique to this test run and `name`.
fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("mineswept-sim-{}-{name}", std::process::id()))
}

fn assert_usage_error(output: &Output, expected: &str) {
    assert_eq!(output.status.code(), Some(2), "{}", stderr(output));
    let err = stderr(output);
    assert!(err.contains(expected), "{err}");
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn run_a_batch() {
    let output = sim(&["run", "--agent", "random", "--games", "50", "--seed", "3"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.starts_with("agent random, board 9,9,10, 50 games, base seed 3\n"),
        "{out}"
    );
    assert!(out.contains("95% CI"), "{out}");
}

#[test]
fn run_the_solver() {
    let output = sim(&["run", "--agent", "solver", "--games", "50", "--seed", "3"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).starts_with("agent solver, board 9,9,10, 50 games, base seed 3\n"),
        "{}",
        stdout(&output)
    );

    let path = temp_file("solver.replay");
    let played = sim(&[
        "play",
        "--agent",
        "solver",
        "--seed",
        "4",
        "--out",
        path.to_str().unwrap(),
    ]);
    assert_eq!(played.status.code(), Some(0), "{}", stderr(&played));
    let replayed = sim(&["replay", path.to_str().unwrap()]);
    assert_eq!(replayed.status.code(), Some(0), "{}", stderr(&replayed));
}

#[test]
fn no_guess_boards() {
    let output = sim(&[
        "run",
        "--agent",
        "solver",
        "--games",
        "100",
        "--seed",
        "5",
        "--no-guess",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.contains("no-guess boards    100 found, 0 not found"),
        "{out}"
    );
    assert!(out.contains("won           100  100.0%"), "{out}");

    let path = temp_file("no-guess.replay");
    let played = sim(&[
        "play",
        "--no-guess",
        "--seed",
        "8",
        "--out",
        path.to_str().unwrap(),
    ]);
    assert_eq!(played.status.code(), Some(0), "{}", stderr(&played));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("# no-guess board from base seed 8 after "),
        "{text}"
    );
    let replayed = sim(&["replay", path.to_str().unwrap()]);
    assert_eq!(replayed.status.code(), Some(0), "{}", stderr(&replayed));

    assert_usage_error(
        &sim(&["run", "--no-guess", "yes"]),
        "unexpected argument \"yes\"",
    );
}

#[test]
fn boss_report_lines() {
    let output = sim(&["run", "--agent", "solver", "--games", "100", "--boss"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    for line in [
        "lost on the boss",
        "wrong marks              0",
        "boss not findable",
    ] {
        assert!(out.contains(line), "{out}");
    }

    let path = temp_file("boss.replay");
    let played = sim(&[
        "play",
        "--boss",
        "--seed",
        "3",
        "--out",
        path.to_str().unwrap(),
    ]);
    assert_eq!(played.status.code(), Some(0), "{}", stderr(&played));
    assert!(std::fs::read_to_string(&path).unwrap().contains("\nboss\n"));
    let replayed = sim(&["replay", path.to_str().unwrap()]);
    assert_eq!(replayed.status.code(), Some(0), "{}", stderr(&replayed));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn boss_not_with_no_guess() {
    assert_usage_error(
        &sim(&["run", "--boss", "--no-guess"]),
        "--boss and --no-guess can't be combined",
    );
    assert_usage_error(
        &sim(&["play", "--seed", "1", "--no-guess", "--boss"]),
        "can't be combined",
    );
}

#[test]
fn same_batch_same_output() {
    let args = ["run", "--board", "8,8,10", "--games", "100", "--seed", "9"];
    let (first, second) = (sim(&args), sim(&args));
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(stdout(&first), stdout(&second));
}

#[test]
fn play_then_replay() {
    let path = temp_file("round-trip.replay");
    let output = sim(&["play", "--seed", "12", "--out", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stderr(&output).starts_with("rules on 9,9,10 with seed 12: "),
        "{}",
        stderr(&output)
    );

    let replayed = sim(&["replay", path.to_str().unwrap()]);
    assert_eq!(replayed.status.code(), Some(0), "{}", stderr(&replayed));
    assert!(
        stdout(&replayed).contains("as recorded"),
        "{}",
        stdout(&replayed)
    );

    // Without --out the replay goes to stdout, identically.
    let to_stdout = sim(&["play", "--seed", "12"]);
    assert_eq!(stdout(&to_stdout), std::fs::read_to_string(&path).unwrap());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn tampered_replay_exits_1() {
    let played = sim(&["play", "--seed", "5"]);
    let text = stdout(&played);
    let result = text.lines().last().unwrap();
    let flipped = if result == "result won" {
        "result lost"
    } else {
        "result won"
    };
    let path = temp_file("tampered.replay");
    std::fs::write(&path, text.replace(result, flipped)).unwrap();

    let output = sim(&["replay", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("but replaying gives"),
        "{}",
        stderr(&output)
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn unreadable_replay_exits_1() {
    let path = temp_file("unreadable.replay");
    std::fs::write(
        &path,
        "mineswept-replay 1\nboard 9,9,10\nseed 1\nagent rules\npoke 1,1\n",
    )
    .unwrap();
    let output = sim(&["replay", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("line 5:"), "{}", stderr(&output));
    std::fs::remove_file(path).unwrap();

    let missing = sim(&["replay", temp_file("missing.replay").to_str().unwrap()]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(
        stderr(&missing).contains("cannot read"),
        "{}",
        stderr(&missing)
    );
}

#[test]
fn invalid_arguments_exit_2() {
    assert_usage_error(&sim(&["run", "--board", "3,3,9"]), "3,3,9");
    assert_usage_error(&sim(&["run", "--agent", "oracle"]), "unknown agent");
    assert_usage_error(&sim(&["solve"]), "unknown command");
    assert_usage_error(&sim(&["play"]), "--seed");
    assert_usage_error(&sim(&["run", "--games", "0"]), "--games");
    assert_usage_error(&sim(&["run", "--games"]), "needs a value");
    assert_usage_error(&sim(&[]), "no command");
}

#[test]
fn help_exits_0() {
    let output = sim(&["help"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout(&output).contains("mineswept-sim run"));
}

#[test]
fn runs_prints_run_statistics() {
    let output = sim(&[
        "runs", "--agent", "rules", "--path", "random", "--runs", "50", "--seed", "3",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.starts_with("agent rules, path random, 50 runs, base seed 3\n"),
        "{out}"
    );
    assert!(out.contains("ended on floor"), "{out}");
    assert!(out.contains("health left after a win"), "{out}");
}

#[test]
fn runs_default_to_the_solver_and_cautious_paths() {
    let output = sim(&["runs", "--runs", "3"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.starts_with("agent solver, path cautious, 3 runs, base seed 0\n"),
        "{out}"
    );
}

#[test]
fn runs_reject_bad_arguments() {
    assert_usage_error(
        &sim(&["runs", "--path", "bold"]),
        "unknown path policy \"bold\"",
    );
    assert_usage_error(&sim(&["runs", "--runs", "0"]), "--runs must be at least 1");
    assert_usage_error(&sim(&["runs", "--board", "9,9,10"]), "board");
}

#[test]
fn runs_spend_hints() {
    let output = sim(&["runs", "--agent", "rules", "--hints", "--runs", "50"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.starts_with("agent rules, path cautious, hints on, 50 runs, base seed 0\n"),
        "{out}"
    );
    let used: f64 = out
        .lines()
        .find_map(|line| line.strip_prefix("hints used per run"))
        .expect("a hints line")
        .trim()
        .parse()
        .unwrap();
    assert!(used > 0.0, "{out}");
    for line in [
        "gold earned per run",
        "gold spent per run",
        "charges bought per run",
        "healing bought per run",
        "relics gained per run",
    ] {
        assert!(out.contains(line), "{line}: {out}");
    }
}

#[test]
fn runs_with_the_fallible_agent() {
    let output = sim(&["runs", "--agent", "fallible", "--runs", "20"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.starts_with("agent fallible, path cautious, 20 runs, base seed 0\n"),
        "{out}"
    );
}

#[test]
fn runs_skip_purchases() {
    let output = sim(&["runs", "--hints", "--skip-buy", "hint,heal", "--runs", "30"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.starts_with(
            "agent solver, path cautious, hints on, skipping hint,heal, 30 runs, base seed 0\n"
        ),
        "{out}"
    );
    for line in [
        "charges bought per run    0.00",
        "healing bought per run    0.00",
        "floors cleared per run",
        "shop visits per run",
        "visits with a purchase",
        "visits left wanting",
    ] {
        assert!(out.contains(line), "{line}: {out}");
    }
    assert_usage_error(
        &sim(&["runs", "--skip-buy", "sword"]),
        "unknown shop item \"sword\"",
    );
}

#[test]
fn runs_buy_first() {
    let output = sim(&[
        "runs",
        "--agent",
        "fallible",
        "--hints",
        "--skip-buy",
        "hint",
        "--buy-first",
        "relic",
        "--runs",
        "50",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.starts_with(
            "agent fallible, path cautious, hints on, skipping hint, buying relic first, 50 runs, base seed 0\n"
        ),
        "{out}"
    );
    assert!(out.contains("charges bought per run    0.00"), "{out}");
    let relics = out
        .lines()
        .find_map(|line| line.strip_prefix("relics bought per run"))
        .and_then(|rest| rest.trim().parse::<f64>().ok())
        .expect("a relics bought line");
    assert!(relics > 0.0, "{out}");
    assert_usage_error(
        &sim(&["runs", "--buy-first", "sword"]),
        "unknown shop item \"sword\"",
    );
}

#[test]
fn runs_write_a_profile() {
    let path = temp_file("runs.profile");
    let args = ["runs", "--runs", "50", "--seed", "3"];
    let with = sim(&[&args[..], &["--profile", path.to_str().unwrap()]].concat());
    assert_eq!(with.status.code(), Some(0), "{}", stderr(&with));
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let profile = mineswept_meta::Profile::from_text(&text).expect("a readable profile");
    assert_eq!(profile.runs, 50, "{text}");
    assert!(profile.wins > 0, "{text}");
    assert!(
        profile.milestones.contains(&mineswept_meta::Milestone::Win),
        "{text}"
    );
    assert!(text.contains("milestone win\n"), "{text}");
    let won_line = format!("won        {:>6}", profile.wins);
    assert!(
        stdout(&with).contains(&won_line),
        "{text}\n{}",
        stdout(&with)
    );

    // The statistics don't change with --profile.
    let without = sim(&args);
    assert_eq!(stdout(&with), stdout(&without));
}

#[test]
fn unwritable_profile_exits_1() {
    let path = temp_file("missing-dir").join("runs.profile");
    let output = sim(&["runs", "--runs", "5", "--profile", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("cannot write profile"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn default_setup_unchanged() {
    let args = ["runs", "--runs", "50", "--seed", "2"];
    let plain = sim(&args);
    let standard = sim(&[&args[..], &["--loadout", "standard"]].concat());
    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(stdout(&plain), stdout(&standard));
    assert!(!stdout(&plain).contains("loadout"));
}

#[test]
fn runs_with_a_loadout() {
    let output = sim(&["runs", "--loadout", "hoarder", "--runs", "50"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.lines().next().unwrap().contains(", loadout hoarder,"),
        "{out}"
    );
    let spent: f64 = out
        .lines()
        .find_map(|line| line.strip_prefix("gold spent per run"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert!(spent > 0.0, "{out}");
}

#[test]
fn runs_with_pools_named() {
    let output = sim(&[
        "runs",
        "--relics",
        "heart,purse,satchel,charm",
        "--events",
        "herbalist,prospector,tinker",
        "--runs",
        "50",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let header = stdout(&output).lines().next().unwrap().to_owned();
    assert!(
        header.contains(", relics heart+purse+satchel+charm"),
        "{header}"
    );
    assert!(header.contains(", events "), "{header}");
    for event in ["herbalist", "prospector", "tinker"] {
        assert!(header.contains(event), "{header}");
    }
    assert!(!header.contains("loadout"), "{header}");
}

#[test]
fn runs_reject_unknown_setup_names() {
    assert_usage_error(
        &sim(&["runs", "--loadout", "knight"]),
        "unknown loadout \"knight\"",
    );
    assert_usage_error(
        &sim(&["runs", "--relics", "heart,sword"]),
        "unknown relic \"sword\"",
    );
    assert_usage_error(
        &sim(&["runs", "--events", "party"]),
        "unknown event \"party\"",
    );
}

#[test]
fn progress_printed() {
    let output = sim(&["progress", "--runs", "50"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().skip(1).take(7).collect();
    let names = [
        "floor-3",
        "floor-5",
        "two-elites",
        "three-puzzles",
        "three-relics",
        "hoard",
        "win",
    ];
    for (line, name) in lines.iter().zip(names) {
        assert!(line.starts_with(name), "{text}");
        assert!(
            line.ends_with("not earned") || line.contains(" run "),
            "{text}"
        );
    }
    assert_eq!(lines.len(), 7, "{text}");
    assert_eq!(text, stdout(&sim(&["progress", "--runs", "50"])));
}

#[test]
fn progress_rejects_bad_arguments() {
    for args in [
        &["progress", "--runs", "0"][..],
        &["progress", "--hints"],
        &["progress", "--agent", "wizard"],
    ] {
        assert_eq!(sim(args).status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn level_runs() {
    let args = ["runs", "--runs", "50", "--seed", "1"];
    let plain = sim(&args);
    let level_0 = sim(&[&args[..], &["--level", "0"]].concat());
    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(stdout(&plain), stdout(&level_0));
    let level_4 = sim(&[&args[..], &["--level", "4"]].concat());
    assert_eq!(level_4.status.code(), Some(0), "{}", stderr(&level_4));
    let header = stdout(&level_4).lines().next().unwrap().to_owned();
    assert!(header.contains(", level 4,"), "{header}");
    let won = |text: &str| -> u32 {
        let line = text.lines().find(|l| l.starts_with("won ")).unwrap();
        line.split_whitespace().nth(1).unwrap().parse().unwrap()
    };
    assert!(
        won(&stdout(&level_4)) < won(&stdout(&plain)),
        "{}\n{}",
        stdout(&plain),
        stdout(&level_4)
    );
}

#[test]
fn level_above_the_ladder() {
    for level in ["6", "-1", "one"] {
        let output = sim(&["runs", "--runs", "5", "--level", level]);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{level}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn profile_at_a_locked_level() {
    let path = temp_file("locked.profile");
    let output = sim(&[
        "runs",
        "--runs",
        "5",
        "--level",
        "1",
        "--profile",
        path.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("hasn't opened level 1"),
        "{}",
        stderr(&output)
    );
    assert!(!path.exists());
}
