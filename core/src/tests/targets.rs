use super::*;

const P: Point = [6, 4];

fn open() -> World {
    let mut w = board();
    w.tiles.fill(Tile::Floor);
    w
}

fn post(w: &mut World, p: Point) {
    w.features.prisms.push(p);
    let i = w.index(p);
    w.tiles[i] = Tile::Pillar;
}

fn showers(w: &mut World) {
    w.features.spray = Some(Spray::new(vec![vec![P, [6, 6]], vec![[4, 2], [8, 8]]]));
}

fn event(w: &World, name: &str) -> bool {
    w.events.iter().any(|e| e.feature.as_deref() == Some(name))
}

#[test]
fn all_faces_detach_the_fuse_even_on_the_first_kick() {
    for d in DIRS {
        for distance in [1, 3] {
            let mut w = open();
            post(&mut w, P);
            let contact = d.offset(P, -1);
            spawn(&mut w, d.offset(P, -distance), 150, true);
            w.players[0].pos = w.middle(d.offset(P, -distance - 1));
            w.step(&[go(d)]);
            if distance > 1 {
                let wait = w.forecast()[w.index(contact)].unwrap();
                assert!(wait < 20);
                advance(&mut w, wait);
            }
            let e = w
                .events
                .iter()
                .find(|e| e.feature.as_deref() == Some("prism"))
                .unwrap();
            assert_eq!(([e.x, e.y], e.land, e.dir), (P, Some(contact), Some(d)));
            assert!(w.bombs.is_empty());
            assert!(w.flames.iter().any(|f| f.at == contact && f.reach == 0));
            assert!(!w.flames.iter().any(|f| f.at == P));
            assert_eq!(w.tile(P), Tile::Pillar);
        }
        let mut w = open();
        post(&mut w, P);
        w.players[0].pos = w.middle(d.offset(P, -1));
        for _ in 0..60 {
            w.step(&[go(d)])
        }
        w.step(&[press(d)]);
        assert!(w.players[0].alive);
        assert_eq!(w.tile(P), Tile::Pillar);
        assert!(w.bombs.iter().all(|b| b.grounded()));
        assert!(!event(&w, "prism"));
    }
}

#[test]
fn dry_intervals_have_no_safe_cells_and_both_edges_are_announced() {
    let mut w = open();
    showers(&mut w);
    assert!(!w.features.wet(P));
    for t in 1..=1440 {
        w.step(&[]);
        let s = w.features.spray_state().unwrap();
        assert_eq!(s.group, t / 600 % 2);
        assert_eq!(s.wet, t % 600 >= 240);
        assert_eq!(event(&w, "spray_warning"), t % 600 == 150);
        assert_eq!(event(&w, "spray_on"), t % 600 == 240);
        assert_eq!(event(&w, "spray_fade"), t % 600 == 540);
        assert_eq!(event(&w, "spray_off"), t % 600 == 0);
        assert_eq!(w.features.wet(P), s.wet && s.group == 0);
        assert_eq!(w.features.wet([4, 2]), s.wet && s.group == 1);
        assert_eq!(w.contacts, Contacts::default());
    }
}

#[test]
fn water_extinguishes_existing_fire_blocks_rays_and_returns_capacity() {
    let mut w = open();
    showers(&mut w);
    w.tick = 239;
    ignite(&mut w, P, false);
    w.players[0].pos = w.middle(P);
    spawn(&mut w, P, 1, false);
    spawn(&mut w, Left.offset(P, 1), 1, false);
    w.bombs[1].owner = 1;
    w.bombs[1].fire = 5;
    assert_eq!(w.free(0), 0);
    w.step(&[]);
    assert!(event(&w, "fizzle"));
    assert_eq!(w.free(0), 1);
    assert!(w.players[0].alive);
    assert!(w.flames.iter().all(|f| f.at[0] < 6));
    assert_eq!(
        w.events
            .iter()
            .find(|e| e.kind == EventKind::Explode)
            .unwrap()
            .arms
            .unwrap()[1],
        0
    );
    w.tick = 599;
    w.step(&[]);
    assert!(w.flames.iter().all(|f| f.at[0] < 6));
}

#[test]
fn only_real_contacts_count_once_per_round() {
    let mut w = open();
    showers(&mut w);
    w.tick = 239;
    spawn(&mut w, Left.offset(P, 1), 1, false);
    w.step(&[]);
    assert!(!event(&w, "fizzle"));
    assert!(w.contacts.spray);
    advance(&mut w, 30);
    assert_eq!(
        w.contacts,
        Contacts {
            spray: true,
            ..Default::default()
        }
    );
    let mut w = open();
    showers(&mut w);
    w.tick = 239;
    ignite(&mut w, P, false);
    w.step(&[]);
    assert!(w.contacts.spray);
}

#[test]
fn a_live_fuse_survives_the_end_of_a_shower() {
    let mut w = open();
    showers(&mut w);
    w.tick = 597;
    spawn(&mut w, P, 3, false);
    assert_eq!(w.forecast()[w.index(P)], Some(3));
    advance(&mut w, 2);
    assert_eq!(w.bombs[0].fuse, 1);
    w.step(&[]);
    assert!(!event(&w, "fizzle"));
    assert!(w.flames.iter().any(|f| f.at == P));
}

#[test]
fn wind_crosses_a_string_and_triggers_a_post_even_on_a_wet_cell() {
    for wet in [true, false] {
        let mut w = open();
        post(&mut w, Right.offset(P, 1));
        if wet {
            showers(&mut w)
        }
        w.features.breeze = Some(Breeze::new([[2, 1], [10, 9]], Right));
        w.features.lines.push(Edge {
            at: [2, 3],
            dir: Right,
            len: 1,
        });
        w.tick = 479;
        spawn(&mut w, P, 100, true);
        spawn(&mut w, [2, 3], 100, true);
        w.step(&[]);
        assert!(event(&w, "prism"));
        assert_eq!(event(&w, "fizzle"), wet);
        assert_eq!(
            w.contacts,
            Contacts {
                prism: true,
                spray: wet,
                wind: true,
                wind_into_prism: true,
                wind_over_line: true,
                ..Default::default()
            }
        );
        assert_eq!(w.flames.is_empty(), wet);
        assert_eq!(w.bombs.len(), 1);
        assert_eq!(w.at(w.bombs[0].pos), [3, 3]);
        let mut crossed = w
            .events
            .iter()
            .filter(|e| e.feature.as_deref() == Some("wind_over_line"));
        let e = crossed.next().unwrap();
        assert_eq!(
            ([e.x, e.y], e.land, e.dir),
            ([2, 3], Some([3, 3]), Some(Right))
        );
        assert_eq!(
            (e.id, e.seat, e.quick),
            (Some(w.bombs[0].id), Some(w.bombs[0].owner), Some(true))
        );
        assert!(crossed.next().is_none());
    }
}

#[test]
fn air_and_rolling_charges_can_be_sent_into_water() {
    for air in [true, false] {
        let mut w = open();
        showers(&mut w);
        w.tick = 310;
        spawn(&mut w, Left.offset(P, 1), 7, false);
        w.bombs[0].motion = if air {
            Motion::Air {
                dir: Right,
                land: P,
                left: 6,
                total: 6,
            }
        } else {
            Motion::Slide(Right)
        };
        advance(&mut w, 7);
        assert!(event(&w, "fizzle"));
        assert!(w.flames.is_empty());
    }
}
