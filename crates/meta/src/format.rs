//! The profile save format: short, versioned, line-based text.
//!
//! The first line is `mineswept-profile` and the format version. The four
//! totals follow, `runs N`, `wins N`, `elites N` and `puzzles N`, each
//! exactly once, then one `level L runs N wins N best F` line for each level
//! played at, in increasing order of level, then one `milestone NAME` line
//! for each milestone earned, in the order of [`Milestone::ALL`]. Blank lines
//! and lines starting with `#` are ignored.
//!
//! Version 1 had no milestone lines. It still reads: the profile read has
//! the milestones that follow from its records (Floor 3, Floor 5, Three
//! puzzles, Win), and is written back as version 2. In version 2, those
//! milestones must be present exactly when the records hold them, Two elites
//! needs 2 elites in total, and Three relics and Hoard need a run.
//!
//! In every version, a level is at most [`MAX_LEVEL`], and a level above 0
//! is played only once a run at the level below it has been won: a win
//! opens the next level.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{self, Write as _};
use std::str::FromStr;

use mineswept_run::{MAX_LEVEL, RUN_FLOORS};

use crate::profile::{LevelRecord, Profile};
use crate::unlocks::{ELITES_IN_A_RUN, FLOOR_MILESTONES, Milestone, PUZZLES_SOLVED};

/// The profile format version this crate writes. It reads this version and
/// every earlier one.
pub const FORMAT_VERSION: u32 = 2;

const MAGIC: &str = "mineswept-profile";

/// The totals, in the order they are written.
const TOTALS: [&str; 4] = ["runs", "wins", "elites", "puzzles"];

/// Why a saved profile could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileError {
    /// The line at fault, counted from 1; `None` when the fault is in the
    /// file as a whole, such as a missing total or totals that disagree.
    pub line: Option<usize>,
    /// What is wrong.
    pub kind: ProfileErrorKind,
}

/// What is wrong with a saved profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileErrorKind {
    /// The text doesn't start with a `mineswept-profile` line naming a
    /// version.
    Header,
    /// The profile was saved by a newer version of the game, in this format
    /// version. It must not be overwritten.
    NewerVersion(u32),
    /// A line starts with a key the format doesn't have.
    UnknownKey(String),
    /// A line has the wrong number of words, or the wrong words between its
    /// numbers.
    Malformed,
    /// A number is malformed, or too large.
    BadNumber,
    /// This total has no line.
    Missing(&'static str),
    /// A total, or a level, appears twice.
    Repeated,
    /// A level comes after a higher one.
    LevelOrder,
    /// A `milestone` line names no milestone.
    UnknownMilestone(String),
    /// A milestone comes after a later one.
    MilestoneOrder,
    /// Records disagree with each other: this says how.
    Inconsistent(&'static str),
}

impl ProfileError {
    const fn at(line: usize, kind: ProfileErrorKind) -> Self {
        Self {
            line: Some(line),
            kind,
        }
    }

    const fn whole(kind: ProfileErrorKind) -> Self {
        Self { line: None, kind }
    }

    /// Whether the profile was saved by a newer version of the game, and so
    /// must not be overwritten.
    #[must_use]
    pub const fn is_newer_version(&self) -> bool {
        matches!(self.kind, ProfileErrorKind::NewerVersion(_))
    }
}

impl fmt::Display for ProfileErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Header => write!(f, "not a profile: expected `{MAGIC} {FORMAT_VERSION}`"),
            Self::NewerVersion(version) => write!(
                f,
                "saved by a newer version (format {version}; this build reads up to {FORMAT_VERSION})"
            ),
            Self::UnknownKey(key) => write!(f, "unknown key `{key}`"),
            Self::Malformed => f.write_str("malformed line"),
            Self::BadNumber => f.write_str("malformed or too large number"),
            Self::Missing(total) => write!(f, "missing `{total}`"),
            Self::Repeated => f.write_str("repeated line"),
            Self::LevelOrder => f.write_str("levels out of order"),
            Self::UnknownMilestone(name) => write!(f, "unknown milestone `{name}`"),
            Self::MilestoneOrder => f.write_str("milestones out of order"),
            Self::Inconsistent(how) => write!(f, "records disagree: {how}"),
        }
    }
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line}: {}", self.kind),
            None => self.kind.fmt(f),
        }
    }
}

impl Error for ProfileError {}

fn number<T: FromStr>(word: &str, line: usize) -> Result<T, ProfileError> {
    word.parse()
        .map_err(|_| ProfileError::at(line, ProfileErrorKind::BadNumber))
}

/// Reads a `level L runs N wins N best F` line's words after `level`.
fn level_line(words: &[&str], line: usize) -> Result<(u8, LevelRecord), ProfileError> {
    let [level, "runs", runs, "wins", wins, "best", best] = words else {
        return Err(ProfileError::at(line, ProfileErrorKind::Malformed));
    };
    let record = LevelRecord {
        runs: number(runs, line)?,
        wins: number(wins, line)?,
        best_floor: number(best, line)?,
    };
    let inconsistent = |how| Err(ProfileError::at(line, ProfileErrorKind::Inconsistent(how)));
    if record.runs == 0 {
        return inconsistent("a level with no runs");
    }
    if record.wins > record.runs {
        return inconsistent("more wins than runs");
    }
    if record.best_floor == 0 || usize::from(record.best_floor) > RUN_FLOORS {
        return inconsistent("best floor out of range");
    }
    let level = number(level, line)?;
    if level > MAX_LEVEL {
        return inconsistent("a level above the ladder");
    }
    Ok((level, record))
}

/// Reads a `milestone NAME` line's words after `milestone` into
/// `milestones`, which must not hold it or a later one.
fn milestone_line(
    words: &[&str],
    line: usize,
    milestones: &mut BTreeSet<Milestone>,
) -> Result<(), ProfileError> {
    let [name] = words else {
        return Err(ProfileError::at(line, ProfileErrorKind::Malformed));
    };
    let milestone = Milestone::from_name(name).ok_or_else(|| {
        ProfileError::at(line, ProfileErrorKind::UnknownMilestone((*name).to_owned()))
    })?;
    match milestones.last() {
        Some(&last) if last == milestone => Err(ProfileError::at(line, ProfileErrorKind::Repeated)),
        Some(&last) if last > milestone => {
            Err(ProfileError::at(line, ProfileErrorKind::MilestoneOrder))
        }
        _ => {
            milestones.insert(milestone);
            Ok(())
        }
    }
}

/// The milestones that the records alone decide: each is earned exactly
/// when the records hold it.
fn derived(levels: &BTreeMap<u8, LevelRecord>, wins: u64, puzzles: u64) -> BTreeSet<Milestone> {
    let best = levels
        .values()
        .map(|level| level.best_floor)
        .max()
        .unwrap_or(0);
    [
        (Milestone::Floor3, best >= FLOOR_MILESTONES[0]),
        (Milestone::Floor5, best >= FLOOR_MILESTONES[1]),
        (Milestone::ThreePuzzles, puzzles >= PUZZLES_SOLVED),
        (Milestone::Win, wins > 0),
    ]
    .into_iter()
    .filter_map(|(milestone, held)| held.then_some(milestone))
    .collect()
}

/// How a milestone disagrees with the records.
const fn disagrees(milestone: Milestone) -> &'static str {
    match milestone {
        Milestone::Floor3 => "the Floor 3 milestone disagrees with the records",
        Milestone::Floor5 => "the Floor 5 milestone disagrees with the records",
        Milestone::TwoElites => "the Two elites milestone disagrees with the records",
        Milestone::ThreePuzzles => "the Three puzzles milestone disagrees with the records",
        Milestone::ThreeRelics => "the Three relics milestone disagrees with the records",
        Milestone::Hoard => "the Hoard milestone disagrees with the records",
        Milestone::Win => "the Win milestone disagrees with the records",
    }
}

/// Checks version 2 milestones against the records.
fn check_milestones(
    milestones: &BTreeSet<Milestone>,
    derived: &BTreeSet<Milestone>,
    runs: u64,
    elites: u64,
) -> Result<(), ProfileError> {
    for milestone in Milestone::ALL {
        let present = milestones.contains(&milestone);
        let agrees = match milestone {
            Milestone::Floor3 | Milestone::Floor5 | Milestone::ThreePuzzles | Milestone::Win => {
                present == derived.contains(&milestone)
            }
            Milestone::TwoElites => !present || elites >= u64::from(ELITES_IN_A_RUN),
            Milestone::ThreeRelics | Milestone::Hoard => !present || runs >= 1,
        };
        if !agrees {
            return Err(ProfileError::whole(ProfileErrorKind::Inconsistent(
                disagrees(milestone),
            )));
        }
    }
    Ok(())
}

impl Profile {
    /// The profile as saved text, in the current format version. Equal
    /// profiles give equal text.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut text = format!("{MAGIC} {FORMAT_VERSION}\n");
        let totals = [self.runs, self.wins, self.elites, self.puzzles];
        for (key, value) in TOTALS.into_iter().zip(totals) {
            let _ = writeln!(text, "{key} {value}");
        }
        for (level, record) in &self.levels {
            let _ = writeln!(
                text,
                "level {level} runs {} wins {} best {}",
                record.runs, record.wins, record.best_floor
            );
        }
        for milestone in &self.milestones {
            let _ = writeln!(text, "milestone {}", milestone.name());
        }
        text
    }

    /// Reads a profile saved by [`Profile::to_text`].
    ///
    /// # Errors
    ///
    /// A [`ProfileError`] naming the line at fault, if any, when the text
    /// isn't a profile, was saved by a newer version, has an unknown key, a
    /// malformed line or number, a missing or repeated total, a repeated or
    /// out-of-order level, an unknown, repeated or out-of-order milestone,
    /// or records that disagree.
    pub fn from_text(text: &str) -> Result<Self, ProfileError> {
        let mut lines = text
            .lines()
            .enumerate()
            .map(|(index, line)| (index + 1, line.trim()))
            .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'));

        let Some((line, header)) = lines.next() else {
            return Err(ProfileError::whole(ProfileErrorKind::Header));
        };
        let version = match header.split_whitespace().collect::<Vec<_>>()[..] {
            [MAGIC, version] => version.parse::<u32>().ok().filter(|&version| version > 0),
            _ => None,
        }
        .ok_or(ProfileError::at(line, ProfileErrorKind::Header))?;
        if version > FORMAT_VERSION {
            return Err(ProfileError::at(
                line,
                ProfileErrorKind::NewerVersion(version),
            ));
        }

        let mut totals: [Option<u64>; 4] = [None; 4];
        let mut levels = BTreeMap::new();
        let mut milestones = BTreeSet::new();
        for (line, text) in lines {
            let words: Vec<&str> = text.split_whitespace().collect();
            let Some((key, rest)) = words.split_first() else {
                continue;
            };
            if *key == "level" {
                let (level, record) = level_line(rest, line)?;
                match levels.last_key_value() {
                    Some((&last, _)) if last == level => {
                        return Err(ProfileError::at(line, ProfileErrorKind::Repeated));
                    }
                    Some((&last, _)) if last > level => {
                        return Err(ProfileError::at(line, ProfileErrorKind::LevelOrder));
                    }
                    _ => levels.insert(level, record),
                };
                continue;
            }
            if *key == "milestone" && version >= 2 {
                milestone_line(rest, line, &mut milestones)?;
                continue;
            }
            let Some(index) = TOTALS.iter().position(|total| total == key) else {
                return Err(ProfileError::at(
                    line,
                    ProfileErrorKind::UnknownKey((*key).to_owned()),
                ));
            };
            let [value] = rest else {
                return Err(ProfileError::at(line, ProfileErrorKind::Malformed));
            };
            if totals[index].is_some() {
                return Err(ProfileError::at(line, ProfileErrorKind::Repeated));
            }
            totals[index] = Some(number(value, line)?);
        }

        let mut values = [0; 4];
        for (index, total) in totals.into_iter().enumerate() {
            values[index] = total.ok_or(ProfileError::whole(ProfileErrorKind::Missing(
                TOTALS[index],
            )))?;
        }
        let [runs, wins, elites, puzzles] = values;
        let inconsistent = |how| Err(ProfileError::whole(ProfileErrorKind::Inconsistent(how)));
        if wins > runs {
            return inconsistent("more wins than runs");
        }
        let sum = |field: fn(&LevelRecord) -> u64| -> Option<u64> {
            levels.values().map(field).try_fold(0_u64, u64::checked_add)
        };
        if sum(|level| level.runs) != Some(runs) || sum(|level| level.wins) != Some(wins) {
            return inconsistent("the totals differ from the levels");
        }
        let opened = |level: u8| {
            level == 0
                || levels
                    .get(&(level - 1))
                    .is_some_and(|below: &LevelRecord| below.wins > 0)
        };
        if !levels.keys().all(|&level| opened(level)) {
            return inconsistent("a level played before it was opened");
        }
        let derived = derived(&levels, wins, puzzles);
        if version == 1 {
            milestones = derived;
        } else {
            check_milestones(&milestones, &derived, runs, elites)?;
        }
        Ok(Self {
            runs,
            wins,
            elites,
            puzzles,
            levels,
            milestones,
        })
    }
}

#[cfg(test)]
mod tests {
    use mineswept_core::GameRng;

    use super::*;
    use crate::summary::{Ending, RunSummary};

    fn read_err(text: &str) -> ProfileError {
        Profile::from_text(text).expect_err("should not read")
    }

    const VALID: &str = "mineswept-profile 2\nruns 12\nwins 3\nelites 15\npuzzles 7\nlevel 0 runs 12 wins 3 best 6\nmilestone floor-3\nmilestone floor-5\nmilestone three-puzzles\nmilestone win\n";

    /// A version 1 profile: 1 win, 2 puzzles, best floor 6.
    const VERSION_1: &str =
        "mineswept-profile 1\nruns 4\nwins 1\nelites 3\npuzzles 2\nlevel 0 runs 4 wins 1 best 6\n";

    #[test]
    fn written_profile() {
        let profile = Profile {
            runs: 12,
            wins: 3,
            elites: 15,
            puzzles: 7,
            levels: BTreeMap::from([(
                0,
                LevelRecord {
                    runs: 12,
                    wins: 3,
                    best_floor: 6,
                },
            )]),
            milestones: BTreeSet::from([
                Milestone::Floor3,
                Milestone::Floor5,
                Milestone::ThreePuzzles,
                Milestone::Win,
            ]),
        };
        assert_eq!(profile.to_text(), VALID);
        assert_eq!(Profile::from_text(VALID), Ok(profile));
    }

    #[test]
    fn new_profile_written() {
        assert_eq!(
            Profile::new().to_text(),
            "mineswept-profile 2\nruns 0\nwins 0\nelites 0\npuzzles 0\n"
        );
        assert_eq!(
            Profile::from_text(&Profile::new().to_text()),
            Ok(Profile::new())
        );
    }

    #[test]
    fn round_trip() {
        let mut rng = GameRng::new(7);
        let mut profile = Profile::new();
        for _ in 0..1000 {
            let ending = [Ending::Won, Ending::Lost, Ending::Abandoned]
                [usize::try_from(rng.below(3)).unwrap()];
            let open = u64::from(profile.levels_unlocked());
            profile.record(&RunSummary {
                level: u8::try_from(rng.below(open + 1)).unwrap(),
                ending,
                floor: u8::try_from(rng.below(6) + 1).unwrap(),
                elites: u32::try_from(rng.below(4)).unwrap(),
                puzzles: u32::try_from(rng.below(3)).unwrap(),
                relics: u8::try_from(rng.below(4)).unwrap(),
                gold: u32::try_from(rng.below(130)).unwrap(),
            });
            let text = profile.to_text();
            assert_eq!(Profile::from_text(&text).as_ref(), Ok(&profile), "{text}");
        }
        assert_eq!(profile.levels.len(), usize::from(MAX_LEVEL) + 1);
        assert_eq!(profile.milestones.len(), Milestone::ALL.len());
    }

    #[test]
    fn round_trips_along_the_way() {
        // Fewer, poorer runs, so profiles pass through partial milestones.
        for seed in 0..50 {
            let mut rng = GameRng::new(seed);
            let mut profile = Profile::new();
            for _ in 0..8 {
                profile.record(&RunSummary {
                    level: 0,
                    ending: [Ending::Won, Ending::Lost, Ending::Abandoned]
                        [usize::try_from(rng.below(3)).unwrap()],
                    floor: u8::try_from(rng.below(6) + 1).unwrap(),
                    elites: u32::try_from(rng.below(3)).unwrap(),
                    puzzles: u32::try_from(rng.below(2)).unwrap(),
                    relics: u8::try_from(rng.below(4)).unwrap(),
                    gold: u32::try_from(rng.below(120)).unwrap(),
                });
                let text = profile.to_text();
                assert_eq!(Profile::from_text(&text).as_ref(), Ok(&profile), "{text}");
            }
        }
    }

    #[test]
    fn milestones_written() {
        let mut profile = Profile::new();
        profile.record(&RunSummary {
            level: 0,
            ending: Ending::Won,
            floor: 3,
            elites: 0,
            puzzles: 0,
            relics: 0,
            gold: 0,
        });
        let text = profile.to_text();
        assert!(
            text.ends_with("milestone floor-3\nmilestone win\n"),
            "{text}"
        );
    }

    #[test]
    fn unknown_milestone() {
        let error = read_err(&format!("{VALID}milestone dragon\n"));
        assert_eq!(
            error,
            ProfileError::at(11, ProfileErrorKind::UnknownMilestone("dragon".into()))
        );
        assert_eq!(error.to_string(), "line 11: unknown milestone `dragon`");
        assert_eq!(
            read_err(&VALID.replace("milestone win", "milestone win now")),
            ProfileError::at(10, ProfileErrorKind::Malformed)
        );
    }

    #[test]
    fn milestones_repeated_or_out_of_order() {
        assert_eq!(
            read_err(&VALID.replace("milestone win\n", "milestone win\nmilestone win\n")),
            ProfileError::at(11, ProfileErrorKind::Repeated)
        );
        assert_eq!(
            read_err(&VALID.replace(
                "milestone floor-3\nmilestone floor-5",
                "milestone floor-5\nmilestone floor-3"
            )),
            ProfileError::at(8, ProfileErrorKind::MilestoneOrder)
        );
    }

    #[test]
    fn milestone_without_its_record() {
        let text = "mineswept-profile 2\nruns 1\nwins 0\nelites 0\npuzzles 0\nlevel 0 runs 1 wins 0 best 1\nmilestone win\n";
        let error = read_err(text);
        assert_eq!(
            error.kind,
            ProfileErrorKind::Inconsistent("the Win milestone disagrees with the records")
        );
        assert_eq!(error.line, None);
    }

    #[test]
    fn missing_milestone() {
        let text = "mineswept-profile 2\nruns 1\nwins 0\nelites 0\npuzzles 0\nlevel 0 runs 1 wins 0 best 4\n";
        assert_eq!(
            read_err(text).kind,
            ProfileErrorKind::Inconsistent("the Floor 3 milestone disagrees with the records")
        );
        assert!(Profile::from_text(&format!("{text}milestone floor-3\n")).is_ok());
    }

    #[test]
    fn milestones_needing_runs_or_elites() {
        let one_elite = VALID.replace("elites 15", "elites 1").replace(
            "milestone three-puzzles",
            "milestone two-elites\nmilestone three-puzzles",
        );
        assert_eq!(
            read_err(&one_elite).kind,
            ProfileErrorKind::Inconsistent("the Two elites milestone disagrees with the records")
        );
        assert!(Profile::from_text(&one_elite.replace("elites 1\n", "elites 2\n")).is_ok());
        let empty = "mineswept-profile 2\nruns 0\nwins 0\nelites 0\npuzzles 0\n";
        for (name, how) in [
            (
                "three-relics",
                "the Three relics milestone disagrees with the records",
            ),
            ("hoard", "the Hoard milestone disagrees with the records"),
        ] {
            assert_eq!(
                read_err(&format!("{empty}milestone {name}\n")).kind,
                ProfileErrorKind::Inconsistent(how)
            );
        }
    }

    #[test]
    fn version_1_profile() {
        let profile = Profile::from_text(VERSION_1).expect("reads");
        assert_eq!(
            profile.milestones,
            BTreeSet::from([Milestone::Floor3, Milestone::Floor5, Milestone::Win])
        );
        assert!(profile.to_text().starts_with("mineswept-profile 2\n"));
        assert_eq!(Profile::from_text(&profile.to_text()), Ok(profile));
        assert_eq!(
            read_err(&format!("{VERSION_1}milestone win\n")),
            ProfileError::at(7, ProfileErrorKind::UnknownKey("milestone".into()))
        );
    }

    #[test]
    fn newer_version() {
        let error = read_err("mineswept-profile 3\nruns 0\n");
        assert_eq!(
            error,
            ProfileError::at(1, ProfileErrorKind::NewerVersion(3))
        );
        assert!(error.is_newer_version());
        assert!(error.to_string().contains("format 3"), "{error}");
    }

    #[test]
    fn unknown_key() {
        let error = read_err(&VALID.replace("puzzles 7\n", "puzzles 7\ngems 4\n"));
        assert_eq!(
            error,
            ProfileError::at(6, ProfileErrorKind::UnknownKey("gems".into()))
        );
        assert_eq!(error.to_string(), "line 6: unknown key `gems`");
        assert!(!error.is_newer_version());
    }

    #[test]
    fn records_disagree() {
        let text = "mineswept-profile 1\nruns 5\nwins 0\nelites 0\npuzzles 0\nlevel 0 runs 4 wins 0 best 2\n";
        assert_eq!(
            read_err(text).kind,
            ProfileErrorKind::Inconsistent("the totals differ from the levels")
        );
        let wins = VALID.replace("wins 3\n", "wins 13\n");
        assert_eq!(
            read_err(&wins).kind,
            ProfileErrorKind::Inconsistent("more wins than runs")
        );
        let level_wins = VALID.replace("wins 3 best", "wins 13 best");
        assert_eq!(
            read_err(&level_wins),
            ProfileError::at(6, ProfileErrorKind::Inconsistent("more wins than runs"))
        );
    }

    #[test]
    fn comments_ignored() {
        let text = format!(
            "# my profile\n\n{}",
            VALID.replace("wins 3\n", "wins 3\n\n  # note\n")
        );
        assert_eq!(Profile::from_text(&text), Profile::from_text(VALID));
    }

    #[test]
    fn no_header() {
        assert_eq!(read_err(""), ProfileError::whole(ProfileErrorKind::Header));
        assert_eq!(read_err("runs 0\n").kind, ProfileErrorKind::Header);
        assert_eq!(
            read_err("mineswept-replay 1\n").kind,
            ProfileErrorKind::Header
        );
        assert_eq!(
            read_err("mineswept-profile 0\n").kind,
            ProfileErrorKind::Header
        );
        assert_eq!(
            read_err("mineswept-profile\n").kind,
            ProfileErrorKind::Header
        );
    }

    #[test]
    fn bad_number() {
        assert_eq!(
            read_err(&VALID.replace("elites 15", "elites lots")),
            ProfileError::at(4, ProfileErrorKind::BadNumber)
        );
        assert_eq!(
            read_err(&VALID.replace("level 0 ", "level 300 ")).kind,
            ProfileErrorKind::BadNumber
        );
        assert_eq!(
            read_err(&VALID.replace("runs 12\n", "runs -1\n")).kind,
            ProfileErrorKind::BadNumber
        );
    }

    #[test]
    fn malformed_lines() {
        assert_eq!(
            read_err(&VALID.replace("runs 12\n", "runs 12 13\n")),
            ProfileError::at(2, ProfileErrorKind::Malformed)
        );
        assert_eq!(
            read_err(&VALID.replace("best 6", "top 6")).kind,
            ProfileErrorKind::Malformed
        );
    }

    #[test]
    fn missing_total() {
        assert_eq!(
            read_err(&VALID.replace("elites 15\n", "")),
            ProfileError::whole(ProfileErrorKind::Missing("elites"))
        );
    }

    #[test]
    fn repeated_total() {
        assert_eq!(
            read_err(&VALID.replace("wins 3\n", "wins 3\nwins 3\n")),
            ProfileError::at(4, ProfileErrorKind::Repeated)
        );
    }

    #[test]
    fn levels_out_of_order() {
        let base = "mineswept-profile 1\nruns 3\nwins 1\nelites 0\npuzzles 0\n";
        let repeated =
            format!("{base}level 0 runs 1 wins 0 best 1\nlevel 0 runs 2 wins 0 best 1\n");
        assert_eq!(
            read_err(&repeated),
            ProfileError::at(7, ProfileErrorKind::Repeated)
        );
        let order = format!("{base}level 1 runs 1 wins 0 best 1\nlevel 0 runs 2 wins 0 best 1\n");
        assert_eq!(
            read_err(&order),
            ProfileError::at(7, ProfileErrorKind::LevelOrder)
        );
        let fine = format!("{base}level 0 runs 1 wins 1 best 6\nlevel 1 runs 2 wins 0 best 1\n");
        assert_eq!(
            Profile::from_text(&fine).map(|profile| profile.levels.len()),
            Ok(2)
        );
    }

    #[test]
    fn best_floor_out_of_range() {
        // A best floor of 7 is the boss floor; 8 is beyond it.
        assert!(Profile::from_text(&VALID.replace("best 6", "best 7")).is_ok());
        for best in ["best 0", "best 8"] {
            assert_eq!(
                read_err(&VALID.replace("best 6", best)),
                ProfileError::at(6, ProfileErrorKind::Inconsistent("best floor out of range"))
            );
        }
    }

    #[test]
    fn level_without_runs() {
        let text = "mineswept-profile 1\nruns 0\nwins 0\nelites 0\npuzzles 0\nlevel 0 runs 0 wins 0 best 1\n";
        assert_eq!(
            read_err(text).kind,
            ProfileErrorKind::Inconsistent("a level with no runs")
        );
    }

    #[test]
    fn level_above_the_ladder() {
        let text = VALID.replace("level 0 ", "level 6 ");
        assert_eq!(
            read_err(&text),
            ProfileError::at(
                6,
                ProfileErrorKind::Inconsistent("a level above the ladder")
            )
        );
    }

    #[test]
    fn level_no_win_opened() {
        let base = "mineswept-profile 2\nruns 3\nwins 1\nelites 0\npuzzles 0\n";
        let milestones = "milestone floor-3\nmilestone floor-5\nmilestone win\n";
        // Level 2 played with no win at level 1.
        let text = format!(
            "{base}level 0 runs 1 wins 1 best 6\nlevel 1 runs 1 wins 0 best 2\nlevel 2 runs 1 wins 0 best 2\n{milestones}"
        );
        assert_eq!(
            read_err(&text).kind,
            ProfileErrorKind::Inconsistent("a level played before it was opened")
        );
        // Level 1 with no level 0 line at all.
        let text = format!("{base}level 1 runs 3 wins 1 best 6\n{milestones}");
        assert_eq!(
            read_err(&text).kind,
            ProfileErrorKind::Inconsistent("a level played before it was opened")
        );
        let fine = format!(
            "{base}level 0 runs 2 wins 1 best 6\nlevel 1 runs 1 wins 0 best 2\n{milestones}"
        );
        assert!(Profile::from_text(&fine).is_ok(), "{fine}");
    }
}
