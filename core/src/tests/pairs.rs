//! Exercise each combination on its installed layout, with the actual
//! starting crates, edges and device timings. Positions are grid centers.
use super::*;

fn arena(id: &str) -> Option<World> {
    Some(World::new(board_rules(id, false)?, 42, 0))
}

fn kick(w: &mut World, from: Point, d: Dir, fuse: u32) {
    let foot = d.offset(from, -1);
    for p in [foot, from] {
        assert_eq!(w.tile(p), Tile::Floor, "{p:?}");
    }
    move_to(w, 0, foot);
    spawn(w, from, fuse, true);
    w.step(&[go(d)]);
    assert!(kinds(w).contains(&EventKind::Kick));
}

#[test]
fn gutters_deliver_the_same_charge_to_a_wet_or_dry_outlet() {
    for (from, dir, outlet, group) in [([1, 2], Right, [2, 3], 0), ([4, 5], Up, [3, 4], 1)] {
        for wet in [false, true] {
            let Some(mut w) = arena("bathhouse") else {
                return;
            };
            w.tick = group * 600 + if wet { 240 } else { 0 };
            kick(&mut w, from, dir, 45);
            advance(&mut w, 43);
            assert!(w.contacts.groove);
            assert_eq!(w.bombs[0].pos, w.middle(outlet));
            w.step(&[]);
            assert_eq!(w.contacts.spray, wet);
            assert_eq!(w.flames.iter().any(|f| f.at == outlet), !wet);
            assert_eq!(
                w.events
                    .iter()
                    .any(|e| e.feature.as_deref() == Some("fizzle")),
                wet
            );
        }
    }
}

#[test]
fn rain_can_quench_an_immediate_prism_hit_in_each_group() {
    for (p, d, group) in [([3, 2], Right, 0), ([6, 4], Right, 1), ([5, 2], Left, 2)] {
        for wet in [false, true] {
            let Some(mut w) = arena("cloudstep") else {
                return;
            };
            w.tick = group * 600 + if wet { 240 } else { 0 };
            kick(&mut w, p, d, 100);
            assert!(w.contacts.prism && w.bombs.is_empty());
            assert_eq!(w.contacts.spray, wet);
            assert_eq!(w.flames.is_empty(), wet);
        }
    }
}

#[test]
fn a_cord_protects_only_the_outside_face_of_a_bridge_prism() {
    let Some(mut w) = arena("shuttle") else {
        return;
    };
    kick(&mut w, [1, 4], Right, 100);
    advance(&mut w, 34);
    assert!(w.contacts.line && !w.contacts.prism);
    assert_eq!(w.bombs[0].pos, w.middle([4, 4]));
    assert_eq!(w.bombs[0].motion, Motion::Rest);
    kick(&mut w, [6, 4], Left, 100);
    assert!(w.contacts.prism);
    assert!(
        w.events
            .iter()
            .any(|e| e.feature.as_deref() == Some("prism") && e.land == Some([6, 4]))
    );
    assert_eq!(w.bombs.len(), 1);
}

#[test]
fn wind_moves_a_caught_charge_past_the_cord_without_another_kick() {
    let Some(mut w) = arena("kite_hill") else {
        return;
    };
    w.tick = 440;
    kick(&mut w, [1, 2], Right, 100);
    advance(&mut w, 38);
    assert!(w.contacts.line && !w.contacts.wind_over_line);
    assert_eq!(w.bombs[0].pos, w.middle([3, 2]));
    w.step(&[]);
    assert!(w.contacts.wind_over_line);
    assert_eq!(w.bombs[0].pos, w.middle([4, 2]));
}

#[test]
fn a_windsock_gust_can_touch_a_prism_from_the_first_clear_path() {
    let Some(mut w) = arena("windsock") else {
        return;
    };
    w.tick = 479;
    spawn(&mut w, [2, 3], 100, true);
    w.step(&[]);
    assert!(w.contacts.wind_into_prism && w.bombs.is_empty());
    assert!(w.flames.iter().any(|f| f.at == [2, 3]));
}

#[test]
fn a_gust_sets_up_the_next_turn_on_a_pinwheel_blade() {
    let Some(mut w) = arena("pinwheel") else {
        return;
    };
    w.tick = 479;
    move_to(&mut w, 0, [1, 2]);
    spawn(&mut w, [2, 2], 100, true);
    w.step(&[]);
    assert!(w.contacts.wind && !w.contacts.groove);
    assert_eq!(w.bombs[0].pos, w.middle([3, 2]));
    assert_eq!(w.bombs[0].motion, Motion::Rest);
    w.step(&[go(Right)]);
    assert!(kinds(&w).contains(&EventKind::Kick));
    assert!(w.contacts.groove);
    assert_eq!(w.bombs[0].motion, Motion::Slide(Down));
}
