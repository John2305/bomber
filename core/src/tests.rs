use super::*;
use Dir::*;
mod switches;

fn board() -> World {
    let mut w = World::new(Rules::default(), 42, 0);
    for tile in &mut w.tiles {
        if *tile != Tile::Pillar {
            *tile = Tile::Floor
        }
    }
    w.hidden.fill(None);
    w
}
fn go(dir: Dir) -> Action {
    Action {
        dir,
        ..Action::default()
    }
}
fn press(dir: Dir) -> Action {
    Action {
        bomb: true,
        ..go(dir)
    }
}
fn advance(w: &mut World, n: u32) {
    for _ in 0..n {
        w.step(&[])
    }
}
fn spawn(w: &mut World, p: Point, fuse: u32, quick: bool) {
    w.bombs.push(Bomb {
        id: w.next,
        pos: w.middle(p),
        owner: 0,
        fire: 2,
        fuse,
        quick,
        motion: Motion::Rest,
        triggered: false,
        total: fuse,
        since: w.tick,
        settling: false,
    });
    w.next += 1;
}
fn ignite(w: &mut World, at: Point, quick: bool) {
    w.flames.push(Flame {
        at,
        left: 10,
        quick,
        owner: 0,
        bomb: 0,
        dir: Stay,
        reach: 0,
        tip: false,
    });
}
fn both(dir: Dir, alt: Dir) -> Action {
    Action {
        alt: Some(alt),
        ..go(dir)
    }
}
fn kinds(w: &World) -> Vec<EventKind> {
    w.events.iter().map(|e| e.kind).collect()
}

#[test]
fn invalid_or_overlapping_delivery_schedules_are_rejected() {
    let mut r = Rules::default();
    let timing = r.egg_timing.unwrap();
    let original = r.digest();
    for invalid in [
        EggTiming {
            notice_seconds: 0,
            ..timing
        },
        EggTiming {
            first_seconds: timing.notice_seconds,
            ..timing
        },
        EggTiming {
            gap_seconds: [timing.notice_seconds, 10],
            ..timing
        },
        EggTiming {
            gap_seconds: [12, 8],
            ..timing
        },
        EggTiming {
            max_difference: -1,
            ..timing
        },
        EggTiming {
            min_distance: -1,
            ..timing
        },
        EggTiming {
            first_seconds: u32::MAX,
            ..timing
        },
    ] {
        r.egg_timing = Some(invalid);
        assert!(r.validate().is_err());
        assert_ne!(r.digest(), original);
    }
    r.egg_timing = None;
    assert!(r.validate().is_err());
    r.eggs = false;
    assert!(r.validate().is_ok());
    let disabled = r.digest();
    r.egg_timing = Some(timing);
    assert_eq!(disabled, r.digest());
}

fn approach() -> (World, Point) {
    let mut w = board();
    advance(&mut w, 2219);
    assert!(w.eggs.is_empty());
    w.step(&[]);
    assert_eq!(w.eggs[0].left, 180);
    let at = w.eggs[0].at;
    assert_eq!(kinds(&w), [EventKind::EggWarning]);
    assert!(w.events[0].item.is_none());
    assert!((at[0] + at[1] - 11).abs() <= 1);
    advance(&mut w, 179);
    assert_eq!(w.eggs[0].left, 1);
    (w, at)
}

#[test]
fn neutral_drop_lands_on_second_forty_and_both_collectors_get_it() {
    let (mut w, at) = approach();
    for seat in 0..2 {
        move_to(&mut w, seat, at);
    }
    w.step(&[]);
    assert_eq!(w.tick, 2400);
    assert_eq!(
        kinds(&w),
        [EventKind::EggLand, EventKind::Pickup, EventKind::Pickup]
    );
    assert!(
        w.events
            .iter()
            .all(|e| e.item.is_some() && e.item == w.events[0].item)
    );
    assert!(w.items.is_empty() && w.eggs.is_empty());
    assert!(
        w.players
            .iter()
            .all(|p| p.alive && (p.bombs, p.fire, p.speed) != (1, 2, 80))
    );
    let mut last = w.tick;
    while w.result.is_none() {
        w.step(&[]);
        if kinds(&w).contains(&EventKind::EggLand) {
            assert!((480..=720).contains(&(w.tick - last)));
            last = w.tick;
        }
    }
    assert!(last >= w.rules.limit() - 720);
}

#[test]
fn neutral_drop_never_detonates_a_charge_or_overwrites_fire() {
    let (mut w, at) = approach();
    let mut frying = w.clone();
    ignite(&mut frying, at, true);
    frying.step(&[]);
    assert_eq!(kinds(&frying), [EventKind::EggFry]);
    assert!(frying.items.is_empty());
    let mut closed = w.clone();
    let i = closed.index(at);
    closed.tiles[i] = Tile::Thorn;
    closed.step(&[]);
    assert_eq!(kinds(&closed), [EventKind::EggLand]);
    assert!(closed.items.is_empty() && closed.events[0].item.is_none());
    spawn(&mut w, at, 2, false);
    w.step(&[]);
    assert_eq!(w.bombs[0].fuse, 1);
    assert_eq!(w.items[0].0, at);
    w.step(&[]);
    assert!(kinds(&w).contains(&EventKind::Burn));
    assert!(w.items.is_empty());
}

#[test]
fn neutral_drop_only_offers_useful_kinds_and_stops_on_death() {
    let (mut w, at) = approach();
    for p in &mut w.players {
        p.bombs = w.rules.capacity_limit;
        p.fire = w.rules.fire_limit;
        p.speed = w.rules.speed + w.rules.speed_gain * w.rules.speed_limit;
    }
    let mut capped = w.clone();
    advance(&mut capped, 800);
    assert!(capped.items.is_empty() && capped.eggs.is_empty());
    w.players[1].bombs -= 1;
    w.step(&[]);
    assert_eq!(w.items, [(at, Kind::Bomb)]);
    while w.eggs.is_empty() {
        w.step(&[]);
        assert!(w.tick < 3120);
    }
    let start = w.at(w.players[0].pos);
    ignite(&mut w, start, false);
    w.step(&[]);
    assert!(w.eggs.is_empty());
    assert!(!w.players[0].alive);
}

#[test]
fn neutral_drop_uses_an_independent_deck_and_excludes_future_thorns() {
    let r = Rules::default();
    let a = World::new(r.clone(), 88, 0);
    let b = World::new(Rules { eggs: false, ..r }, 88, 0);
    assert_eq!(a.tiles, b.tiles);
    assert_eq!(a.hidden, b.hidden);
    let mut w = board();
    w.tiles.fill(Tile::Box);
    // Two isolated pockets force the Manhattan fallback. Exclude a thorn,
    // an item, a grounded charge and a landing site at equal distance.
    for p in [[0, 0], [12, 10], [5, 6], [6, 5], [4, 7], [3, 8], [2, 9]] {
        let i = w.index(p);
        w.tiles[i] = Tile::Floor;
    }
    w.growth = vec![(2399, [5, 6])];
    w.items.push(([6, 5], Kind::Fire));
    spawn(&mut w, [4, 7], 2500, true);
    advance(&mut w, 2219);
    spawn(&mut w, [2, 7], 90, true);
    w.bombs.last_mut().unwrap().motion = Motion::Air {
        dir: Down,
        land: [2, 9],
        left: 24,
        total: 24,
    };
    w.step(&[]);
    assert_eq!(w.eggs[0].at, [3, 8]);
}

#[test]
fn sorting_lane_interception_changes_touchdown() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../config/maps/post_office.toml");
    if !path.exists() {
        return;
    }
    let mut r = Rules::default();
    r.apply_map(
        "post_office",
        false,
        &std::fs::read_to_string(path).unwrap(),
    )
    .unwrap();
    for intercept in [false, true] {
        let mut w = World::new(r.clone(), 42, 0);
        let mut events = vec![];
        for t in 0..180 {
            let a = match t {
                8 => press(Down),
                9..96 => go(Down),
                104..112 => go(Up),
                124 | 136 => press(Right),
                112..148 => go(Right),
                _ => Action::default(),
            };
            if intercept && t == 150 {
                move_to(&mut w, 1, [2, 0]);
            }
            let b = if intercept && t == 150 {
                go(Down)
            } else {
                go(Stay)
            };
            w.step(&[a, b]);
            events.extend(w.events.iter().cloned());
        }
        assert_eq!(w.players[0].bombs, 2);
        assert_eq!(
            events
                .iter()
                .filter(|e| e.kind == EventKind::Throw && e.quick == Some(true))
                .count(),
            2
        );
        assert_eq!(
            events.iter().any(|e| e.kind == EventKind::Bounce),
            !intercept
        );
        let last = events
            .iter()
            .rev()
            .find(|e| e.kind == EventKind::Land)
            .unwrap();
        assert_eq!([last.x, last.y], if intercept { [2, 1] } else { [4, 1] });
    }
}
fn board_rules(id: &str, wide: bool) -> Option<Rules> {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../config/maps/{id}.toml"));
    if !path.exists() {
        return None;
    }
    let mut r = Rules::default();
    r.apply_map(id, wide, &std::fs::read_to_string(path).unwrap())
        .unwrap();
    Some(r)
}

#[test]
fn all_four_type_tracks_start_full_and_clear_to_straight_floor() {
    let Some(r) = board_rules("letterpress", false) else {
        return;
    };
    let tracks = r.map.features.letterpress.unwrap();
    let mut world = World::new(r.clone(), 42, 0);
    let mut count = 0;
    for x in 0..r.width {
        for y in 0..r.height {
            let p = [x, y];
            if tracks.contains(p) {
                assert_eq!(world.tile(p), Tile::Box);
                assert!(world.features.occupies(p));
                let k = world.index(p);
                world.tiles[k] = Tile::Floor;
                count += 1;
            }
        }
    }
    assert_eq!(count, 44);
    for y in tracks.rows {
        spawn(&mut world, [0, y], 120, false);
        world.bombs.last_mut().unwrap().motion = Motion::Slide(Right);
    }
    advance(&mut world, 100);
    for (b, y) in world.bombs.iter().zip(tracks.rows) {
        assert_eq!(world.at(b.pos), [r.width - 1, y]);
        assert_eq!(b.motion, Motion::Rest);
    }
    let mut invalid = r.clone();
    invalid.map.layout[3].replace_range(0..1, "#");
    invalid.map.layout[7].replace_range(12..13, "#");
    assert!(invalid.validate().is_err());
}

#[test]
fn one_rooftop_has_two_proportional_layouts_and_open_throwing_entrances() {
    for (wide, width, boxes, items) in [(false, 11, 44, 16), (true, 17, 68, 24)] {
        let Some(mut r) = board_rules("rooftops", wide) else {
            return;
        };
        assert_eq!(r.map_id(), "rooftops");
        assert_eq!(r.map.theme, "rooftops");
        assert_eq!(r.wide(), wide);
        assert_eq!([r.width, r.height], [width, 9]);
        assert_eq!(r.spawns, [[0, 0], [width - 1, 8]]);
        assert_eq!(r.map.open_rows().collect::<Vec<_>>(), [2, 6]);
        r.shrink = true;
        for seed in 1..=32 {
            let w = World::new(r.clone(), seed, seed as usize % 2);
            assert_eq!(
                w.tiles
                    .iter()
                    .filter(|&&t| matches!(t, Tile::Egg | Tile::Box))
                    .count(),
                boxes
            );
            assert_eq!(w.hidden.iter().flatten().count(), items);
            assert_eq!(boxes * 9, w.tiles.len() * 4);
            if !wide {
                for p in [[2, 0], [width - 3, 8]] {
                    assert_eq!(w.tile(p), Tile::Egg);
                    assert_eq!(w.hidden[(p[1] * width + p[0]) as usize], Some(Kind::Bomb));
                }
            }
            assert!(w.tiles.iter().eq(w.tiles.iter().rev()));
            assert!(w.growth.iter().all(|&(_, p)| w.tile(p) != Tile::Pillar));
            for y in r.map.open_rows() {
                assert!((0..width).all(|x| w.tile([x, y]) == Tile::Floor));
                for x in [1, width - 2] {
                    assert_eq!(w.tile([x, 4]), Tile::Floor);
                    assert_eq!(w.tile([x, (4 + y) / 2]), Tile::Pillar);
                }
            }
        }
        for (x, dir, to) in [(1, Up, 2), (width - 2, Down, 6)] {
            let mut w = World::new(r.clone(), 42, 0);
            move_to(&mut w, 0, [x, 4]);
            w.step(&[go(dir)]);
            w.step(&[press(dir)]);
            assert!(kinds(&w).contains(&EventKind::Throw));
            advance(&mut w, r.throw);
            assert_eq!(w.bombs[0].pos, w.middle([x, to]));
        }
    }
}

#[test]
fn a_single_rooftop_kick_can_reach_the_other_eave_without_changing_its_fuse() {
    for wide in [false, true] {
        let Some(r) = board_rules("rooftops", wide) else {
            return;
        };
        for (dir, y) in [(Right, 2), (Left, 6)] {
            let mut w = World::new(r.clone(), 42, 0);
            let x = if dir == Right { 0 } else { r.width - 1 };
            move_to(&mut w, 0, [x, y]);
            spawn(&mut w, dir.offset([x, y], 1), 120, false);
            w.step(&[go(dir)]);
            assert!(kinds(&w).contains(&EventKind::Kick));
            advance(&mut w, 110);
            assert_eq!(w.bombs[0].pos, w.middle([r.width - 1 - x, y]));
            assert_eq!(w.bombs[0].motion, Motion::Rest);
            assert_eq!(w.bombs[0].fuse, 9);
        }
    }
}

#[test]
fn kite_lines_center_a_slide_from_either_side_and_reject_a_second_push() {
    let Some(r) = board_rules("kite_hill", false) else {
        return;
    };
    for (start, dir, end) in [
        ([1, 2], Right, [3, 2]),
        ([6, 2], Left, [4, 2]),
        ([6, 8], Right, [8, 8]),
        ([11, 8], Left, [9, 8]),
    ] {
        let mut w = World::new(r.clone(), 11, 0);
        w.tiles.fill(Tile::Floor);
        w.hidden.fill(None);
        move_to(&mut w, 0, dir.opposite().offset(start, 1));
        spawn(&mut w, start, 120, false);
        w.step(&[go(dir)]);
        assert!(kinds(&w).contains(&EventKind::Kick));
        let mut snags = 0;
        for _ in 0..24 {
            w.step(&[]);
            let p = w.at(w.bombs[0].pos);
            assert!(!w.features.line(p, dir.opposite()));
            for event in &w.events {
                if event.feature.as_deref() == Some("snag") {
                    assert_eq!(event.kind, EventKind::Feature);
                    assert_eq!(event.dir, Some(dir));
                    assert_eq!(event.id, Some(w.bombs[0].id));
                    assert_eq!([event.px, event.py], w.middle(end));
                    assert!(kinds(&w).contains(&EventKind::Stop));
                    snags += 1;
                }
            }
        }
        assert_eq!(snags, 1);
        assert_eq!(w.bombs[0].motion, Motion::Rest);
        assert_eq!(w.bombs[0].pos, w.middle(end));
        move_to(&mut w, 0, dir.opposite().offset(end, 1));
        for _ in 0..4 {
            w.step(&[go(dir)]);
            assert!(!kinds(&w).contains(&EventKind::Kick));
            assert_eq!(w.bombs[0].pos, w.middle(end));
        }
        move_to(&mut w, 0, dir.offset(end, 1));
        w.step(&[go(dir.opposite())]);
        assert!(kinds(&w).contains(&EventKind::Kick));
        assert_eq!(w.bombs[0].motion, Motion::Slide(dir.opposite()));
    }
}

#[test]
fn strings_allow_people_fire_throws_and_bounces_to_cross() {
    let Some(r) = board_rules("kite_hill", false) else {
        return;
    };
    let empty = || {
        let mut w = World::new(r.clone(), 12, 0);
        for t in &mut w.tiles {
            if *t != Tile::Pillar {
                *t = Tile::Floor;
            }
        }
        w.hidden.fill(None);
        w
    };
    let mut w = empty();
    move_to(&mut w, 0, [3, 2]);
    for _ in 0..16 {
        w.step(&[go(Right)]);
    }
    assert_eq!(w.at(w.players[0].pos), [4, 2]);
    let mut w = empty();
    spawn(&mut w, [3, 2], 2, false);
    assert_eq!(w.forecast()[w.index([5, 2])], Some(2));
    advance(&mut w, 2);
    assert!(w.flames.iter().any(|f| f.at == [5, 2]));
    for bounce in [false, true] {
        let mut w = empty();
        move_to(&mut w, 0, [2, 5]);
        w.step(&[go(Right)]);
        w.step(&[press(Right)]);
        assert!(kinds(&w).contains(&EventKind::Throw));
        if bounce {
            spawn(&mut w, [4, 5], 120, false);
        }
        advance(&mut w, r.throw + r.bounce);
        assert_eq!(
            w.bombs[0].pos,
            w.middle(if bounce { [6, 5] } else { [4, 5] })
        );
        assert_eq!(w.bombs[0].motion, Motion::Rest);
    }
    let mut invalid = r.clone();
    invalid.map.features.lines.pop();
    assert!(invalid.validate().is_err());
}

#[test]
fn dockyard_keeps_both_routes_and_their_refuges_clear_of_boxes_and_fire() {
    let Some(mut r) = board_rules("dockyard", false) else {
        return;
    };
    r.shrink = true;
    for seed in 1..=32 {
        let mut w = World::new(r.clone(), seed, 0);
        for x in [2, 10] {
            for y in 0..11 {
                assert_eq!(w.tile([x, y]), Tile::Floor)
            }
        }
        for &(y, refuge) in &[(0, 1), (10, 9)] {
            for x in 2..=10 {
                assert_eq!(w.tile([x, y]), Tile::Floor)
            }
            for x in [4, 8] {
                assert_eq!(w.tile([x, refuge]), Tile::Floor)
            }
        }
        for (i, t) in w.tiles.iter().enumerate() {
            if *t == Tile::Wall {
                assert!(w.hidden[i].is_none());
                assert!(w.growth.iter().all(|&(_, p)| w.index(p) != i));
            }
        }
        assert_eq!(w.tiles.iter().filter(|&&t| t == Tile::Wall).count(), 38);
        move_to(&mut w, 0, [4, 1]);
        move_to(&mut w, 1, [8, 9]);
        for y in [0, 10] {
            spawn(&mut w, [6, y], 1, false);
            w.bombs.last_mut().unwrap().fire = 8;
        }
        w.step(&[]);
        assert!(w.players.iter().all(|p| p.alive));
        for y in [0, 10] {
            assert!(w.flames.iter().any(|f| f.at == [4, y]));
            assert!(w.flames.iter().any(|f| f.at == [8, y]));
        }
        assert!(w.flames.iter().all(|f| w.tile(f.at) != Tile::Wall));
    }
}

#[test]
fn water_stops_slides_walks_and_arms_and_never_accepts_a_throw() {
    let Some(r) = board_rules("dockyard", false) else {
        return;
    };
    let empty = || {
        let mut w = World::new(r.clone(), 17, 0);
        for tile in &mut w.tiles {
            if matches!(tile, Tile::Box | Tile::Egg) {
                *tile = Tile::Floor;
            }
        }
        w.hidden.fill(None);
        w
    };
    let mut w = empty();
    move_to(&mut w, 0, [2, 2]);
    for _ in 0..28 {
        w.step(&[go(Right)])
    }
    assert_eq!(w.players[0].pos, w.middle([2, 2]));
    assert_eq!(w.players[0].pushing, None);
    let mut w = empty();
    move_to(&mut w, 0, [0, 2]);
    spawn(&mut w, [1, 2], 100, true);
    w.step(&[go(Right)]);
    advance(&mut w, 15);
    assert_eq!(w.bombs[0].pos, w.middle([2, 2]));
    assert_eq!(w.bombs[0].motion, Motion::Rest);
    assert_eq!(w.forecast()[w.index([3, 2])], None);
    advance(&mut w, 84);
    assert!(w.flames.iter().any(|f| f.at == [2, 2]));
    assert!(w.flames.iter().all(|f| f.at != [3, 2]));
    for (p, d, valid) in [([4, 5], Up, false), ([3, 4], Right, true)] {
        let mut w = empty();
        move_to(&mut w, 0, p);
        w.step(&[go(d)]);
        assert_eq!(w.players[0].pushing, Some(d));
        w.step(&[press(d)]);
        assert_eq!(kinds(&w).contains(&EventKind::Throw), valid);
        assert_eq!(w.bomb_at(p).is_some(), !valid);
        if valid {
            advance(&mut w, 24);
            assert!(w.bomb_at([5, 4]).is_some());
        }
    }
}

#[test]
fn a_bay_cannot_isolate_a_landing_even_after_all_boxes_break() {
    assert!(water::check_shores(5, 3, b"..~....~....~..").is_err());
    assert!(water::check_shores(5, 3, b"..~....+....~..").is_ok());
}

#[test]
fn hinged_fire_stops_are_symmetric_and_only_switch_after_the_last_flame() {
    let Some(r) = board_rules("shadow_theatre", false) else {
        return;
    };
    let hot = r.flame;
    let mut w = World::new(r, 2026, 0);
    for p in [[2, 0], [1, 0], [2, 1]] {
        assert!(w.features.occupies(p));
        assert_eq!(w.tile(p), Tile::Floor);
    }
    w.step(&[press(Stay), press(Stay)]);
    let fuse = w.bombs[0].fuse;
    advance(&mut w, fuse);
    assert!(
        w.flames
            .iter()
            .all(|f| f.quick && !matches!(f.at, [2, 0] | [10, 10]))
    );
    assert_eq!(
        w.events
            .iter()
            .filter(|e| e.feature.as_deref() == Some("screen"))
            .count(),
        2
    );
    assert_eq!(w.features.screens[0].left, hot - 1);
    advance(&mut w, hot - 2);
    assert_eq!(w.features.screens[0].dir, Left);
    // Touch from both sides on the previous flame's very last tick.
    spawn(&mut w, [2, 0], 1, true);
    spawn(&mut w, [1, 0], 1, true);
    w.step(&[]);
    assert_eq!(w.features.screens[0].left, hot - 1);
    assert_eq!(w.features.screens[0].dir, Left);
    assert_eq!(
        w.events
            .iter()
            .filter(|e| e.feature.as_deref() == Some("pivot"))
            .count(),
        1
    );
    assert_eq!(w.features.screens[4].dir, Up);
    advance(&mut w, hot - 1);
    assert_eq!(
        w.events
            .iter()
            .filter(|e| e.feature.as_deref() == Some("pivot"))
            .count(),
        1
    );
    assert_eq!(w.features.screens[0].dir, Down);
    assert!(w.flames.is_empty());
    // The opposite face of the new position now protects the diagonal cell.
    spawn(&mut w, [2, 1], 1, false);
    spawn(&mut w, [2, 0], 100, false);
    assert_eq!(w.forecast()[w.index([2, 0])], Some(100));
    w.step(&[]);
    assert!(w.flames.iter().all(|f| f.at != [2, 0]));
    advance(&mut w, hot - 1);
    assert_eq!(w.features.screens[0].dir, Left);
    assert_eq!(w.rules.map.features.screens[0].left, 0);
}

#[test]
fn hinge_is_no_obstacle_to_a_person_or_charge() {
    let Some(r) = board_rules("shadow_theatre", false) else {
        return;
    };
    let mut w = World::new(r, 39, 0);
    move_to(&mut w, 0, [1, 0]);
    for _ in 0..15 {
        w.step(&[go(Right)])
    }
    assert_eq!(w.at(w.players[0].pos), [2, 0]);
    move_to(&mut w, 0, [0, 0]);
    spawn(&mut w, [1, 0], 100, true);
    w.step(&[go(Right)]);
    advance(&mut w, 6);
    assert_eq!(w.at(w.bombs[0].pos), [2, 0]);
    w.bombs.clear();
    move_to(&mut w, 0, [0, 1]);
    w.step(&[go(Right)]);
    w.step(&[press(Right)]);
    assert!(kinds(&w).contains(&EventKind::Throw));
    advance(&mut w, 24);
    assert_eq!(w.at(w.bombs[0].pos), [2, 1]);
    assert_eq!(w.bombs[0].motion, Motion::Rest);
}

#[test]
fn both_stops_need_a_free_cell_and_an_inward_normal() {
    let Some(r) = board_rules("shadow_theatre", false) else {
        return;
    };
    let mut duplicate = r.clone();
    duplicate
        .map
        .features
        .screens
        .extend_from_slice(&r.map.features.screens);
    assert!(duplicate.validate().is_err());
    for d in [Right, Up, Stay] {
        let mut bad = r.clone();
        bad.map.features.screens[0].dir = d;
        bad.map.features.screens[4].dir = d.opposite();
        assert!(bad.validate().is_err());
    }
    let mut occupied = r;
    occupied.map.layout[1].replace_range(2..3, ".");
    occupied.map.layout[9].replace_range(10..11, ".");
    assert!(occupied.validate().is_err());
}

#[test]
fn curtains_cut_only_the_crossing_arm_and_prevent_chains_in_either_direction() {
    let Some(r) = board_rules("bathhouse", false) else {
        return;
    };
    for (from, to, dir) in [([2, 2], [3, 2], Right), ([3, 2], [2, 2], Left)] {
        for quick in [false, true] {
            let mut w = World::new(r.clone(), 17, 0);
            w.tiles.fill(Tile::Floor);
            spawn(&mut w, from, 1, quick);
            spawn(&mut w, to, 100, false);
            let future = w.forecast();
            assert_eq!(future[w.index(to)], Some(100));
            w.step(&[]);
            assert_eq!(w.bombs[0].fuse, 99);
            assert!(!w.flames.iter().any(|f| f.at == to));
            assert!(w.flames.iter().any(|f| f.at == Down.offset(from, 2)));
            let event = w
                .events
                .iter()
                .find(|e| e.kind == EventKind::Feature)
                .unwrap();
            assert_eq!(
                ([event.x, event.y], event.dir, event.quick),
                (from, Some(dir), Some(quick))
            );
            assert_eq!(event.feature.as_deref(), Some("steam"));
        }
    }
}

#[test]
fn curtains_pass_walks_kicks_and_a_bouncing_throw() {
    let Some(r) = board_rules("bathhouse", false) else {
        return;
    };
    let mut w = World::new(r, 27, 0);
    for t in &mut w.tiles {
        if *t != Tile::Pillar {
            *t = Tile::Floor;
        }
    }
    w.hidden.fill(None);
    move_to(&mut w, 0, [2, 0]);
    for _ in 0..15 {
        w.step(&[go(Right)])
    }
    assert_eq!(w.at(w.players[0].pos), [3, 0]);
    move_to(&mut w, 0, [1, 0]);
    spawn(&mut w, [2, 0], 100, true);
    w.step(&[go(Right)]);
    advance(&mut w, 6);
    assert_eq!(w.at(w.bombs[0].pos), [3, 0]);
    w.bombs.clear();
    move_to(&mut w, 0, [0, 1]);
    w.players[0].bombs = 2;
    spawn(&mut w, [2, 1], 120, false);
    w.step(&[go(Right)]);
    w.step(&[press(Right)]);
    assert!(kinds(&w).contains(&EventKind::Throw));
    advance(&mut w, 41);
    assert_eq!(w.at(w.bombs[1].pos), [4, 1]);
    assert_eq!(w.bombs[1].motion, Motion::Rest);
}

#[test]
fn the_marked_mouths_turn_both_ways_and_keep_the_leftover_distance() {
    let corner = [2, 2];
    for (from, to) in [(Right, Down), (Up, Left), (Left, Left), (Down, Down)] {
        let mut w = board();
        w.features.grooves.push(Groove {
            at: corner,
            ends: [Left, Down],
        });
        spawn(&mut w, from.opposite().offset(corner, 1), 60, true);
        w.bombs[0].motion = Motion::Slide(from);
        advance(&mut w, 7);
        assert_eq!(w.bombs[0].motion, Motion::Slide(to));
        assert_eq!(w.bombs[0].pos, to.offset(w.middle(corner), 32));
        assert_eq!(
            w.events
                .iter()
                .any(|e| e.feature.as_deref() == Some("bend")),
            from != to
        );
    }
}

#[test]
fn a_blocked_mouth_stops_at_center_and_resumes_on_a_later_kick() {
    let mut w = board();
    w.features.grooves.push(Groove {
        at: [2, 2],
        ends: [Left, Down],
    });
    move_to(&mut w, 0, [0, 2]);
    spawn(&mut w, [1, 2], 150, false);
    w.step(&[go(Right)]);
    advance(&mut w, 5);
    move_to(&mut w, 1, [2, 3]);
    w.step(&[]);
    assert_eq!(w.bombs[0].motion, Motion::Rest);
    assert_eq!(w.bombs[0].pos, w.middle([2, 2]));
    move_to(&mut w, 0, [1, 2]);
    w.step(&[go(Right)]);
    assert_eq!(w.bombs[0].motion, Motion::Rest);
    move_to(&mut w, 1, [4, 4]);
    w.step(&[go(Right)]);
    assert_eq!(w.bombs[0].motion, Motion::Slide(Down));
    assert_eq!(kinds(&w), [EventKind::Kick, EventKind::Feature]);
}

#[test]
fn cue_hall_opens_with_two_banks_or_a_stationary_throw() {
    let Some(r) = board_rules("cue_hall", false) else {
        return;
    };
    let mut w = World::new(r.clone(), 73, 0);
    move_to(&mut w, 0, [2, 0]);
    w.step(&[go(Down)]);
    w.step(&[press(Down)]);
    advance(&mut w, r.throw - 1);
    assert_eq!(w.bombs[0].motion, Motion::Rest);
    assert_eq!(w.bombs[0].pos, w.middle([2, 2]));
    let mut w = World::new(r, 73, 0);
    let mut turns = vec![];
    for t in 0..108 {
        let a = match t {
            8..36 => go(Down),
            36..48 => go(Right),
            48 => press(Left),
            49..56 => go(Left),
            56..72 => go(Right),
            _ => go(Stay),
        };
        w.step(&[a]);
        turns.extend(
            w.events
                .iter()
                .filter(|e| e.feature.as_deref() == Some("bend"))
                .map(|e| ([e.x, e.y], e.dir)),
        );
    }
    assert_eq!(turns, [([2, 2], Some(Down)), ([2, 6], Some(Right))]);
    assert_eq!(w.tile([4, 6]), Tile::Burning);
}

#[test]
fn grooves_reject_a_loop_even_when_boxes_would_block_it() {
    let mut f = Features::default();
    for (at, ends) in [
        ([2, 2], [Right, Down]),
        ([10, 2], [Left, Down]),
        ([2, 8], [Right, Up]),
        ([10, 8], [Left, Up]),
    ] {
        f.grooves.push(Groove { at, ends });
    }
    let mut cells = [b'_'; 143];
    cells[2 * 13 + 6] = b'+';
    assert!(
        f.validate_grooves(13, 11, &cells)
            .unwrap_err()
            .contains("loops")
    );
    cells[2 * 13 + 6] = b'#';
    assert!(f.validate_grooves(13, 11, &cells).is_ok());
}
const SPEEDS: [i32; 4] = [80, 96, 112, 128];
fn move_to(w: &mut World, i: usize, at: Point) {
    w.players[i].pos = w.middle(at)
}

#[test]
fn symmetric_board_independent_loot_and_rotation() {
    let w = World::new(Rules::default(), 7, 0);
    assert_eq!(w.tiles.iter().filter(|t| **t == Tile::Pillar).count(), 30);
    assert_eq!(w.tiles.iter().filter(|t| **t == Tile::Egg).count(), 5);
    assert_eq!(w.tiles.iter().filter(|t| **t == Tile::Box).count(), 76);
    assert!(w.tiles.iter().eq(w.tiles.iter().rev()));
    assert!(!w.hidden.iter().eq(w.hidden.iter().rev()));
    for side in [&w.hidden[..71], &w.hidden[72..]] {
        for (&k, &n) in w.rules.drops.iter().zip(&w.rules.per_half) {
            assert_eq!(side.iter().filter(|v| **v == Some(k)).count(), n);
        }
    }
    assert_eq!(
        w.players[0].pos,
        World::new(w.rules.clone(), 7, 1).players[1].pos
    );
    assert!(
        w.tiles
            .iter()
            .zip(&w.hidden)
            .all(|(&t, v)| t != Tile::Egg || v.is_some())
    );
}

#[test]
fn integer_distance_and_repeatable_ticks() {
    let mut w = board();
    let mut v = w.clone();
    for _ in 0..15 {
        w.step(&[go(Right)]);
        v.step(&[go(Right)])
    }
    assert_eq!(w.players[0].pos, [1800, 600]);
    assert_eq!(v.players[0].pos, w.players[0].pos);
    assert_eq!(w.rules.unit * 4, w.rules.speed * w.rules.tick_rate as i32);
    assert_eq!(w.rules.tick_rate, 60);
}

#[test]
fn early_turn_and_late_turn_stay_on_track() {
    for x in [2300, 2460, 2940, 3160, 3500] {
        let mut w = board();
        w.players[0].pos = [x, 3000];
        w.players[0].coast = 1;
        for _ in 0..21 {
            w.step(&[go(Up)])
        }
        assert_eq!(w.players[0].pos[0], 3000);
        assert!(w.players[0].pos[1] < 2000);
        assert_eq!(w.players[0].pushing, None);
    }
}
#[test]
fn turn_threshold_fallback_and_diagonal_speed() {
    let mut w = board();
    w.players[0].pos = [2220, 3000];
    w.step(&[go(Up)]);
    assert_eq!(w.players[0].pos, [2300, 3000]);
    w.players[0].pos = [1800, 3000];
    w.step(&[Action {
        alt: Some(Left),
        ..go(Up)
    }]);
    assert_eq!(w.players[0].pos, [1720, 3000]);
    w.players[0].pos = [2650, 3000];
    w.step(&[go(Up)]);
    let [x, y] = w.players[0].pos;
    assert!(x > 2650 && y < 3000);
    assert!((78..=80).contains(&((x - 2650).pow(2) + (y - 3000).pow(2)).isqrt()));
}
#[test]
fn simultaneous_press_cancel_buffer_and_exit() {
    let mut w = board();
    move_to(&mut w, 1, [0, 0]);
    w.step(&[press(Stay), press(Stay)]);
    assert!(w.bombs.is_empty());
    move_to(&mut w, 1, [12, 10]);
    w.players[0].bombs = 2;
    w.step(&[press(Right)]);
    for _ in 0..5 {
        w.step(&[go(Right)])
    }
    w.step(&[press(Right)]);
    for _ in 0..5 {
        w.step(&[go(Right)])
    }
    assert_eq!(w.bombs.len(), 2);
    for _ in 0..20 {
        w.step(&[go(Left)])
    }
    assert_eq!(w.at(w.players[0].pos), [1, 0]);
}
#[test]
fn first_four_are_harmless_but_still_break_boxes() {
    let mut w = board();
    for i in 0..4 {
        w.tiles[1] = Tile::Box;
        w.step(&[press(Stay)]);
        assert_eq!(w.players[0].quick_left, 3 - i);
        advance(&mut w, 59);
        assert_eq!(w.tile([1, 0]), Tile::Burning);
        assert!(w.players[0].alive);
        advance(&mut w, 17);
    }
    w.step(&[press(Stay)]);
    assert!(!w.bombs[0].quick);
    advance(&mut w, 149);
    assert!(!w.players[0].alive && w.players[0].self_kill);
}
#[test]
fn chain_three_ticks_and_mixed_fire_is_lethal() {
    let mut w = board();
    spawn(&mut w, [0, 0], 1, true);
    spawn(&mut w, [2, 0], 99, false);
    spawn(&mut w, [4, 0], 99, true);
    w.step(&[]);
    assert_eq!(w.bombs[0].fuse, 3);
    assert!(w.players[0].alive);
    advance(&mut w, 2);
    assert_eq!(w.bombs.len(), 2);
    w.step(&[]);
    assert!(!w.players[0].alive);
    assert_eq!(w.bombs[0].fuse, 3);
    advance(&mut w, 3);
    assert!(w.bombs.is_empty());
    assert!(w.events.iter().any(|e| e.kind == EventKind::Explode));
}
#[test]
fn simultaneous_rays_stop_at_same_item_and_reveal_after_cooling() {
    let mut w = board();
    w.items.push(([2, 2], Kind::Fire));
    spawn(&mut w, [1, 2], 1, true);
    spawn(&mut w, [2, 1], 1, true);
    w.tiles[26] = Tile::Egg;
    w.hidden[26] = Some(Kind::Speed);
    w.step(&[]);
    assert!(!w.flames.iter().any(|f| f.at == [3, 2] || f.at == [2, 3]));
    assert!(w.items.is_empty());
    advance(&mut w, 16);
    assert_eq!(w.tile([0, 2]), Tile::Burning);
    advance(&mut w, 1);
    assert_eq!(w.items, vec![([0, 2], Kind::Speed)]);
}
#[test]
fn kick_slide_stop_reverse_and_ignite() {
    let mut w = board();
    spawn(&mut w, [1, 0], 100, true);
    move_to(&mut w, 1, [4, 0]);
    w.items.push(([2, 0], Kind::Speed));
    w.step(&[go(Right)]);
    assert_eq!(w.bombs[0].pos, [1976, 600]);
    advance(&mut w, 14);
    assert_eq!(w.bombs[0].pos, [4200, 600]);
    assert_eq!(w.bombs[0].motion, Motion::Rest);
    assert_eq!(w.items.len(), 1);
    ignite(&mut w, [2, 0], true);
    for _ in 0..4 {
        w.step(&[go(Stay), go(Left)])
    }
    assert!(w.bombs.is_empty());
    assert!(w.items.is_empty());
}
#[test]
fn obstructed_and_competing_kicks() {
    let mut w = board();
    spawn(&mut w, [2, 2], 99, false);
    move_to(&mut w, 0, [1, 2]);
    move_to(&mut w, 1, [2, 1]);
    w.step(&[go(Right), go(Down)]);
    assert_eq!(w.bombs[0].motion, Motion::Rest);
    w.tiles[29] = Tile::Box;
    w.step(&[go(Right)]);
    assert_eq!(w.bombs[0].motion, Motion::Rest);
}

#[test]
fn throw_queued_while_aligning_bounce_and_expired_fuse() {
    let mut w = board();
    w.players[0].pos = [2000, 600];
    w.players[0].bombs = 2;
    w.rules.quick_fuse = 5;
    spawn(&mut w, [1, 2], 99, false);
    w.step(&[go(Down)]);
    w.step(&[press(Down)]);
    w.step(&[go(Down)]);
    assert_eq!(w.players[0].pushing, Some(Down));
    w.step(&[go(Down)]);
    assert!(matches!(w.bombs[1].motion, Motion::Air { left: 23, .. }));
    advance(&mut w, 23);
    assert!(matches!(
        w.bombs[1].motion,
        Motion::Air {
            left: 18,
            land: [1, 4],
            ..
        }
    ));
    advance(&mut w, 18);
    assert!(w.flames.iter().any(|f| f.at == [1, 4]));
}
#[test]
fn blocked_bounce_falls_back_and_running_press_is_drop() {
    let mut w = board();
    move_to(&mut w, 0, [1, 0]);
    w.players[0].bombs = 2;
    spawn(&mut w, [1, 2], 99, false);
    w.tiles[53] = Tile::Box;
    w.step(&[go(Down)]);
    w.step(&[press(Down)]);
    assert!(w.bomb_at([1, 0]).is_some());
    let mut w = board();
    w.players[0].pos = [2340, 600];
    w.players[0].coast = 1;
    w.step(&[press(Down)]);
    assert_eq!(w.bombs[0].motion, Motion::Rest);
}
#[test]
fn simultaneous_landings_both_bounce() {
    let mut w = board();
    move_to(&mut w, 0, [1, 0]);
    move_to(&mut w, 1, [1, 4]);
    w.step(&[go(Down), go(Up)]);
    w.step(&[press(Down), press(Up)]);
    advance(&mut w, 23);
    assert!(
        w.bombs
            .iter()
            .all(|b| matches!(b.motion, Motion::Air { left: 18, .. }))
    );
    assert_eq!(w.bombs.len(), 2);
}
#[test]
fn simultaneous_pickup_including_cap() {
    let mut w = board();
    w.players[0].speed = 128;
    move_to(&mut w, 1, [0, 0]);
    w.items.push(([0, 0], Kind::Speed));
    w.step(&[]);
    assert_eq!((w.players[0].speed, w.players[1].speed), (128, 96));
    assert!(w.items.is_empty());
}
#[test]
fn simultaneous_death_settles_as_draw() {
    let mut w = board();
    move_to(&mut w, 1, [2, 0]);
    spawn(&mut w, [1, 0], 1, false);
    spawn(&mut w, [6, 0], 50, false);
    w.step(&[]);
    assert!(w.players.iter().all(|p| !p.alive));
    assert!(w.bombs.is_empty());
    advance(&mut w, 29);
    assert!(w.result.is_none());
    w.step(&[]);
    assert_eq!(w.result.unwrap().winner, None);
}
#[test]
fn delayed_chain_can_erase_win() {
    let mut w = board();
    move_to(&mut w, 1, [4, 0]);
    spawn(&mut w, [0, 0], 1, false);
    spawn(&mut w, [2, 0], 60, false);
    w.step(&[]);
    assert!(w.players[1].alive);
    advance(&mut w, 30);
    assert_eq!(w.result.unwrap().reason, "draw");
}
#[test]
fn warning_growth_before_input_and_safe_center() {
    let mut w = World::new(
        Rules {
            shrink: true,
            ..Rules::default()
        },
        9,
        0,
    );
    w.tick = 7140;
    assert_eq!(
        w.warnings().collect::<Vec<_>>(),
        vec![([0, 0], 60), ([12, 10], 60)]
    );
    w.tick = 7200;
    w.step(&[press(Right)]);
    assert_eq!(w.tile([0, 0]), Tile::Thorn);
    assert!(w.bombs.is_empty());
    assert!(
        w.growth
            .iter()
            .all(|&(_, [x, y])| !(4..=8).contains(&x) || !(4..=6).contains(&y))
    );
}
#[test]
fn place_before_movement_then_pickup_before_blast() {
    let mut w = board();
    w.players[0].pos = [1190, 600];
    w.items.push(([1, 0], Kind::Fire));
    w.rules.quick_fuse = 1;
    w.step(&[press(Right)]);
    assert_eq!(w.players[0].fire, 3);
    assert!(w.flames.iter().any(|f| f.at == [0, 0]));
    assert!(!w.flames.iter().any(|f| f.at == [3, 0]));
}

#[test]
fn refused_throw_does_not_spoil_later_turns() {
    for speed in SPEEDS {
        let mut w = board();
        move_to(&mut w, 0, [1, 0]);
        w.players[0].speed = speed;
        w.step(&[go(Down)]);
        assert_eq!(w.players[0].pushing, Some(Down));
        // The only charge is in the air, so the second press expires.
        w.step(&[press(Down)]);
        assert!(!w.bombs[0].grounded());
        w.step(&[press(Down)]);
        for _ in 0..10 {
            w.step(&[go(Down)])
        }
        assert_eq!(w.players[0].held_throw, None);
        for _ in 0..30 {
            w.step(&[both(Down, Right)])
        }
        assert_eq!(w.at(w.players[0].pos)[0], 2);
        assert!(w.players[0].pos[1] > 1200, "speed {speed}");
    }
}
#[test]
fn leaving_the_pillar_cancels_a_pending_throw() {
    for speed in SPEEDS {
        for delay in 1..=6 {
            let mut w = board();
            move_to(&mut w, 0, [1, 0]);
            w.players[0].speed = speed;
            spawn(&mut w, [12, 0], 999, true);
            w.step(&[go(Down)]);
            // Capacity is used up. It becomes free again while running away.
            w.step(&[press(Down)]);
            for _ in 0..delay {
                w.step(&[go(Right)])
            }
            w.bombs.clear();
            for _ in 0..30 {
                w.step(&[go(Right)]);
                assert!(!kinds(&w).contains(&EventKind::Throw));
            }
        }
    }
}
#[test]
fn running_turns_never_throw() {
    // Any phase, any speed, any moment of the press.
    for speed in SPEEDS {
        for start in (0..2400).step_by(40) {
            for when in 0..12 {
                let mut w = board();
                w.players[0].speed = speed;
                w.players[0].bombs = 6;
                w.players[0].pos = [3000 + start, 3000];
                for _ in 0..3 {
                    w.step(&[go(Right)])
                }
                for t in 0..25 {
                    let mut a = both(Up, Right);
                    a.bomb = t == when;
                    w.step(&[a]);
                    assert!(!kinds(&w).contains(&EventKind::Throw));
                }
            }
        }
    }
}
#[test]
fn kick_travels_equally_in_all_directions() {
    for fuse in 1..60 {
        let mut reach = vec![];
        for (d, from) in [
            (Right, [2, 4]),
            (Left, [10, 4]),
            (Down, [6, 0]),
            (Up, [6, 10]),
        ] {
            let mut w = board();
            move_to(&mut w, 1, [0, 10]);
            spawn(&mut w, d.offset(from, 1), fuse, true);
            move_to(&mut w, 0, from);
            let start = w.at(w.bombs[0].pos);
            w.step(&[go(d)]);
            let mut last = w.bombs.first().map_or(start, |b| w.at(b.pos));
            while !w.bombs.is_empty() {
                last = w.at(w.bombs[0].pos);
                w.step(&[]);
            }
            let e = w.events.iter().find(|e| e.kind == EventKind::Explode);
            last = e.map_or(last, |e| [e.x, e.y]);
            reach.push((last[0] - start[0]).abs() + (last[1] - start[1]).abs());
        }
        assert_eq!(reach[0], reach[1], "fuse {fuse}");
        assert_eq!(reach[2], reach[3], "fuse {fuse}");
    }
}
#[test]
fn slide_speed_must_not_touch_cell_borders() {
    let valid = |slide| {
        Rules {
            slide,
            ..Rules::default()
        }
        .validate()
        .is_ok()
    };
    assert!(valid(176));
    for slide in [180, 200, 120, 150, 40] {
        assert!(!valid(slide), "{slide}");
    }
    for slide in 1..600 {
        let touches = (1..1200).any(|n| (600 + n * slide) % 1200 == 0);
        assert_eq!(valid(slide), !touches, "{slide}");
    }
}
#[test]
fn two_key_kick_waits_behind_the_charge() {
    for speed in SPEEDS {
        let mut w = board();
        w.players[0].speed = speed;
        move_to(&mut w, 0, [2, 6]);
        spawn(&mut w, [2, 5], 999, true);
        let mut kicked = false;
        for _ in 0..12 {
            w.step(&[both(Up, Right)]);
            kicked |= kinds(&w).contains(&EventKind::Kick);
            assert_eq!(w.players[0].pos[0], 3000, "speed {speed}");
        }
        assert!(kicked && w.players[0].pos[1] < 7800);
    }
}
#[test]
fn two_key_kick_works_from_any_phase_at_any_speed() {
    for speed in SPEEDS {
        for start in 1800..3000 {
            let mut w = board();
            w.players[0].speed = speed;
            w.players[0].pos = [start, 4 * 1200 + 600];
            spawn(&mut w, [2, 3], 999, true);
            for _ in 0..2 {
                w.step(&[go(Right)])
            }
            let mut kicked = false;
            for _ in 0..20 {
                w.step(&[both(Up, Right)]);
                kicked |= kinds(&w).contains(&EventKind::Kick);
            }
            assert!(kicked, "speed {speed} start {start}");
        }
    }
}
#[test]
fn opposite_keys_against_a_box_stand_still() {
    for d in DIRS {
        let mut w = board();
        move_to(&mut w, 0, [4, 4]);
        let wall = w.index(d.offset([4, 4], 1));
        w.tiles[wall] = Tile::Box;
        for _ in 0..30 {
            w.step(&[both(d, d.opposite())]);
            assert_eq!(w.players[0].pos, w.middle([4, 4]));
            assert_eq!(w.players[0].dir, d);
        }
    }
}
#[test]
fn held_keys_never_make_a_player_shuttle() {
    // Every key pair from a grid of positions on several maps.
    for seed in 0..12 {
        for speed in SPEEDS {
            let mut fresh = World::new(Rules::default(), seed, 0);
            if seed % 2 == 0 {
                for i in (0..fresh.tiles.len()).step_by(3) {
                    if fresh.tiles[i] == Tile::Box {
                        fresh.tiles[i] = Tile::Floor
                    }
                }
            }
            fresh.players[0].speed = speed;
            fresh.items.clear();
            for i in 0..fresh.tiles.len() as i32 {
                let at = [i % 13, i / 13];
                if fresh.tile(at) != Tile::Floor {
                    continue;
                }
                for dir in DIRS {
                    for alt in DIRS {
                        let mut w = fresh.clone();
                        move_to(&mut w, 0, at);
                        let mut trail = vec![];
                        for _ in 0..60 {
                            w.step(&[both(dir, alt)]);
                            trail.push((w.players[0].pos, w.players[0].dir));
                        }
                        let n = trail.len();
                        assert!(
                            trail[n - 1] == trail[n - 2] || trail[n - 1] != trail[n - 3],
                            "{seed} {at:?} {dir:?} {alt:?}"
                        );
                        // Held keys lead somewhere. Afterwards the player rests.
                        let turns = trail
                            .windows(3)
                            .filter(|v| v[0].0 == v[2].0 && v[0].0 != v[1].0)
                            .count();
                        assert!(turns <= 1, "{seed} {at:?} {dir:?} {alt:?}");
                    }
                }
            }
        }
    }
}
#[test]
fn older_key_can_push_a_pillar_and_throw() {
    let mut w = board();
    move_to(&mut w, 0, [2, 3]);
    move_to(&mut w, 1, [12, 0]);
    let at = [3, 2];
    move_to(&mut w, 0, at);
    let i = w.index([4, 2]);
    w.tiles[i] = Tile::Box;
    w.step(&[go(Up)]);
    w.step(&[both(Right, Up)]);
    assert_eq!(w.players[0].pushing, Some(Up));
    let mut a = both(Right, Up);
    a.bomb = true;
    w.step(&[a]);
    assert!(matches!(w.bombs[0].motion, Motion::Air { dir: Up, .. }));
}
#[test]
fn a_run_survives_a_short_gap_between_keys() {
    for gap in 0..=4 {
        let mut w = board();
        w.players[0].speed = 128;
        w.players[0].pos = [3000, 3000];
        for _ in 0..11 {
            w.step(&[go(Right)])
        }
        // Past the next pillar's axis, within the early window only.
        assert!((1..420).contains(&(w.players[0].pos[0] - 4200)));
        for _ in 0..gap {
            w.step(&[])
        }
        for _ in 0..25 {
            w.step(&[go(Up)])
        }
        assert_eq!(w.players[0].pos[0], 5400, "gap {gap}");
        assert!(w.players[0].pos[1] < 2400);
    }
}
#[test]
fn refused_slide_rolls_back_smoothly() {
    let mut w = board();
    spawn(&mut w, [2, 0], 999, true);
    move_to(&mut w, 0, [1, 0]);
    w.step(&[go(Right)]);
    while w.bombs[0].pos[0] <= 4200 + 300 {
        w.step(&[])
    }
    move_to(&mut w, 1, [4, 0]);
    let mut last = w.bombs[0].pos[0];
    let mut stopped = 0;
    for _ in 0..8 {
        w.step(&[]);
        let x = w.bombs[0].pos[0];
        assert!((x - last).abs() <= w.rules.slide);
        last = x;
        stopped += kinds(&w).iter().filter(|k| **k == EventKind::Stop).count();
        // The way being free again does not matter any more.
        move_to(&mut w, 1, [12, 10]);
    }
    assert_eq!((last, stopped), (4200, 1));
}
#[test]
fn head_on_slides_both_stop() {
    let mut w = board();
    move_to(&mut w, 0, [1, 0]);
    move_to(&mut w, 1, [11, 0]);
    spawn(&mut w, [2, 0], 999, true);
    spawn(&mut w, [10, 0], 999, true);
    w.step(&[go(Right), go(Left)]);
    let mut last = [w.bombs[0].pos[0], w.bombs[1].pos[0]];
    for _ in 0..60 {
        w.step(&[]);
        let now = [w.bombs[0].pos[0], w.bombs[1].pos[0]];
        assert!(now.iter().zip(last).all(|(a, b)| (a - b).abs() <= 176));
        last = now;
    }
    assert!(w.bombs.iter().all(|b| b.motion == Motion::Rest));
    assert_eq!(last, [w.middle([5, 0])[0], w.middle([7, 0])[0]]);
}
#[test]
fn events_carry_everything_a_display_needs() {
    let mut w = World::new(Rules::default(), 3, 0);
    assert_eq!(kinds(&w), vec![EventKind::Start]);
    w = board();
    w.players[0].fire = 3;
    w.tiles[2] = Tile::Egg;
    w.hidden[2] = Some(Kind::Fire);
    w.step(&[press(Stay)]);
    let e = w.events[0].clone();
    assert_eq!(
        (e.kind, e.tick, e.seat, e.quick, [e.px, e.py]),
        (EventKind::Place, 0, Some(0), Some(true), [600, 600])
    );
    let mut log = vec![];
    for _ in 0..90 {
        w.step(&[]);
        log.extend(w.events.clone());
    }
    let blast = log.iter().find(|e| e.kind == EventKind::Explode).unwrap();
    assert_eq!((blast.id, blast.tick), (e.id, 59));
    assert_eq!(blast.arms, Some([0, 2, 3, 0]));
    let broken = log.iter().find(|e| e.kind == EventKind::Break).unwrap();
    assert_eq!((broken.x, broken.egg), (2, Some(true)));
    let shown = log.iter().find(|e| e.kind == EventKind::Reveal).unwrap();
    assert_eq!(shown.item, Some(Kind::Fire));
    // Throw, bounce, land, kick, stop.
    let mut w = board();
    w.players[0].bombs = 2;
    move_to(&mut w, 0, [1, 0]);
    spawn(&mut w, [1, 2], 999, true);
    w.rules.quick_fuse = 200;
    w.step(&[go(Down)]);
    w.step(&[press(Down)]);
    let e = w.events[0].clone();
    assert_eq!(
        (e.kind, e.dir, e.land, e.ticks),
        (EventKind::Throw, Some(Down), Some([1, 2]), Some(24))
    );
    let mut log = vec![];
    for _ in 0..50 {
        w.step(&[]);
        log.extend(w.events.clone());
    }
    let seen: Vec<_> = log
        .iter()
        .map(|e| (e.kind, [e.x, e.y], e.land, e.tick))
        .collect();
    assert_eq!(
        seen,
        vec![
            (EventKind::Bounce, [1, 2], Some([1, 4]), 24),
            (EventKind::Land, [1, 4], None, 42)
        ]
    );
}
#[test]
fn flames_know_their_arm() {
    let mut w = board();
    spawn(&mut w, [2, 2], 1, true);
    w.step(&[]);
    assert_eq!(w.flames.len(), 9);
    for f in &w.flames {
        assert_eq!(f.at, f.dir.offset([2, 2], f.reach));
        assert_eq!(f.tip, f.reach == 2);
    }
}
#[test]
fn thorns_announce_themselves_once() {
    let rules = Rules {
        shrink: true,
        minutes: 1,
        ..Rules::default()
    };
    let mut w = World::new(rules, 9, 0);
    let (mut warned, mut grown) = (vec![], vec![]);
    while w.result.is_none() {
        w.step(&[]);
        for e in &w.events {
            match e.kind {
                EventKind::Warning => warned.push(([e.x, e.y], e.tick + e.ticks.unwrap())),
                EventKind::Thorn => grown.push(([e.x, e.y], e.tick)),
                _ => (),
            }
        }
    }
    // Both players stand on the first cells, which grow without a lead.
    assert_eq!(grown[..2], [([0, 0], 0), ([12, 10], 0)]);
    assert!(grown[2..].iter().all(|g| warned.contains(g)));
}
#[test]
fn stances_and_deeds_have_a_beginning() {
    let mut w = board();
    let look = |w: &World| (w.players[0].stance, w.players[0].stance_since);
    w.step(&[]);
    assert_eq!(look(&w), (Stance::Stand, 0));
    for _ in 0..15 {
        w.step(&[go(Right)])
    }
    assert_eq!(look(&w), (Stance::Walk, 1));
    assert_eq!(w.players[0].travel, 1200);
    w.step(&[go(Down)]);
    assert_eq!(look(&w), (Stance::Push, 16));
    w.step(&[press(Down)]);
    assert_eq!(w.players[0].deed, Some((Deed::Throw, 17)));
    w.step(&[go(Right)]);
    w.step(&[go(Right)]);
    assert_eq!(look(&w), (Stance::Walk, 18));
    ignite(&mut w, [12, 10], false);
    w.step(&[]);
    assert_eq!(w.players[1].stance, Stance::Dead);
    assert_eq!(w.players[1].stance_since, 20);
    while w.result.is_none() {
        w.step(&[])
    }
    assert_eq!(w.players[0].stance, Stance::Win);
    assert_eq!(kinds(&w).last(), Some(&EventKind::End));
    assert_eq!(w.events.last().unwrap().seat, Some(0));
}

/// Repeats key holds of random length, like a player who never rests.
fn wander(deck: &mut u64, held: &mut (Action, u32)) -> Action {
    let mut roll = |n: u64| {
        *deck = deck
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (*deck >> 33) % n
    };
    if held.1 == 0 {
        held.0 = go(DIRS[roll(4) as usize]);
        held.0.alt = (roll(2) == 0).then(|| DIRS[roll(4) as usize]);
        held.1 = 1 + roll(30) as u32;
    }
    held.1 -= 1;
    Action {
        bomb: roll(25) == 0,
        ..held.0
    }
}
#[test]
fn opposite_corners_play_exactly_alike() {
    let mut kicks = 0;
    let mut throws = 0;
    for seed in 0..800 {
        let rules = Rules {
            minutes: 1,
            shrink: seed % 2 == 0,
            // A single neutral delivery would break the paired pickup fixture.
            eggs: false,
            // Reach every speed.
            speed: SPEEDS[seed as usize % 4],
            ..Rules::default()
        };
        let mut w = World::new(rules, seed, 0);
        let n = w.hidden.len();
        for i in 0..n / 2 {
            w.hidden[n - 1 - i] = w.hidden[i]
        }
        let turn = |[x, y]: Point| [13 * 1200 - x, 11 * 1200 - y];
        let mut deck = seed;
        let mut held = (go(Stay), 0);
        while w.result.is_none() {
            let a = wander(&mut deck, &mut held);
            let b = Action {
                dir: a.dir.opposite(),
                alt: a.alt.map(Dir::opposite),
                ..a
            };
            w.step(&[a, b]);
            let [p, q] = &w.players[..] else {
                unreachable!()
            };
            assert_eq!(p.pos, turn(q.pos), "seed {seed} tick {}", w.tick);
            assert_eq!((p.alive, p.bombs, p.fire), (q.alive, q.bombs, q.fire));
            assert_eq!(p.dir, q.dir.opposite());
            let mut one: Vec<_> = w.bombs.iter().map(|b| (b.pos, b.fuse)).collect();
            let mut two: Vec<_> = w.bombs.iter().map(|b| (turn(b.pos), b.fuse)).collect();
            one.sort();
            two.sort();
            assert_eq!(one, two, "seed {seed} tick {}", w.tick);
            assert!(w.tiles.iter().eq(w.tiles.iter().rev()));
            for k in kinds(&w) {
                kicks += u32::from(k == EventKind::Kick);
                throws += u32::from(k == EventKind::Throw);
            }
        }
        assert_eq!(w.result.unwrap().winner, None);
    }
    assert!(kicks > 100 && throws > 100);
}
#[test]
fn same_seed_and_input_repeat_exactly() {
    for seed in 0..50 {
        let run = || {
            let mut w = World::new(Rules::default(), seed, 0);
            let mut decks = [seed, seed + 99];
            let mut held = [(go(Stay), 0); 2];
            let mut log = vec![];
            while w.result.is_none() && w.tick < 3000 {
                let a = [0, 1].map(|i| wander(&mut decks[i], &mut held[i]));
                w.step(&a);
                log.extend(w.events.clone());
            }
            (w.tick, w.result.clone(), w.players[0].pos, log)
        };
        assert!(run() == run());
    }
}
#[test]
fn digest_covers_the_simulation_only() {
    let r = Rules::default();
    let with = |f: fn(&mut Rules)| {
        let mut r = r.clone();
        f(&mut r);
        r.digest()
    };
    assert_eq!(with(|r| r.wins = 5), r.digest());
    assert_eq!(with(|r| r.ready_ms = 1), r.digest());
    assert_ne!(with(|r| r.slide = 170), r.digest());
    assert_ne!(with(|r| r.fuse = 120), r.digest());
    assert_ne!(with(|r| r.shrink = true), r.digest());
}
