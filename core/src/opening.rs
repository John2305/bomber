//! Half-turn pairs of guaranteed pickups, general crates and clear floor.
use super::*;
use crate::arena::Deck;

pub(super) fn drawing_zone(w: i32, h: i32, features: &Features) -> [i32; 4] {
    let (x, y) = (w / 2, h / 2);
    let (a, b) = match w {
        11 => (3, 2),
        // Full-height cords reserve four central columns. Include the landings
        // on either side so not every prize has to sit on the same bridge.
        17 if features
            .lines
            .iter()
            .any(|e| e.dir == Dir::Right && e.len == h) =>
        {
            (6, 3)
        }
        _ => (4, 3),
    };
    [x - a, y - b, x + a, y + b]
}

pub(super) fn drawing_pairs(drops: usize, width: i32) -> usize {
    // A sparse drawing can have just enough crates for its pickups. Mark as
    // many of those as the size, usable sites and central spacing permit.
    drops.min(match width {
        11 => 6,
        17 => 10,
        _ => 9,
    })
}

// Typeset rows are crates too. Only active devices reserve their approaches.
fn clear(f: &Features, p: Point) -> bool {
    !f.prism(p)
        && !f.lines.iter().any(|edge| edge.touches(p))
        && !f.breeze.is_some_and(|wind| wind.anchors.contains(&p))
        && !f
            .spray
            .as_ref()
            .is_some_and(|s| s.groups.iter().flatten().any(|&q| p == q))
        && !f
            .grooves
            .iter()
            .any(|g| g.at == p || g.ends.iter().any(|d| d.offset(g.at, 1) == p))
}

// Measure the opening routes around posts and water, from both ends. A crate
// costs one step here and one extra opening in the tie breaker.
fn routes(cells: &[u8], width: usize) -> Vec<(u8, u8)> {
    let mut cost = vec![(u8::MAX, u8::MAX); cells.len()];
    let mut queue = std::collections::VecDeque::from([0, cells.len() - 1]);
    for &i in &queue {
        cost[i] = (0, 0);
    }
    while let Some(i) = queue.pop_front() {
        let (n, boxes) = cost[i];
        if n >= 6 {
            continue;
        }
        let next = (n + 1, boxes + u8::from(b".?+G".contains(&cells[i])));
        for j in [
            i.wrapping_sub(width),
            i + width,
            if i % width == 0 { i } else { i - 1 },
            if i % width == width - 1 { i } else { i + 1 },
        ] {
            if j < cells.len() && Tile::fixed(cells[j]).is_none() && next < cost[j] {
                cost[j] = next;
                queue.push_back(j);
            }
        }
    }
    cost
}

pub(super) struct Layout {
    pub eggs: Vec<usize>,
    pub plain: Vec<usize>,
    capacity: usize,
    matched: usize,
}

// Choose guaranteed sites before filling the remaining random crates. Forced
// crates can take a marker without changing a drawing or the duel box limit.
pub(super) fn plan(
    cells: &[u8],
    width: i32,
    devices: &Features,
    zone: [i32; 4],
    pairs: usize,
    target: usize,
    deck: &mut Deck,
) -> Layout {
    let other = |i: usize| cells.len() - 1 - i;
    let point = |i: usize| [i as i32 % width, i as i32 / width];
    let [l, t, r, b] = zone;
    let inside = |i| {
        let [x, y] = point(i);
        (l..=r).contains(&x) && (t..=b).contains(&y)
    };
    let middle = cells.len() / 2;
    let floor = (0..cells.len())
        .filter(|&i| inside(i) && Tile::fixed(cells[i]).is_none())
        .count();
    let limit = (floor * 2 / 3).saturating_sub(usize::from(cells[middle] == b'E')) / 2;
    let cost = routes(cells, width as usize);
    let fixed = |i: usize| matches!(cells[i], b'+' | b'G');
    let mut pool: Vec<_> = (0..middle)
        .filter(|&i| fixed(i) || matches!(cells[i], b'.' | b'?') && cost[i].0 > 1)
        .collect();
    deck.shuffle(&mut pool);
    let mut free = pairs.saturating_sub(pool.iter().filter(|&&i| fixed(i)).count());
    let mut eggs = Vec::new();
    let mut capacity = 0;
    let mut near = 0;
    let mut central = 0;
    // Choose the two corner prizes on different approaches when possible.
    let across = |i| {
        let [x, y] = point(i);
        let [a, b] = point(other(i));
        if x + y <= a + b { x > y } else { a > b }
    };
    let in_reach = |i: usize| (3..=6).contains(&cost[i].0);
    let mut first = None;
    let wanted = target.saturating_mul(2).div_ceil(3).min(limit);
    let mut available: Vec<_> = pool
        .iter()
        .copied()
        .filter(|&i| clear(devices, point(i)))
        .collect();
    while eggs.len() < target {
        let best = available
            .iter()
            .enumerate()
            .filter(|&(_, &i)| (free > 0 || fixed(i)) && (!inside(i) || central < limit))
            .min_by_key(|&(_, &i)| {
                let (steps, blocks) = cost[i];
                if cells[i] == b'G' {
                    (0, 0, 0)
                } else if near < 2 && in_reach(i) {
                    // The first two pods can open either the prize itself or
                    // the single crate in front of it. Vary both routes.
                    (
                        1,
                        u8::from(first == Some(across(i))),
                        blocks.saturating_sub(1),
                    )
                } else if inside(i) && central < wanted {
                    (2, u8::from(steps <= 6), 0)
                } else if !inside(i) && steps > 6 {
                    (3, 0, 0)
                } else {
                    (4, u8::from(steps <= 6), 0)
                }
            });
        let Some((k, &i)) = best else { break };
        available.swap_remove(k);
        free -= usize::from(!fixed(i));
        capacity += usize::from(cells[i] == b'G');
        if in_reach(i) {
            near += 1;
            first.get_or_insert(across(i));
        }
        central += usize::from(inside(i));
        eggs.push(i);
    }
    eggs[capacity..].sort_by_key(|&i| cost[i].0 > 6);
    let matched = capacity
        + eggs[capacity..]
            .iter()
            .take_while(|&&i| cost[i].0 <= 6)
            .count();
    pool.retain(|i| !eggs.contains(i));
    pool.sort_by_key(|&i| !fixed(i));
    pool.truncate(pairs.saturating_sub(eggs.len()));
    Layout {
        eggs,
        plain: pool,
        capacity,
        matched,
    }
}

pub(super) fn deal(r: &Rules, deck: &mut Deck) -> (Vec<Tile>, Vec<Option<Kind>>) {
    let cells: Vec<_> = r.map.layout.iter().flat_map(|row| row.bytes()).collect();
    let mut tiles: Vec<_> = cells
        .iter()
        .map(|&c| Tile::fixed(c).unwrap_or(Tile::Floor))
        .collect();
    let mut hidden = vec![None; cells.len()];
    let mut layout = plan(
        &cells,
        r.width,
        &r.map.features,
        r.egg_zone,
        r.opening_boxes() / 2,
        r.egg_pairs.min(r.per_half.iter().sum()),
        deck,
    );
    let mid = cells.len() / 2;
    if cells[mid] == b'E' {
        tiles[mid] = if clear(&r.map.features, [r.width / 2, r.height / 2]) {
            Tile::Egg
        } else {
            Tile::Box
        };
        hidden[mid] = Some(r.drops[deck.pick(r.drops.len())]);
    }
    for reverse in [false, true] {
        let mut bag: Vec<_> = r
            .drops
            .iter()
            .zip(&r.per_half)
            .flat_map(|(&v, &k)| std::iter::repeat_n(v, k))
            .collect();
        deck.shuffle(&mut bag);
        for (j, &i) in layout.eggs.iter().take(layout.matched).enumerate() {
            let wanted = if j < layout.capacity {
                Kind::Bomb
            } else if reverse {
                hidden[i].unwrap()
            } else {
                continue;
            };
            if let Some(k) = bag[j..].iter().position(|&v| v == wanted) {
                bag.swap(j, j + k);
            }
        }
        deck.shuffle(&mut layout.plain);
        for (j, &k) in layout.eggs.iter().chain(&layout.plain).enumerate() {
            let i = if reverse { cells.len() - 1 - k } else { k };
            tiles[i] = if j < layout.eggs.len() {
                Tile::Egg
            } else {
                Tile::Box
            };
            hidden[i] = bag.get(j).copied();
        }
    }
    (tiles, hidden)
}
