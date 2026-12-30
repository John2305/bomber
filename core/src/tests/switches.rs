use super::*;

fn put(w: &mut World, p: Point, tile: Tile) {
    let i = w.index(p);
    w.tiles[i] = tile;
}

fn open() -> World {
    let mut w = board();
    w.tiles.fill(Tile::Floor);
    w
}

#[test]
fn cheese_stops_feet_and_charges_but_not_fire_or_a_second_ray() {
    let mut w = open();
    let p = [3, 2];
    put(&mut w, p, Tile::Box);
    let idx = w.index(p);
    w.hidden[idx] = Some(Kind::Fire);
    w.features.cheese.push(p);
    w.players[0].pos = w.middle([2, 2]);
    w.step(&[go(Right)]);
    assert_eq!(w.players[0].pos, w.middle([2, 2]));
    w.players[0].pos = w.middle([1, 2]);
    spawn(&mut w, [2, 2], 2, true);
    w.step(&[go(Right)]);
    assert_eq!(w.bombs[0].motion, Motion::Rest);
    assert_eq!(w.forecast()[w.index([4, 2])], Some(1));
    w.step(&[]);
    assert_eq!(w.tile(p), Tile::Burning);
    assert!(
        w.events
            .iter()
            .any(|e| e.feature.as_deref() == Some("cheese"))
    );
    spawn(&mut w, [3, 1], 1, true);
    w.step(&[]);
    assert!(w.flames.iter().any(|f| f.at == [3, 3]));
    let duration = w.rules.flame;
    advance(&mut w, duration);
    assert_eq!(w.tile(p), Tile::Floor);
    assert!(w.features.cheese.is_empty());
    assert_eq!(w.items, [(p, Kind::Fire)]);
}

#[test]
fn a_shutter_checks_each_incoming_ray_before_any_crate_is_opened() {
    let p = [4, 4];
    for dir in DIRS {
        let mut w = open();
        put(&mut w, p, Tile::Box);
        w.features.shutters.push(Shutter { at: p, dir });
        for d in DIRS {
            if d != dir {
                spawn(&mut w, d.offset(p, 1), 1, true);
            }
        }
        assert_eq!(w.forecast()[w.index(p)], None);
        w.step(&[]);
        assert_eq!(w.tile(p), Tile::Box);
        spawn(&mut w, dir.offset(p, 1), 1, true);
        spawn(&mut w, dir.offset(p, -1), 1, true);
        w.step(&[]);
        let hits: Vec<_> = w
            .events
            .iter()
            .filter(|e| e.feature.as_deref() == Some("shutter"))
            .collect();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].land, Some(p));
        assert_eq!(hits[1].land, None);
        assert_eq!(w.flames.iter().filter(|f| f.at == p).count(), 1);
        assert_eq!(w.tile(p), Tile::Burning);
        assert_eq!(
            w.events
                .iter()
                .filter(|e| e.kind == EventKind::Break)
                .count(),
            1
        );
    }
}

fn sample() -> mosaic::Blueprint {
    let mut layout = vec!["_".repeat(11); 9];
    layout[4] = "___+___+___".into();
    mosaic::Blueprint {
        layout,
        features: Features {
            shutters: vec![
                Shutter {
                    at: [3, 4],
                    dir: Left,
                },
                Shutter {
                    at: [7, 4],
                    dir: Right,
                },
            ],
            ..Default::default()
        },
    }
}

#[test]
fn special_crates_need_matching_cells_and_a_real_route_to_the_front() {
    let mut r = Rules::default();
    let mut b = sample();
    r.apply_blueprint("custom_demo", &b).unwrap();
    let ok = r.clone();
    b.features.shutters[0].dir = Right;
    assert!(r.apply_blueprint("custom_demo", &b).is_err());
    b.features.shutters[0].dir = Left;
    b.features.cheese = vec![[3, 4], [7, 4]];
    assert!(r.apply_blueprint("custom_demo", &b).is_err());
    b.features.shutters.clear();
    b.features.cheese[0][0] = i32::MIN;
    assert!(r.apply_blueprint("custom_demo", &b).is_err());
    let mut b = sample();
    b.layout.fill("___#___#___".into());
    b.layout[4] = "___+___+___".into();
    for s in &mut b.features.shutters {
        s.dir = s.dir.opposite();
    }
    assert!(
        access::issues(&b.layout, &b.features)
            .iter()
            .any(|i| i.at == [3, 4])
    );
    assert!(r.apply_blueprint("custom_demo", &b).is_err());
    assert_eq!(r, ok);
}

fn draft(dir: Dir) -> World {
    let mut w = open();
    w.features.breeze = Some(Breeze {
        anchors: [[1, 1], [11, 9]],
        dir,
        period: 4,
        warning: 2,
    });
    w
}

#[test]
fn breeze_warns_then_shifts_the_whole_line_and_reverses() {
    for d in DIRS {
        let mut w = draft(d);
        let p = [6, 5];
        w.players[0].pos = w.middle(p);
        spawn(&mut w, p, 100, false);
        spawn(&mut w, d.offset(p, 1), 100, false);
        w.step(&[]);
        assert!(w.events.is_empty());
        w.step(&[]);
        let warn = &w.events[0];
        assert_eq!(warn.feature.as_deref(), Some("breeze_warning"));
        assert_eq!((warn.dir, warn.ticks), (Some(d), Some(2)));
        assert_eq!(
            w.features.state().breeze,
            Some(WindState { dir: d, left: 2 })
        );
        let at = warn.tick;
        advance(&mut w, 2);
        assert_eq!(w.events[0].feature.as_deref(), Some("breeze"));
        assert_eq!(w.events[0].tick - at, 2);
        assert_eq!(w.players[0].pos, w.middle(d.offset(p, 1)));
        assert_eq!(w.players[0].pos, w.bombs[0].pos);
        assert_eq!(w.bombs[1].pos, w.middle(d.offset(p, 2)));
        assert_eq!(
            w.features.wind(),
            Some(WindState {
                dir: d.opposite(),
                left: 4
            })
        );
        advance(&mut w, 4);
        assert_eq!(w.players[0].pos, w.middle(p));
        assert_eq!(w.bombs[1].pos, w.middle(d.offset(p, 1)));
    }
}

#[test]
fn a_solid_stop_blocks_the_entire_line_and_airborne_charges_ignore_wind() {
    let mut w = draft(Right);
    advance(&mut w, 3);
    w.players[0].pos = w.middle([3, 2]);
    spawn(&mut w, [4, 2], 50, false);
    spawn(&mut w, [5, 2], 50, false);
    put(&mut w, [6, 2], Tile::Box);
    spawn(&mut w, [3, 4], 50, false);
    w.bombs[2].motion = Motion::Air {
        dir: Down,
        land: [3, 6],
        left: 3,
        total: 3,
    };
    w.step(&[]);
    assert_eq!(w.players[0].pos, w.middle([3, 2]));
    for (b, p) in w.bombs.iter().zip([[4, 2], [5, 2], [3, 4]]) {
        assert_eq!(b.pos, w.middle(p));
    }
    assert!(matches!(w.bombs[2].motion, Motion::Air { left: 2, .. }));
}

#[test]
fn a_bomb_blown_into_fire_explodes_in_the_predicted_cell() {
    let mut w = draft(Left);
    advance(&mut w, 3);
    spawn(&mut w, [4, 2], 50, false);
    ignite(&mut w, [3, 2], false);
    assert_eq!(w.forecast()[w.index([3, 4])], Some(1));
    w.step(&[]);
    assert!(w.bombs.is_empty());
    assert!(
        w.events
            .iter()
            .any(|e| e.kind == EventKind::Explode && [e.x, e.y] == [3, 2])
    );
}

#[test]
fn reject_disabled_or_asymmetric_wind() {
    let mut r = Rules::default();
    let mut b = sample();
    let valid = Breeze::new([[3, 3], [7, 5]], Up);
    b.features.breeze = Some(valid);
    r.apply_blueprint("custom_demo", &b).unwrap();
    for bad in [
        Breeze {
            warning: 0,
            ..valid
        },
        Breeze {
            period: valid.warning,
            ..valid
        },
        Breeze { dir: Stay, ..valid },
        Breeze {
            anchors: [[3, 3], [8, 5]],
            ..valid
        },
        Breeze {
            anchors: [[i32::MIN, 3], [7, 5]],
            ..valid
        },
    ] {
        b.features.breeze = Some(bad);
        assert!(r.apply_blueprint("custom_demo", &b).is_err());
    }
}

fn nail(w: &mut World, at: Point, hold: u32) {
    put(w, at, Tile::Pillar);
    w.features.spikes.push(Spike {
        hold,
        ..Spike::new(at)
    });
}

#[test]
fn spike_requires_a_continuous_press_and_can_never_launch_a_throw() {
    for d in DIRS {
        let mut w = open();
        let at = [6, 5];
        let origin = d.offset(at, -1);
        w.players[0].pos = w.middle(origin);
        nail(&mut w, at, 3);
        w.step(&[go(d)]);
        assert_eq!(
            w.features.state().spikes[0].push,
            Some(Pressure {
                dir: d,
                seat: 0,
                ticks: 1
            })
        );
        w.step(&[]);
        assert_eq!(w.features.state().spikes[0].push, None);
        w.step(&[go(d)]);
        w.step(&[press(d)]);
        assert_eq!(w.tile(at), Tile::Pillar);
        assert_eq!(w.bombs[0].motion, Motion::Rest);
        w.step(&[go(d)]);
        assert_eq!(w.tile(at), Tile::Floor);
        assert_eq!(w.tile(d.offset(at, 1)), Tile::Pillar);
        assert!(w.features.spike(d.offset(at, 1)));
        assert_eq!(w.events[0].feature.as_deref(), Some("spike"));
        assert_eq!(w.events[0].land, Some(d.offset(at, 1)));
        w.step(&[go(d)]);
        assert_eq!(
            w.players[0].pos,
            d.offset(w.middle(origin), w.players[0].speed)
        );
    }
}

#[test]
fn spike_moves_are_atomic_and_do_not_crush_occupants() {
    let mut w = open();
    let at = [6, 5];
    nail(&mut w, [5, 5], 1);
    nail(&mut w, [7, 5], 1);
    w.players[0].pos = w.middle([4, 5]);
    w.players[1].pos = w.middle([8, 5]);
    w.step(&[go(Right), go(Left)]);
    assert_eq!(w.tile(at), Tile::Floor);
    w.players[1].pos = w.middle(at);
    w.step(&[go(Right)]);
    assert_eq!(w.tile(at), Tile::Floor);
    w.players[1].pos = w.middle([8, 5]);
    spawn(&mut w, at, 20, true);
    w.step(&[go(Right)]);
    w.bombs[0].motion = Motion::Air {
        dir: Right,
        land: at,
        left: 10,
        total: 10,
    };
    w.step(&[go(Right)]);
    w.bombs.clear();
    w.items.push((at, Kind::Fire));
    w.step(&[go(Right)]);
    w.items.clear();
    assert_eq!(w.tile(at), Tile::Floor);
    w.step(&[go(Right)]);
    assert_eq!(w.tile(at), Tile::Pillar);
    assert_eq!(w.tile([5, 5]), Tile::Floor);
}

#[test]
fn kicks_hit_the_near_face_of_a_spike_without_a_stop_or_a_fuse_delay() {
    for d in DIRS {
        for distance in [1, 3] {
            let mut w = open();
            let at = [6, 5];
            let contact = d.offset(at, -1);
            nail(&mut w, at, 4);
            spawn(&mut w, d.offset(at, -distance), 150, true);
            w.players[0].pos = w.middle(d.offset(at, -distance - 1));
            w.step(&[go(d)]);
            if distance > 1 {
                let delay = w.forecast()[w.index(contact)].unwrap();
                assert!(delay < 20);
                advance(&mut w, delay);
            }
            assert!(w.bombs.is_empty());
            assert!(!kinds(&w).contains(&EventKind::Stop));
            let hit = w
                .events
                .iter()
                .find(|e| e.feature.as_deref() == Some("spike_hit"))
                .unwrap();
            let fire = w
                .events
                .iter()
                .find(|e| e.kind == EventKind::Explode)
                .unwrap();
            assert_eq!((hit.dir, hit.land, hit.id), (Some(d), Some(at), fire.id));
            assert_eq!([fire.x, fire.y], contact);
            assert_eq!(w.tile(at), Tile::Pillar);
        }
    }
}

#[test]
fn growth_owns_the_original_spike_cell_even_after_a_push() {
    let mut r = Rules {
        shrink: true,
        ..Rules::default()
    };
    let mut b = sample();
    b.layout[1] = "___#_______".into();
    b.layout[7] = "_______#___".into();
    b.features.spikes = [[3, 1], [7, 7]].map(Spike::new).to_vec();
    r.apply_blueprint("custom_demo", &b).unwrap();
    let mut w = World::new(r, 1, 0);
    assert!(w.growth.iter().any(|&(_, p)| p == [3, 1]));
    w.growth = vec![(0, [3, 1])];
    w.step(&[]);
    assert!(!w.features.spike([3, 1]));
    assert_eq!(w.tile([3, 1]), Tile::Thorn);
    assert_eq!(w.features.state().spikes[0].at, [7, 7]);
    b.features.spikes[0].at = [i32::MIN, 0];
    assert!(w.rules.apply_blueprint("custom_demo", &b).is_err());
}
