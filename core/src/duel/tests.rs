use super::*;

fn arena(rotation: usize) -> World {
    let rules = Rules {
        duel: true,
        eggs: false,
        minutes: 3,
        ..Rules::default()
    };
    let mut w = World::new(rules, 42, rotation);
    w.tiles.fill(Tile::Floor);
    w.hidden.fill(None);
    w
}

fn advance(w: &mut World, steps: u32) {
    for _ in 0..steps {
        w.step(&[]);
    }
}

fn burn(w: &mut World, at: Point, owner: usize) {
    w.flames.push(Flame {
        at,
        owner,
        left: 1,
        quick: false,
        bomb: 99,
        dir: Dir::Stay,
        reach: 0,
        tip: true,
    });
}

fn hit(w: &mut World, seat: usize, owner: usize) {
    let at = w.at(w.players[seat].pos);
    burn(w, at, owner);
}

fn charge(w: &mut World, at: Point, fuse: u32) {
    w.bombs.push(Bomb {
        id: w.next,
        pos: w.middle(at),
        owner: 0,
        fire: 2,
        fuse,
        quick: false,
        motion: Motion::Rest,
        triggered: false,
        total: fuse,
        since: w.tick,
        settling: false,
    });
    w.next += 1;
}

#[test]
fn one_round_with_drops_and_no_shrink_changes_only_duels() {
    let mut classic = Rules::default();
    let before = classic.clone();
    classic.apply_duel_settings();
    assert_eq!(classic, before);
    assert!(World::new(classic, 0, 0).duel.is_none());
    for (minutes, expected) in [(0, 3), (2, 2), (3, 3), (5, 5), (10, 3)] {
        let rules = Rules {
            duel: true,
            minutes,
            wins: 3,
            shrink: true,
            eggs: true,
            ..Rules::default()
        };
        let w = World::new(rules, 0, 1);
        assert_eq!((w.rules.minutes, w.rules.wins), (expected, 1));
        assert!(w.rules.eggs && !w.rules.shrink && w.growth.is_empty());
        let d = w.duel.unwrap();
        assert_eq!(d.home, [w.rules.spawns[1], w.rules.spawns[0]]);
        assert_eq!(d.left, expected * 60 * w.rules.tick_rate);
        assert_eq!(
            toml::from_str::<Duel>(&toml::to_string(&d).unwrap()).unwrap(),
            d
        );
    }
}

#[test]
fn duel_shortens_the_opening_without_erasing_fixed_crates_or_pickups() {
    let mut r = Rules::default();
    let count = |w: &World| {
        w.tiles
            .iter()
            .filter(|t| matches!(t, Tile::Box | Tile::Egg))
            .count()
    };
    let before = World::new(r.clone(), 77, 0);
    assert_eq!(count(&before), 81);
    let digest = r.digest();
    r.duel = true;
    let faster = World::new(r.clone(), 77, 0);
    assert_eq!(count(&faster), 61);
    assert_eq!(
        faster.hidden.iter().flatten().count(),
        before.hidden.iter().flatten().count()
    );
    let mut public = r.clone();
    public.boxes = r.opening_boxes();
    assert_eq!(r.digest(), public.digest());
    assert_eq!(faster.tiles, World::new(public, 77, 0).tiles);
    r.duel = false;
    assert_eq!(r.digest(), digest);
    assert_eq!(World::new(r.clone(), 77, 0).tiles, before.tiles);
    r.duel = true;
    r.per_half = vec![12, 11, 10];
    assert_eq!(r.opening_boxes(), 66);
    r.map.layout = vec!["+".repeat(68)];
    assert_eq!(r.opening_boxes(), 72);
}

#[test]
fn live_charge_scores_after_death_and_respawn_preserves_upgrades() {
    let mut w = arena(0);
    let hz = w.rules.tick_rate;
    w.players[0].bombs = 3;
    w.players[0].fire = 4;
    w.players[0].speed += w.rules.speed_gain;
    w.players[0].quick_left = 0;
    let speed = w.players[0].speed;
    w.players[1].pos = w.middle([2, 0]);
    let crate_index = w.index([1, 1]);
    w.tiles[crate_index] = Tile::Box;
    charge(&mut w, [1, 0], 2);
    hit(&mut w, 0, 0);
    hit(&mut w, 0, 0);
    w.step(&[]);
    let d = w.duel.unwrap();
    assert_eq!((d.score, d.self_kills), ([0, 1], [1, 0]));
    assert_eq!(d.respawn, [2 * hz, 0]);
    assert_eq!(w.free(0), 2);
    assert!(w.ending.is_none() && w.result.is_none());
    w.step(&[]);
    assert_eq!(w.duel.unwrap().score, [1, 1]);
    assert!(w.bombs.is_empty() && w.players.iter().all(|p| !p.alive));
    advance(&mut w, 2 * hz - 2);
    assert_eq!(w.duel.unwrap().respawn, [1, 2]);
    assert_eq!(w.tile([1, 1]), Tile::Floor);
    w.step(&[]);
    let p = &w.players[0];
    assert!(p.alive && !p.self_kill && !w.players[1].alive);
    assert_eq!((p.bombs, p.fire, p.speed, p.quick_left), (3, 4, speed, 0));
    let shield = hz * 3 / 2;
    assert_eq!(w.duel.unwrap().shield, [shield, 0]);
    assert!(w.events.iter().any(|e| {
        e.feature.as_deref() == Some("respawn") && e.seat == Some(0) && e.ticks == Some(shield)
    }));
    advance(&mut w, shield - 2);
    hit(&mut w, 0, 1);
    w.step(&[]);
    assert!(w.players[0].alive);
    assert_eq!(w.duel.unwrap().shield[0], 1);
    hit(&mut w, 0, 1);
    w.step(&[]);
    assert!(!w.players[0].alive);
    assert_eq!(w.duel.unwrap().score, [1, 2]);
    assert_eq!(w.duel.unwrap().self_kills, [1, 0]);
}

#[test]
fn gifts_only_affect_score_and_trades_end_both_streaks() {
    for lead in 0..2 {
        let mut w = arena(lead);
        let wait = 4 * w.rules.tick_rate;
        let other = 1 - lead;
        for owner in [lead, other] {
            hit(&mut w, other, owner);
            w.step(&[]);
            advance(&mut w, wait);
        }
        assert_eq!(w.duel.unwrap().streak[lead], 1);
        hit(&mut w, 0, 1);
        hit(&mut w, 1, 0);
        w.step(&[]);
        let d = w.duel.unwrap();
        assert_eq!((d.score[lead], d.score[other]), (3, 1));
        assert_eq!((d.self_kills[lead], d.self_kills[other]), (0, 1));
        assert_eq!((d.best[lead], d.best[other]), (2, 1));
        assert_eq!(d.streak, [0, 0]);
    }
}

#[test]
fn return_uses_farther_corner_and_avoids_fire_and_charges_after_rotation() {
    for rotation in 0..2 {
        let mut w = arena(rotation);
        let [near, far] = w.duel.unwrap().home;
        let wait = 2 * w.rules.tick_rate;
        hit(&mut w, 0, 1);
        w.step(&[]);
        advance(&mut w, wait - 1);
        w.players[1].pos = w.middle(near);
        let mut clear = w.clone();
        clear.step(&[]);
        assert_eq!(clear.at(clear.players[0].pos), far);
        let inward = if far[0] == 0 { 1 } else { -1 };
        burn(&mut w, far, 1);
        charge(&mut w, [far[0] + inward, far[1]], 120);
        w.step(&[]);
        assert_eq!(w.at(w.players[0].pos), [far[0], far[1] + inward]);
        assert!(w.players[0].alive);
    }
}

#[test]
fn simultaneous_returns_wait_for_two_cells_and_respect_rotation() {
    for rotation in 0..2 {
        let mut w = arena(rotation);
        let wait = 2 * w.rules.tick_rate;
        hit(&mut w, 0, 1);
        hit(&mut w, 1, 0);
        w.step(&[]);
        w.tiles.fill(Tile::Wall);
        w.tiles[0] = Tile::Floor;
        advance(&mut w, wait);
        assert_eq!(w.duel.unwrap().respawn, [1, 1]);
        assert!(w.players.iter().all(|p| !p.alive));
        *w.tiles.last_mut().unwrap() = Tile::Floor;
        w.step(&[]);
        assert_eq!(w.duel.unwrap().score, [1, 1]);
        for p in &w.players {
            assert!(p.alive);
            assert_eq!(w.at(p.pos), w.duel.unwrap().home[p.seat]);
        }
    }
}

#[test]
fn only_successful_attacks_remove_protection_before_the_fire_check() {
    for kind in [EventKind::Place, EventKind::Throw, EventKind::Kick] {
        let mut w = arena(0);
        let mut action = Action {
            bomb: true,
            ..Action::default()
        };
        if kind == EventKind::Kick {
            charge(&mut w, [1, 0], 100);
            action.dir = Dir::Right;
            action.bomb = false;
        } else if kind == EventKind::Throw {
            w.tiles[1] = Tile::Pillar;
            action.dir = Dir::Right;
            w.step(&[Action {
                bomb: false,
                ..action
            }]);
        }
        w.duel.as_mut().unwrap().shield = [90, 90];
        hit(&mut w, 0, 1);
        w.step(&[action]);
        assert!(w.events.iter().any(|e| e.kind == kind));
        assert_eq!(w.duel.unwrap().shield, [0, 89]);
        assert!(!w.players[0].alive);
    }
    let mut w = arena(0);
    w.players[1].pos = w.players[0].pos;
    w.duel.as_mut().unwrap().shield = [90, 90];
    hit(&mut w, 0, 1);
    w.step(
        &[Action {
            bomb: true,
            ..Action::default()
        }; 2],
    );
    assert!(w.bombs.is_empty() && w.players.iter().all(|p| p.alive));
    assert_eq!(w.duel.unwrap().shield, [89, 89]);
}

#[test]
fn regulation_counts_the_last_tick_and_forfeit_never_awards_a_point() {
    let mut w = arena(0);
    w.tick = w.rules.limit() - 1;
    let mut quit = w.clone();
    quit.duel.as_mut().unwrap().shield[1] = 10;
    quit.step(&[
        Action::default(),
        Action {
            forfeit: true,
            ..Action::default()
        },
    ]);
    assert_eq!(quit.duel.unwrap().score, [0, 0]);
    assert_eq!(
        quit.result,
        Some(ResultInfo {
            winner: Some(0),
            reason: "forfeit"
        })
    );
    let mut tied = w.clone();
    tied.duel.as_mut().unwrap().score = [1, 0];
    hit(&mut tied, 0, 0);
    tied.step(&[]);
    assert!(tied.result.is_none() && tied.duel.unwrap().overtime);
    hit(&mut tied, 1, 0);
    tied.step(&[]);
    assert_eq!(tied.duel.unwrap().score, [2, 1]);
    assert_eq!(
        tied.result,
        Some(ResultInfo {
            winner: Some(0),
            reason: "overtime"
        })
    );
    hit(&mut w, 0, 1);
    w.step(&[]);
    assert_eq!(w.duel.unwrap().left, 0);
    assert_eq!(
        w.result,
        Some(ResultInfo {
            winner: Some(1),
            reason: "time"
        })
    );
}

#[test]
fn overtime_allows_trades_and_stops_exactly_at_one_minute() {
    let mut w = arena(1);
    let minute = 60 * w.rules.tick_rate;
    w.tick = w.rules.limit() - 1;
    w.step(&[]);
    let d = w.duel.unwrap();
    assert!(d.overtime && w.result.is_none());
    assert_eq!(d.left, minute);
    hit(&mut w, 0, 1);
    hit(&mut w, 1, 0);
    w.step(&[]);
    assert_eq!(w.duel.unwrap().score, [1, 1]);
    assert!(w.result.is_none());
    advance(&mut w, minute - 2);
    assert_eq!(w.duel.unwrap().left, 1);
    let mut decisive = w.clone();
    hit(&mut decisive, 1, 1);
    decisive.step(&[]);
    assert_eq!(decisive.duel.unwrap().score, [2, 1]);
    assert_eq!(
        decisive.result,
        Some(ResultInfo {
            winner: Some(0),
            reason: "overtime"
        })
    );
    hit(&mut w, 0, 1);
    hit(&mut w, 1, 0);
    w.step(&[]);
    assert_eq!(w.tick, w.rules.limit() + minute);
    assert_eq!(w.duel.unwrap().left, 0);
    assert_eq!(w.duel.unwrap().score, [2, 2]);
    assert_eq!(
        w.result,
        Some(ResultInfo {
            winner: None,
            reason: "draw"
        })
    );
    assert_eq!(
        w.events.iter().filter(|e| e.kind == EventKind::End).count(),
        1
    );
}
