use super::*;

fn board(id: &str, rotation: usize) -> World {
    let mut r = Rules {
        minutes: 1,
        eggs: true,
        shrink: true,
        ..Default::default()
    };
    let text = match id {
        "treasure" => include_str!("../../../config/maps/treasure.toml"),
        "sweep" => include_str!("../../../config/maps/sweep.toml"),
        _ => unreachable!(),
    };
    r.apply_map(id, false, text).unwrap();
    assert_eq!(r.limit(), 10800);
    assert!(!r.eggs && !r.shrink);
    World::new(r, 9, rotation)
}

fn burn(w: &mut World, at: Point, quick: bool) {
    w.flames.push(Flame {
        at,
        left: 2,
        quick,
        owner: 0,
        bomb: 13,
        dir: Dir::Stay,
        reach: 0,
        tip: true,
    });
}

#[test]
fn collect_each_value_then_cross_the_target() {
    let mut w = board("treasure", 0);
    for (p, total) in [([0, 2], 1), ([2, 2], 3), ([6, 5], 6)] {
        w.players[0].pos = w.middle(p);
        w.step(&[]);
        assert_eq!(w.objective.as_ref().unwrap().score, [total, 0]);
    }
    w.objective.as_mut().unwrap().score[0] = 21;
    w.players[0].pos = w.middle([10, 8]);
    w.step(&[]);
    assert_eq!(
        w.result,
        Some(ResultInfo {
            winner: Some(0),
            reason: "treasure"
        })
    );
    assert_eq!(w.objective.unwrap().score, [23, 0]);
}

#[test]
fn a_shared_stone_is_not_duplicated_or_awarded_by_seat() {
    let mut w = board("treasure", 1);
    let p = w.middle([6, 5]);
    w.players[0].pos = p;
    w.players[1].pos = p;
    w.step(&[]);
    assert_eq!(w.objective.as_ref().unwrap().score, [0, 0]);
    w.players[0].pos[0] += 100;
    w.step(&[]);
    assert_eq!(w.objective.unwrap().score, [0, 3]);
}

#[test]
fn scattering_conserves_points_and_rejoining_respects_rotation_and_hazards() {
    let mut w = board("treasure", 1);
    w.objective.as_mut().unwrap().score[0] = 21;
    let total = |w: &World| {
        w.objective
            .as_ref()
            .unwrap()
            .gems
            .iter()
            .map(|g| g.value)
            .sum::<u32>()
    };
    let before = total(&w);
    burn(&mut w, [12, 10], false);
    w.step(&[]);
    assert_eq!(total(&w), before + 21);
    let o = w.objective.as_ref().unwrap();
    assert_eq!(o.score, [0, 0]);
    assert_eq!(o.respawn, [180, 0]);
    let scattered: Vec<_> = o.gems.iter().filter(|g| g.left > 0).map(|g| g.at).collect();
    assert!(scattered.len() > 1);
    assert!(
        scattered
            .iter()
            .enumerate()
            .all(|(i, p)| !scattered[..i].contains(p) && w.quiet(*p))
    );
    for _ in 0..179 {
        w.step(&[]);
    }
    assert!(!w.players[0].alive && w.result.is_none());
    burn(&mut w, [12, 10], false);
    w.step(&[]);
    assert!(w.players[0].alive);
    let pos = w.at(w.players[0].pos);
    assert_eq!(distance(pos, [12, 10]), 1);
    assert_eq!(w.objective.as_ref().unwrap().shield, [90, 0]);
    burn(&mut w, pos, false);
    w.step(&[]);
    assert!(w.players[0].alive);
    for _ in 0..88 {
        w.step(&[]);
    }
    burn(&mut w, pos, false);
    w.step(&[]);
    assert!(!w.players[0].alive);
}

#[test]
fn split_banks_reject_broken_rivers_and_crossing_throws() {
    let mut w = board("sweep", 0);
    for y in 0..9 {
        assert_eq!(w.tile([8, y]), Tile::Wall);
    }
    assert!(w.rules.crosses_river([7, 2], [9, 2]));
    assert!(!w.rules.crosses_river([5, 2], [7, 2]));
    w.rules.map.layout[4].replace_range(8..9, "_");
    assert!(w.rules.validate().is_err());
    w.rules.map.layout[4].replace_range(8..9, "~");
    w.rules.map.layout[0].replace_range(7..8, "#");
    w.rules.map.layout[8].replace_range(9..10, "#");
    assert!(w.rules.validate().is_ok());
}

#[test]
fn mirrored_banks_advance_together_and_transfer_each_victim_once() {
    let mut w = board("sweep", 1);
    for _ in 0..300 {
        w.step(&[]);
        let o = w.objective.as_ref().unwrap();
        for pair in o.bugs.chunks(2) {
            assert_eq!(pair[0].seat, 1);
            assert_eq!(pair[1].at, w.rules.mirror(pair[0].at));
            assert_eq!(pair[1].to, w.rules.mirror(pair[0].to));
        }
    }
    let b = w.objective.as_ref().unwrap().bugs[0];
    burn(&mut w, b.at, true);
    burn(&mut w, b.at, false);
    w.step(&[]);
    let o = w.objective.as_ref().unwrap();
    assert_eq!(o.score, [6, 4]);
    assert_eq!(o.bugs.len(), 10);
    let sent = *o.bugs.iter().find(|s| s.id == b.id).unwrap();
    assert!(sent.at[0] > 8 && sent.seat == 0 && sent.wake == 36);
    assert_eq!(
        w.events
            .iter()
            .filter(|e| e.feature.as_deref() == Some("bug_hit") && e.land == Some(sent.at))
            .count(),
        1
    );
    let wait = sent.left;
    burn(&mut w, sent.at, false);
    for _ in 0..36 {
        w.step(&[]);
    }
    let o = w.objective.as_ref().unwrap();
    assert_eq!(o.score, [6, 4]);
    assert!(
        o.bugs
            .iter()
            .any(|s| s.id == sent.id && s.left == wait && s.wake == 0)
    );
}

#[test]
fn clear_once_or_simultaneously_before_reinforcements_arrive() {
    for seats in [1, 2] {
        let mut w = board("sweep", 0);
        for bug in w.objective.as_ref().unwrap().bugs.clone() {
            if bug.seat < seats {
                burn(&mut w, bug.at, true);
            }
        }
        w.step(&[]);
        assert_eq!(w.result.unwrap().winner, (seats == 1).then_some(0));
        assert_eq!(
            w.objective.unwrap().score,
            if seats == 2 { [0, 0] } else { [0, 5] }
        );
    }
}

#[test]
fn time_favours_more_points_or_fewer_targets_and_forfeit_wins_priority() {
    for (id, winner) in [("treasure", 1), ("sweep", 0)] {
        let mut w = board(id, 0);
        w.tick = w.rules.limit() - 1;
        w.objective.as_mut().unwrap().score = [3, 5];
        let mut other = w.clone();
        w.step(&[]);
        assert_eq!(
            w.result.unwrap(),
            ResultInfo {
                winner: Some(winner),
                reason: "time"
            }
        );
        other.objective.as_mut().unwrap().shield[0] = 30;
        other.step(&[Action {
            forfeit: true,
            ..Action::default()
        }]);
        assert_eq!(
            other.result.unwrap(),
            ResultInfo {
                winner: Some(1),
                reason: "forfeit"
            }
        );
    }
}
