//! The profile screen, shown before every run: the choice of the next run
//! (a loadout and a ladder level, within what the profile has unlocked),
//! Start, the records and the milestones.
//!
//! [`Screen::of`] says what the screen shows, as plain data; the view draws
//! it with `bevy_ui`, and the script step `dump` logs it. Clicking a choice
//! asks for it ([`PickChoice`]); a locked one is refused and logged, like a
//! refused shop row. Start, or Enter, starts a recorded run from the setup
//! the profile gives for the choice.

use bevy::prelude::*;
use mineswept_meta::{Milestone, Profile, Unlock};
use mineswept_run::{Loadout, MAX_LEVEL, ladder};

use crate::config::fresh_seed;
use crate::map_view::{SHOP, SHOP_MARK};
use crate::saving::Saved;
use crate::{AppState, NewGame};

const CHOSEN: Color = SHOP;
const AVAILABLE: Color = Color::srgb(0.24, 0.3, 0.43);
const AVAILABLE_HOVER: Color = Color::srgb(0.32, 0.4, 0.56);
const LOCKED: Color = Color::srgb(0.17, 0.18, 0.22);
const TEXT: Color = Color::srgb(0.85, 0.87, 0.92);
const LOCKED_TEXT: Color = Color::srgb(0.5, 0.52, 0.57);
const TITLE: Color = SHOP_MARK;
const NOTE: Color = Color::srgb(0.93, 0.62, 0.3);

/// The next run's loadout and ladder level, kept between runs while the
/// game runs.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    pub loadout: Loadout,
    pub level: u8,
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            loadout: Loadout::Standard,
            level: 0,
        }
    }
}

/// The seed of the next run: the first run's from the settings, then fresh
/// ones.
#[derive(Resource, Debug, Clone, Copy)]
pub struct Seeds {
    pub first: Option<u64>,
}

impl Seeds {
    /// The next run's seed.
    pub fn next(&mut self) -> u64 {
        self.first.take().unwrap_or_else(fresh_seed)
    }
}

/// What a button on the screen picks.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Loadout(Loadout),
    Level(u8),
    Start,
}

/// The player clicked a button on the screen, or pressed Enter for Start.
#[derive(Message, Debug, Clone, Copy)]
pub struct PickChoice(pub Pick);

/// A choice button as shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    pub pick: Pick,
    pub label: String,
    /// Whether the profile allows it.
    pub available: bool,
    pub chosen: bool,
}

/// Everything the screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    pub loadouts: Vec<Button>,
    pub levels: Vec<Button>,
    /// What the chosen level adds, and what opens the next.
    pub level_lines: Vec<String>,
    pub records: Vec<String>,
    pub milestones: Vec<String>,
    /// A problem with saving.
    pub note: Option<String>,
}

/// The milestone that unlocks `unlock`, if one does.
fn unlocked_by(unlock: Unlock) -> Option<Milestone> {
    Milestone::ALL
        .into_iter()
        .find(|milestone| milestone.unlocks().contains(&unlock))
}

/// An unlock's name for players.
pub fn unlock_name(unlock: Unlock) -> &'static str {
    match unlock {
        Unlock::Relic(relic) => relic.name(),
        Unlock::Event(event) => event.name(),
        Unlock::Loadout(loadout) => loadout.name(),
    }
}

/// What `milestone` unlocks, as names joined by commas.
pub fn unlock_names(milestone: Milestone) -> String {
    let names: Vec<&str> = milestone
        .unlocks()
        .iter()
        .map(|&u| unlock_name(u))
        .collect();
    names.join(", ")
}

impl Screen {
    /// What the screen shows for `profile`, with `choice` chosen.
    pub fn of(profile: &Profile, choice: Choice, note: Option<&str>) -> Self {
        let open = profile.loadouts();
        let loadouts = Loadout::ALL
            .into_iter()
            .map(|loadout| {
                let available = open.contains(&loadout);
                let label = match unlocked_by(Unlock::Loadout(loadout)) {
                    Some(milestone) if !available => {
                        format!("{} ({})", loadout.name(), milestone.title())
                    }
                    _ => loadout.name().to_owned(),
                };
                Button {
                    pick: Pick::Loadout(loadout),
                    label,
                    available,
                    chosen: loadout == choice.loadout,
                }
            })
            .collect();
        let highest = profile.levels_unlocked();
        let levels = (0..=MAX_LEVEL)
            .map(|level| Button {
                pick: Pick::Level(level),
                label: level.to_string(),
                available: level <= highest,
                chosen: level == choice.level,
            })
            .collect();
        let mut level_lines = vec![format!(
            "Level {}: {}",
            choice.level,
            ladder::adds(choice.level)
        )];
        if choice.level > 0 {
            level_lines.push("Each level keeps the modifiers of the levels below".into());
        }
        if highest < MAX_LEVEL {
            level_lines.push(format!("Win level {highest} to open level {}", highest + 1));
        }
        let mut records = vec![format!(
            "Runs {}   Wins {}   Elites {}   Puzzles {}",
            profile.runs, profile.wins, profile.elites, profile.puzzles
        )];
        records.extend(profile.levels.iter().map(|(level, record)| {
            format!(
                "Level {level}: {} runs, {} wins, best floor {}",
                record.runs, record.wins, record.best_floor
            )
        }));
        let milestones = Milestone::ALL
            .into_iter()
            .map(|milestone| {
                let mark = if profile.milestones.contains(&milestone) {
                    "[x]"
                } else {
                    "[ ]"
                };
                format!(
                    "{mark} {}: unlocks {}",
                    milestone.title(),
                    unlock_names(milestone)
                )
            })
            .collect();
        Self {
            loadouts,
            levels,
            level_lines,
            records,
            milestones,
            note: note.map(str::to_owned),
        }
    }

    /// The screen as text, for the script step `dump`: a locked choice is
    /// marked `(locked)`, the chosen one `*`.
    #[cfg_attr(
        not(any(test, feature = "dev")),
        expect(dead_code, reason = "used by scripts")
    )]
    pub fn text(&self) -> String {
        let buttons = |buttons: &[Button]| {
            buttons
                .iter()
                .map(|button| {
                    let chosen = if button.chosen { "*" } else { "" };
                    let locked = if button.available { "" } else { " (locked)" };
                    format!("{chosen}{}{locked}", button.label)
                })
                .collect::<Vec<_>>()
                .join(" | ")
        };
        let mut lines = vec![
            format!("loadouts: {}", buttons(&self.loadouts)),
            format!("levels: {}", buttons(&self.levels)),
        ];
        lines.extend(self.level_lines.iter().cloned());
        lines.push("records:".into());
        lines.extend(self.records.iter().map(|line| format!("  {line}")));
        lines.push("milestones:".into());
        lines.extend(self.milestones.iter().map(|line| format!("  {line}")));
        if let Some(note) = &self.note {
            lines.push(format!("note: {note}"));
        }
        lines.join("\n")
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Choice>()
        .add_message::<PickChoice>()
        .add_systems(
            Update,
            (enter_starts, apply_picks, draw_screen)
                .chain()
                .in_set(ScreenSystems)
                .run_if(in_state(AppState::Profile)),
        );
}

/// The screen's systems: whatever runs a start they ask for goes after them,
/// so a start is played in the same frame.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ScreenSystems;

/// The screen's root node.
#[derive(Component)]
struct ScreenRoot;

/// Enter on the screen starts the run.
fn enter_starts(keys: Res<ButtonInput<KeyCode>>, mut picks: MessageWriter<PickChoice>) {
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
        picks.write(PickChoice(Pick::Start));
    }
}

/// Applies the picks: a choice the profile allows is chosen, a locked one
/// refused; Start starts a recorded run from the profile's setup.
fn apply_picks(
    mut picks: MessageReader<PickChoice>,
    saved: Res<Saved>,
    mut choice: ResMut<Choice>,
    mut seeds: ResMut<Seeds>,
    mut new_game: MessageWriter<NewGame>,
) {
    for PickChoice(pick) in picks.read() {
        match *pick {
            Pick::Loadout(loadout) if saved.profile.loadouts().contains(&loadout) => {
                choice.loadout = loadout;
            }
            Pick::Level(level) if level <= saved.profile.levels_unlocked() => {
                choice.level = level;
            }
            Pick::Loadout(_) | Pick::Level(_) => info!("refused {pick:?}: locked"),
            Pick::Start => match saved.profile.setup(choice.loadout, choice.level) {
                Ok(setup) => {
                    new_game.write(NewGame {
                        seed: seeds.next(),
                        setup,
                        recorded: true,
                    });
                }
                Err(locked) => info!("refused Start: {locked}"),
            },
        }
    }
}

/// Draws the screen when it opens, and again whenever the choice or the
/// profile changes.
fn draw_screen(
    mut commands: Commands,
    roots: Query<Entity, With<ScreenRoot>>,
    saved: Res<Saved>,
    choice: Res<Choice>,
) {
    if !roots.is_empty() && !choice.is_changed() && !saved.is_changed() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let screen = Screen::of(&saved.profile, *choice, saved.note.as_deref());
    spawn_screen(&mut commands, &screen);
}

fn text(content: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(FontSize::Px(size)),
        TextColor(color),
        Pickable::IGNORE,
    )
}

fn spawn_screen(commands: &mut Commands, screen: &Screen) {
    let root = commands
        .spawn((
            ScreenRoot,
            DespawnOnExit(AppState::Profile),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // Centred by its auto margins, not by `JustifyContent::Center`: in a
    // window too short for it, the screen then runs off the bottom only, and
    // the title stays in view.
    let column = commands
        .spawn((
            Node {
                margin: UiRect::all(auto()),
                padding: UiRect::vertical(px(8)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(column);
    let title = commands.spawn(text("Mineswept", 34.0, TITLE)).id();
    let mut children = vec![
        title,
        commands.spawn(text("Loadout", 18.0, TEXT)).id(),
        button_row(commands, &screen.loadouts, 150.0),
        commands.spawn(text("Ladder level", 18.0, TEXT)).id(),
        button_row(commands, &screen.levels, 48.0),
    ];
    for line in &screen.level_lines {
        children.push(commands.spawn(text(line.clone(), 15.0, LOCKED_TEXT)).id());
    }
    children.push(button(
        commands,
        &Button {
            pick: Pick::Start,
            label: "Start run  (Enter)".into(),
            available: true,
            chosen: false,
        },
        220.0,
    ));
    let lists = commands
        .spawn((
            // Side by side when they fit, one under the other in a narrow
            // window.
            Node {
                max_width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(48),
                row_gap: px(10),
                margin: UiRect::top(px(8)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let records = list(commands, "Records", &screen.records);
    let milestones = list(commands, "Milestones", &screen.milestones);
    commands.entity(lists).add_children(&[records, milestones]);
    children.push(lists);
    if let Some(note) = &screen.note {
        children.push(commands.spawn(text(note.clone(), 15.0, NOTE)).id());
    }
    commands.entity(column).add_children(&children);
}

fn list(commands: &mut Commands, title: &str, lines: &[String]) -> Entity {
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mut children = vec![commands.spawn(text(title, 17.0, TITLE)).id()];
    for line in lines {
        children.push(commands.spawn(text(line.clone(), 15.0, TEXT)).id());
    }
    commands.entity(column).add_children(&children);
    column
}

fn button_row(commands: &mut Commands, buttons: &[Button], width: f32) -> Entity {
    let row = commands
        .spawn((
            // Wraps in a window too narrow for one line, so every button
            // stays in reach.
            Node {
                max_width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(8),
                row_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let children: Vec<Entity> = buttons
        .iter()
        .map(|look| button(commands, look, width))
        .collect();
    commands.entity(row).add_children(&children);
    row
}

const fn colour(look: &Button) -> Color {
    match (look.available, look.chosen) {
        (_, true) => CHOSEN,
        (true, false) => AVAILABLE,
        (false, false) => LOCKED,
    }
}

fn button(commands: &mut Commands, look: &Button, min_width: f32) -> Entity {
    let label_color = if look.available { TEXT } else { LOCKED_TEXT };
    commands
        .spawn((
            look.pick,
            Hover {
                available: look.available && !look.chosen,
            },
            Node {
                min_width: px(min_width),
                padding: UiRect::axes(px(14), px(8)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(colour(look)),
            Pickable::default(),
        ))
        .with_child(text(look.label.clone(), 17.0, label_color))
        .observe(on_button_click)
        .observe(on_hover::<PointerOver>(true))
        .observe(on_hover::<PointerOut>(false))
        .id()
}

/// Whether a button lights up under the pointer.
#[derive(Component)]
struct Hover {
    available: bool,
}

/// Clicking a button asks for its pick, locked or not: the profile
/// decides, and a refusal is logged.
fn on_button_click(
    click: On<PointerClick>,
    picks: Query<&Pick>,
    mut writer: MessageWriter<PickChoice>,
) {
    if let Ok(pick) = picks.get(click.entity) {
        writer.write(PickChoice(*pick));
    }
}

fn on_hover<E: EntityEvent>(over: bool) -> impl Fn(On<E>, Query<(&Hover, &mut BackgroundColor)>) {
    move |event, mut buttons| {
        if let Ok((hover, mut background)) = buttons.get_mut(event.event_target())
            && hover.available
        {
            background.0 = if over { AVAILABLE_HOVER } else { AVAILABLE };
        }
    }
}

#[cfg(test)]
mod tests {
    use mineswept_meta::{Ending, RunSummary};

    use super::*;

    fn summary(ending: Ending, floor: u8, gold: u32) -> RunSummary {
        RunSummary {
            level: 0,
            ending,
            floor,
            elites: 0,
            puzzles: 0,
            relics: 0,
            gold,
        }
    }

    fn button(screen: &Screen, pick: Pick) -> &Button {
        screen
            .loadouts
            .iter()
            .chain(&screen.levels)
            .find(|button| button.pick == pick)
            .unwrap()
    }

    #[test]
    fn fresh_profile() {
        let screen = Screen::of(&Profile::new(), Choice::default(), None);
        let standard = button(&screen, Pick::Loadout(Loadout::Standard));
        assert!(standard.available && standard.chosen);
        // Locked loadout: unavailable, naming its milestone.
        let scout = button(&screen, Pick::Loadout(Loadout::Scout));
        assert!(!scout.available);
        assert_eq!(scout.label, "Scout (Reach floor 5)");
        // Locked level: only level 0 is open.
        let open: Vec<bool> = screen.levels.iter().map(|b| b.available).collect();
        assert_eq!(open, [true, false, false, false, false, false]);
        assert_eq!(
            screen.level_lines,
            ["Level 0: No modifiers", "Win level 0 to open level 1"]
        );
        assert_eq!(screen.records, ["Runs 0   Wins 0   Elites 0   Puzzles 0"]);
        assert_eq!(screen.note, None);
    }

    #[test]
    fn unlocked_loadout_and_opened_level() {
        let mut profile = Profile::new();
        profile.record(&summary(Ending::Won, 6, 120));
        let choice = Choice {
            loadout: Loadout::Hoarder,
            level: 1,
        };
        let screen = Screen::of(&profile, choice, None);
        let hoarder = button(&screen, Pick::Loadout(Loadout::Hoarder));
        assert!(hoarder.available && hoarder.chosen);
        assert_eq!(hoarder.label, "Hoarder");
        let one = button(&screen, Pick::Level(1));
        assert!(one.available && one.chosen);
        assert!(!button(&screen, Pick::Level(2)).available);
        assert_eq!(screen.level_lines[0], "Level 1: Shop prices +25%");
        assert!(
            screen
                .level_lines
                .contains(&"Win level 1 to open level 2".to_owned())
        );
    }

    #[test]
    fn records_after_runs() {
        let mut profile = Profile::new();
        profile.record(&summary(Ending::Lost, 3, 0));
        let screen = Screen::of(&profile, Choice::default(), None);
        assert_eq!(
            screen.records,
            [
                "Runs 1   Wins 0   Elites 0   Puzzles 0",
                "Level 0: 1 runs, 0 wins, best floor 3"
            ]
        );
    }

    #[test]
    fn milestone_list() {
        let mut profile = Profile::new();
        profile.record(&summary(Ending::Lost, 3, 0));
        let screen = Screen::of(&profile, Choice::default(), None);
        assert_eq!(screen.milestones.len(), 7);
        assert_eq!(screen.milestones[0], "[x] Reach floor 3: unlocks Spyglass");
        assert_eq!(
            screen.milestones[1],
            "[ ] Reach floor 5: unlocks Compass, Scout"
        );
        assert_eq!(
            screen
                .milestones
                .iter()
                .filter(|line| line.starts_with("[ ]"))
                .count(),
            6
        );
    }

    #[test]
    fn note_and_text() {
        let screen = Screen::of(
            &Profile::new(),
            Choice::default(),
            Some("Progress won't be saved."),
        );
        let text = screen.text();
        assert!(text.starts_with("loadouts: *Standard | Scout (Reach floor 5) (locked) | "));
        assert!(text.contains("\nlevels: *0 | 1 (locked) | "), "{text}");
        assert!(text.ends_with("note: Progress won't be saved."), "{text}");
    }

    #[test]
    fn seeds() {
        let mut seeds = Seeds { first: Some(7) };
        assert_eq!(seeds.next(), 7);
        assert_ne!(seeds.next(), 7);
    }
}
