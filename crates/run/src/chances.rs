//! Elite chances: from what the player has seen of the map, how likely each
//! room on the next floor is to be an elite.
//!
//! The chances are exact. They weigh every map [`Map::generate`] could have
//! made by how likely it was to make it, keep those that agree with every
//! room kind and danger number the player has seen, weigh them by how
//! likely each was to put its shops where the player sees them, and count. This module
//! restates the generator's rules, so a change there must be mirrored here;
//! the tests check the two against each other.
//!
//! [`Map::generate`]: crate::Map::generate

use std::collections::BTreeMap;

use crate::map::{FLOOR_COUNT, MAP_WIDTH};
use crate::{MapPos, MapTile, MapView, RoomKind, has_shop};

/// A floor's elites, one bit per column.
type Layout = u8;

/// The layouts a floor after the first can have, with their weights: the
/// generator picks 1 or 2 elites with even odds, then the columns uniformly,
/// so a single elite (1 in 5 of half the maps) weighs twice a pair (1 in 10).
fn layouts(floor: usize) -> Vec<(Layout, u64)> {
    if floor == 0 {
        return vec![(0, 1)];
    }
    let mut all = Vec::new();
    for first in 0..MAP_WIDTH {
        all.push((1 << first, 2));
        for second in first + 1..MAP_WIDTH {
            all.push(((1 << first) | (1 << second), 1));
        }
    }
    all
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
/// an elite, given the rooms and shops seen.
///
/// Shops seen above that floor are left out: nothing else seen depends on
/// those floors' elites, so they change no chance.
fn chances(seen: &[Seen], shops: &[ShopSeen; FLOOR_COUNT], current_floor: usize) -> Vec<f64> {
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
    let mut states: BTreeMap<(Layout, Layout), u64> = BTreeMap::new();
    for (layout, weight) in layouts(0) {
        if kinds_fit(0, layout) {
            states.insert((0, layout), weight);
        }
    }
    for (floor, &shop) in shops.iter().enumerate().take(top + 1).skip(1) {
        let mut next = BTreeMap::new();
        for (&(below, own), &weight) in &states {
            for (above, layout_weight) in layouts(floor) {
                if !kinds_fit(floor, above) {
                    continue;
                }
                let layout_weight = layout_weight * shop_weight(shop, above);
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
    let mut total = 0_u64;
    let mut elite = [0_u64; MAP_WIDTH];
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
        reason = "weights stay far below 2^52: at most 20^5 maps times 12^4"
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
/// and how maps are generated. Empty on the last floor.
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
    for floor in 0..map.floors() {
        for column in 0..map.width() {
            let pos = MapPos::new(floor, column);
            match map.tile(pos) {
                MapTile::Entered { kind, danger } => seen.push(Seen {
                    pos,
                    elite: Some(kind == RoomKind::Elite),
                    danger,
                }),
                MapTile::Scouted { danger, .. } => seen.push(Seen {
                    pos,
                    elite: None,
                    danger,
                }),
                MapTile::Fogged { .. } => {}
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
    chances(&seen, &shops, map.current().floor)
}

#[cfg(test)]
#[expect(clippy::float_cmp, reason = "certain chances are exactly 0 or 1")]
mod tests {
    use super::*;
    use crate::{Map, Relic, Run};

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

    fn counted(map: &Map, path: &[MapPos], rules: MapRules) -> Vec<f64> {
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
                    layouts(floor).into_iter().map(move |(next, w)| {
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
        let mut total = 0;
        let mut elite = [0_u64; MAP_WIDTH];
        for (layout, weight) in combos {
            let at = |floor: usize| layout.get(floor).copied().unwrap_or(0);
            // Count the shop columns each floor could have drawn that agree
            // with the shops seen: one in `free` each, scaled by 12.
            let mut weight = weight;
            for floor in (1..=top).filter(|&f| has_shop(f)) {
                let free: Vec<usize> = (0..MAP_WIDTH)
                    .filter(|&c| !is_elite(at(floor), c))
                    .collect();
                let fitting = free
                    .iter()
                    .filter(|&&shop| {
                        (0..MAP_WIDTH).all(|c| {
                            !sight(floor, c) || (c == shop) == (map.shop(floor) == Some(c))
                        })
                    })
                    .count();
                weight = weight * 12 * fitting as u64 / free.len() as u64;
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
        #[expect(clippy::cast_precision_loss, reason = "small weights")]
        elite
            .iter()
            .map(|&count| count as f64 / total as f64)
            .collect()
    }

    /// A run of `seed` moved along `columns`, one per floor after the first.
    fn walked(seed: u64, columns: &[usize]) -> Run {
        let mut run = Run::new(seed);
        for (floor, &column) in columns.iter().enumerate() {
            run.path.push(MapPos::new(floor + 1, column));
        }
        run
    }

    #[test]
    fn the_layouts_weigh_like_the_generator() {
        let layouts = layouts(1);
        assert_eq!(layouts.len(), 15);
        assert_eq!(layouts.iter().map(|(_, w)| w).sum::<u64>(), 20);
        // How often the generator makes each layout, over every floor
        // after the first of 4,000 maps: 20,000 layouts.
        let mut made: BTreeMap<Layout, u64> = BTreeMap::new();
        for seed in 0..4_000 {
            let map = Map::generate(seed);
            for floor in 1..FLOOR_COUNT {
                let layout = (0..MAP_WIDTH)
                    .filter(|&c| map.kind(MapPos::new(floor, c)) == RoomKind::Elite)
                    .fold(0, |layout, c| layout | (1 << c));
                *made.entry(layout).or_insert(0) += 1;
            }
        }
        let total: u64 = made.values().sum();
        assert_eq!(made.len(), 15, "{made:?}");
        // Each layout appears in proportion to its weight out of 20: a
        // single elite 1,000 times per 10,000, a pair 500; within 15%.
        for (layout, weight) in layouts {
            let expected = total * weight / 20;
            let count = made[&layout];
            assert!(
                count.abs_diff(expected) * 100 < expected * 15,
                "{layout:05b}: {count} vs {expected}"
            );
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
            let map = Map::generate(seed);
            let mut rng = mineswept_core::GameRng::new(seed);
            let mut run = Run::new(seed);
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
        let blind = chances(&[], &shops, 0);
        shops[1] = ShopSeen {
            sight: 0b11111,
            at: Some(2),
        };
        let seen = chances(&[], &shops, 0);
        assert_eq!(seen[2], 0.0);
        assert!(
            seen[1] > blind[1] && seen[3] > blind[3],
            "{blind:?} {seen:?}"
        );
        // A shop in sight elsewhere makes column 2 unknown again.
        shops[1].at = Some(0);
        assert!(chances(&[], &shops, 0)[2] > 0.0);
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
        let run = walked(4, &[2, 2, 2, 2, 2]);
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
        for seed in 0..40 {
            let map = Map::generate(seed);
            for columns in paths {
                for (relics, rules) in [
                    (vec![], PLAIN),
                    (vec![Relic::Spyglass, Relic::Compass], with_relics),
                ] {
                    let mut run = walked(seed, columns);
                    run.relics = relics;
                    let path: Vec<MapPos> = run.path.clone();
                    let exact = elite_chances(run.view().map());
                    let reference = counted(&map, &path, rules);
                    for (a, b) in exact.iter().zip(&reference) {
                        assert!(
                            (a - b).abs() < 1e-12,
                            "seed {seed} {columns:?} {rules:?}: {exact:?} vs {reference:?}"
                        );
                    }
                }
            }
        }
    }
}
