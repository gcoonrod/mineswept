//! The panel beside the map: the open shop, an elite's relic offer, or an
//! encounter's options.
//!
//! A shop shows one row per item, with its price and the stock left, and a
//! relic row when it stocks one. Clicking a row buys the item. Rows the run
//! would refuse are drawn as unavailable; clicking one changes nothing, and
//! the refusal is logged. An offer, titled "Pick a relic", shows one row
//! per relic offered; clicking one takes it. An encounter, titled with its
//! kind or its event's name, shows one row per option with its cost and
//! gain; clicking one chooses it. An event's panel also has a line under
//! the title saying who or what it is.
//!
//! Panel entities live only while [`AppState::Map`] is active, and are
//! rebuilt whenever the game changes, so the rows always match the run.

use bevy::prelude::*;
use mineswept_run::{Cost, Encounter, EncounterOption, Gain, OFFER_SIZE, Relic, RunView, ShopItem};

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
const DETAIL_TEXT: Color = Color::srgb(0.8, 0.9, 0.87);
/// How far above the first row an event's title sits, above its line.
const SUBTITLE_Y: f32 = ROW_SIZE.y * 0.85;
/// How far above the first row the title sits when it has a line under it.
const SUBTITLED_TITLE_Y: f32 = ROW_SIZE.y * 1.6;
/// The most rows a panel has: a shop's three items, or a full offer.
const MAX_ROWS: usize = if ShopItem::ALL.len() > OFFER_SIZE {
    ShopItem::ALL.len()
} else {
    OFFER_SIZE
};

/// What a panel row does when clicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelChoice {
    /// Buy a shop item.
    Buy(ShopItem),
    /// Take an offered relic.
    Take(Relic),
    /// Choose the open encounter's option at this index.
    Choose(usize),
}

/// The player clicked a panel row.
#[derive(Message, Debug, Clone, Copy)]
pub struct ChoosePanelRow(pub PanelChoice);

/// A row of the panel.
#[derive(Component, Debug, Clone, Copy)]
pub struct PanelRow {
    pub choice: PanelChoice,
    pub available: bool,
}

/// Any entity of the panel, so it can be rebuilt.
#[derive(Component)]
struct Panel;

/// What a row shows: a label, a smaller line under it for relics, and
/// whether the run would accept it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowLook {
    pub label: String,
    pub detail: Option<String>,
    pub available: bool,
}

/// The item's name in the panel.
pub const fn item_name(item: ShopItem) -> &'static str {
    match item {
        ShopItem::Hint => "Hint charge",
        ShopItem::Heal => "Full healing",
        ShopItem::Relic => "Relic",
    }
}

/// What paying `cost` reads as in a row, if it costs anything.
fn cost_text(cost: Cost) -> Option<String> {
    match cost {
        Cost::None => None,
        Cost::Gold(gold) => Some(format!("Pay {gold} gold")),
        Cost::Health(health) => Some(format!("Lose {health} health")),
        Cost::HintCharge => Some("Give 1 hint charge".into()),
    }
}

/// An encounter option's label, and the line under it saying what it
/// costs and gives. A relic gain names `relic`, the relic the encounter
/// would give, in the label, and its effect in the line.
pub fn option_look(option: EncounterOption, relic: Option<Relic>) -> (String, String) {
    let (label, gain) = match option.gain {
        Gain::Gold(gold) => (option.label.to_owned(), format!("Gain {gold} gold")),
        Gain::Heal(heal) => (option.label.to_owned(), format!("Heal {heal} health")),
        Gain::HintCharges(1) => (option.label.to_owned(), "Gain 1 hint charge".to_owned()),
        Gain::HintCharges(hints) => (
            option.label.to_owned(),
            format!("Gain {hints} hint charges"),
        ),
        Gain::Relic => match relic {
            Some(relic) => (
                format!("{}: {}", option.label, relic.name()),
                relic.effect().to_owned(),
            ),
            None => (option.label.to_owned(), "No relic left".to_owned()),
        },
    };
    let detail = match cost_text(option.cost) {
        Some(cost) => format!("{cost} · {gain}"),
        None => gain,
    };
    (label, detail)
}

/// The line under the panel's title: an open event's description, unless
/// an offer is open.
pub fn panel_subtitle(run: RunView<'_>) -> Option<&'static str> {
    if run.offer().is_some() {
        return None;
    }
    match run.encounter()? {
        Encounter::Event(event) => Some(event.description()),
        // A puzzle opens no encounter: its question is on its board.
        Encounter::Rest | Encounter::Treasure | Encounter::Puzzle => None,
    }
}

/// The panel's title and rows for `run`: the open offer, else the open
/// encounter, else the open shop, else nothing.
pub fn panel(run: RunView<'_>) -> Option<(&'static str, Vec<(PanelChoice, RowLook)>)> {
    if let Some(offer) = run.offer() {
        let rows = offer
            .iter()
            .map(|&relic| {
                let look = RowLook {
                    label: relic.name().into(),
                    detail: Some(relic.effect().into()),
                    available: true,
                };
                (PanelChoice::Take(relic), look)
            })
            .collect();
        return Some(("Pick a relic", rows));
    }
    if let Some(encounter) = run.encounter() {
        let rows = encounter
            .options()
            .iter()
            .enumerate()
            .map(|(index, &option)| {
                let (label, detail) = option_look(option, run.encounter_relic());
                let look = RowLook {
                    label,
                    detail: Some(detail),
                    available: run.can_choose(index).is_ok(),
                };
                (PanelChoice::Choose(index), look)
            })
            .collect();
        return Some((encounter.name(), rows));
    }
    let stock = run.shop()?;
    let rows = ShopItem::ALL
        .into_iter()
        .filter_map(|item| {
            let (name, detail) = match item {
                ShopItem::Relic => {
                    let relic = stock.relic?;
                    (relic.name(), Some(relic.effect().into()))
                }
                _ => (item_name(item), None),
            };
            let look = RowLook {
                label: format!(
                    "{name}   {} gold   {} left",
                    run.price(item),
                    stock.left(item)
                ),
                detail,
                available: run.can_buy(item).is_ok(),
            };
            Some((PanelChoice::Buy(item), look))
        })
        .collect();
    Some(("Shop", rows))
}

/// Where the row for `index` is drawn: right of the map, under the title.
pub fn row_translation(index: usize) -> Vec2 {
    let left = map_area().max.x + PANEL_GAP;
    #[allow(clippy::cast_precision_loss)] // three rows
    let y = -(index as f32) * (ROW_SIZE.y + ROOM_GAP);
    Vec2::new(left + ROW_SIZE.x / 2.0, y)
}

/// The world rectangle covering the panel, its title and an event's line,
/// at its fullest.
pub fn panel_area() -> Rect {
    let top = row_translation(0) + Vec2::new(0.0, SUBTITLED_TITLE_Y);
    let bottom = row_translation(MAX_ROWS - 1);
    Rect::from_center_size(top, ROW_SIZE).union(Rect::from_center_size(bottom, ROW_SIZE))
}

pub fn plugin(app: &mut App) {
    app.add_message::<ChoosePanelRow>()
        .add_systems(Update, rebuild_panel.run_if(in_state(AppState::Map)));
}

/// Draws the panel's rows, replacing any drawn before, when the map is
/// shown and whenever the game changes.
fn rebuild_panel(
    mut commands: Commands,
    game: Res<Game>,
    state: Res<State<AppState>>,
    drawn: Query<Entity, With<Panel>>,
) {
    if !game.is_changed() && !state.is_changed() {
        return;
    }
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    let Some(view) = game.run_view() else {
        return;
    };
    let Some((title, rows)) = panel(view) else {
        return;
    };
    // An event's line sits under the title, which moves up to make room.
    let subtitle = panel_subtitle(view);
    let title_y = if subtitle.is_some() {
        SUBTITLED_TITLE_Y
    } else {
        ROW_SIZE.y
    };
    commands.spawn((
        Panel,
        DespawnOnExit(AppState::Map),
        Text2d::new(title),
        TextFont::from_font_size(FontSize::Px(30.0)),
        TextColor(TITLE),
        Transform::from_translation((row_translation(0) + Vec2::new(0.0, title_y)).extend(0.0)),
        Pickable::IGNORE,
    ));
    if let Some(subtitle) = subtitle {
        commands.spawn((
            Panel,
            DespawnOnExit(AppState::Map),
            Text2d::new(subtitle),
            TextFont::from_font_size(FontSize::Px(15.0)),
            TextColor(DETAIL_TEXT),
            bevy::text::TextBounds::new_horizontal(ROW_SIZE.x),
            TextLayout::justify(Justify::Center),
            Transform::from_translation(
                (row_translation(0) + Vec2::new(0.0, SUBTITLE_Y)).extend(0.0),
            ),
            Pickable::IGNORE,
        ));
    }
    for (index, (choice, look)) in rows.into_iter().enumerate() {
        let (color, text_color, detail_color) = if look.available {
            (AVAILABLE, AVAILABLE_TEXT, DETAIL_TEXT)
        } else {
            (UNAVAILABLE, UNAVAILABLE_TEXT, UNAVAILABLE_TEXT)
        };
        let label_y = if look.detail.is_some() { 10.0 } else { 0.0 };
        let label = commands
            .spawn((
                Text2d::new(look.label),
                TextFont::from_font_size(FontSize::Px(20.0)),
                TextColor(text_color),
                Transform::from_xyz(0.0, label_y, 1.0),
                Pickable::IGNORE,
            ))
            .id();
        let mut row = commands.spawn((
            Panel,
            DespawnOnExit(AppState::Map),
            PanelRow {
                choice,
                available: look.available,
            },
            Sprite::from_color(color, ROW_SIZE),
            Transform::from_translation(row_translation(index).extend(0.0)),
            Pickable::default(),
        ));
        row.add_child(label);
        if let Some(detail) = look.detail {
            row.with_child((
                Text2d::new(detail),
                TextFont::from_font_size(FontSize::Px(15.0)),
                TextColor(detail_color),
                Transform::from_xyz(0.0, -13.0, 1.0),
                Pickable::IGNORE,
            ));
        }
        row.observe(on_row_click)
            .observe(on_hover::<PointerOver>(true))
            .observe(on_hover::<PointerOut>(false));
    }
}

/// Clicking a row asks for its choice, available or not: the run decides,
/// and a refusal is logged.
fn on_row_click(
    click: On<PointerClick>,
    rows: Query<&PanelRow>,
    mut choices: MessageWriter<ChoosePanelRow>,
) {
    if let Ok(row) = rows.get(click.entity) {
        choices.write(ChoosePanelRow(row.choice));
    }
}

/// Highlights an available row while the pointer is over it.
fn on_hover<E: EntityEvent>(over: bool) -> impl Fn(On<E>, Query<(&PanelRow, &mut Sprite)>) {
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
        while let Some(view) = run.view().board()
            && view.status() != BoardStatus::Won
        {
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

    fn plain(label: &str, available: bool) -> RowLook {
        RowLook {
            label: label.into(),
            detail: None,
            available,
        }
    }

    #[test]
    fn rows_show_prices_stock_and_availability() {
        let run = at_shop();
        let (title, rows) = panel(run.view()).unwrap();
        assert_eq!(title, "Shop");
        let gold = run.view().gold();
        assert_eq!(gold, 36, "two ordinary rooms");
        assert_eq!(
            rows[..2],
            [
                (
                    PanelChoice::Buy(ShopItem::Hint),
                    plain("Hint charge   15 gold   2 left", true)
                ),
                (
                    PanelChoice::Buy(ShopItem::Heal),
                    plain("Full healing   20 gold   1 left", false)
                ),
            ]
        );
        // A relic row only when the shop stocks one; 36 gold buys it.
        match run.view().shop().unwrap().relic {
            Some(relic) => assert_eq!(
                rows[2],
                (
                    PanelChoice::Buy(ShopItem::Relic),
                    RowLook {
                        label: format!("{}   30 gold   1 left", relic.name()),
                        detail: Some(relic.effect().into()),
                        available: true
                    }
                )
            ),
            None => assert_eq!(rows.len(), 2),
        }
    }

    #[test]
    fn shops_with_and_without_relics() {
        let (mut with, mut without) = (false, false);
        for seed in 0..40 {
            let mut run = Run::new(seed);
            let Some(column) = (0..mineswept_run::MAP_WIDTH).find(|&c| {
                run.view()
                    .map()
                    .known_shop(mineswept_run::MapPos::new(1, c))
            }) else {
                continue;
            };
            if !run.view().map().reachable().any(|r| r.column == column) {
                continue;
            }
            clear(&mut run);
            if run.apply(RunAction::Enter(column)).is_err() {
                continue;
            }
            clear(&mut run);
            let Some(stock) = run.view().shop() else {
                continue;
            };
            let (_, rows) = panel(run.view()).unwrap();
            let relic_row = rows
                .iter()
                .any(|(choice, _)| *choice == PanelChoice::Buy(ShopItem::Relic));
            assert_eq!(relic_row, stock.relic.is_some());
            with |= relic_row;
            without |= !relic_row;
        }
        assert!(with && without, "{with} {without}");
    }

    /// A run with an elite's offer open: the first floor-2 elite cleared.
    fn at_offer() -> Run {
        for seed in 0.. {
            let mut start = Run::new(seed);
            clear(&mut start);
            for room in start.view().map().reachable().collect::<Vec<_>>() {
                let mut run = start.clone();
                run.apply(RunAction::Enter(room.column)).unwrap();
                clear(&mut run);
                if run.view().offer().is_some() {
                    return run;
                }
            }
        }
        unreachable!()
    }

    #[test]
    fn an_offer_shows_its_relics() {
        let run = at_offer();
        let offer = run.view().offer().unwrap();
        let (title, rows) = panel(run.view()).unwrap();
        assert_eq!(title, "Pick a relic");
        let expected: Vec<_> = offer
            .iter()
            .map(|&relic| {
                (
                    PanelChoice::Take(relic),
                    RowLook {
                        label: relic.name().into(),
                        detail: Some(relic.effect().into()),
                        available: true,
                    },
                )
            })
            .collect();
        assert_eq!(rows, expected);
    }

    /// A run just entered into an encounter of `kind` on floor 2, hurt or
    /// at full health.
    fn at_encounter(kind: mineswept_run::Encounter, hurt: bool) -> Run {
        for seed in 0..5_000 {
            let map = mineswept_run::Map::generate(seed);
            let Some((column, found)) = map.encounter(1) else {
                continue;
            };
            if found != kind || column.abs_diff(2) > 1 {
                continue;
            }
            let mut run = Run::new(seed);
            clear(&mut run);
            let health = run.view().health();
            if health == 0 || (health < run.view().max_health()) != hurt {
                continue;
            }
            run.apply(RunAction::Enter(column)).unwrap();
            return run;
        }
        panic!("no {kind:?} with hurt {hurt} in 5,000 seeds");
    }

    #[test]
    fn rest_panel() {
        let rest = |available| {
            (
                PanelChoice::Choose(0),
                RowLook {
                    label: "Rest".into(),
                    detail: Some("Heal 2 health".into()),
                    available,
                },
            )
        };
        let hurt = at_encounter(mineswept_run::Encounter::Rest, true);
        assert_eq!(panel(hurt.view()), Some(("Rest", vec![rest(true)])));
        // At full health the row is greyed: resting would be refused.
        let full = at_encounter(mineswept_run::Encounter::Rest, false);
        assert_eq!(panel(full.view()), Some(("Rest", vec![rest(false)])));
    }

    #[test]
    fn treasure_panel() {
        let run = at_encounter(mineswept_run::Encounter::Treasure, false);
        let (title, rows) = panel(run.view()).unwrap();
        assert_eq!(title, "Treasure");
        assert_eq!(
            rows,
            [(
                PanelChoice::Choose(0),
                RowLook {
                    label: "Open".into(),
                    detail: Some("Gain 30 gold".into()),
                    available: true,
                }
            )]
        );
    }

    #[test]
    fn event_panel() {
        // After one room: 18 gold, too little for lessons, and 2 charges.
        let run = at_encounter(Encounter::Event(mineswept_run::Event::Sapper), false);
        assert!(run.view().gold() < 20 && run.view().hint_charges() == 2);
        let (title, rows) = panel(run.view()).unwrap();
        assert_eq!(title, "Sapper");
        assert_eq!(
            panel_subtitle(run.view()),
            Some(mineswept_run::Event::Sapper.description())
        );
        assert_eq!(
            rows,
            [
                (
                    PanelChoice::Choose(0),
                    RowLook {
                        label: "Buy lessons".into(),
                        detail: Some("Pay 20 gold · Gain 2 hint charges".into()),
                        available: false,
                    }
                ),
                (
                    PanelChoice::Choose(1),
                    RowLook {
                        label: "Sell notes".into(),
                        detail: Some("Give 1 hint charge · Gain 20 gold".into()),
                        available: true,
                    }
                ),
            ]
        );
    }

    #[test]
    fn relic_named() {
        let run = at_encounter(Encounter::Event(mineswept_run::Event::Shrine), false);
        let relic = run.view().encounter_relic().unwrap();
        let (_, rows) = panel(run.view()).unwrap();
        assert_eq!(
            rows,
            [(
                PanelChoice::Choose(0),
                RowLook {
                    label: format!("Offer blood: {}", relic.name()),
                    detail: Some(format!("Lose 1 health · {}", relic.effect())),
                    available: true,
                }
            )]
        );
    }

    #[test]
    fn no_subtitle_for_rest_or_shop() {
        let run = at_encounter(Encounter::Rest, true);
        assert_eq!(panel_subtitle(run.view()), None);
        assert_eq!(panel_subtitle(Run::new(0).view()), None);
    }

    #[test]
    fn no_rows_without_a_shop() {
        assert_eq!(panel(Run::new(0).view()), None);
    }

    #[test]
    fn the_panel_sits_right_of_the_map() {
        let map = map_area();
        let shop = panel_area();
        assert!(shop.min.x > map.max.x);
        assert!(shop.min.y >= map.min.y && shop.max.y <= map.max.y);
        assert!(row_translation(1).y < row_translation(0).y);
    }
}
