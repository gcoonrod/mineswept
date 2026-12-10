//! The shop panel, shown beside the map once a shop room's board is won:
//! one row per item, with its price and the stock left. Clicking a row buys
//! the item. Rows the run would refuse are drawn as unavailable; clicking
//! one changes nothing, and the refusal is logged.
//!
//! Panel entities live only while [`AppState::Map`] is active, and are
//! rebuilt whenever the game changes, so the rows always match the run.

use bevy::prelude::*;
use mineswept_run::{RunView, ShopItem};

use crate::AppState;
use crate::game::Game;
use crate::map_view::{ROOM_GAP, SHOP, SHOP_MARK, map_area};

/// A row's size, in logical pixels.
const ROW_SIZE: Vec2 = Vec2::new(400.0, 64.0);
/// Space between the map and the panel.
const PANEL_GAP: f32 = 48.0;

const AVAILABLE: Color = SHOP;
const AVAILABLE_HOVER: Color = Color::srgb(0.32, 0.7, 0.6);
const UNAVAILABLE: Color = Color::srgb(0.24, 0.26, 0.3);
const AVAILABLE_TEXT: Color = Color::WHITE;
const UNAVAILABLE_TEXT: Color = Color::srgb(0.55, 0.57, 0.62);
const TITLE: Color = SHOP_MARK;

/// The player clicked a shop row.
#[derive(Message, Debug, Clone, Copy)]
pub struct BuyItem(pub ShopItem);

/// A row of the shop panel.
#[derive(Component, Debug, Clone, Copy)]
pub struct ShopRow {
    pub item: ShopItem,
    pub available: bool,
}

/// Any entity of the panel, so it can be rebuilt.
#[derive(Component)]
struct ShopPanel;

/// What a row shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowLook {
    pub label: String,
    pub available: bool,
}

/// The item's name in the panel.
pub const fn item_name(item: ShopItem) -> &'static str {
    match item {
        ShopItem::Hint => "Hint charge",
        ShopItem::Heal => "Healing +1",
    }
}

/// The panel's rows for `run`: none unless a shop is open.
pub fn rows(run: RunView<'_>) -> Vec<(ShopItem, RowLook)> {
    let Some(stock) = run.shop() else {
        return Vec::new();
    };
    ShopItem::ALL
        .into_iter()
        .map(|item| {
            let look = RowLook {
                label: format!(
                    "{}   {} gold   {} left",
                    item_name(item),
                    item.price(),
                    stock.left(item)
                ),
                available: run.can_buy(item).is_ok(),
            };
            (item, look)
        })
        .collect()
}

/// Where the row for `index` is drawn: right of the map, under the title.
pub fn row_translation(index: usize) -> Vec2 {
    let left = map_area().max.x + PANEL_GAP;
    #[allow(clippy::cast_precision_loss)] // two rows
    let y = -(index as f32) * (ROW_SIZE.y + ROOM_GAP);
    Vec2::new(left + ROW_SIZE.x / 2.0, y)
}

/// The world rectangle covering the panel and its title.
pub fn shop_area() -> Rect {
    let top = row_translation(0) + Vec2::new(0.0, ROW_SIZE.y);
    let bottom = row_translation(ShopItem::ALL.len() - 1);
    Rect::from_center_size(top, ROW_SIZE).union(Rect::from_center_size(bottom, ROW_SIZE))
}

pub fn plugin(app: &mut App) {
    app.add_message::<BuyItem>()
        .add_systems(Update, rebuild_panel.run_if(in_state(AppState::Map)));
}

/// Draws the open shop's rows, replacing any drawn before, when the map is
/// shown and whenever the game changes.
fn rebuild_panel(
    mut commands: Commands,
    game: Res<Game>,
    state: Res<State<AppState>>,
    panel: Query<Entity, With<ShopPanel>>,
) {
    if !game.is_changed() && !state.is_changed() {
        return;
    }
    for entity in &panel {
        commands.entity(entity).despawn();
    }
    let Some(run) = game.run_view() else {
        return;
    };
    let rows = rows(run);
    if rows.is_empty() {
        return;
    }
    commands.spawn((
        ShopPanel,
        DespawnOnExit(AppState::Map),
        Text2d::new("Shop"),
        TextFont::from_font_size(FontSize::Px(30.0)),
        TextColor(TITLE),
        Transform::from_translation((row_translation(0) + Vec2::new(0.0, ROW_SIZE.y)).extend(0.0)),
        Pickable::IGNORE,
    ));
    for (index, (item, look)) in rows.into_iter().enumerate() {
        let (color, text_color) = if look.available {
            (AVAILABLE, AVAILABLE_TEXT)
        } else {
            (UNAVAILABLE, UNAVAILABLE_TEXT)
        };
        let label = commands
            .spawn((
                Text2d::new(look.label),
                TextFont::from_font_size(FontSize::Px(20.0)),
                TextColor(text_color),
                Transform::from_xyz(0.0, 0.0, 1.0),
                Pickable::IGNORE,
            ))
            .id();
        commands
            .spawn((
                ShopPanel,
                DespawnOnExit(AppState::Map),
                ShopRow {
                    item,
                    available: look.available,
                },
                Sprite::from_color(color, ROW_SIZE),
                Transform::from_translation(row_translation(index).extend(0.0)),
                Pickable::default(),
            ))
            .add_child(label)
            .observe(on_row_click)
            .observe(on_hover::<PointerOver>(true))
            .observe(on_hover::<PointerOut>(false));
    }
}

/// Clicking a row asks to buy its item, available or not: the run decides,
/// and a refusal is logged.
fn on_row_click(click: On<PointerClick>, rows: Query<&ShopRow>, mut buys: MessageWriter<BuyItem>) {
    if let Ok(row) = rows.get(click.entity) {
        buys.write(BuyItem(row.item));
    }
}

/// Highlights an available row while the pointer is over it.
fn on_hover<E: EntityEvent>(over: bool) -> impl Fn(On<E>, Query<(&ShopRow, &mut Sprite)>) {
    move |event, mut rows| {
        if let Ok((row, mut sprite)) = rows.get_mut(event.event_target())
            && row.available
        {
            sprite.color = if over { AVAILABLE_HOVER } else { AVAILABLE };
        }
    }
}

#[cfg(test)]
mod tests {
    use mineswept_core::{Action, BoardStatus, TileView};
    use mineswept_run::{Run, RunAction};
    use mineswept_solver::analyse;

    use super::*;

    /// Plays the solver on the current board until it is won.
    fn clear(run: &mut Run) {
        while run.view().board().status() != BoardStatus::Won {
            let view = run.view().board();
            let analysis = analyse(view);
            let next = analysis
                .safe_tiles()
                .find(|&at| view.tile(at) == Some(TileView::Hidden))
                .unwrap_or_else(|| analysis.recommend().unwrap().pos);
            run.apply(RunAction::Board(Action::Reveal(next))).unwrap();
        }
    }

    /// A run of seed 0 at its floor-2 shop (column 4 is out of reach, so
    /// look for a seed whose shop is reachable), board won, if it survives.
    fn at_shop() -> Run {
        for seed in 0.. {
            let mut run = Run::new(seed);
            let Some(column) = run
                .view()
                .map()
                .reachable()
                .map(|room| room.column)
                .find(|&c| {
                    run.view()
                        .map()
                        .known_shop(mineswept_run::MapPos::new(1, c))
                })
            else {
                continue;
            };
            clear(&mut run);
            if run.view().status() != mineswept_run::RunStatus::InProgress {
                continue;
            }
            run.apply(RunAction::Enter(column)).unwrap();
            clear(&mut run);
            if run.view().shop().is_some() {
                return run;
            }
        }
        unreachable!()
    }

    #[test]
    fn rows_show_prices_stock_and_availability() {
        let run = at_shop();
        let rows = rows(run.view());
        let gold = run.view().gold();
        assert_eq!(gold, 20, "two ordinary rooms");
        assert_eq!(
            rows,
            [
                (
                    ShopItem::Hint,
                    RowLook {
                        label: "Hint charge   15 gold   2 left".into(),
                        available: true
                    }
                ),
                (
                    ShopItem::Heal,
                    RowLook {
                        label: "Healing +1   25 gold   1 left".into(),
                        available: false
                    }
                ),
            ]
        );
    }

    #[test]
    fn no_rows_without_a_shop() {
        assert_eq!(rows(Run::new(0).view()), Vec::new());
    }

    #[test]
    fn the_panel_sits_right_of_the_map() {
        let map = map_area();
        let shop = shop_area();
        assert!(shop.min.x > map.max.x);
        assert!(shop.min.y >= map.min.y && shop.max.y <= map.max.y);
        assert!(row_translation(1).y < row_translation(0).y);
    }
}
