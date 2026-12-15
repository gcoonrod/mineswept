//! The `mineswept-sim` command: play boards headless, print statistics,
//! save and check replays. Run `mineswept-sim help` for usage.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

use mineswept_core::BoardConfig;
use mineswept_run::{EventPool, MAX_LEVEL, RelicPool, RunSetup};
use mineswept_sim::{
    AgentKind, Boards, PathKind, Replay, RunOptions, Skip, board_spec, event_from_name,
    item_from_name, loadout_from_name, parse_board, play_boards, progress, record_text,
    relic_from_name, run_batch, run_runs,
};

const USAGE: &str = "\
usage:
  mineswept-sim run    [--agent rules|random|solver|fallible] [--board W,H,M] [--games N] [--seed S] [--no-guess|--boss]
  mineswept-sim play   [--agent rules|random|solver|fallible] [--board W,H,M] --seed S [--out FILE] [--no-guess|--boss]
  mineswept-sim replay FILE
  mineswept-sim runs   [--agent rules|random|solver|fallible] [--path random|cautious] [--runs N] [--seed S] [--hints]
                       [--skip-buy hint,heal,relic] [--buy-first hint|heal|relic] [--profile FILE]
                       [--loadout standard|scout|hoarder] [--relics R,R,...] [--events E,E,...] [--level 0-5]
  mineswept-sim progress [--agent rules|random|solver|fallible] [--path random|cautious] [--runs N] [--seed S]

  run     play N seeded games (default 1000, base seed 0) and print statistics
  play    play the game with seed S and write its replay to FILE or stdout
  replay  play a replay file again and check it ends as recorded
  runs    play N seeded runs (default 1000, base seed 0) and print statistics:
          the agent plays each room, the path policy picks the next room
  progress play N seeded runs (default 200, base seed 0) from one new profile,
          each with the content unlocked so far, and print the run that
          earned each milestone

  --agent defaults to rules, but to solver for runs and progress; --path to
          cautious
  --board defaults to 9,9,10 (W wide, H high, M mines)
  --no-guess swaps each board, at its first reveal, for one that can be won
             without guessing, searched from the game's seed
  --boss     plays boss boards: one mine is the boss, counting 2 in the
             numbers, and a cleared board is won by marking it; the
             solver's recommended mark is played, whatever the agent
  --hints    in runs, spends a hint charge instead of each guess while any
             are left, and plays the hint
  --skip-buy in runs, never buys these shop items (comma-separated)
  --buy-first in runs, buys this shop item before any other whenever it can
  --profile  in runs, records every run in a new player profile and writes
             it to FILE after the batch, replacing any file there
  --loadout  in runs, what each run starts with (default standard)
  --relics   in runs, the only relics runs may draw (comma-separated, e.g.
             heart,purse,satchel,charm; default every relic)
  --events   in runs, the only events maps may place (comma-separated, e.g.
             herbalist,prospector,tinker; default every event)
  --level    in runs, the ladder level every run is played at, 0 to 5
             (default 0); not with --profile above 0";

/// Why the command failed.
enum Failure {
    /// Bad arguments: exit status 2, with usage.
    Usage(String),
    /// The work itself failed: exit status 1.
    Failed(String),
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Usage(message)) => {
            eprintln!("error: {message}\n\n{USAGE}");
            ExitCode::from(2)
        }
        Err(Failure::Failed(message)) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), Failure> {
    let Some((command, rest)) = args.split_first() else {
        return Err(Failure::Usage("no command given".into()));
    };
    match command.as_str() {
        "run" => run_command(&Flags::parse(
            rest,
            &["agent", "board", "games", "seed"],
            &["no-guess", "boss"],
        )?),
        "play" => play_command(&Flags::parse(
            rest,
            &["agent", "board", "seed", "out"],
            &["no-guess", "boss"],
        )?),
        "runs" => runs_command(&Flags::parse(
            rest,
            &[
                "agent",
                "path",
                "runs",
                "seed",
                "skip-buy",
                "buy-first",
                "profile",
                "loadout",
                "relics",
                "events",
                "level",
            ],
            &["hints"],
        )?),
        "progress" => progress_command(&Flags::parse(
            rest,
            &["agent", "path", "runs", "seed"],
            &[],
        )?),
        "replay" => match rest {
            [file] => replay_command(file),
            _ => Err(Failure::Usage("replay takes exactly one file".into())),
        },
        "help" | "--help" | "-h" => emit(&format!("{USAGE}\n")),
        other => Err(Failure::Usage(format!("unknown command {other:?}"))),
    }
}

/// `--key value` flags, and `--switch` flags that take no value.
struct Flags(HashMap<String, String>);

impl Flags {
    fn parse(args: &[String], allowed: &[&str], switches: &[&str]) -> Result<Self, Failure> {
        let mut flags = HashMap::new();
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            if let Some(switch) = arg.strip_prefix("--").filter(|key| switches.contains(key)) {
                if flags.insert(switch.to_owned(), String::new()).is_some() {
                    return Err(Failure::Usage(format!("{arg} is given twice")));
                }
                continue;
            }
            let Some(key) = arg.strip_prefix("--").filter(|key| allowed.contains(key)) else {
                return Err(Failure::Usage(format!("unexpected argument {arg:?}")));
            };
            let Some(value) = args.next() else {
                return Err(Failure::Usage(format!("{arg} needs a value")));
            };
            if flags.insert(key.to_owned(), value.clone()).is_some() {
                return Err(Failure::Usage(format!("{arg} is given twice")));
            }
        }
        Ok(Self(flags))
    }

    fn boards(&self) -> Result<Boards, Failure> {
        match (self.0.contains_key("no-guess"), self.0.contains_key("boss")) {
            (true, true) => Err(Failure::Usage(
                "--boss and --no-guess can't be combined".into(),
            )),
            (true, false) => Ok(Boards::NoGuess),
            (false, true) => Ok(Boards::Boss),
            (false, false) => Ok(Boards::Ordinary),
        }
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }

    fn agent(&self) -> Result<AgentKind, Failure> {
        self.agent_or("rules")
    }

    fn agent_or(&self, default: &str) -> Result<AgentKind, Failure> {
        let name = self.get("agent").unwrap_or(default);
        AgentKind::from_name(name).ok_or_else(|| Failure::Usage(format!("unknown agent {name:?}")))
    }

    fn path(&self) -> Result<PathKind, Failure> {
        let name = self.get("path").unwrap_or("cautious");
        PathKind::from_name(name)
            .ok_or_else(|| Failure::Usage(format!("unknown path policy {name:?}")))
    }

    fn board(&self) -> Result<BoardConfig, Failure> {
        parse_board(self.get("board").unwrap_or("9,9,10")).map_err(Failure::Usage)
    }

    /// The run setup from `--loadout`, `--relics` and `--events`.
    fn setup(&self) -> Result<RunSetup, Failure> {
        let mut setup = RunSetup::DEFAULT;
        if let Some(name) = self.get("loadout") {
            setup.loadout = loadout_from_name(name)
                .ok_or_else(|| Failure::Usage(format!("unknown loadout {name:?}")))?;
        }
        if let Some(list) = self.get("relics") {
            setup.relics = list
                .split(',')
                .map(|name| {
                    relic_from_name(name)
                        .ok_or_else(|| Failure::Usage(format!("unknown relic {name:?}")))
                })
                .collect::<Result<RelicPool, _>>()?;
        }
        if let Some(list) = self.get("events") {
            setup.events = list
                .split(',')
                .map(|name| {
                    event_from_name(name)
                        .ok_or_else(|| Failure::Usage(format!("unknown event {name:?}")))
                })
                .collect::<Result<EventPool, _>>()?;
        }
        if let Some(level) = self.number::<u8>("level")? {
            if level > MAX_LEVEL {
                return Err(Failure::Usage(format!(
                    "--level {level} is above the ladder (0 to {MAX_LEVEL})"
                )));
            }
            setup.level = level;
        }
        Ok(setup)
    }

    fn number<T: std::str::FromStr>(&self, key: &str) -> Result<Option<T>, Failure> {
        self.get(key)
            .map(|value| {
                value
                    .parse()
                    .map_err(|_| Failure::Usage(format!("--{key} {value:?} is not a valid number")))
            })
            .transpose()
    }
}

fn run_command(flags: &Flags) -> Result<(), Failure> {
    let agent = flags.agent()?;
    let config = flags.board()?;
    let games = flags.number::<u32>("games")?.unwrap_or(1000);
    if games == 0 {
        return Err(Failure::Usage("--games must be at least 1".into()));
    }
    let seed = flags.number::<u64>("seed")?.unwrap_or(0);
    let report = run_batch(agent, config, games, seed, flags.boards()?)
        .map_err(|error| Failure::Usage(error.to_string()))?;
    emit(&report.to_string())
}

fn runs_command(flags: &Flags) -> Result<(), Failure> {
    let agent = flags.agent_or("solver")?;
    let path = flags.path()?;
    let runs = flags.number::<u32>("runs")?.unwrap_or(1000);
    if runs == 0 {
        return Err(Failure::Usage("--runs must be at least 1".into()));
    }
    let seed = flags.number::<u64>("seed")?.unwrap_or(0);
    let mut options = RunOptions {
        hints: flags.0.contains_key("hints"),
        skip: Skip::NONE,
        first: None,
        setup: flags.setup()?,
    };
    if let Some(list) = flags.get("skip-buy") {
        for name in list.split(',') {
            let item = item_from_name(name)
                .ok_or_else(|| Failure::Usage(format!("unknown shop item {name:?}")))?;
            options.skip = options.skip.with(item);
        }
    }
    if let Some(name) = flags.get("buy-first") {
        let item = item_from_name(name)
            .ok_or_else(|| Failure::Usage(format!("unknown shop item {name:?}")))?;
        options.first = Some(item);
    }
    if options.setup.level > 0 && flags.get("profile").is_some() {
        return Err(Failure::Usage(format!(
            "--profile needs level 0: a new profile hasn't opened level {}",
            options.setup.level
        )));
    }
    let report = run_runs(agent, path, options, runs, seed);
    emit(&report.to_string())?;
    if let Some(path) = flags.get("profile") {
        fs::write(path, report.profile.to_text())
            .map_err(|error| Failure::Failed(format!("cannot write profile {path}: {error}")))?;
    }
    Ok(())
}

fn progress_command(flags: &Flags) -> Result<(), Failure> {
    let agent = flags.agent_or("solver")?;
    let path = flags.path()?;
    let runs = flags.number::<u32>("runs")?.unwrap_or(200);
    if runs == 0 {
        return Err(Failure::Usage("--runs must be at least 1".into()));
    }
    let seed = flags.number::<u64>("seed")?.unwrap_or(0);
    emit(&progress(agent, path, runs, seed).to_string())
}

fn play_command(flags: &Flags) -> Result<(), Failure> {
    let agent = flags.agent()?;
    let config = flags.board()?;
    let Some(seed) = flags.number::<u64>("seed")? else {
        return Err(Failure::Usage("play needs --seed".into()));
    };
    let record = play_boards(config, seed, agent.build(seed).as_mut(), flags.boards()?)
        .map_err(|error| Failure::Usage(error.to_string()))?;
    let text = record_text(&record, agent.name());
    match flags.get("out") {
        Some(path) => fs::write(path, text)
            .map_err(|error| Failure::Failed(format!("cannot write {path}: {error}")))?,
        None => emit(&text)?,
    }
    let guesses = record.guesses();
    eprintln!(
        "{agent} on {} with seed {seed}: {} after {} actions ({guesses} {})",
        board_spec(config),
        record.outcome.name(),
        record.moves.len(),
        if guesses == 1 { "guess" } else { "guesses" },
    );
    Ok(())
}

fn replay_command(path: &str) -> Result<(), Failure> {
    let text = fs::read_to_string(path)
        .map_err(|error| Failure::Failed(format!("cannot read {path}: {error}")))?;
    let replay =
        Replay::parse(&text).map_err(|error| Failure::Failed(format!("{path}: {error}")))?;
    let check = replay
        .check()
        .map_err(|error| Failure::Failed(format!("{path}: {error}")))?;
    if check.matches() {
        emit(&format!(
            "{path}: {} after {} actions, as recorded\n",
            check.actual,
            replay.actions.len()
        ))
    } else {
        Err(Failure::Failed(format!(
            "{path}: recorded {}, but replaying gives {}",
            check.recorded, check.actual
        )))
    }
}

/// Writes `text` to stdout. A reader that closed the pipe early (`| head`)
/// is not an error.
fn emit(text: &str) -> Result<(), Failure> {
    let mut out = io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            Err(Failure::Failed(format!("cannot write output: {error}")))
        }
        _ => Ok(()),
    }
}
