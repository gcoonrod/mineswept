//! Counters and the end banners, built with `bevy_ui`.

use bevy::prelude::*;
use mineswept_core::BoardStatus;
use mineswept_run::{Gain, MapTile, PuzzleView, Relic, RoomKind, RunView};

use crate::game::Game;
use crate::hint::{Hints, hint_text};
use crate::profile_screen::unlock_names;
use crate::saving::LastRecord;
use crate::{AppState, Outcome};

#[derive(Component)]
struct Counters;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_counters)
        .add_systems(Update, update_counters)
        .add_systems(OnEnter(AppState::GameOver), spawn_banner);
}

fn spawn_counters(mut commands: Commands) {
    commands.spawn((
        Counters,
        Text::new(""),
        TextFont::from_font_size(FontSize::Px(18.0)),
        TextColor(Color::srgb(0.85, 0.87, 0.92)),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(14),
            ..default()
        },
    ));
}

/// The run's part of the HUD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunLine<'a> {
    /// The current floor, 1-based.
    pub floor: usize,
    pub floors: usize,
    pub health: u8,
    /// The most health the run can have.
    pub max_health: u8,
    pub gold: u32,
    /// Hint charges left.
    pub hints: u8,
    pub elite: bool,
    /// The relics owned, in the order taken.
    pub relics: &'a [Relic],
    /// The open puzzle, in a puzzle room.
    pub puzzle: Option<PuzzleView>,
    /// The ladder level.
    pub level: u8,
    /// Whether the boss board waits for the boss's mark.
    pub awaiting_mark: bool,
}

impl<'a> RunLine<'a> {
    pub fn of(run: RunView<'a>) -> Self {
        let elite = matches!(
            run.map().tile(run.position()),
            MapTile::Entered {
                kind: RoomKind::Elite,
                ..
            }
        );
        Self {
            floor: run.floor() + 1,
            floors: run.floor_count(),
            health: run.health(),
            max_health: run.max_health(),
            gold: run.gold(),
            hints: run.hint_charges(),
            elite,
            relics: run.relics(),
            puzzle: run.puzzle(),
            level: run.setup().level,
            awaiting_mark: run
                .board()
                .is_some_and(|board| board.status() == BoardStatus::AwaitingMark),
        }
    }
}

/// What a puzzle's reward reads as: its gold, its hint charges, or its
/// relic's name.
pub fn reward_text(puzzle: PuzzleView) -> String {
    match (puzzle.reward, puzzle.relic) {
        (Gain::Gold(gold), _) => format!("{gold} gold"),
        (Gain::HintCharges(1), _) => "1 hint charge".to_owned(),
        (Gain::HintCharges(hints), _) => format!("{hints} hint charges"),
        (Gain::Heal(heal), _) => format!("{heal} health"),
        (Gain::Relic, Some(relic)) => relic.name().to_owned(),
        (Gain::Relic, None) => "a relic".to_owned(),
    }
}

/// The puzzle's line: its goal and reward, then whether it was solved.
pub fn puzzle_text(puzzle: PuzzleView) -> String {
    match puzzle.answer {
        None => format!("Puzzle: reveal a safe tile for {}", reward_text(puzzle)),
        Some(answer) if answer.solved => format!("Puzzle solved: {}", reward_text(puzzle)),
        Some(_) => "Puzzle failed: no reward, no health lost".to_owned(),
    }
}

/// The second HUD line while the boss board waits for the mark.
pub const MARK_PROMPT: &str = "Every safe tile is open: click the tile hiding the boss";

/// The HUD's counter text, without the hint line.
///
/// - In a run's room: floor, health, gold, mines, flags, hint charges left
///   and the run's seed, then `Elite` in an elite room. In a puzzle, a
///   second line gives the puzzle's goal and reward, or its outcome. On a
///   boss board waiting for the mark, a second line asks for it.
/// - On the map: the cleared floor, health, gold, hint charges and seed, and
///   on a second line where to go next.
/// - In a run with relics, a last line lists them.
/// - On a single board: mines, flags, hints used (`hints`), seed and the
///   game's state.
pub fn hud_text(
    run: Option<RunLine<'_>>,
    state: AppState,
    mines: u32,
    flags: u32,
    hints: u32,
    seed: u64,
) -> String {
    if state == AppState::Profile {
        return String::new();
    }
    let Some(run) = run else {
        let status = match state {
            AppState::GameOver => "over",
            AppState::Playing | AppState::Map | AppState::Profile => "playing",
        };
        return format!("Mines {mines}   Flags {flags}   Hints {hints}   Seed {seed}   ({status})");
    };
    let (floor, floors, health, gold) = (run.floor, run.floors, run.health, run.gold);
    let (charges, max) = (run.hints, run.max_health);
    let level = match run.level {
        0 => String::new(),
        level => format!("   Level {level}"),
    };
    let mut text = if state == AppState::Map {
        format!(
            "Floor {floor}/{floors} cleared{level}   Health {health}/{max}   Gold {gold}   Hints {charges}   Seed {seed}\n\
             Choose a room on floor {}",
            floor + 1
        )
    } else {
        let mut text = format!(
            "Floor {floor}/{floors}{level}   Health {health}/{max}   Gold {gold}   Mines {mines}   Flags {flags}   Hints {charges}   Seed {seed}"
        );
        if run.elite {
            text.push_str("   Elite");
        }
        if let Some(puzzle) = run.puzzle {
            text.push('\n');
            text.push_str(&puzzle_text(puzzle));
        }
        if run.awaiting_mark {
            text.push('\n');
            text.push_str(MARK_PROMPT);
        }
        text
    };
    if !run.relics.is_empty() {
        let names: Vec<&str> = run.relics.iter().map(|relic| relic.name()).collect();
        text.push_str("\nRelics: ");
        text.push_str(&names.join(", "));
    }
    text
}

/// Counts come from the run, so during a flood fill (or a mine hit) they
/// can run ahead of the animation by up to ~350 ms (accepted since v0.1).
fn update_counters(
    game: Res<Game>,
    hints: Res<Hints>,
    state: Res<State<AppState>>,
    mut counters: Single<&mut Text, With<Counters>>,
) {
    let (mines, flags) = game
        .board_view()
        .map_or((0, 0), |view| (view.mine_count(), view.flags_placed()));
    counters.0 = hud_text(
        game.run_view().map(RunLine::of),
        *state.get(),
        mines,
        flags,
        hints.used,
        game.seed(),
    );
    if let Some(shown) = hints.shown {
        counters.0.push('\n');
        counters.0.push_str(&hint_text(shown.kind));
    } else if hints.out_of_charges {
        counters.0.push_str("\nno hints left");
    }
}

/// The banner shown at the end of a run or single board.
///
/// In a run, the milestones it earned and the level it opened (`last`)
/// come first, a line each. A run lost with health left (`health`) was lost
/// to the boss.
pub fn banner_text(in_run: bool, won: bool, health: u8, last: &LastRecord) -> String {
    let end = match (in_run, won) {
        (true, true) => "The boss is beaten: dungeon cleared!  Press R to continue",
        (true, false) if health > 0 => "The boss won.  Press R to continue",
        (true, false) => "Out of health.  Press R to continue",
        (false, true) => "Board cleared!  Press R for a new board",
        (false, false) => "Boom.  Press R to try again",
    };
    if !in_run {
        return end.to_owned();
    }
    let mut lines: Vec<String> = last
        .milestones
        .iter()
        .map(|&milestone| {
            format!(
                "New: {}: unlocks {}",
                milestone.title(),
                unlock_names(milestone)
            )
        })
        .collect();
    if let Some(level) = last.opened {
        lines.push(format!("Level {level} is open"));
    }
    lines.push(end.to_owned());
    lines.join("\n")
}

/// Despawned automatically when the state leaves `GameOver`.
fn spawn_banner(
    mut commands: Commands,
    outcome: Res<Outcome>,
    game: Res<Game>,
    last: Res<LastRecord>,
) {
    let health = game.run_view().map_or(0, |run| run.health());
    let message = banner_text(
        game.run_view().is_some(),
        outcome.0 == Some(true),
        health,
        &last,
    );
    commands.spawn((
        DespawnOnExit(AppState::GameOver),
        Text::new(message),
        TextFont::from_font_size(FontSize::Px(20.0)),
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(12),
            left: px(8),
            padding: UiRect::axes(px(6), px(4)),
            ..default()
        },
        // Dark backing, so the banner reads over a large board.
        BackgroundColor(crate::view::BACKGROUND.with_alpha(0.88)),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: RunLine = RunLine {
        floor: 2,
        floors: 7,
        health: 2,
        max_health: 3,
        gold: 30,
        hints: 1,
        elite: false,
        relics: &[],
        puzzle: None,
        level: 0,
        awaiting_mark: false,
    };

    #[test]
    fn puzzle_lines() {
        use mineswept_core::Pos;
        use mineswept_run::PuzzleAnswer;
        let open = PuzzleView {
            reward: Gain::HintCharges(2),
            relic: None,
            answer: None,
        };
        let line = |puzzle| RunLine {
            puzzle: Some(puzzle),
            ..ROOM
        };
        let text = hud_text(Some(line(open)), AppState::Playing, 8, 0, 0, 42);
        assert!(
            text.ends_with("\nPuzzle: reveal a safe tile for 2 hint charges"),
            "{text}"
        );
        let relic = PuzzleView {
            reward: Gain::Relic,
            relic: Some(Relic::Lantern),
            ..open
        };
        assert_eq!(puzzle_text(relic), "Puzzle: reveal a safe tile for Lantern");
        let answer = |solved| PuzzleAnswer {
            pos: Pos::new(1, 1),
            solved,
        };
        let gold = PuzzleView {
            reward: Gain::Gold(40),
            relic: None,
            answer: Some(answer(true)),
        };
        assert_eq!(puzzle_text(gold), "Puzzle solved: 40 gold");
        let failed = PuzzleView {
            answer: Some(answer(false)),
            ..gold
        };
        let text = hud_text(Some(line(failed)), AppState::Playing, 8, 0, 0, 42);
        assert!(text.contains("Health 2/3"), "{text}");
        assert!(
            text.ends_with("\nPuzzle failed: no reward, no health lost"),
            "{text}"
        );
        // On the map, the puzzle's line is gone.
        let text = hud_text(Some(line(gold)), AppState::Map, 8, 0, 0, 42);
        assert!(!text.contains("Puzzle"), "{text}");
    }

    #[test]
    fn room() {
        assert_eq!(
            hud_text(Some(ROOM), AppState::Playing, 12, 3, 9, 42),
            "Floor 2/7   Health 2/3   Gold 30   Mines 12   Flags 3   Hints 1   Seed 42"
        );
    }

    #[test]
    fn elite_room() {
        let elite = RunLine {
            elite: true,
            ..ROOM
        };
        assert!(hud_text(Some(elite), AppState::Playing, 15, 0, 0, 1).ends_with("   Elite"));
    }

    #[test]
    fn map() {
        assert_eq!(
            hud_text(Some(ROOM), AppState::Map, 12, 3, 9, 42),
            "Floor 2/7 cleared   Health 2/3   Gold 30   Hints 1   Seed 42\nChoose a room on floor 3"
        );
    }

    #[test]
    fn relics_and_maximum_health() {
        let line = RunLine {
            health: 4,
            max_health: 4,
            relics: &[Relic::Heart, Relic::Lantern],
            ..ROOM
        };
        assert_eq!(
            hud_text(Some(line), AppState::Playing, 12, 3, 9, 42),
            "Floor 2/7   Health 4/4   Gold 30   Mines 12   Flags 3   Hints 1   Seed 42\nRelics: Heart, Lantern"
        );
        assert!(
            hud_text(Some(line), AppState::Map, 12, 3, 9, 42).ends_with("\nRelics: Heart, Lantern")
        );
    }

    #[test]
    fn run_over_keeps_the_room_line() {
        let lost = RunLine { health: 0, ..ROOM };
        assert!(hud_text(Some(lost), AppState::GameOver, 12, 3, 1, 42).contains("Health 0/3"));
    }

    #[test]
    fn single_board() {
        assert_eq!(
            hud_text(None, AppState::Playing, 10, 1, 0, 7),
            "Mines 10   Flags 1   Hints 0   Seed 7   (playing)"
        );
        assert!(hud_text(None, AppState::GameOver, 10, 1, 0, 7).ends_with("(over)"));
    }

    #[test]
    fn banners() {
        let none = LastRecord::default();
        assert_eq!(
            banner_text(true, true, 2, &none),
            "The boss is beaten: dungeon cleared!  Press R to continue"
        );
        assert_eq!(
            banner_text(true, false, 0, &none),
            "Out of health.  Press R to continue"
        );
        assert!(banner_text(false, true, 0, &none).starts_with("Board cleared!"));
        assert!(banner_text(false, false, 0, &none).starts_with("Boom."));
    }

    /// Revealing the boss, or a wrong mark, loses with health left.
    #[test]
    fn lost_to_the_boss() {
        let none = LastRecord::default();
        assert_eq!(
            banner_text(true, false, 2, &none),
            "The boss won.  Press R to continue"
        );
    }

    #[test]
    fn waiting_for_the_mark() {
        let line = RunLine {
            awaiting_mark: true,
            ..ROOM
        };
        let text = hud_text(Some(line), AppState::Playing, 40, 0, 0, 42);
        assert!(text.ends_with(&format!("\n{MARK_PROMPT}")), "{text}");
        let text = hud_text(Some(ROOM), AppState::Playing, 40, 0, 0, 42);
        assert!(!text.contains(MARK_PROMPT));
    }

    #[test]
    fn new_milestone_and_level_opened() {
        use mineswept_meta::Milestone;
        let floor_3 = LastRecord {
            milestones: vec![Milestone::Floor3],
            opened: None,
        };
        assert_eq!(
            banner_text(true, false, 0, &floor_3),
            "New: Reach floor 3: unlocks Spyglass\nOut of health.  Press R to continue"
        );
        let won = LastRecord {
            milestones: vec![Milestone::Win],
            opened: Some(1),
        };
        assert_eq!(
            banner_text(true, true, 3, &won),
            "New: Win a run: unlocks Lantern\nLevel 1 is open\nThe boss is beaten: dungeon cleared!  Press R to continue"
        );
        // Single boards earn nothing.
        assert_eq!(
            banner_text(false, true, 3, &won),
            "Board cleared!  Press R for a new board"
        );
    }

    #[test]
    fn ladder_level() {
        let line = RunLine { level: 2, ..ROOM };
        let room = hud_text(Some(line), AppState::Playing, 12, 3, 9, 42);
        assert!(
            room.starts_with("Floor 2/7   Level 2   Health 2/3"),
            "{room}"
        );
        let map = hud_text(Some(line), AppState::Map, 12, 3, 9, 42);
        assert!(
            map.starts_with("Floor 2/7 cleared   Level 2   Health"),
            "{map}"
        );
        let plain = hud_text(Some(ROOM), AppState::Playing, 12, 3, 9, 42);
        assert!(!plain.contains("Level"), "{plain}");
        assert_eq!(hud_text(Some(ROOM), AppState::Profile, 12, 3, 9, 42), "");
    }
}
