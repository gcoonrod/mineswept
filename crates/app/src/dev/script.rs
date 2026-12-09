//! Scripted runs: drive and inspect the game without a person at the mouse.
//!
//! `MINESWEPT_SCRIPT` holds space-separated steps, run in order, each once
//! event playback is idle. The game exits after the last step.
//!
//! - `rX,Y` / `fX,Y` / `cX,Y`: send a reveal / flag toggle / chord directly
//! - `LX,Y` / `RX,Y` / `MX,Y`: click tile (X,Y) with the left / right / middle
//!   button, through the same pointer handling a player uses
//! - `key:r` / `key:h`: press the restart / hint key
//! - `dump`: log the tiles as drawn, as a text grid: `#` hidden, `F` flagged,
//!   `.` empty, digits, `*` mine, `X` wrong flag
//! - `hud`: log the HUD and banner text
//! - `state`: log whether the game is playing or over
//! - `shot:PATH`: save a screenshot to PATH and wait until it is written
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
use mineswept_core::{Action, Pos};

use crate::anim::EventQueue;
use crate::config::Settings;
use crate::view::{Shown, Tile, TileIndex};
use crate::{AppState, PlayerAction};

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
    PointerMove(Pos),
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
    match token {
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

/// What the inspection steps read.
#[derive(SystemParam)]
struct Inspect<'w, 's> {
    tiles: Query<'w, 's, (&'static Tile, &'static Shown)>,
    labels: Query<'w, 's, &'static Text2d>,
    state: Res<'w, State<AppState>>,
    ui_texts: Query<'w, 's, &'static Text>,
}

fn run_script(
    time: Res<Time>,
    settings: Res<Settings>,
    mut script: ResMut<Script>,
    queue: Res<EventQueue>,
    index: Res<TileIndex>,
    transforms: Query<&GlobalTransform>,
    camera: Single<(&Camera, &GlobalTransform)>,
    window: Single<Entity, With<PrimaryWindow>>,
    mut actions: MessageWriter<PlayerAction>,
    mut pointer_input: MessageWriter<PointerInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
    mut commands: Commands,
    inspect: Inspect,
) {
    let Inspect {
        tiles,
        labels,
        state,
        ui_texts,
    } = inspect;
    for key in SCRIPT_KEYS {
        keys.release(key);
    }
    if script.wait > 0.0 {
        script.wait -= time.delta_secs();
        return;
    }
    if !queue.is_idle() {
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
        Op::PointerMove(pos) => {
            let Some(world) = index
                .get(pos)
                .and_then(|entity| transforms.get(entity).ok())
            else {
                error!("script: tile {pos:?} is not on the board");
                exit.write(AppExit::error());
                return;
            };
            let (camera, camera_transform) = *camera;
            let Ok(screen) = camera.world_to_viewport(camera_transform, world.translation()) else {
                error!("script: tile {pos:?} is not on screen");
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
        Op::Dump => {
            let mut rows = vec![String::new(); usize::from(settings.board.height)];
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
            info!("view ({} tiles):\n{}", cells.len(), rows.join("\n"));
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
            "jump", "r4", "r4,x", "x4,2", "L-1,0", "shot:", "key:q", "é1,1",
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
