//! Tile entities: a view of the board, changed only by played events.

use bevy::prelude::*;
use mineswept_core::{BoardView, Pos, TileView};

use crate::camera::FitArea;

/// Side length of a tile, in logical pixels.
pub const TILE_SIZE: f32 = 40.0;
/// Space between tiles.
pub const GAP: f32 = 3.0;

pub const BACKGROUND: Color = Color::srgb(0.09, 0.1, 0.13);
pub const HIDDEN: Color = Color::srgb(0.24, 0.3, 0.43);
pub const HIDDEN_HOVER: Color = Color::srgb(0.32, 0.4, 0.56);
pub const REVEALED: Color = Color::srgb(0.84, 0.86, 0.9);
pub const FLAGGED: Color = Color::srgb(0.93, 0.55, 0.2);
pub const DETONATED: Color = Color::srgb(0.86, 0.2, 0.2);
pub const MINE: Color = Color::srgb(0.45, 0.16, 0.18);
pub const WRONG_FLAG: Color = Color::srgb(0.55, 0.5, 0.5);

/// A board tile. `label` is the child entity showing its number or marker.
#[derive(Component)]
pub struct Tile {
    pub pos: Pos,
    pub label: Entity,
}

/// What a tile currently shows. Trails the board while events are queued.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shown {
    Hidden,
    Flagged,
    Revealed,
    /// A mine or wrong flag shown at the end of a game.
    Final,
}

/// Tile entities indexed `y * width + x`, rebuilt with each board.
#[derive(Resource, Default)]
pub struct TileIndex {
    width: u16,
    entities: Vec<Entity>,
}

impl TileIndex {
    pub fn get(&self, pos: Pos) -> Option<Entity> {
        if pos.x >= self.width {
            return None;
        }
        let index = usize::from(pos.y) * usize::from(self.width) + usize::from(pos.x);
        self.entities.get(index).copied()
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<TileIndex>();
}

/// How a tile the board already shows is drawn when its board is spawned:
/// what it shows, its colour, its label and the label's colour. A new
/// room's board is all hidden; a puzzle's comes mostly revealed.
pub fn tile_look(tile: TileView) -> (Shown, Color, String, Color) {
    match tile {
        TileView::Hidden => (Shown::Hidden, HIDDEN, String::new(), Color::BLACK),
        TileView::Flagged => (Shown::Flagged, FLAGGED, "F".to_owned(), Color::WHITE),
        TileView::Revealed(0) => (Shown::Revealed, REVEALED, String::new(), Color::BLACK),
        TileView::Revealed(value) => (
            Shown::Revealed,
            REVEALED,
            value.to_string(),
            number_color(value),
        ),
        TileView::Detonated => (Shown::Final, DETONATED, "*".to_owned(), Color::WHITE),
    }
}

/// Spawns one tile per board position, drawn as the board shows it (see
/// [`tile_look`]), centred on the world origin, and asks the camera to fit
/// the board.
pub fn spawn_board(commands: &mut Commands, view: BoardView<'_>) {
    let step = TILE_SIZE + GAP;
    let origin = Vec2::new(
        -(f32::from(view.width()) - 1.0) * step / 2.0,
        (f32::from(view.height()) - 1.0) * step / 2.0,
    );
    let size = Vec2::new(f32::from(view.width()), f32::from(view.height())) * step - GAP;
    commands.insert_resource(FitArea(Rect::from_center_size(Vec2::ZERO, size)));
    let mut entities = Vec::with_capacity(usize::from(view.width()) * usize::from(view.height()));
    for (pos, tile) in view.tiles() {
        let (shown, color, text, text_color) = tile_look(tile);
        let label = commands
            .spawn((
                Text2d::new(text),
                TextFont::from_font_size(FontSize::Px(22.0)),
                TextColor(text_color),
                Transform::from_xyz(0.0, 0.0, 1.0),
            ))
            .id();
        // Board rows grow downwards; Bevy's y axis grows upwards.
        let translation = origin + Vec2::new(f32::from(pos.x) * step, -f32::from(pos.y) * step);
        let tile = commands
            .spawn((
                Tile { pos, label },
                shown,
                Sprite::from_color(color, Vec2::splat(TILE_SIZE)),
                Transform::from_translation(translation.extend(0.0)),
                Pickable::default(),
            ))
            .add_child(label)
            .observe(crate::input::on_tile_click)
            .observe(on_hover::<PointerOver>(true))
            .observe(on_hover::<PointerOut>(false))
            .id();
        entities.push(tile);
    }
    commands.insert_resource(TileIndex {
        width: view.width(),
        entities,
    });
}

/// Highlights hidden, unflagged tiles while the pointer is over them.
fn on_hover<E: EntityEvent>(over: bool) -> impl Fn(On<E>, Query<(&Shown, &mut Sprite)>) {
    move |event, mut tiles| {
        if let Ok((Shown::Hidden, mut sprite)) = tiles.get_mut(event.event_target()) {
            sprite.color = if over { HIDDEN_HOVER } else { HIDDEN };
        }
    }
}

/// Colour of each number, 1 to 8.
pub fn number_color(value: u8) -> Color {
    match value {
        1 => Color::srgb(0.15, 0.35, 0.85),
        2 => Color::srgb(0.15, 0.55, 0.25),
        3 => Color::srgb(0.8, 0.2, 0.2),
        4 => Color::srgb(0.25, 0.15, 0.6),
        5 => Color::srgb(0.55, 0.15, 0.15),
        6 => Color::srgb(0.1, 0.5, 0.55),
        7 => Color::BLACK,
        _ => Color::srgb(0.4, 0.4, 0.4),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_spawn_as_the_board_shows_them() {
        assert_eq!(tile_look(TileView::Hidden).0, Shown::Hidden);
        assert_eq!(
            tile_look(TileView::Revealed(3)),
            (Shown::Revealed, REVEALED, "3".to_owned(), number_color(3))
        );
        assert_eq!(tile_look(TileView::Revealed(0)).2, "");
        assert_eq!(tile_look(TileView::Flagged).0, Shown::Flagged);
        assert_eq!(tile_look(TileView::Detonated).0, Shown::Final);
    }

    #[test]
    fn every_number_has_its_own_colour() {
        let colours: Vec<Color> = (1..=8).map(number_color).collect();
        for (i, a) in colours.iter().enumerate() {
            for b in &colours[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn index_rejects_positions_off_the_board() {
        let index = TileIndex {
            width: 2,
            entities: vec![Entity::PLACEHOLDER; 4],
        };
        assert!(index.get(Pos::new(1, 1)).is_some());
        assert!(index.get(Pos::new(2, 0)).is_none());
        assert!(index.get(Pos::new(0, 2)).is_none());
    }
}
