//! Elite chances: from what the player has seen of the map, how likely each
//! room on the next floor is to be an elite.
//!
//! The chances are exact. They weigh every map [`Map::generate`] could have
//! made by how likely it was to make it, keep those that agree with every
//! room kind and danger number the player has seen, weigh them by how
//! likely each was to put its shops where the player sees them, and its
//! encounter rooms where the player found them or didn't, and count. This
//! module restates the generator's rules, so a change there must be mirrored
//! here; the tests check the two against each other.
//!
//! [`Map::generate`]: crate::Map::generate

use std::collections::BTreeMap;

use crate::map::{ENCOUNTER_CHANCE, ENCOUNTER_WEIGHTS, FLOOR_COUNT, MAP_WIDTH};
use crate::{MapPos, MapTile, MapView, RoomKind, has_shop};

/// Map weights: products of layout, shop and encounter weights, which
/// overflow `u64` over six floors.
type Weight = u128;

/// A floor's elites, one bit per column.
type Layout = u8;

/// The layouts a floor after the first can have, with their weights, when
/// each floor has `extra` more elites than at level 0: the generator picks
/// `1 + extra` or `2 + extra` elites with even odds, then the columns
/// uniformly. A layout of `k` elites is one of `C(5, k)`, so each weighs
/// the other count's `C(5, k)`, divided by their common factor: at level 0
/// a single elite (1 in 5 of half the maps) weighs 2 and a pair (1 in 10)
/// weighs 1; with one more, pairs and triples (1 in 10 each) weigh 1.
fn layouts(floor: usize, extra: usize) -> Vec<(Layout, u64)> {
    if floor == 0 {
        return vec![(0, 1)];
    }
    let (fewer, more) = (1 + extra, 2 + extra);
    let ways =
        |k: usize| -> u64 { (0..k).fold(1, |n, i| n * (MAP_WIDTH - i) as u64 / (i as u64 + 1)) };
    let (a, b) = (ways(more), ways(fewer));
    let common = (1..=a.min(b))
        .rev()
        .find(|d| a % d == 0 && b % d == 0)
        .unwrap_or(1);
    (1..1_u8 << MAP_WIDTH)
        .filter_map(|layout| match layout.count_ones() as usize {
            k if k == fewer => Some((layout, a / common)),
            k if k == more => Some((layout, b / common)),
            _ => None,
        })
        .collect()
}

/// A room the player has entered: what it showed.
#[derive(Debug, Clone, Copy)]
struct Seen {
    pos: MapPos,
    /// Whether it is an elite: known for rooms entered, not for rooms only
    /// scouted.
    elite: Option<bool>,
    danger: u8,
}

/// What the player knows of a floor's shop.
#[derive(Debug, Clone, Copy, Default)]
struct ShopSeen {
    /// The columns in sight, one bit each: each is known to be the shop or
    /// not.
    sight: Layout,
    /// The shop's column, if it is in sight.
    at: Option<usize>,
}

/// Every shop likelihood is scaled by this, so that weights stay integers:
/// a floor has 3 or 4 columns without an elite.
const SHOP_SCALE: u64 = 12;

/// How likely the generator was to put the floor's shop where the player
/// sees it, given the floor's elites, times [`SHOP_SCALE`]; or 1 when
/// nothing of it is seen. The shop is uniform among the `m` columns without
/// an elite: a known shop has chance `1/m` (0 on an elite), and sight
/// columns showing none have chance `(m - those without an elite) / m`.
fn shop_weight(shop: ShopSeen, layout: Layout) -> u64 {
    if shop.sight == 0 {
        return 1;
    }
    let free: u64 = (0..MAP_WIDTH)
        .map(|c| u64::from(!is_elite(layout, c)))
        .sum();
    match shop.at {
        Some(column) if is_elite(layout, column) => 0,
        Some(_) => SHOP_SCALE / free,
        None => {
            let ruled_out = u64::from((shop.sight & !layout).count_ones());
            SHOP_SCALE * (free - ruled_out) / free
        }
    }
}

/// Every encounter likelihood is scaled by this, so that weights stay
/// integers: 100 for the chance in percent, times 60, which every count of
/// columns an encounter can take (2 to 5) divides.
const ENCOUNTER_SCALE: u64 = 6_000;

/// The chance, in percent, that `floor` has an encounter room: none when its
/// kinds all weigh 0, as the generator does.
fn encounter_percent(floor: usize) -> u64 {
    if ENCOUNTER_WEIGHTS[floor].iter().sum::<u64>() == 0 {
        0
    } else {
        ENCOUNTER_CHANCE[floor].min(100)
    }
}

/// How likely the generator was to make the room entered on `floor` an
/// encounter, if `found`, or not, given the floor's elites, times
/// [`ENCOUNTER_SCALE`]; or 1 when no room that could hold the encounter
/// (`found` is `None`) was entered there. With chance `p` the encounter
/// takes one of the `n` columns holding neither an elite nor the shop,
/// uniformly: a given one with chance `p / n`, which depends on how many
/// elites the floor has.
fn encounter_weight(floor: usize, found: Option<bool>, layout: Layout) -> u64 {
    let Some(found) = found else {
        return 1;
    };
    let free = (0..MAP_WIDTH)
        .map(|c| u64::from(!is_elite(layout, c)))
        .sum::<u64>()
        - u64::from(has_shop(floor));
    let here = encounter_percent(floor) * (ENCOUNTER_SCALE / 100) / free;
    if found { here } else { ENCOUNTER_SCALE - here }
}

fn is_elite(layout: Layout, column: usize) -> bool {
    layout & (1 << column) != 0
}

/// Elites among the up to 8 neighbours of a room in `column` of the middle
/// floor, given the layouts of the floor below, its own and the floor above.
fn danger(below: Layout, own: Layout, above: Layout, column: usize) -> u8 {
    let mut count = 0;
    for c in column.saturating_sub(1)..=(column + 1).min(MAP_WIDTH - 1) {
        count += u8::from(is_elite(below, c)) + u8::from(is_elite(above, c));
        if c != column {
            count += u8::from(is_elite(own, c));
        }
    }
    count
}

/// For each column of the floor after `current_floor`, its chance of being
/// an elite, given the rooms, shops and encounters seen. `encounters` says,
/// for each floor, whether the room entered there is the encounter, when
/// that room is neither an elite nor a shop.
///
/// Shops seen above that floor are left out: nothing else seen depends on
/// those floors' elites, so they change no chance.
fn chances(
    seen: &[Seen],
    shops: &[ShopSeen; FLOOR_COUNT],
    encounters: [Option<bool>; FLOOR_COUNT],
    current_floor: usize,
    extra: usize,
) -> Vec<f64> {
    let top = current_floor + 1;
    if top >= FLOOR_COUNT {
        return Vec::new();
    }
    let kinds_fit = |floor: usize, layout: Layout| {
        seen.iter()
            .filter(|room| room.pos.floor == floor)
            .all(|room| {
                room.elite
                    .is_none_or(|elite| is_elite(layout, room.pos.column) == elite)
            })
    };
    // States: (layout of the floor below, layout of this floor) -> weight.
    // Floor 0 has nothing below it, which reads as no elites.
    let mut states: BTreeMap<(Layout, Layout), Weight> = BTreeMap::new();
    for (layout, weight) in layouts(0, extra) {
        if kinds_fit(0, layout) {
            let weight = weight * encounter_weight(0, encounters[0], layout);
            states.insert((0, layout), Weight::from(weight));
        }
    }
    for (floor, &shop) in shops.iter().enumerate().take(top + 1).skip(1) {
        let mut next = BTreeMap::new();
        for (&(below, own), &weight) in &states {
            for (above, layout_weight) in layouts(floor, extra) {
                if !kinds_fit(floor, above) {
                    continue;
                }
                let layout_weight = Weight::from(layout_weight)
                    * Weight::from(shop_weight(shop, above))
                    * Weight::from(encounter_weight(floor, encounters[floor], above));
                if layout_weight == 0 {
                    continue;
                }
                // The rooms one floor down now have all their neighbours.
                let dangers_fit = seen
                    .iter()
                    .filter(|room| room.pos.floor == floor - 1)
                    .all(|room| danger(below, own, above, room.pos.column) == room.danger);
                if dangers_fit {
                    *next.entry((own, above)).or_insert(0) += weight * layout_weight;
                }
            }
        }
        states = next;
    }
    let mut total: Weight = 0;
    let mut elite: [Weight; MAP_WIDTH] = [0; MAP_WIDTH];
    for (&(_, layout), &weight) in &states {
        total += weight;
        for (column, count) in elite.iter_mut().enumerate() {
            if is_elite(layout, column) {
                *count += weight;
            }
        }
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a ratio of weights loses only digits a chance doesn't need"
    )]
    elite
        .iter()
        .map(|&count| count as f64 / total.max(1) as f64)
        .collect()
}

/// For each column of the floor after the current room's, its chance of
/// being an elite, from what the player can see of the map: the kinds and
/// danger numbers of the rooms entered, the danger numbers of the rooms they
/// scouted, the shops in sight and the rooms in sight that are not shops,
/// which rooms entered are encounters, and how maps are generated at the
/// run's ladder level ([`MapView::level`]). Empty on
/// the grid's last floor and in the boss room.
///
/// ```
/// use mineswept_run::{Run, elite_chances};
///
/// let run = Run::new(0);
/// let chances = elite_chances(run.view().map());
/// assert_eq!(chances.len(), 5);
/// // Seed 0's starting room shows danger 1: one of the three rooms above
/// // it is an elite, and the rooms out of its reach are less likely to be.
/// assert!(chances[2] > chances[0]);
/// ```
#[must_use]
pub fn elite_chances(map: MapView<'_>) -> Vec<f64> {
    let mut seen = Vec::new();
    let mut entered_kinds = [None; FLOOR_COUNT];
    for (floor, entered_kind) in entered_kinds.iter_mut().enumerate() {
        for column in 0..map.width() {
            let pos = MapPos::new(floor, column);
            match map.tile(pos) {
                MapTile::Entered { kind, danger } => {
                    seen.push(Seen {
                        pos,
                        elite: Some(kind == RoomKind::Elite),
                        danger,
                    });
                    *entered_kind = Some(kind);
                }
                MapTile::Scouted { danger, .. } => seen.push(Seen {
                    pos,
                    elite: None,
                    danger,
                }),
                // Grid positions only: the boss room is never one.
                MapTile::Fogged { .. } | MapTile::Boss => {}
            }
        }
    }
    let mut shops = [ShopSeen::default(); FLOOR_COUNT];
    for (floor, shop) in shops.iter_mut().enumerate() {
        if !has_shop(floor) {
            continue;
        }
        for column in 0..map.width() {
            let pos = MapPos::new(floor, column);
            if map.in_shop_sight(pos) || map.known_shop(pos) {
                shop.sight |= 1 << column;
                if map.known_shop(pos) {
                    shop.at = Some(column);
                }
            }
        }
    }
    // Whether the room entered on each floor is its encounter, for rooms
    // that could have been: neither an elite nor a shop.
    let encounters = entered_kinds.map(|kind| match kind? {
        RoomKind::Ordinary => Some(false),
        RoomKind::Encounter(_) => Some(true),
        // The grid holds no boss room.
        RoomKind::Elite | RoomKind::Shop | RoomKind::Boss => None,
    });
    let extra = crate::ladder::extra_elites(map.level());
    chances(&seen, &shops, encounters, map.current().floor, extra)
}

#[cfg(test)]
#[expect(clippy::float_cmp, reason = "certain chances are exactly 0 or 1")]
mod tests {
    use super::*;
    use crate::ladder::{CROWDED, extra_elites};
    use crate::map::EncounterTables;
    use crate::{EventPool, Map, Relic, Run};

    /// Brute force: every map of floors 1 to `top`, weighted, kept if it
    /// agrees with `map` on the rooms in `path`; the share of weight with an
    /// elite in each column of floor `top`.
    /// The map rules relics change: whether rooms scout both sides
    /// (Spyglass), and shop sight in floors (Compass).
    #[derive(Debug, Clone, Copy)]
    struct MapRules {
        both_sides: bool,
        sight_floors: usize,
    }

    const PLAIN: MapRules = MapRules {
        both_sides: false,
        sight_floors: 2,
    };

    fn counted(map: &Map, path: &[MapPos], rules: MapRules, extra: usize) -> Vec<f64> {
        let top = path.last().unwrap().floor + 1;
        let mut seen: Vec<Seen> = path
            .iter()
            .map(|&pos| Seen {
                pos,
                elite: Some(map.kind(pos) == RoomKind::Elite),
                danger: map.danger(pos),
            })
            .collect();
        // Each room entered scouts one neighbour, or both with Spyglass:
        // its number, not its kind.
        for &pos in path {
            let mut scouted = vec![map.scouted(pos)];
            if rules.both_sides {
                scouted = [pos.column.checked_sub(1), Some(pos.column + 1)]
                    .into_iter()
                    .flatten()
                    .map(|column| MapPos::new(pos.floor, column))
                    .filter(|n| n.on_map())
                    .collect();
            }
            for scouted in scouted {
                if !path.contains(&scouted) {
                    seen.push(Seen {
                        pos: scouted,
                        elite: None,
                        danger: map.danger(scouted),
                    });
                }
            }
        }
        let mut combos: Vec<(Vec<Layout>, u64)> = vec![(vec![0], 1)];
        for floor in 1..=top {
            combos = combos
                .into_iter()
                .flat_map(|(layout, weight)| {
                    layouts(floor, extra).into_iter().map(move |(next, w)| {
                        let mut layout = layout.clone();
                        layout.push(next);
                        (layout, weight * w)
                    })
                })
                .collect();
        }
        // The shops in sight, worked out from the path and the map alone.
        let sight = |floor: usize, column: usize| {
            has_shop(floor)
                && path.iter().any(|room| {
                    room.floor < floor
                        && floor <= room.floor + rules.sight_floors
                        && room.column.abs_diff(column) <= 2
                })
        };
        let mut total = 0.0;
        let mut elite = [0.0; MAP_WIDTH];
        for (layout, weight) in combos {
            let at = |floor: usize| layout.get(floor).copied().unwrap_or(0);
            #[expect(clippy::cast_precision_loss, reason = "small weights")]
            let mut weight = weight as f64;
            for floor in 0..=top {
                weight *= drawn(map, path, &sight, at(floor), floor);
            }
            let fits = seen.iter().all(|room| {
                let f = room.pos.floor;
                let below = if f == 0 { 0 } else { at(f - 1) };
                room.elite
                    .is_none_or(|elite| is_elite(at(f), room.pos.column) == elite)
                    && danger(below, at(f), at(f + 1), room.pos.column) == room.danger
            });
            if fits {
                total += weight;
                for (column, count) in elite.iter_mut().enumerate() {
                    if is_elite(at(top), column) {
                        *count += weight;
                    }
                }
            }
        }
        elite.iter().map(|&count| count / total).collect()
    }

    /// How likely the generator was to draw `floor`'s shop and encounter
    /// where the player saw them, or didn't, given the floor's elites
    /// `layout`: every shop column and encounter it could have drawn, by
    /// chance, kept if they agree with the shops in sight and with whether
    /// the room entered there is the encounter.
    #[expect(clippy::cast_precision_loss, reason = "small counts")]
    fn drawn(
        map: &Map,
        path: &[MapPos],
        sight: &dyn Fn(usize, usize) -> bool,
        layout: Layout,
        floor: usize,
    ) -> f64 {
        let free: Vec<usize> = (0..MAP_WIDTH).filter(|&c| !is_elite(layout, c)).collect();
        let shops: Vec<Option<usize>> = if has_shop(floor) {
            free.iter().map(|&c| Some(c)).collect()
        } else {
            vec![None]
        };
        let entered = path.iter().find(|room| room.floor == floor);
        let mut fitting = 0.0;
        for &shop in &shops {
            let shop_fits = (0..MAP_WIDTH)
                .all(|c| !sight(floor, c) || (Some(c) == shop) == (map.shop(floor) == Some(c)));
            if !shop_fits {
                continue;
            }
            let open: Vec<usize> = free.iter().copied().filter(|&c| Some(c) != shop).collect();
            let p = encounter_percent(floor) as f64 / 100.0;
            let mut outcomes = vec![(None, 1.0 - p)];
            outcomes.extend(open.iter().map(|&c| (Some(c), p / open.len() as f64)));
            for (encounter, chance) in outcomes {
                let agrees = entered.is_none_or(|room| {
                    matches!(map.kind(*room), RoomKind::Encounter(_))
                        == (encounter == Some(room.column))
                });
                if agrees {
                    fitting += chance / shops.len() as f64;
                }
            }
        }
        fitting
    }

    /// A run of `seed` at `level` moved along `columns`, one per floor
    /// after the first.
    fn walked(seed: u64, level: u8, columns: &[usize]) -> Run {
        let mut run = Run::with_setup(seed, crate::RunSetup::DEFAULT.at_level(level));
        for (floor, &column) in columns.iter().enumerate() {
            run.path.push(MapPos::new(floor + 1, column));
        }
        run
    }

    #[test]
    fn the_layouts_weigh_like_the_generator() {
        for (level, extra, count) in [(0, 0, 15), (CROWDED, 1, 20)] {
            let layouts = layouts(1, extra);
            assert_eq!(layouts.len(), count);
            let sum: u64 = layouts.iter().map(|(_, w)| w).sum();
            assert_eq!(sum, 20);
            // How often the generator makes each layout, over every floor
            // after the first of 4,000 maps: 20,000 layouts.
            let mut made: BTreeMap<Layout, u64> = BTreeMap::new();
            for seed in 0..4_000 {
                let map =
                    Map::generate_with(seed, EncounterTables::DEFAULT, EventPool::FULL, level);
                for floor in 1..FLOOR_COUNT {
                    let layout = (0..MAP_WIDTH)
                        .filter(|&c| map.kind(MapPos::new(floor, c)) == RoomKind::Elite)
                        .fold(0, |layout, c| layout | (1 << c));
                    *made.entry(layout).or_insert(0) += 1;
                }
            }
            let total: u64 = made.values().sum();
            assert_eq!(made.len(), count, "{made:?}");
            // Each layout appears in proportion to its weight out of 20,
            // within 15%.
            for (layout, weight) in layouts {
                let expected = total * weight / sum;
                let count = made[&layout];
                assert!(
                    count.abs_diff(expected) * 100 < expected * 15,
                    "level {level} {layout:05b}: {count} vs {expected}"
                );
            }
        }
    }

    #[test]
    fn nothing_above_a_zero() {
        let seed = (0..1_000)
            .find(|&seed| Map::generate(seed).danger(MapPos::new(0, 2)) == 0)
            .unwrap();
        let run = Run::new(seed);
        let chances = elite_chances(run.view().map());
        assert_eq!(&chances[1..4], [0.0, 0.0, 0.0]);
        // One or two elites must still be on that floor: at the edges, but
        // not in a known shop.
        for column in [0, MAP_WIDTH - 1] {
            let shop = run.view().map().known_shop(MapPos::new(1, column));
            assert_eq!(chances[column] > 0.0, !shop, "column {column}");
        }
    }

    /// Over many seeds and random paths, a room given chance 1 is an
    /// elite and a room given chance 0 is not; and both certainties occur.
    #[test]
    fn certain_chances_are_right() {
        let (mut proven_elite, mut proven_clear) = (0, 0);
        for seed in 0..300 {
            // Every third seed plays at level 2, with more elites.
            let level = if seed % 3 == 0 { CROWDED } else { 0 };
            let mut rng = mineswept_core::GameRng::new(seed);
            let mut run = Run::with_setup(seed, crate::RunSetup::DEFAULT.at_level(level));
            let map = run.map.clone();
            // Odd seeds see the map through Spyglass and Compass.
            if seed % 2 == 1 {
                run.relics = vec![Relic::Spyglass, Relic::Compass];
            }
            while run.view().map().reachable().next().is_some() {
                let current = run.view().map().current();
                let chances = elite_chances(run.view().map());
                for (column, &chance) in chances.iter().enumerate() {
                    let elite = map.kind(MapPos::new(current.floor + 1, column)) == RoomKind::Elite;
                    if chance == 1.0 {
                        assert!(elite, "seed {seed}");
                        proven_elite += 1;
                    } else if chance == 0.0 {
                        assert!(!elite, "seed {seed}");
                        proven_clear += 1;
                    }
                }
                let next: Vec<MapPos> = run.view().map().reachable().collect();
                let pick = usize::try_from(rng.below(next.len() as u64)).unwrap();
                run.path.push(next[pick]);
            }
        }
        assert!(
            proven_elite > 0 && proven_clear > 0,
            "{proven_elite} {proven_clear}"
        );
    }

    #[test]
    fn shops_weigh_like_the_generator() {
        // Over 4,000 maps, for floors whose only elite is column 0, each of
        // the other columns holds the shop about a quarter of the time.
        let mut counts = [0_u32; MAP_WIDTH];
        for seed in 0..4_000 {
            let map = Map::generate(seed);
            for floor in (1..FLOOR_COUNT).filter(|&f| has_shop(f)) {
                let elites: Vec<usize> = (0..MAP_WIDTH)
                    .filter(|&c| map.kind(MapPos::new(floor, c)) == RoomKind::Elite)
                    .collect();
                if elites == [0] {
                    counts[map.shop(floor).unwrap()] += 1;
                }
            }
        }
        assert_eq!(counts[0], 0);
        let total: u32 = counts.iter().sum();
        for &count in &counts[1..] {
            assert!(
                count.abs_diff(total / 4) * 100 < total / 4 * 15,
                "{counts:?}"
            );
        }
    }

    #[test]
    fn a_known_shop_is_no_elite_and_crowds_its_neighbours() {
        let mut shops = [ShopSeen::default(); FLOOR_COUNT];
        let none = [None; FLOOR_COUNT];
        let blind = chances(&[], &shops, none, 0, 0);
        shops[1] = ShopSeen {
            sight: 0b11111,
            at: Some(2),
        };
        let seen = chances(&[], &shops, none, 0, 0);
        assert_eq!(seen[2], 0.0);
        assert!(
            seen[1] > blind[1] && seen[3] > blind[3],
            "{blind:?} {seen:?}"
        );
        // A shop in sight elsewhere makes column 2 unknown again.
        shops[1].at = Some(0);
        assert!(chances(&[], &shops, none, 0, 0)[2] > 0.0);
    }

    #[test]
    fn known_shops_have_chance_0() {
        let mut found = 0;
        for seed in 0..200 {
            let mut run = Run::new(seed);
            if seed % 2 == 1 {
                run.relics = vec![Relic::Spyglass, Relic::Compass];
            }
            let map = run.view().map();
            let chances = elite_chances(map);
            for (column, &chance) in chances.iter().enumerate() {
                if map.known_shop(MapPos::new(1, column)) {
                    assert_eq!(chance, 0.0, "seed {seed}");
                    found += 1;
                }
            }
        }
        assert_eq!(found, 200, "every new run sees floor 2's shop");
    }

    #[test]
    fn last_floor_has_none() {
        let run = walked(4, 0, &[2, 2, 2, 2, 2]);
        assert_eq!(run.view().map().current().floor, FLOOR_COUNT - 1);
        assert_eq!(elite_chances(run.view().map()), Vec::<f64>::new());
    }

    #[test]
    fn matches_counting() {
        let paths: [&[usize]; 6] = [&[], &[1], &[3, 4], &[2, 1, 0], &[1, 0, 0], &[3, 4, 4]];
        let with_relics = MapRules {
            both_sides: true,
            sight_floors: 3,
        };
        // Rooms entered on floors with an encounter: encounters, and not.
        let (mut found, mut missed) = (0, 0);
        // Level 2 has more layouts per floor, so counting deep paths is
        // slow: it checks the paths up to floor 3.
        let levels = (0..40)
            .map(|seed| (seed, 0))
            .chain((0..20).map(|seed| (seed, CROWDED)));
        for (seed, level) in levels {
            let map = Map::generate_with(seed, EncounterTables::DEFAULT, EventPool::FULL, level);
            let extra = extra_elites(level);
            let depth = if level == 0 { usize::MAX } else { 2 };
            for columns in paths.iter().filter(|columns| columns.len() <= depth) {
                for (floor, &column) in columns.iter().enumerate() {
                    match map.kind(MapPos::new(floor + 1, column)) {
                        RoomKind::Encounter(_) => found += 1,
                        RoomKind::Ordinary if map.encounter(floor + 1).is_some() => missed += 1,
                        _ => {}
                    }
                }
                for (relics, rules) in [
                    (vec![], PLAIN),
                    (vec![Relic::Spyglass, Relic::Compass], with_relics),
                ] {
                    let mut run = walked(seed, level, columns);
                    run.relics = relics;
                    assert_eq!(run.map, map);
                    let path: Vec<MapPos> = run.path.clone();
                    let exact = elite_chances(run.view().map());
                    let reference = counted(&map, &path, rules, extra);
                    for (a, b) in exact.iter().zip(&reference) {
                        assert!(
                            (a - b).abs() < 1e-12,
                            "seed {seed} level {level} {columns:?} {rules:?}: {exact:?} vs {reference:?}"
                        );
                    }
                }
            }
        }
        assert!(found > 0 && missed > 0, "{found} {missed}");
    }

    #[test]
    fn encounters_weigh_like_the_generator() {
        // Over 4,000 maps, a floor-3 room that is neither an elite nor the
        // shop is the encounter one time in `n`, `n` being how many such
        // rooms the floor has: as `encounter_weight` says.
        let mut by_free = [(0_u32, 0_u32); MAP_WIDTH + 1];
        for seed in 0..4_000 {
            let map = Map::generate(seed);
            let floor = 2;
            let open: Vec<usize> = (0..MAP_WIDTH)
                .filter(|&c| {
                    let kind = map.kind(MapPos::new(floor, c));
                    kind != RoomKind::Elite && kind != RoomKind::Shop
                })
                .collect();
            let column = open[usize::try_from(seed).unwrap() % open.len()];
            let found = matches!(map.kind(MapPos::new(floor, column)), RoomKind::Encounter(_));
            by_free[open.len()].0 += u32::from(found);
            by_free[open.len()].1 += 1;
        }
        for free in [2, 3] {
            let (found, total) = by_free[free];
            let elites = MAP_WIDTH - 1 - free;
            let layout: Layout = (1 << elites) - 1;
            let weight = encounter_weight(2, Some(true), layout);
            #[expect(clippy::cast_precision_loss, reason = "small counts")]
            let (share, expected) = (
                f64::from(found) / f64::from(total),
                weight as f64 / ENCOUNTER_SCALE as f64,
            );
            assert!(
                (share - expected).abs() < 0.05,
                "{free}: {share} vs {expected}"
            );
        }
    }
}
