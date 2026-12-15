//! Replays: a game saved as text, and checked by playing it again.
//!
//! ```text
//! mineswept-replay 1
//! board 9,9,10
//! seed 1234567890
//! agent rules
//! reveal 4,4
//! flag 0,1
//! result won
//! ```
//!
//! The version line comes first, then `board`, `seed`, a `boss` line for a
//! boss board, and `agent`, then one action per line (`reveal X,Y`,
//! `flag X,Y` to toggle a flag, `chord X,Y`, `mark X,Y` for the boss mark),
//! then the `result` line: `won`, `lost` or `abandoned`. Replays without the
//! `boss` line, those recorded before boss boards among them, are ordinary
//! boards. Blank lines and
//! lines starting with `#` are ignored. The `agent` line is for people:
//! replaying needs only the board, the seed and the actions.

use std::error::Error;
use std::fmt::{self, Write as _};

use mineswept_core::{Action, Board, BoardConfig, BoardStatus, ConfigError, MineHits, Pos};

use crate::game::{GameRecord, Outcome};
use crate::{board_spec, parse_board};

/// The replay format version this crate writes and reads.
pub const FORMAT_VERSION: u32 = 1;

const MAGIC: &str = "mineswept-replay";

/// How a game ended, as a replay records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ending {
    /// Every safe tile was uncovered.
    Won,
    /// A mine was uncovered.
    Lost,
    /// An action was refused, or the actions ran out before the game ended.
    Abandoned,
}

impl Ending {
    /// `won`, `lost` or `abandoned`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Won => "won",
            Self::Lost => "lost",
            Self::Abandoned => "abandoned",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        [Self::Won, Self::Lost, Self::Abandoned]
            .into_iter()
            .find(|ending| ending.name() == name)
    }
}

impl From<Outcome> for Ending {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Won => Self::Won,
            Outcome::Lost => Self::Lost,
            Outcome::Abandoned(_) => Self::Abandoned,
        }
    }
}

impl fmt::Display for Ending {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A saved game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replay {
    /// The board size.
    pub config: BoardConfig,
    /// The board's seed.
    pub seed: u64,
    /// Whether the board is a boss board.
    pub boss: bool,
    /// The name of the agent that played; informational.
    pub agent: String,
    /// Every action, in order.
    pub actions: Vec<Action>,
    /// How the game ended when it was recorded.
    pub ending: Ending,
}

/// The replay of `record`, played by `agent`, as text. For a game that
/// asked for a no-guess board, a comment after the version line names the
/// base seed and the attempts; replaying ignores it.
#[must_use]
pub fn record_text(record: &GameRecord, agent: &str) -> String {
    let text = Replay::from_record(record, agent).to_text();
    let Some(no_guess) = record.no_guess else {
        return text;
    };
    let note = if no_guess.found {
        format!(
            "# no-guess board from base seed {} after {} attempts",
            no_guess.base_seed, no_guess.attempts
        )
    } else {
        format!(
            "# no no-guess board from base seed {} in {} attempts: an ordinary board",
            no_guess.base_seed, no_guess.attempts
        )
    };
    match text.split_once('\n') {
        Some((version, rest)) => format!("{version}\n{note}\n{rest}"),
        None => text,
    }
}

/// The result of replaying a [`Replay`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Check {
    /// The ending the replay recorded.
    pub recorded: Ending,
    /// The ending playing the actions again gave.
    pub actual: Ending,
}

impl Check {
    /// Whether the replay reproduced its recorded ending.
    #[must_use]
    pub fn matches(self) -> bool {
        self.recorded == self.actual
    }
}

/// A replay that can't be read: the line at fault (counted from 1) and what
/// is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// The line number, counted from 1. For a missing line, one past the end.
    pub line: usize,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl Error for ParseError {}

impl Replay {
    /// The replay of a played game.
    #[must_use]
    pub fn from_record(record: &GameRecord, agent: &str) -> Self {
        Self {
            config: record.config,
            seed: record.seed,
            boss: record.boss.is_some(),
            agent: agent.to_owned(),
            actions: record.actions().collect(),
            ending: record.outcome.into(),
        }
    }

    /// The replay as text, in the format described in the module docs.
    ///
    /// [`record_text`] also notes how a no-guess board was found.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut text = format!(
            "{MAGIC} {FORMAT_VERSION}\nboard {}\nseed {}\n{}agent {}\n",
            board_spec(self.config),
            self.seed,
            if self.boss { "boss\n" } else { "" },
            self.agent
        );
        for action in &self.actions {
            let (verb, pos) = match *action {
                Action::Reveal(pos) => ("reveal", pos),
                Action::ToggleFlag(pos) => ("flag", pos),
                Action::Chord(pos) => ("chord", pos),
                Action::MarkBoss(pos) => ("mark", pos),
            };
            // Writing to a String cannot fail.
            let _ = writeln!(text, "{verb} {},{}", pos.x, pos.y);
        }
        let _ = writeln!(text, "result {}", self.ending);
        text
    }

    /// Reads a replay from text.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] naming the first line that isn't what the
    /// format expects there.
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        let mut lines = text
            .lines()
            .enumerate()
            .map(|(index, line)| (index + 1, line.trim()))
            .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'));
        let end = text.lines().count() + 1;
        let mut next = |what: &str| {
            lines.next().ok_or_else(|| ParseError {
                line: end,
                message: format!("missing {what}"),
            })
        };

        let (line, version) = next("the version line")?;
        let version = field(line, version, MAGIC, "the version line")?;
        if version != FORMAT_VERSION.to_string() {
            return Err(error(
                line,
                format!(
                    "unsupported replay version {version:?} (this build reads {FORMAT_VERSION})"
                ),
            ));
        }
        let (line, board) = next("the board line")?;
        let config = parse_board(field(line, board, "board", "the board line")?)
            .map_err(|message| error(line, message))?;
        let (line, seed) = next("the seed line")?;
        let seed = field(line, seed, "seed", "the seed line")?;
        let seed = seed
            .parse()
            .map_err(|_| error(line, format!("{seed:?} is not a valid seed")))?;
        let (mut line, mut agent) = next("the agent line")?;
        let boss = agent == "boss";
        if boss {
            (line, agent) = next("the agent line")?;
        }
        let agent = field(line, agent, "agent", "the agent line")?.to_owned();

        let mut actions = Vec::new();
        let ending = loop {
            let (line, text) = next("the result line")?;
            if let Some(result) = text.strip_prefix("result ") {
                break Ending::from_name(result.trim()).ok_or_else(|| {
                    error(line, format!("{result:?} is not won, lost or abandoned"))
                })?;
            }
            actions.push(parse_action(text).ok_or_else(|| {
                error(
                    line,
                    format!(
                        "expected \"reveal X,Y\", \"flag X,Y\", \"chord X,Y\", \"mark X,Y\" or \"result ...\", found {text:?}"
                    ),
                )
            })?);
        };
        drop(next);
        if let Some((line, text)) = lines.next() {
            return Err(error(
                line,
                format!("unexpected {text:?} after the result line"),
            ));
        }
        Ok(Self {
            config,
            seed,
            boss,
            agent,
            actions,
            ending,
        })
    }

    /// Plays the actions on a fresh board and compares the ending with the
    /// recorded one.
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] when the replay's board size is not
    /// playable.
    pub fn check(&self) -> Result<Check, ConfigError> {
        let (_, actual) = run(self.config, self.seed, self.boss, &self.actions)?;
        Ok(Check {
            recorded: self.ending,
            actual,
        })
    }
}

/// Plays `actions` on a fresh board, a boss board if `boss`. The ending is `abandoned` when an
/// action is refused (later actions are not played) or when the board is
/// still in play after the last action.
///
/// # Errors
///
/// Returns a [`ConfigError`] when `config` is not a playable board.
pub fn run(
    config: BoardConfig,
    seed: u64,
    boss: bool,
    actions: &[Action],
) -> Result<(Board, Ending), ConfigError> {
    let mut board = if boss {
        Board::with_boss(config, seed, MineHits::Lose)?
    } else {
        Board::new(config, seed)?
    };
    for &action in actions {
        if board.apply(action).is_err() {
            return Ok((board, Ending::Abandoned));
        }
    }
    let ending = match board.status() {
        BoardStatus::Won => Ending::Won,
        BoardStatus::Lost => Ending::Lost,
        BoardStatus::NotStarted | BoardStatus::InProgress | BoardStatus::AwaitingMark => {
            Ending::Abandoned
        }
    };
    Ok((board, ending))
}

fn error(line: usize, message: String) -> ParseError {
    ParseError { line, message }
}

/// The value of a `key value` line.
fn field<'a>(line: usize, text: &'a str, key: &str, what: &str) -> Result<&'a str, ParseError> {
    text.strip_prefix(key)
        .and_then(|rest| rest.strip_prefix(' '))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            error(
                line,
                format!("expected {what} (\"{key} ...\"), found {text:?}"),
            )
        })
}

fn parse_action(text: &str) -> Option<Action> {
    let (verb, pos) = text.split_once(' ')?;
    let (x, y) = pos.trim().split_once(',')?;
    let pos = Pos::new(x.trim().parse().ok()?, y.trim().parse().ok()?);
    match verb {
        "reveal" => Some(Action::Reveal(pos)),
        "flag" => Some(Action::ToggleFlag(pos)),
        "chord" => Some(Action::Chord(pos)),
        "mark" => Some(Action::MarkBoss(pos)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::AgentKind;
    use crate::game::play;

    const SMALL: BoardConfig = BoardConfig::new(9, 9, 10);

    #[test]
    fn no_guess_replays_round_trip_with_a_note() {
        use crate::game::{Boards, play_boards};

        for seed in 0..20 {
            let kind = AgentKind::Rules;
            let record =
                play_boards(SMALL, seed, kind.build(seed).as_mut(), Boards::NoGuess).unwrap();
            let no_guess = record
                .no_guess
                .expect("the game asked for a no-guess board");
            assert!(no_guess.found);
            let text = record_text(&record, kind.name());
            let note = format!(
                "# no-guess board from base seed {seed} after {} attempts",
                no_guess.attempts
            );
            assert_eq!(text.lines().nth(1), Some(note.as_str()), "{text}");
            let replay = Replay::parse(&text).unwrap();
            assert_eq!(replay, Replay::from_record(&record, kind.name()));
            assert_eq!(replay.seed, record.seed);
            assert!(replay.check().unwrap().matches(), "seed {seed}");
        }
        // Ordinary games get no note.
        let record = play(SMALL, 1, AgentKind::Rules.build(1).as_mut()).unwrap();
        assert!(!record_text(&record, "rules").contains('#'));
    }

    fn replay_of(kind: AgentKind, seed: u64) -> Replay {
        let record = play(SMALL, seed, kind.build(seed).as_mut()).unwrap();
        Replay::from_record(&record, kind.name())
    }

    fn first_with(ending: Ending) -> Replay {
        AgentKind::ALL
            .into_iter()
            .flat_map(|kind| (0..100).map(move |seed| replay_of(kind, seed)))
            .find(|replay| replay.ending == ending)
            .expect("some game ends that way")
    }

    #[test]
    fn won_and_lost_games_round_trip() {
        for ending in [Ending::Won, Ending::Lost] {
            let replay = first_with(ending);
            let parsed = Replay::parse(&replay.to_text()).unwrap();
            assert_eq!(parsed, replay);
            let check = parsed.check().unwrap();
            assert!(check.matches(), "{check:?}");
            assert_eq!(check.actual, ending);
        }
    }

    #[test]
    fn abandoned_game_round_trips() {
        let mut replay = first_with(Ending::Won);
        // A refused action: revealing the first tile again.
        replay.actions.truncate(1);
        replay.actions.push(replay.actions[0]);
        replay.ending = Ending::Abandoned;
        let parsed = Replay::parse(&replay.to_text()).unwrap();
        assert_eq!(parsed.check().unwrap().actual, Ending::Abandoned);
        // Actions that stop before the end also count as abandoned.
        replay.actions.truncate(1);
        assert!(replay.check().unwrap().matches());
    }

    #[test]
    fn tampered_replay_mismatches() {
        let mut replay = first_with(Ending::Won);
        replay.actions.pop();
        let check = replay.check().unwrap();
        assert!(!check.matches());
        assert_eq!(
            (check.recorded, check.actual),
            (Ending::Won, Ending::Abandoned)
        );
    }

    #[test]
    fn text_format() {
        let replay = Replay {
            config: SMALL,
            seed: 42,
            boss: false,
            agent: "rules".into(),
            actions: vec![
                Action::Reveal(Pos::new(4, 4)),
                Action::ToggleFlag(Pos::new(0, 1)),
                Action::Chord(Pos::new(2, 3)),
            ],
            ending: Ending::Lost,
        };
        let text = "mineswept-replay 1\nboard 9,9,10\nseed 42\nagent rules\n\
                    reveal 4,4\nflag 0,1\nchord 2,3\nresult lost\n";
        assert_eq!(replay.to_text(), text);
        let commented = format!(
            "# a comment\n\n{}\n# trailing\n",
            text.replace("flag", "  flag")
        );
        assert_eq!(Replay::parse(&commented).unwrap(), replay);
    }

    /// Boss games, ended by a mark or on the boss, round trip.
    #[test]
    fn boss_round_trip() {
        use crate::game::{Boards, play_boards};

        let mut marked = 0;
        for seed in 0..30 {
            let kind = AgentKind::Solver;
            let record = play_boards(SMALL, seed, kind.build(seed).as_mut(), Boards::Boss).unwrap();
            let text = record_text(&record, kind.name());
            assert_eq!(text.lines().nth(3), Some("boss"), "{text}");
            if text.contains("\nmark ") {
                marked += 1;
            }
            let replay = Replay::parse(&text).unwrap();
            assert!(replay.boss);
            assert_eq!(replay, Replay::from_record(&record, kind.name()));
            assert!(replay.check().unwrap().matches(), "seed {seed}");
            // Read as an ordinary board, the mark is refused.
            if text.contains("\nmark ") {
                let ordinary = Replay::parse(&text.replace("\nboss\n", "\n")).unwrap();
                assert_eq!(ordinary.check().unwrap().actual, Ending::Abandoned);
            }
        }
        assert!(marked > 15, "only {marked} games reached the mark");
    }

    /// A replay recorded before boss boards existed, kept as it was written.
    #[test]
    fn older_replay() {
        let text = include_str!("../tests/fixtures/before-boss.replay");
        let replay = Replay::parse(text).unwrap();
        assert!(!replay.boss);
        let check = replay.check().unwrap();
        assert!(check.matches(), "{check:?}");
        assert_eq!(replay.to_text(), text);
    }

    fn parse_error(text: &str) -> ParseError {
        Replay::parse(text).expect_err("should not parse")
    }

    #[test]
    fn unreadable_replays_name_the_line() {
        let good =
            "mineswept-replay 1\nboard 9,9,10\nseed 42\nagent rules\nreveal 4,4\nresult won\n";
        assert!(Replay::parse(good).is_ok());

        let bad_version = parse_error(&good.replace("replay 1", "replay 2"));
        assert_eq!(bad_version.line, 1);
        assert!(bad_version.message.contains("version"), "{bad_version}");

        let missing_header = parse_error(&good.replace("seed 42\n", ""));
        assert_eq!(missing_header.line, 3);
        assert!(missing_header.message.contains("seed"), "{missing_header}");

        let bad_board = parse_error(&good.replace("9,9,10", "3,3,9"));
        assert_eq!(bad_board.line, 2);

        let bad_action = parse_error(&good.replace("reveal 4,4", "poke 4,4"));
        assert_eq!(bad_action.line, 5);
        assert!(bad_action.message.contains("reveal X,Y"), "{bad_action}");

        let bad_result = parse_error(&good.replace("result won", "result tied"));
        assert_eq!(bad_result.line, 6);

        let no_result = parse_error(&good.replace("result won\n", ""));
        assert_eq!(no_result.line, 6);
        assert!(no_result.message.contains("result"), "{no_result}");

        let trailing = parse_error(&format!("{good}reveal 1,1\n"));
        assert_eq!(trailing.line, 7);

        assert_eq!(parse_error("").line, 1);
    }
}
