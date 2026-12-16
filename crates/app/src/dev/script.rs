//! Scripted runs: drive and inspect the game without a person at the mouse.
//!
//! `MINESWEPT_SCRIPT` holds space-separated steps, run in order, each once
//! event playback is idle (the pause on a cleared room counts as playback).
//! The game exits after the last step.
//!
//! - `rX,Y` / `fX,Y` / `cX,Y`: send a reveal / flag toggle / chord directly
//! - `LX,Y` / `RX,Y` / `MX,Y`: click tile (X,Y) with the left / right / middle
//!   button, through the same pointer handling a player uses
//! - `key:r` / `key:h`: press the restart / hint key
//! - `enter:C`: choose the room in column C on the next floor directly
//! - `pick:C`: click that room on the map screen, through pointer handling
//! - `buy:hint` / `buy:heal` / `buy:relic`: click that item in the open
//!   shop's panel, through pointer handling; with no such row, the refusal
//!   is logged
//! - `take:NAME`: click the relic NAME (any case) in the open offer panel;
//!   with no such row, the refusal is logged
//! - `solve`: play the solver's moves until the current board is won or the
//!   game is over; in a puzzle, one proven safe reveal, which answers it
//! - `dump`: log the tiles as drawn, as a text grid: `#` hidden, `F` flagged,
//!   `.` empty, digits, `*` mine, `X` wrong flag, then in a puzzle its line
//!   (`puzzle:`): its goal and reward, or its outcome. On the map screen, log the
//!   map instead, top floor first, two characters a room: `##` fogged, `??`
//!   fogged and reachable, `o3` / `e1` / `S1` an entered ordinary / elite /
//!   shop room and its danger number, `r0` / `t1` / `v2` / `p1` an entered
//!   rest / treasure / event / puzzle, `s2` a scouted room and its danger
//!   number, `$$` a
//!   known shop (`$?` if reachable) and `$2` one scouted; then the current
//!   room, the open shop's stock, the open relic offer (`offer:`), the open
//!   encounter (`encounter:`) with one line per option, its cost and gain,
//!   and whether it can be chosen, and the relics owned (`relics:`)
//! - `hud`: log the HUD and banner text
//! - `state`: log whether a board is played (`Playing`), the map is shown
//!   (`Map`), or the game is over (`GameOver`)
//! - `shot:PATH`: save a screenshot to PATH and wait until it is written
//! - `menu`: leave the run for the profile screen, as R does (recording it as
//!   abandoned if it is recorded and was played), even when an override
//!   skips the screen
//! - `loadout:NAME` / `level:N`: click that loadout or ladder level on the
//!   profile screen, through pointer handling; a locked one is refused and
//!   the refusal logged, as is a choice with no button
//! - `start`: click Start on the profile screen
//!
//! On the profile screen, `dump` logs what it shows: the loadouts and levels
//! (`*` chosen, `(locked)`), what the chosen level adds, the records, the
//! milestones (`[x]` earned) and any note about saving; `state` logs
//! `Profile`.
//!
//! An unknown or malformed step stops the run with an error naming it.

use std::collections::VecDeque;
use std::path::PathBuf;

use bevy::camera::NormalizedRenderTarget;
use bevy::ecs::system::SystemParam;
use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PrimaryWindow, WindowRef};
use mineswept_core::{Action, BoardStatus, Pos, TileView};
use mineswept_run::{
    BOSS_ROOM, Encounter, Loadout, MAX_LEVEL, MapPos, MapTile, Relic, RoomKind, RunView, ShopItem,
};
use mineswept_solver::{HintKind, analyse, hint};

use crate::anim::{EventQueue, RoomPause};
use crate::game::Game;
use crate::hud::puzzle_text;
use crate::map_view::MapRoom;
use crate::panel::{PanelChoice, PanelRow, option_look};
use crate::profile_screen::{Choice, Pick, Screen};
use crate::saving::Saved;
use crate::view::{Shown, Tile, TileIndex};
use crate::{AppState, ChooseRoom, LeaveRun, PlayerAction};

/// Keys a script can press; released again on the next frame.
const SCRIPT_KEYS: [KeyCode; 2] = [KeyCode::KeyR, KeyCode::KeyH];

/// Seconds to let the view settle between operations.
const SETTLE_SECONDS: f32 = 0.2;
/// Seconds to wait before the first step, while render pipelines compile.
const WARMUP_SECONDS: f32 = 2.0;

/// One operation of a run. Most steps are one operation; a click is three
/// (move, press, release), so picking sees the pointer arrive first.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Op {
    Act(Action),
    Enter(usize),
    Solve,
    PointerMove(Pos),
    /// Move the pointer to the room in this column on the next floor.
    PointerMoveRoom(usize),
    /// Move the pointer to this choice's row in the panel.
    PointerMovePanel(PanelChoice),
    /// Move the pointer to this button on the profile screen.
    PointerMovePick(Pick),
    Menu,
    PointerPress(PointerButton),
    PointerRelease(PointerButton),
    PressKey(KeyCode),
    Shot(PathBuf),
    AwaitFile(PathBuf),
    Dump,
    LogState,
    LogHud,
}

#[derive(Resource)]
struct Script {
    ops: VecDeque<Op>,
    wait: f32,
    pointer: Vec2,
    /// The moves `solve` sent last, to stop if it would repeat them.
    last_solve: Vec<Action>,
}

pub fn plugin(app: &mut App) {
    let Ok(source) = std::env::var("MINESWEPT_SCRIPT") else {
        return;
    };
    match parse_script(&source) {
        Ok(ops) => {
            app.insert_resource(Script {
                ops: ops.into(),
                wait: WARMUP_SECONDS,
                pointer: Vec2::ZERO,
                last_solve: Vec::new(),
            })
            .add_systems(
                Update,
                run_script
                    .before(crate::input::restart_on_key)
                    .before(crate::hint::hint_on_key),
            );
        }
        Err(problem) => {
            error!("MINESWEPT_SCRIPT: {problem}");
            app.add_systems(Startup, |mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::error());
            });
        }
    }
}

/// Parses a whole script, or names the first bad step.
fn parse_script(source: &str) -> Result<Vec<Op>, String> {
    let mut ops = Vec::new();
    for token in source.split_whitespace() {
        ops.extend(
            parse_step(token).ok_or_else(|| format!("unknown or malformed step {token:?}"))?,
        );
    }
    Ok(ops)
}

fn parse_step(token: &str) -> Option<Vec<Op>> {
    if let Some(path) = token.strip_prefix("shot:") {
        if path.is_empty() {
            return None;
        }
        let path = PathBuf::from(path);
        return Some(vec![Op::Shot(path.clone()), Op::AwaitFile(path)]);
    }
    if let Some(column) = token.strip_prefix("enter:") {
        return Some(vec![Op::Enter(column.parse().ok()?)]);
    }
    let pick = if let Some(name) = token.strip_prefix("loadout:") {
        let loadout = Loadout::ALL
            .into_iter()
            .find(|loadout| loadout.name().eq_ignore_ascii_case(name))?;
        Some(Pick::Loadout(loadout))
    } else if let Some(level) = token.strip_prefix("level:") {
        Some(Pick::Level(
            level.parse().ok().filter(|&level| level <= MAX_LEVEL)?,
        ))
    } else if token == "start" {
        Some(Pick::Start)
    } else {
        None
    };
    if let Some(pick) = pick {
        let button = PointerButton::Primary;
        return Some(vec![
            Op::PointerMovePick(pick),
            Op::PointerPress(button),
            Op::PointerRelease(button),
        ]);
    }
    let choice = if let Some(n) = token.strip_prefix("choose:") {
        let n: usize = n.parse().ok()?;
        Some(PanelChoice::Choose(n.checked_sub(1)?))
    } else if let Some(item) = token.strip_prefix("buy:") {
        Some(PanelChoice::Buy(match item {
            "hint" => ShopItem::Hint,
            "heal" => ShopItem::Heal,
            "relic" => ShopItem::Relic,
            _ => return None,
        }))
    } else if let Some(name) = token.strip_prefix("take:") {
        let relic = Relic::ALL
            .into_iter()
            .find(|relic| relic.name().eq_ignore_ascii_case(name))?;
        Some(PanelChoice::Take(relic))
    } else {
        None
    };
    if let Some(choice) = choice {
        let button = PointerButton::Primary;
        return Some(vec![
            Op::PointerMovePanel(choice),
            Op::PointerPress(button),
            Op::PointerRelease(button),
        ]);
    }
    if let Some(column) = token.strip_prefix("pick:") {
        let button = PointerButton::Primary;
        return Some(vec![
            Op::PointerMoveRoom(column.parse().ok()?),
            Op::PointerPress(button),
            Op::PointerRelease(button),
        ]);
    }
    match token {
        "solve" => return Some(vec![Op::Solve]),
        "menu" => return Some(vec![Op::Menu]),
        "key:r" => return Some(vec![Op::PressKey(KeyCode::KeyR)]),
        "key:h" => return Some(vec![Op::PressKey(KeyCode::KeyH)]),
        "dump" => return Some(vec![Op::Dump]),
        "state" => return Some(vec![Op::LogState]),
        "hud" => return Some(vec![Op::LogHud]),
        _ => {}
    }
    let kind = token.chars().next()?;
    let pos = parse_pos(&token[kind.len_utf8()..])?;
    let button = match kind {
        'r' => return Some(vec![Op::Act(Action::Reveal(pos))]),
        'f' => return Some(vec![Op::Act(Action::ToggleFlag(pos))]),
        'c' => return Some(vec![Op::Act(Action::Chord(pos))]),
        'L' => PointerButton::Primary,
        'R' => PointerButton::Secondary,
        'M' => PointerButton::Middle,
        _ => return None,
    };
    Some(vec![
        Op::PointerMove(pos),
        Op::PointerPress(button),
        Op::PointerRelease(button),
    ])
}

fn parse_pos(text: &str) -> Option<Pos> {
    let (x, y) = text.split_once(',')?;
    Some(Pos::new(x.parse().ok()?, y.parse().ok()?))
}

/// What the inspection steps, and the steps that depend on the game, read.
#[derive(SystemParam)]
struct Inspect<'w, 's> {
    tiles: Query<'w, 's, (&'static Tile, &'static Shown)>,
    labels: Query<'w, 's, &'static Text2d>,
    rooms: Query<'w, 's, (Entity, &'static MapRoom)>,
    panel_rows: Query<'w, 's, (Entity, &'static PanelRow)>,
    state: Res<'w, State<AppState>>,
    ui_texts: Query<'w, 's, &'static Text>,
    game: Res<'w, Game>,
    pause: Res<'w, RoomPause>,
    picks: Query<
        'w,
        's,
        (
            &'static Pick,
            &'static UiGlobalTransform,
            &'static ComputedNode,
        ),
    >,
    saved: Res<'w, Saved>,
    choice: Res<'w, Choice>,
}

/// The map as the player sees it, as text: see the module docs.
fn map_dump(run: RunView<'_>) -> String {
    let map = run.map();
    let reachable: Vec<MapPos> = map.reachable().collect();
    // The boss room first, above the middle column: `BB`, or `B?` once
    // reachable.
    let boss = if reachable.contains(&BOSS_ROOM) {
        "B?"
    } else {
        "BB"
    };
    let pad = "   ".repeat(BOSS_ROOM.column);
    let mut lines = vec![format!("{pad}{boss}")];
    for floor in (0..map.floors()).rev() {
        let mut line = String::new();
        for column in 0..map.width() {
            let pos = MapPos::new(floor, column);
            let room = match map.tile(pos) {
                MapTile::Fogged { shop: true } if reachable.contains(&pos) => "$?".to_owned(),
                MapTile::Fogged { shop: true } => "$$".to_owned(),
                MapTile::Fogged { shop: false } if reachable.contains(&pos) => "??".to_owned(),
                MapTile::Fogged { shop: false } => "##".to_owned(),
                MapTile::Boss => "BB".to_owned(),
                MapTile::Scouted { danger, shop } => {
                    format!("{}{danger}", if shop { '$' } else { 's' })
                }
                MapTile::Entered { kind, danger } => {
                    let kind = match kind {
                        RoomKind::Ordinary => 'o',
                        RoomKind::Elite => 'e',
                        RoomKind::Shop => 'S',
                        RoomKind::Encounter(Encounter::Rest) => 'r',
                        RoomKind::Encounter(Encounter::Treasure) => 't',
                        RoomKind::Encounter(Encounter::Event(_)) => 'v',
                        RoomKind::Encounter(Encounter::Puzzle) => 'p',
                        RoomKind::Boss => 'B',
                    };
                    format!("{kind}{danger}")
                }
            };
            if column > 0 {
                line.push(' ');
            }
            line.push_str(&room);
        }
        lines.push(line);
    }
    let current = map.current();
    lines.push(format!("current {},{}", current.floor, current.column));
    if let Some(stock) = run.shop() {
        let relic = stock.relic.map_or(String::new(), |relic| {
            let sold = if stock.relics == 0 { " (sold)" } else { "" };
            format!(", relic {}{sold}", relic.name())
        });
        lines.push(format!(
            "shop: hint charges {}, healing {}{relic}",
            stock.hints, stock.heals
        ));
    }
    let names = |relics: &[Relic]| {
        relics
            .iter()
            .map(|relic| relic.name())
            .collect::<Vec<_>>()
            .join(", ")
    };
    if let Some(offer) = run.offer() {
        lines.push(format!("offer: {}", names(offer)));
    }
    if let Some(encounter) = run.encounter() {
        lines.push(format!("encounter: {}", encounter.name()));
        for (index, &option) in encounter.options().iter().enumerate() {
            let (label, detail) = option_look(option, run.encounter_relic());
            let can = match run.can_choose(index) {
                Ok(_) => "ok".to_owned(),
                Err(rejection) => format!("refused: {rejection:?}"),
            };
            lines.push(format!("  {}. {label}: {detail} ({can})", index + 1));
        }
    }
    if !run.relics().is_empty() {
        lines.push(format!("relics: {}", names(run.relics())));
    }
    lines.join("\n")
}

/// The open puzzle's line under the board dump: see the module docs.
fn puzzle_line(run: RunView<'_>) -> Option<String> {
    run.puzzle()
        .map(|puzzle| format!("puzzle: {}", puzzle_text(puzzle)))
}

/// The board's tiles as drawn, as text: see the module docs.
fn board_dump(tiles: &Query<(&Tile, &Shown)>, labels: &Query<&Text2d>, height: u16) -> String {
    let mut rows = vec![String::new(); usize::from(height)];
    let mut cells: Vec<_> = tiles.iter().collect();
    cells.sort_by_key(|(tile, _)| (tile.pos.y, tile.pos.x));
    for (tile, shown) in &cells {
        let text = labels.get(tile.label).map_or("", |label| label.0.as_str());
        let cell = match (shown, text) {
            (Shown::Hidden, _) => "#",
            (Shown::Revealed, "") => ".",
            (_, text) => text,
        };
        let row = &mut rows[usize::from(tile.pos.y)];
        row.push_str(cell);
        row.push(' ');
    }
    format!("view ({} tiles):\n{}", cells.len(), rows.join("\n"))
}

/// The solver's next moves on `game`'s board: every proven-safe hidden
/// tile, or else the hint's move (unflagging a wrong flag, or the safest
/// guess). A hinted tile that is flagged is unflagged first. On a boss
/// board waiting for the mark, the solver's mark. None once the board is
/// finished.
fn solver_moves(game: &Game) -> Vec<Action> {
    let Some(view) = game.board_view() else {
        return Vec::new();
    };
    if matches!(view.status(), BoardStatus::Won | BoardStatus::Lost) {
        return Vec::new();
    }
    let puzzle = game.run_view().and_then(|run| run.puzzle());
    if puzzle.is_some_and(|puzzle| puzzle.answer.is_some()) {
        return Vec::new();
    }
    let analysis = analyse(view);
    if view.status() == BoardStatus::AwaitingMark {
        return analysis
            .recommend()
            .filter(|best| best.mark)
            .map_or_else(Vec::new, |best| vec![Action::MarkBoss(best.pos)]);
    }
    let mut safe: Vec<Action> = analysis
        .safe_tiles()
        .filter(|&at| view.tile(at) == Some(TileView::Hidden))
        .map(Action::Reveal)
        .collect();
    if puzzle.is_some() {
        // A puzzle takes one reveal: its answer.
        safe.truncate(1);
    }
    if !safe.is_empty() {
        return safe;
    }
    let Some(next) = hint(view) else {
        return Vec::new();
    };
    match (next.kind, view.tile(next.pos)) {
        (HintKind::WrongFlag, _) | (_, Some(TileView::Flagged)) => {
            vec![Action::ToggleFlag(next.pos)]
        }
        _ => vec![Action::Reveal(next.pos)],
    }
}

#[expect(clippy::too_many_lines, reason = "one short match arm per script step")]
fn run_script(
    time: Res<Time>,
    mut script: ResMut<Script>,
    queue: Res<EventQueue>,
    index: Res<TileIndex>,
    transforms: Query<&GlobalTransform>,
    camera: Single<(&Camera, &GlobalTransform)>,
    window: Single<Entity, With<PrimaryWindow>>,
    mut actions: MessageWriter<PlayerAction>,
    mut choices: MessageWriter<ChooseRoom>,
    mut pointer_input: MessageWriter<PointerInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
    mut leave: MessageWriter<LeaveRun>,
    mut commands: Commands,
    inspect: Inspect,
) {
    let Inspect {
        tiles,
        labels,
        rooms,
        panel_rows,
        state,
        ui_texts,
        game,
        pause,
        picks,
        saved,
        choice,
    } = inspect;
    for key in SCRIPT_KEYS {
        keys.release(key);
    }
    if script.wait > 0.0 {
        script.wait -= time.delta_secs();
        return;
    }
    if !queue.is_idle() || pause.0.is_some() {
        return;
    }
    let Some(op) = script.ops.pop_front() else {
        info!("script finished");
        exit.write(AppExit::Success);
        return;
    };
    script.wait = SETTLE_SECONDS;

    let target = WindowRef::Primary
        .normalize(Some(*window))
        .map(NormalizedRenderTarget::Window)
        .expect("primary window exists");
    let (camera, camera_transform) = *camera;
    let mut send = |position: Vec2, action: PointerAction| {
        pointer_input.write(PointerInput::new(
            PointerId::Mouse,
            Location {
                target: target.clone(),
                position,
            },
            action,
        ));
    };

    match op {
        Op::Act(action) => {
            actions.write(PlayerAction(action));
        }
        Op::Enter(column) => {
            choices.write(ChooseRoom(column));
        }
        Op::Solve => {
            let moves = solver_moves(&game);
            if *state.get() != AppState::Playing || moves.is_empty() {
                script.last_solve.clear();
            } else if moves == script.last_solve {
                // The same moves again: the last ones changed nothing.
                error!("script: solve is stuck, repeating {moves:?}");
                exit.write(AppExit::error());
            } else {
                actions.write_batch(moves.iter().copied().map(PlayerAction));
                script.last_solve = moves;
                script.ops.push_front(Op::Solve);
            }
        }
        Op::PointerMovePanel(choice) if !panel_rows.iter().any(|(_, row)| row.choice == choice) => {
            // No such row: nothing to click, so the press and release go too.
            info!("script: refused {choice:?}: no panel row for it");
            let skipped = script.ops.len().min(2);
            script.ops.drain(..skipped);
        }
        Op::Menu => {
            leave.write(LeaveRun);
        }
        Op::PointerMovePick(pick) => {
            // A UI node's transform is its centre, in physical pixels.
            let button = picks
                .iter()
                .find(|(button, _, _)| **button == pick)
                .map(|(_, transform, node)| transform.translation * node.inverse_scale_factor());
            if let Some(screen) = button {
                let delta = screen - script.pointer;
                script.pointer = screen;
                send(screen, PointerAction::Move { delta });
            } else {
                info!("script: refused {pick:?}: no button for it on screen");
                let skipped = script.ops.len().min(2);
                script.ops.drain(..skipped);
            }
        }
        Op::PointerMove(_) | Op::PointerMoveRoom(_) | Op::PointerMovePanel(_) => {
            let target = match op {
                Op::PointerMove(pos) => index.get(pos),
                Op::PointerMoveRoom(column) => {
                    let next_floor = game.run_view().map(|run| run.floor() + 1);
                    rooms
                        .iter()
                        .find(|(_, room)| {
                            Some(room.pos.floor) == next_floor && room.pos.column == column
                        })
                        .map(|(entity, _)| entity)
                }
                Op::PointerMovePanel(choice) => panel_rows
                    .iter()
                    .find(|(_, row)| row.choice == choice)
                    .map(|(entity, _)| entity),
                _ => unreachable!("matched above"),
            };
            let screen = target
                .and_then(|entity| transforms.get(entity).ok())
                .and_then(|world| {
                    camera
                        .world_to_viewport(camera_transform, world.translation())
                        .ok()
                });
            let Some(screen) = screen else {
                error!("script: {op:?} targets nothing on screen");
                exit.write(AppExit::error());
                return;
            };
            let delta = screen - script.pointer;
            script.pointer = screen;
            send(screen, PointerAction::Move { delta });
        }
        Op::PointerPress(button) => send(script.pointer, PointerAction::Press(button)),
        Op::PointerRelease(button) => send(script.pointer, PointerAction::Release(button)),
        Op::PressKey(key) => keys.press(key),
        Op::Shot(path) => {
            let _ = std::fs::remove_file(&path);
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
        }
        Op::AwaitFile(path) => {
            let written = std::fs::metadata(&path).is_ok_and(|meta| meta.len() > 0);
            if !written {
                script.ops.push_front(Op::AwaitFile(path));
                script.wait = 0.05;
            }
        }
        Op::Dump if *state.get() == AppState::Profile => {
            let screen = Screen::of(&saved.profile, *choice, saved.note.as_deref());
            info!("profile screen:\n{}", screen.text());
        }
        Op::Dump if *state.get() == AppState::Map => {
            if let Some(run) = game.run_view() {
                info!("map:\n{}", map_dump(run));
            }
        }
        Op::Dump => {
            let mut dump = board_dump(
                &tiles,
                &labels,
                game.board_view().map_or(0, |view| view.height()),
            );
            if let Some(line) = game.run_view().and_then(puzzle_line) {
                dump.push('\n');
                dump.push_str(&line);
            }
            info!("{dump}");
        }
        Op::LogState => info!("state: {:?}", state.get()),
        Op::LogHud => {
            for text in &ui_texts {
                info!("hud: {}", text.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: Pos = Pos::new(4, 2);

    #[test]
    fn direct_actions() {
        assert_eq!(parse_script("r4,2"), Ok(vec![Op::Act(Action::Reveal(POS))]));
        assert_eq!(
            parse_script("f4,2"),
            Ok(vec![Op::Act(Action::ToggleFlag(POS))])
        );
        assert_eq!(parse_script("c4,2"), Ok(vec![Op::Act(Action::Chord(POS))]));
    }

    #[test]
    fn clicks_move_then_press_then_release() {
        for (step, button) in [
            ("L4,2", PointerButton::Primary),
            ("R4,2", PointerButton::Secondary),
            ("M4,2", PointerButton::Middle),
        ] {
            assert_eq!(
                parse_script(step),
                Ok(vec![
                    Op::PointerMove(POS),
                    Op::PointerPress(button),
                    Op::PointerRelease(button),
                ])
            );
        }
    }

    #[test]
    fn keys_and_inspection() {
        assert_eq!(
            parse_script("key:r key:h dump hud state"),
            Ok(vec![
                Op::PressKey(KeyCode::KeyR),
                Op::PressKey(KeyCode::KeyH),
                Op::Dump,
                Op::LogHud,
                Op::LogState
            ])
        );
    }

    #[test]
    fn profile_screen_steps() {
        let click = PointerButton::Primary;
        let clicked = |pick| {
            vec![
                Op::PointerMovePick(pick),
                Op::PointerPress(click),
                Op::PointerRelease(click),
            ]
        };
        assert_eq!(parse_script("menu"), Ok(vec![Op::Menu]));
        assert_eq!(
            parse_script("loadout:scout"),
            Ok(clicked(Pick::Loadout(Loadout::Scout)))
        );
        assert_eq!(
            parse_script("loadout:Hoarder"),
            Ok(clicked(Pick::Loadout(Loadout::Hoarder)))
        );
        assert_eq!(parse_script("level:5"), Ok(clicked(Pick::Level(5))));
        assert_eq!(parse_script("start"), Ok(clicked(Pick::Start)));
        assert!(parse_script("loadout:knight").is_err());
        assert!(parse_script("level:6").is_err());
        assert!(parse_script("level:x").is_err());
    }

    #[test]
    fn run_steps() {
        let click = PointerButton::Primary;
        assert_eq!(
            parse_script("solve enter:3 pick:1"),
            Ok(vec![
                Op::Solve,
                Op::Enter(3),
                Op::PointerMoveRoom(1),
                Op::PointerPress(click),
                Op::PointerRelease(click),
            ])
        );
    }

    #[test]
    fn panel_steps() {
        let click = PointerButton::Primary;
        let clicked = |choice| {
            vec![
                Op::PointerMovePanel(choice),
                Op::PointerPress(click),
                Op::PointerRelease(click),
            ]
        };
        assert_eq!(
            parse_script("buy:relic"),
            Ok(clicked(PanelChoice::Buy(ShopItem::Relic)))
        );
        assert_eq!(
            parse_script("take:Lantern"),
            Ok(clicked(PanelChoice::Take(Relic::Lantern)))
        );
        assert_eq!(
            parse_script("take:heart"),
            Ok(clicked(PanelChoice::Take(Relic::Heart)))
        );
        assert!(parse_script("take:sword").is_err());
        assert!(parse_script("buy:sword").is_err());
        // Options count from 1.
        assert_eq!(
            parse_script("choose:1"),
            Ok(clicked(PanelChoice::Choose(0)))
        );
        assert_eq!(
            parse_script("choose:2"),
            Ok(clicked(PanelChoice::Choose(1)))
        );
        assert!(parse_script("choose:0").is_err());
        assert!(parse_script("choose:x").is_err());
    }

    #[test]
    fn solve_has_nothing_to_play_without_a_board() {
        // A run whose first room is solved, then an encounter room entered.
        for seed in 0..100 {
            let map = mineswept_run::Map::generate(seed);
            let Some((column, kind)) = map.encounter(1) else {
                continue;
            };
            // A puzzle has a board: see `solve_answers_a_puzzle`.
            if column.abs_diff(2) > 1 || kind == Encounter::Puzzle {
                continue;
            }
            let mut game = Game::new(None, seed);
            for _ in 0..500 {
                let moves = solver_moves(&game);
                if moves.is_empty() {
                    break;
                }
                for action in moves {
                    let _ = game.act(action);
                }
            }
            if game.enter(column).is_err() {
                continue; // the solver lost the first room
            }
            assert!(game.board_view().is_none());
            assert_eq!(solver_moves(&game), Vec::new());
            return;
        }
        panic!("no encounter next to the start in 100 seeds");
    }

    #[test]
    fn solve_answers_a_puzzle() {
        let mut game = crate::game::in_puzzle();
        let moves = solver_moves(&game);
        assert_eq!(moves.len(), 1, "{moves:?}");
        let events = game.act(moves[0]).unwrap();
        assert!(events.contains(&mineswept_run::RunEvent::PuzzleAnswered {
            pos: match moves[0] {
                Action::Reveal(pos) => pos,
                other => panic!("{other:?}"),
            },
            solved: true
        }));
        assert_eq!(solver_moves(&game), Vec::new());
        let run = game.run_view().unwrap();
        let line = puzzle_line(run).unwrap();
        assert!(line.starts_with("puzzle: Puzzle solved: "), "{line}");
    }

    #[test]
    fn dump_in_a_puzzle() {
        let mut game = crate::game::in_puzzle();
        let run = game.run_view().unwrap();
        let line = puzzle_line(run).unwrap();
        assert!(
            line.starts_with("puzzle: Puzzle: reveal a safe tile for "),
            "{line}"
        );
        // A chord is refused, and the puzzle stays open.
        let number = run
            .board()
            .unwrap()
            .tiles()
            .find(|(_, tile)| matches!(tile, TileView::Revealed(n) if *n > 0))
            .unwrap()
            .0;
        assert_eq!(
            game.act(Action::Chord(number)),
            Err("PuzzleChord".to_owned())
        );
        assert_eq!(game.run_view().unwrap().puzzle().unwrap().answer, None);
        // Once answered, the map marks the room as a puzzle.
        game.act(solver_moves(&game)[0]).unwrap();
        let run = game.run_view().unwrap();
        let dump = map_dump(run);
        // The boss line first, then floors 6 down to 1: floor 2 is line 5.
        let row = dump.lines().nth(5).unwrap();
        let column = run.position().column;
        assert_eq!(row.as_bytes()[column * 3], b'p', "{dump}");
        assert!(!dump.contains("encounter:"), "{dump}");
    }

    #[test]
    fn map_dump_in_an_event() {
        // The first seed with an event on floor 2 next to the start.
        for seed in 0..2_000 {
            let map = mineswept_run::Map::generate(seed);
            let Some((column, Encounter::Event(event))) = map.encounter(1) else {
                continue;
            };
            if column.abs_diff(2) > 1 {
                continue;
            }
            let mut game = Game::new(None, seed);
            for _ in 0..500 {
                let moves = solver_moves(&game);
                if moves.is_empty() {
                    break;
                }
                for action in moves {
                    let _ = game.act(action);
                }
            }
            if game.enter(column).is_err() {
                continue;
            }
            let run = game.run_view().unwrap();
            let dump = map_dump(run);
            // The boss line first, then floors 6 down to 1: floor 2 is line 5.
            let row = dump.lines().nth(5).unwrap();
            assert_eq!(row.as_bytes()[column * 3], b'v', "{dump}");
            assert!(
                dump.contains(&format!("\nencounter: {}\n  1. ", event.name())),
                "{dump}"
            );
            for (index, &option) in event.options().iter().enumerate() {
                let (label, detail) = option_look(option, run.encounter_relic());
                let can = run.can_choose(index).map_or("refused", |_| "ok");
                assert!(
                    dump.contains(&format!("  {}. {label}: {detail} ({can}", index + 1)),
                    "{dump}"
                );
            }
            return;
        }
        panic!("no event next to the start in 2,000 seeds");
    }

    #[test]
    fn map_dump_shows_the_offer_and_relics() {
        // Seed 0: the elite above the start room.
        let mut run = mineswept_run::Run::new(0);
        let clear = |run: &mut mineswept_run::Run| {
            while let Some(view) = run.view().board()
                && view.status() != BoardStatus::Won
            {
                let analysis = analyse(view);
                let next = analysis
                    .safe_tiles()
                    .find(|&at| view.tile(at) == Some(TileView::Hidden))
                    .unwrap_or_else(|| analysis.recommend().unwrap().pos);
                run.apply(mineswept_run::RunAction::Board(Action::Reveal(next)))
                    .unwrap();
            }
        };
        clear(&mut run);
        run.apply(mineswept_run::RunAction::Enter(2)).unwrap();
        clear(&mut run);
        let offer = run.view().offer().unwrap().to_vec();
        let names: Vec<&str> = offer.iter().map(|relic| relic.name()).collect();
        let dump = map_dump(run.view());
        assert!(
            dump.ends_with(&format!("\noffer: {}", names.join(", "))),
            "{dump}"
        );
        run.apply(mineswept_run::RunAction::TakeRelic(offer[0]))
            .unwrap();
        let dump = map_dump(run.view());
        assert!(
            dump.ends_with(&format!("\nrelics: {}", offer[0].name())),
            "{dump}"
        );
    }

    #[test]
    fn map_dump_shows_entered_and_scouted_rooms() {
        // Seed 0's map has its only floor-2 elite above the start room, and
        // the start scouts the room to its right. Floors 2 and 3 show their
        // shops, in columns 4 and 3.
        let run = mineswept_run::Run::new(0);
        assert_eq!(
            map_dump(run.view()),
            "      BB\n\
             ## ## ## ## ##\n\
             ## ## ## ## ##\n\
             ## ## ## ## ##\n\
             ## ## ## $$ ##\n\
             ## ?? ?? ?? $$\n\
             ## ## o1 s1 ##\n\
             current 0,2"
        );
    }

    #[test]
    fn solve_unflags_before_revealing() {
        let mut game = Game::new(Some(mineswept_core::BoardConfig::new(9, 9, 10)), 1);
        let centre = Pos::new(4, 4);
        game.act(Action::ToggleFlag(centre)).unwrap();
        assert_eq!(solver_moves(&game), [Action::ToggleFlag(centre)]);
        game.act(Action::ToggleFlag(centre)).unwrap();
        assert_eq!(solver_moves(&game), [Action::Reveal(centre)]);
    }

    #[test]
    fn solve_never_reveals_a_flag() {
        // Flag every hidden tile after the first reveal: each move must
        // then be an unflag, never a refused reveal.
        let mut game = Game::new(Some(mineswept_core::BoardConfig::new(9, 9, 10)), 3);
        game.act(Action::Reveal(Pos::new(4, 4))).unwrap();
        let hidden: Vec<Pos> = game
            .board_view()
            .unwrap()
            .tiles()
            .filter(|&(_, tile)| tile == TileView::Hidden)
            .map(|(at, _)| at)
            .collect();
        for at in hidden {
            game.act(Action::ToggleFlag(at)).unwrap();
        }
        for _ in 0..200 {
            let moves = solver_moves(&game);
            if moves.is_empty() {
                break;
            }
            for action in moves {
                if let Action::Reveal(at) = action {
                    assert_ne!(game.board_view().unwrap().tile(at), Some(TileView::Flagged));
                }
                let _ = game.act(action);
            }
        }
        assert_ne!(game.board_view().unwrap().status(), BoardStatus::InProgress);
    }

    #[test]
    fn screenshot_waits_for_its_file() {
        let path = PathBuf::from("/tmp/a.png");
        assert_eq!(
            parse_script("shot:/tmp/a.png"),
            Ok(vec![Op::Shot(path.clone()), Op::AwaitFile(path)])
        );
    }

    #[test]
    fn steps_run_in_order() {
        assert_eq!(
            parse_script("  f0,0   dump\nr1,1 "),
            Ok(vec![
                Op::Act(Action::ToggleFlag(Pos::new(0, 0))),
                Op::Dump,
                Op::Act(Action::Reveal(Pos::new(1, 1))),
            ])
        );
    }

    #[test]
    fn unknown_steps_are_named() {
        for step in [
            "jump", "r4", "r4,x", "x4,2", "L-1,0", "shot:", "key:q", "é1,1", "enter:", "enter:x",
            "pick:-1", "solve:2",
        ] {
            let error = parse_script(&format!("dump {step}")).unwrap_err();
            assert!(error.contains(&format!("{step:?}")), "{step}: {error}");
        }
    }

    #[test]
    fn empty_script_has_no_steps() {
        assert_eq!(parse_script(""), Ok(vec![]));
    }
}
