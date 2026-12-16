//! The map screen, shown between rooms: the run's fogged map, drawn from its
//! view, where the player clicks the next room.
//!
//! Map entities live only while [`AppState::Map`] is active. Rooms not
//! entered never show their kind, so the screen never tells an elite from an
//! ordinary room before the player enters it; scouted rooms show only their
//! danger number, on the fogged colour. Known shops carry a shop mark, and
//! the open shop's panel, an elite's relic offer or an encounter's options
//! are drawn beside the map: see [`crate::panel`]. An encounter room, which
//! has no board, is played from this screen. The boss room sits alone above
//! the middle of the last row, always shown as the boss.

use bevy::prelude::*;
use mineswept_run::{BOSS_ROOM, Encounter, MAP_WIDTH, MapPos, MapTile, RUN_FLOORS, RoomKind};

use crate::camera::FitArea;
use crate::game::Game;
use crate::panel::panel_area;
use crate::view::number_color;
use crate::{AppState, ChooseRoom};

/// Side length of a room, in logical pixels.
pub const ROOM_SIZE: f32 = 72.0;
/// Space between rooms.
pub const ROOM_GAP: f32 = 12.0;

const FOGGED: Color = Color::srgb(0.17, 0.2, 0.27);
const REACHABLE: Color = Color::srgb(0.3, 0.45, 0.72);
const REACHABLE_HOVER: Color = Color::srgb(0.42, 0.58, 0.86);
const ORDINARY: Color = Color::srgb(0.84, 0.86, 0.9);
const ELITE: Color = Color::srgb(0.66, 0.2, 0.42);
/// Shops are teal, apart from the gold frame of the current room.
pub const SHOP: Color = Color::srgb(0.24, 0.58, 0.5);
/// Rests are violet.
pub const REST: Color = Color::srgb(0.45, 0.36, 0.7);
/// Treasures are amber.
pub const TREASURE: Color = Color::srgb(0.7, 0.5, 0.16);
/// Events are brick red.
pub const EVENT: Color = Color::srgb(0.6, 0.3, 0.22);
/// Puzzles are olive green.
pub const PUZZLE: Color = Color::srgb(0.47, 0.6, 0.2);
/// The mark on a known shop not yet entered.
pub const SHOP_MARK: Color = Color::srgb(0.48, 0.88, 0.74);
/// The danger number of a scouted room: muted, on the fogged colour.
const SCOUTED_LABEL: Color = Color::srgb(0.62, 0.68, 0.8);
const CURRENT_FRAME: Color = Color::srgb(0.95, 0.78, 0.3);
/// The boss room: deep crimson, brighter once it can be entered.
pub const BOSS: Color = Color::srgb(0.45, 0.08, 0.12);
const BOSS_REACHABLE: Color = Color::srgb(0.7, 0.12, 0.18);
const BOSS_HOVER: Color = Color::srgb(0.85, 0.2, 0.26);

/// A room on the map screen.
#[derive(Component, Debug, Clone, Copy)]
pub struct MapRoom {
    pub pos: MapPos,
    /// Whether the player can enter it from the current room.
    pub reachable: bool,
    /// Its colour while the pointer isn't over it.
    pub color: Color,
}

/// How a room is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomLook {
    pub color: Color,
    pub label: String,
    pub label_color: Color,
}

/// How a room looks, from what the player can see of it.
pub fn room_look(tile: MapTile, reachable: bool) -> RoomLook {
    let fog = if reachable { REACHABLE } else { FOGGED };
    let (color, label, label_color) = match tile {
        // A known shop shows "$" on the fog, with its number once scouted.
        MapTile::Fogged { shop: true } => (fog, "$".to_owned(), SHOP_MARK),
        MapTile::Fogged { shop: false } if reachable => (REACHABLE, "?".to_owned(), Color::WHITE),
        MapTile::Fogged { shop: false } => (FOGGED, String::new(), Color::WHITE),
        MapTile::Scouted { danger, shop: true } => (fog, format!("${danger}"), SHOP_MARK),
        MapTile::Boss if reachable => (BOSS_REACHABLE, "B".to_owned(), Color::WHITE),
        MapTile::Boss => (BOSS, "B".to_owned(), Color::WHITE),
        // Never reachable in play: scouted rooms share the entered room's
        // floor. The number shows even when it is 0.
        MapTile::Scouted {
            danger,
            shop: false,
        } => (fog, danger.to_string(), SCOUTED_LABEL),
        MapTile::Entered { kind, danger } => {
            let label = if danger == 0 {
                String::new()
            } else {
                danger.to_string()
            };
            match kind {
                RoomKind::Ordinary => (ORDINARY, label, number_color(danger)),
                RoomKind::Elite => (ELITE, label, Color::WHITE),
                RoomKind::Shop => (SHOP, label, Color::WHITE),
                RoomKind::Encounter(Encounter::Rest) => (REST, label, Color::WHITE),
                RoomKind::Encounter(Encounter::Treasure) => (TREASURE, label, Color::WHITE),
                RoomKind::Encounter(Encounter::Event(_)) => (EVENT, label, Color::WHITE),
                RoomKind::Encounter(Encounter::Puzzle) => (PUZZLE, label, Color::WHITE),
                // The boss room reads as `MapTile::Boss`, entered or not.
                RoomKind::Boss => (BOSS, "B".to_owned(), Color::WHITE),
            }
        }
    };
    RoomLook {
        color,
        label,
        label_color,
    }
}

/// Where a room is drawn: floor 0 at the bottom, column 0 on the left, the
/// map centred on the origin, the boss room's row included.
pub fn room_translation(pos: MapPos) -> Vec2 {
    let step = ROOM_SIZE + ROOM_GAP;
    #[allow(clippy::cast_precision_loss)] // the map is a few rooms across
    let (column, floor, width, floors) = (
        pos.column as f32,
        pos.floor as f32,
        MAP_WIDTH as f32,
        RUN_FLOORS as f32,
    );
    Vec2::new(
        (column - (width - 1.0) / 2.0) * step,
        (floor - (floors - 1.0) / 2.0) * step,
    )
}

/// The world rectangle covering the whole map.
pub fn map_area() -> Rect {
    let step = ROOM_SIZE + ROOM_GAP;
    #[allow(clippy::cast_precision_loss)] // the map is a few rooms across
    let size = Vec2::new(MAP_WIDTH as f32, RUN_FLOORS as f32) * step - ROOM_GAP;
    Rect::from_center_size(Vec2::ZERO, size)
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(AppState::Map), spawn_map)
        .add_systems(Update, redraw_map.run_if(in_state(AppState::Map)));
}

/// Any entity of the map screen, so it can be redrawn.
#[derive(Component)]
struct MapPart;

/// The room the map screen was drawn for.
#[derive(Resource)]
struct DrawnFor(MapPos);

/// Redraws the map when the player enters a room without leaving the map
/// screen: a room without a board.
fn redraw_map(
    mut commands: Commands,
    game: Res<Game>,
    drawn_for: Option<Res<DrawnFor>>,
    parts: Query<Entity, With<MapPart>>,
) {
    let (Some(run), Some(drawn_for)) = (game.run_view(), drawn_for) else {
        return;
    };
    // A room with a board leaves the map screen: the board's drawing owns
    // the fitted area then, so the map must not replace it.
    if !game.is_changed() || run.position() == drawn_for.0 || run.board().is_some() {
        return;
    }
    for part in &parts {
        commands.entity(part).despawn();
    }
    spawn_map(commands, game);
}

/// Draws the run's map as the player can see it, and fits it to the window.
fn spawn_map(mut commands: Commands, game: Res<Game>) {
    let Some(run) = game.run_view() else {
        return;
    };
    commands.insert_resource(DrawnFor(run.position()));
    let map = run.map();
    let reachable: Vec<MapPos> = map.reachable().collect();
    let area = if run.shop().is_some() || run.offer().is_some() || run.encounter().is_some() {
        map_area().union(panel_area())
    } else {
        map_area()
    };
    commands.insert_resource(FitArea(area));
    commands.spawn((
        MapPart,
        DespawnOnExit(AppState::Map),
        Sprite::from_color(CURRENT_FRAME, Vec2::splat(ROOM_SIZE + ROOM_GAP)),
        Transform::from_translation(room_translation(map.current()).extend(-0.5)),
        Pickable::IGNORE,
    ));
    let rooms = (0..map.floors())
        .flat_map(|floor| (0..map.width()).map(move |column| MapPos::new(floor, column)))
        .chain([BOSS_ROOM]);
    for pos in rooms {
        let is_reachable = reachable.contains(&pos);
        let look = room_look(map.tile(pos), is_reachable);
        let label = commands
            .spawn((
                Text2d::new(look.label),
                TextFont::from_font_size(FontSize::Px(30.0)),
                TextColor(look.label_color),
                Transform::from_xyz(0.0, 0.0, 1.0),
            ))
            .id();
        let mut room = commands.spawn((
            MapPart,
            DespawnOnExit(AppState::Map),
            MapRoom {
                pos,
                reachable: is_reachable,
                color: look.color,
            },
            Sprite::from_color(look.color, Vec2::splat(ROOM_SIZE)),
            Transform::from_translation(room_translation(pos).extend(0.0)),
        ));
        room.add_child(label);
        if is_reachable {
            room.insert(Pickable::default())
                .observe(on_room_click)
                .observe(on_hover::<PointerOver>(true))
                .observe(on_hover::<PointerOut>(false));
        } else {
            room.insert(Pickable::IGNORE);
        }
    }
}

/// Clicking a reachable room chooses it.
fn on_room_click(
    click: On<PointerClick>,
    rooms: Query<&MapRoom>,
    mut choices: MessageWriter<ChooseRoom>,
) {
    if let Ok(room) = rooms.get(click.entity)
        && room.reachable
    {
        choices.write(ChooseRoom(room.pos.column));
    }
}

/// Highlights a reachable room while the pointer is over it.
fn on_hover<E: EntityEvent>(over: bool) -> impl Fn(On<E>, Query<(&mut Sprite, &MapRoom)>) {
    move |event, mut rooms| {
        if let Ok((mut sprite, room)) = rooms.get_mut(event.event_target()) {
            sprite.color = match (over, room.pos.is_boss_room()) {
                (true, true) => BOSS_HOVER,
                (true, false) => REACHABLE_HOVER,
                (false, _) => room.color,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fog_hides_the_kind() {
        let fogged = room_look(MapTile::Fogged { shop: false }, false);
        assert_eq!((fogged.color, fogged.label.as_str()), (FOGGED, ""));
        let reachable = room_look(MapTile::Fogged { shop: false }, true);
        assert_eq!(
            (reachable.color, reachable.label.as_str()),
            (REACHABLE, "?")
        );
    }

    #[test]
    fn scouted_rooms_show_only_their_number() {
        for danger in [0, 3] {
            let scouted = room_look(
                MapTile::Scouted {
                    danger,
                    shop: false,
                },
                false,
            );
            assert_eq!(
                scouted,
                RoomLook {
                    color: FOGGED,
                    label: danger.to_string(),
                    label_color: SCOUTED_LABEL
                }
            );
            let entered = room_look(
                MapTile::Entered {
                    kind: RoomKind::Ordinary,
                    danger,
                },
                false,
            );
            assert_ne!(scouted.color, entered.color);
        }
        // A scouted 0 shows "0"; a fogged room shows nothing.
        assert_ne!(
            room_look(
                MapTile::Scouted {
                    danger: 0,
                    shop: false
                },
                false
            )
            .label,
            room_look(MapTile::Fogged { shop: false }, false).label
        );
    }

    #[test]
    fn entered_rooms_show_kind_and_danger() {
        let ordinary = room_look(
            MapTile::Entered {
                kind: RoomKind::Ordinary,
                danger: 2,
            },
            false,
        );
        assert_eq!(
            ordinary,
            RoomLook {
                color: ORDINARY,
                label: "2".into(),
                label_color: number_color(2)
            }
        );
        let elite = room_look(
            MapTile::Entered {
                kind: RoomKind::Elite,
                danger: 0,
            },
            false,
        );
        assert_eq!((elite.color, elite.label.as_str()), (ELITE, ""));
    }

    #[test]
    fn entered_encounters_show_their_kind() {
        let look = |encounter| {
            room_look(
                MapTile::Entered {
                    kind: RoomKind::Encounter(encounter),
                    danger: 1,
                },
                false,
            )
        };
        let (rest, treasure) = (look(Encounter::Rest), look(Encounter::Treasure));
        let event = look(Encounter::Event(mineswept_run::Event::Sapper));
        let puzzle = look(Encounter::Puzzle);
        assert_eq!((rest.color, rest.label.as_str()), (REST, "1"));
        assert_eq!((treasure.color, treasure.label.as_str()), (TREASURE, "1"));
        assert_eq!((event.color, event.label.as_str()), (EVENT, "1"));
        assert_eq!((puzzle.color, puzzle.label.as_str()), (PUZZLE, "1"));
        let others = [ORDINARY, ELITE, SHOP, FOGGED, REACHABLE, CURRENT_FRAME];
        let kinds = [REST, TREASURE, EVENT, PUZZLE];
        for (i, color) in kinds.iter().enumerate() {
            assert!(!others.contains(color), "{color:?}");
            assert!(!kinds[i + 1..].contains(color), "{color:?}");
        }
    }

    #[test]
    fn known_shops_are_marked() {
        let fogged = room_look(MapTile::Fogged { shop: true }, false);
        assert_eq!((fogged.color, fogged.label.as_str()), (FOGGED, "$"));
        let reachable = room_look(MapTile::Fogged { shop: true }, true);
        assert_eq!(
            (reachable.color, reachable.label.as_str()),
            (REACHABLE, "$")
        );
        let scouted = room_look(
            MapTile::Scouted {
                danger: 2,
                shop: true,
            },
            false,
        );
        assert_eq!((scouted.color, scouted.label.as_str()), (FOGGED, "$2"));
        let entered = room_look(
            MapTile::Entered {
                kind: RoomKind::Shop,
                danger: 1,
            },
            false,
        );
        assert_eq!((entered.color, entered.label.as_str()), (SHOP, "1"));
    }

    #[test]
    fn every_look_is_distinct() {
        let colors = [
            FOGGED,
            REACHABLE,
            REACHABLE_HOVER,
            ORDINARY,
            ELITE,
            SHOP,
            CURRENT_FRAME,
        ];
        for (i, a) in colors.iter().enumerate() {
            for b in &colors[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn layout() {
        let bottom_left = room_translation(MapPos::new(0, 0));
        // The boss row is the top one: its corner is where a room would be.
        let top_right = room_translation(MapPos::new(RUN_FLOORS - 1, MAP_WIDTH - 1));
        assert!(bottom_left.x < 0.0 && bottom_left.y < 0.0);
        assert!(top_right.x > 0.0 && top_right.y > 0.0);
        assert_eq!(bottom_left, -top_right, "centred on the origin");
        // The boss room sits above the middle of the last row.
        let boss = room_translation(BOSS_ROOM);
        let below = room_translation(MapPos::new(RUN_FLOORS - 2, MAP_WIDTH / 2));
        assert_eq!(boss - below, Vec2::new(0.0, ROOM_SIZE + ROOM_GAP));
        assert_eq!(boss.x, 0.0);
        // Higher floors are higher up; neighbours never overlap.
        let step = ROOM_SIZE + ROOM_GAP;
        let above = room_translation(MapPos::new(1, 0));
        assert_eq!(above - bottom_left, Vec2::new(0.0, step));
        let right = room_translation(MapPos::new(0, 1));
        assert_eq!(right - bottom_left, Vec2::new(step, 0.0));
        // The area holds every room exactly.
        let area = map_area();
        let half = Vec2::splat(ROOM_SIZE / 2.0);
        assert_eq!(area.min, bottom_left - half);
        assert_eq!(area.max, top_right + half);
    }
}
