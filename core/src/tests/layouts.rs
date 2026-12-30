use super::*;

// Count lanes after opening the field. A seven-cell kick needs both the
// player's own square and the initial charge in addition to its path.
#[test]
fn street_plans_keep_throw_posts_and_long_kicks_between_their_devices() {
    for (name, wide, pair) in [
        ("post_office", false, ""),
        ("shadow_theatre", false, ""),
        ("rooftops", true, ""),
        ("dockyard", false, ""),
        ("cue_hall", false, "bend prism"),
        ("windsock", false, "wind prism"),
        ("kite_hill", false, "wind line"),
        ("bathhouse", false, "bend spray"),
        ("cloudstep", false, "prism spray"),
        ("pinwheel", false, "bend wind"),
        ("shuttle", false, "line prism"),
    ] {
        let Some(r) = board_rules(name, wide) else {
            continue;
        };
        let f = &r.map.features;
        let active = [
            (!f.grooves.is_empty(), "bend"),
            (f.breeze.is_some(), "wind"),
            (!f.lines.is_empty(), "line"),
            (!f.prisms.is_empty(), "prism"),
            (f.spray.is_some(), "spray"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect::<Vec<_>>();
        assert_eq!(active.join(" "), pair, "{name}");
        assert!(f.letterpress.is_none());
        assert!(
            access::issues(&r.map.layout, &r.map.features).is_empty(),
            "{name}"
        );
        let w = World::new(r.clone(), 0, 0);
        let open = |p| !matches!(w.tile(p), Tile::Pillar | Tile::Wall);
        let (mut lanes, mut posts, mut squares, mut ends) = (0, 0, 0, 0);
        let mut clear = std::collections::BTreeSet::new();
        for y in 0..r.height {
            for x in 0..r.width {
                let p = [x, y];
                if w.tile(p) == Tile::Pillar
                    && !f.prism(p)
                    && [Right, Down]
                        .iter()
                        .any(|d| open(d.offset(p, 1)) && open(d.offset(p, -1)))
                {
                    posts += 1;
                }
                if !open(p) {
                    continue;
                }
                if DIRS.iter().filter(|d| open(d.offset(p, 1))).count() == 1 {
                    ends += 1;
                    assert!(x + y > 3 && r.width + r.height - 2 - x - y > 3);
                }
                if open([x + 1, y]) && open([x, y + 1]) && open([x + 1, y + 1]) {
                    squares += 1;
                    for q in [p, [x + 1, y], [x, y + 1], [x + 1, y + 1]] {
                        assert!(clear.insert(q), "joined empty squares on {name}");
                    }
                }
                for d in [Right, Down] {
                    if !open(d.offset(p, -1))
                        && (1..=8).all(|i| open(d.offset(p, i)))
                        && (1..8).all(|i| {
                            let from = d.offset(p, i);
                            f.exit(from, d) == d && !f.line(from, d)
                        })
                    {
                        lanes += 1;
                    }
                }
            }
        }
        println!(
            "{name}: {posts} throw posts, {lanes} kick lanes, {squares} empty squares, {ends} dead ends"
        );
        assert!(
            posts >= 8 && lanes >= 2 && squares <= 4 && (2..=6).contains(&ends),
            "{name}: {posts} posts, {lanes} lanes, {squares} open squares, {ends} dead ends"
        );
    }
}

#[test]
fn installed_maps_accept_both_rules_and_exclude_reserved_pickups() {
    for entry in
        std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../config/maps"))
            .unwrap()
            .flatten()
    {
        let path = entry.path();
        if path.extension().is_none_or(|s| s != "toml") {
            continue;
        }
        let id = path.file_stem().unwrap().to_str().unwrap();
        let Some(mut r) = board_rules(id, false) else {
            continue;
        };
        for duel in [false, true] {
            r.duel = duel;
            r.apply_duel_settings();
            r.validate().unwrap();
            let w = World::new(r.clone(), 77, 1);
            assert_eq!(w.duel.is_some(), duel);
            assert!(
                w.tiles.iter().filter(|&&t| t == Tile::Wall).count() * 8 <= w.tiles.len(),
                "{id}"
            );
            if let Some(s) = &w.features.spray {
                for &p in s.groups.iter().flatten() {
                    assert!(
                        w.features.occupies(p)
                            && w.tile(p) == Tile::Floor
                            && w.hidden[w.index(p)].is_none()
                    );
                }
            }
        }
    }
}
