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
    w.features.lines.push(Edge {
        at: [4, 2],
        dir: Right,
        len: 1,
    });
    spawn(&mut w, [3, 4], 50, false);
    w.bombs[2].motion = Motion::Air {
        dir: Down,
        land: [3, 6],
        left: 3,
        total: 3,
    };
    w.step(&[]);
    assert!(!w.contacts.wind_over_line);
    assert!(
        w.events
            .iter()
            .all(|e| e.feature.as_deref() != Some("wind_over_line"))
    );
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
    let mut b = mosaic::Blueprint {
        layout: vec!["_".repeat(11); 9],
        features: Features::default(),
    };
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
