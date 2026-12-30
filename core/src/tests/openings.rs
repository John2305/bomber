use super::*;

// Keep two real approaches. A crate can be one blast away from a junction
// even when it sits on the far side of a bend or next to a long post row.
fn reachable_prizes(w: &World, first: Dir, steps: &[usize]) -> Vec<usize> {
    let mut best = vec![usize::MAX; w.tiles.len()];
    let mut prizes = vec![];
    let mut path = std::collections::VecDeque::from([(first.offset([0, 0], 1), 1, 0)]);
    while let Some((p, depth, boxes)) = path.pop_front() {
        let tile = w.tile(p);
        if p == [0, 0] || matches!(tile, Tile::Pillar | Tile::Wall) {
            continue;
        }
        let i = w.index(p);
        if boxes >= best[i] {
            continue;
        }
        best[i] = boxes;
        if tile == Tile::Egg && (3..=6).contains(&steps[i]) {
            prizes.push(i);
        }
        let boxes = boxes + usize::from(matches!(tile, Tile::Box | Tile::Egg));
        if depth < 6 && boxes <= 1 {
            for d in DIRS {
                path.push_back((d.offset(p, 1), depth + 1, boxes));
            }
        }
    }
    prizes
}

fn check(r: &Rules, seed: u64) -> (usize, usize, usize) {
    let w = World::new(r.clone(), seed, 0);
    let mid = w.tiles.len() / 2;
    let extra =
        usize::from(r.map.layout[r.height as usize / 2].as_bytes()[r.width as usize / 2] == b'E');
    let [l, t, right, b] = r.egg_zone;
    let mut steps = vec![usize::MAX; w.tiles.len()];
    let mut path = std::collections::VecDeque::from([[0, 0]]);
    steps[0] = 0;
    while let Some(p) = path.pop_front() {
        for d in DIRS {
            let q = d.offset(p, 1);
            if !matches!(w.tile(q), Tile::Floor | Tile::Box | Tile::Egg) {
                continue;
            }
            let i = w.index(q);
            if steps[i] == usize::MAX {
                steps[i] = steps[w.index(p)] + 1;
                path.push_back(q);
            }
        }
    }
    let mut near = 0;
    let mut middle = 0;
    let mut room = 0;
    let mut marked = 0;
    let mut crates = 0;
    for (i, &tile) in w.tiles.iter().enumerate() {
        let p @ [x, y] = [i as i32 % r.width, i as i32 / r.width];
        let inside = (l..=right).contains(&x) && (t..=b).contains(&y);
        let glyph = r.map.layout[y as usize].as_bytes()[x as usize];
        if inside && !matches!(tile, Tile::Wall | Tile::Pillar) {
            room += 1;
        }
        if matches!(tile, Tile::Egg | Tile::Box) {
            crates += 1;
            assert!(b"+EG.".contains(&glyph));
        } else {
            assert!(w.hidden[i].is_none());
        }
        if glyph == b'G' {
            assert_eq!(tile, Tile::Egg);
            assert_eq!(w.hidden[i], Some(Kind::Bomb));
        }
        if tile != Tile::Egg {
            continue;
        }
        marked += 1;
        middle += usize::from(inside);
        assert!(w.hidden[i].is_some());
        if steps[i] <= 6 {
            near += usize::from(steps[i] >= 3);
            assert_eq!(w.hidden[i], w.hidden[2 * mid - i]);
        }
        let f = &r.map.features;
        assert!(!f.lines.iter().any(|e| e.touches(p)));
        assert!(!f.breeze.is_some_and(|wind| wind.anchors.contains(&p)));
        assert!(
            !f.spray
                .as_ref()
                .is_some_and(|a| a.groups.iter().flatten().any(|&q| q == p))
        );
        for g in &f.grooves {
            assert_ne!(p, g.at);
            assert!(!g.ends.iter().any(|d| d.offset(g.at, 1) == p));
        }
    }
    let id = r.map_id();
    assert!(w.tiles.iter().eq(w.tiles.iter().rev()));
    assert_eq!(crates, r.opening_boxes() + extra);
    assert_eq!(marked, 2 * r.egg_pairs + extra, "{id} seed {seed}");
    assert!(near >= 2, "{id} seed {seed} near {near}");
    let right = reachable_prizes(&w, Dir::Right, &steps);
    let down = reachable_prizes(&w, Dir::Down, &steps);
    assert!(
        right.iter().any(|a| down.iter().any(|b| a != b)),
        "{id} seed {seed} must have two routes"
    );
    assert!(
        middle * 3 <= room * 2,
        "{id} seed {seed} center {middle}/{room}"
    );
    assert!(
        middle * 2 >= marked,
        "{id} seed {seed} center {middle}/{marked}"
    );
    for half in [&w.hidden[..mid], &w.hidden[mid + 1..]] {
        for (&k, &n) in r.drops.iter().zip(&r.per_half) {
            assert_eq!(half.iter().filter(|v| **v == Some(k)).count(), n);
        }
    }
    assert_eq!(w.hidden[mid].is_some(), extra == 1);
    (marked, middle, near)
}

#[test]
fn each_board_has_two_opening_routes_and_room_between_prizes() {
    for (id, wide) in [
        ("jungle", false),
        ("post_office", false),
        ("cue_hall", false),
        ("bathhouse", false),
        ("letterpress", false),
        ("shadow_theatre", false),
        ("dockyard", false),
        ("kite_hill", false),
        ("rooftops", false),
        ("rooftops", true),
        ("shuttle", false),
        ("cloudstep", false),
        ("pinwheel", false),
        ("windsock", false),
    ] {
        let Some(mut r) = board_rules(id, wide) else {
            continue;
        };
        for duel in [false, true] {
            r.duel = duel;
            r.apply_duel_settings();
            r.validate().unwrap();
            let mut totals = [0; 3];
            let mut sets = std::collections::BTreeSet::new();
            for seed in 0..64 {
                let (eggs, middle, near) = check(&r, seed);
                totals[0] += eggs;
                totals[1] += middle;
                totals[2] += near;
                let a = World::new(r.clone(), seed, 0);
                let b = World::new(r.clone(), seed, 1);
                assert_eq!(a.tiles, b.tiles);
                assert_eq!(a.hidden, b.hidden);
                sets.insert(a.tiles.iter().map(|t| *t == Tile::Egg).collect::<Vec<_>>());
            }
            println!(
                "{id} wide={wide} duel={duel} {totals:?} {} layouts",
                sets.len()
            );
            assert!(sets.len() > 1, "{id}");
        }
    }
}

#[test]
fn generated_fields_also_keep_a_race_from_both_corners() {
    let mut r = Rules::default();
    for seed in (0..512).chain([u64::MAX]) {
        r.select_mosaic(seed).unwrap();
        r.duel = seed % 2 == 1;
        r.apply_duel_settings();
        check(&r, seed);
    }
}

#[test]
fn hand_drawn_fields_never_gain_or_move_crates() {
    let mut r = Rules::default();
    let mut b = mosaic::Blueprint {
        layout: vec!["_".repeat(11); 9],
        features: Features::default(),
    };
    for n in 0..=4 {
        if n > 0 {
            let (x, y) = (n + 2, n - 1);
            b.layout[y].replace_range(x..=x, "+");
            b.layout[8 - y].replace_range(10 - x..=10 - x, "+");
        }
        r.apply_blueprint("custom_sparse", &b).unwrap();
        let w = World::new(r.clone(), 13, 0);
        for (i, c) in b.layout.iter().flat_map(|row| row.bytes()).enumerate() {
            assert_eq!(w.tiles[i], if c == b'+' { Tile::Egg } else { Tile::Floor });
        }
        assert_eq!(w.hidden.iter().flatten().count(), 2 * n);
    }
}
