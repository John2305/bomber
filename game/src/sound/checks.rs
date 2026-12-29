use super::*;

fn board() -> (Session, Theme, Score) {
    let mut s = Session::with(
        bomber_core::Rules::default(),
        toml::from_str(include_str!("../../../config/zh.toml")).unwrap(),
        vec![],
        7,
    );
    s.pages.clear();
    s.phase = Phase::Play;
    (s, Theme::load("jungle").unwrap(), Score::default())
}
#[test]
fn quiet_visitors_follow_the_jungle_clock_and_yield_to_action() {
    let (s, t, mut score) = board();
    let mut v = s.snapshot();
    for (time, name, side) in [
        (1.45, "jungle_leaves", -1.),
        (3.71, "jungle_wings", 1.),
        (8.15, "jungle_wings", -1.),
    ] {
        v.clock = time - 0.04;
        score.frame(&s, &v, &t, [], []);
        v.clock = time + 0.01;
        let hits = score.frame(&s, &v, &t, [], []).1;
        assert!(hits.iter().any(|h| h.name == name && h.pan * side > 0.3));
        assert!(score.frame(&s, &v, &t, [], []).1.is_empty());
    }
    let outside = Theme::load("post_office").unwrap();
    v.clock = 1.43;
    score.frame(&s, &v, &outside, [], []);
    v.clock = 1.46;
    assert!(score.frame(&s, &v, &outside, [], []).1.is_empty());
}
#[test]
fn a_drop_moves_to_the_correct_speaker_and_never_repeats_while_paused() {
    let (mut s, t, mut score) = board();
    let mut v = s.snapshot();
    v.eggs = vec![([1, 2], 2.99)];
    assert!(score.frame(&s, &v, &t, [], []).1.is_empty());
    v.eggs[0].1 = 0.71;
    s.paused = true;
    assert!(score.frame(&s, &v, &t, [], []).1.is_empty());
    s.paused = false;
    let hit = score.frame(&s, &v, &t, [], []).1;
    assert_eq!(hit[0].name, "egg_fall");
    assert!(hit[0].pan < -0.4);
    assert!(score.frame(&s, &v, &t, [], []).1.is_empty());
    v.eggs.clear();
    let mut e = s.world.events[0].clone();
    for (kind, name) in [
        (EventKind::EggLand, "egg_crack"),
        (EventKind::EggFry, "egg_fry"),
    ] {
        e.kind = kind;
        let sound = score.frame(&s, &v, &t, [&e], []).1;
        assert!(sound.iter().any(|h| h.name == name));
    }
    v.eggs.push(([v.size[0] - 1, 2], 0.67));
    assert!(score.frame(&s, &v, &t, [], []).1[0].pan > 0.4);
}

#[test]
fn last_half_minute_and_match_point() {
    let (mut s, t, mut score) = board();
    s.score[0] = s.world.rules.wins - 1;
    let (m, h) = score.frame(&s, &s.snapshot(), &t, [], [Cue::Count(3)]);
    assert!(m.tense > 0. && m.tense < 1.);
    assert!(h.iter().any(|h| h.name == "point"));
    s.world.tick = s.world.rules.limit() - 30 * s.world.rules.tick_rate;
    let (m, h) = score.frame(&s, &s.snapshot(), &t, [], []);
    assert_eq!(m.tense, 1.);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].name, "thirty");
    assert!(score.frame(&s, &s.snapshot(), &t, [], []).1.is_empty());
    s.paused = true;
    let (m, h) = score.frame(&s, &s.snapshot(), &t, [], [Cue::Back]);
    assert!(m.pause);
    assert_eq!(h[0].name, "back");
}
#[test]
fn only_bends_strike_the_rails_and_the_gold_ball_sounds_different() {
    let (s, _, mut score) = board();
    let t = Theme::load("cue_hall").unwrap();
    let mut v = s.snapshot();
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Feature;
    e.feature = Some("other".into());
    assert!(score.frame(&s, &v, &t, [&e], []).1.is_empty());
    e.feature = Some("bend".into());
    for (quick, x, name, side) in [(false, 2, "rail", -1.), (true, 10, "rail_light", 1.)] {
        e.quick = Some(quick);
        e.px = s.world.middle([x, 2])[0];
        let hits = score.frame(&s, &v, &t, [&e], []).1;
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, name);
        assert!(hits[0].pan * side > 0.4);
    }
    e.kind = EventKind::Break;
    for gold in [false, true] {
        e.egg = Some(gold);
        let hits = score.frame(&s, &v, &t, [&e], []).1;
        assert_eq!(hits[0].name, if gold { "rack_gold" } else { "rack" });
    }
    v.actors[0].travel = 1.;
    assert!(
        score.frame(&s, &v, &t, [], []).1[0]
            .name
            .starts_with("felt_")
    );
}
#[test]
fn paper_catches_fire_and_waits_for_the_hinge_signal() {
    let (s, _, mut score) = board();
    let theme = Theme::load("shadow_theatre").unwrap();
    let mut v = s.snapshot();
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Feature;
    e.feature = Some("screen".into());
    e.px = s.world.middle([1, 0])[0];
    e.quick = Some(true);
    let mut other = e.clone();
    other.px = s.world.middle([11, 10])[0];
    other.quick = Some(false);
    let hits = score.frame(&s, &v, &theme, [&e, &e, &other], []).1;
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].name, "paper_tap");
    assert_eq!(hits[1].name, "paper_thump");
    assert!(hits[0].pan < -0.4 && hits[1].pan > 0.4);
    assert!(score.frame(&s, &v, &theme, [], []).1.is_empty());
    e.feature = Some("pivot".into());
    let hits = score.frame(&s, &v, &theme, [&e, &e], []).1;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].name, "hinge");
    e.kind = EventKind::Break;
    assert_eq!(score.frame(&s, &v, &theme, [&e], []).1[0].name, "lacquer");
    e.egg = Some(true);
    assert_eq!(score.frame(&s, &v, &theme, [&e], []).1[0].name, "lantern");
    v.actors[0].travel = 1.;
    assert!(
        score.frame(&s, &v, &theme, [], []).1[0]
            .name
            .starts_with("stage_")
    );
}

#[test]
fn a_single_press_stroke_under_multiple_pieces_of_type() {
    let (s, _, mut score) = board();
    let theme = Theme::load("letterpress").unwrap();
    let mut v = s.snapshot();
    v.features.letterpress = Some(bomber_core::Letterpress {
        rows: [3, 7],
        columns: [3, 9],
    });
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Place;
    assert_eq!(score.frame(&s, &v, &theme, [&e], []).1[0].name, "typeset");
    e.kind = EventKind::Break;
    (e.x, e.y) = (1, 2);
    let loose = score.frame(&s, &v, &theme, [&e], []).1;
    assert_eq!(loose.len(), 1);
    assert_eq!(loose[0].name, "type_loose");
    for (x, y) in [(3, 2), (2, 3), (9, 7), (9, 4)] {
        (e.x, e.y) = (x, y);
        let mut gold = e.clone();
        gold.egg = Some(true);
        let h = score.frame(&s, &v, &theme, [&e, &gold], []).1;
        let cues = h.iter().map(|a| a.name.as_str()).collect::<Vec<_>>();
        assert_eq!(cues, ["platen", "type_loose", "type_gilt"]);
    }
    v.actors[0].travel = 1.;
    assert!(
        score.frame(&s, &v, &theme, [], []).1[0]
            .name
            .starts_with("proof_")
    );
}
#[test]
fn each_side_hisses_once_per_frame_and_the_duck_squeaks() {
    let (s, _, mut score) = board();
    let t = Theme::load("bathhouse").unwrap();
    let mut v = s.snapshot();
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Feature;
    e.feature = Some("steam".into());
    e.px = s.world.middle([2, 0])[0];
    let mut right = e.clone();
    right.px = s.world.middle([10, 10])[0];
    let hits = score.frame(&s, &v, &t, [&e, &e, &right, &right], []).1;
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(|h| h.name == "steam"));
    assert!(hits[0].pan < -0.4 && hits[1].pan > 0.4);
    assert_eq!(score.frame(&s, &v, &t, [&e], []).1.len(), 1);
    e.quick = Some(true);
    for (id, sound) in [(2, "water_mist"), (3, "water_drop")] {
        e.id = Some(id);
        assert_eq!(score.frame(&s, &v, &t, [&e], []).1[0].name, sound);
    }
    e.kind = EventKind::Break;
    for duck in [false, true] {
        e.egg = Some(duck);
        let hits = score.frame(&s, &v, &t, [&e], []).1;
        assert_eq!(hits[0].name, if duck { "duck" } else { "pail" });
    }
    v.actors[0].travel = 1.;
    assert!(
        score.frame(&s, &v, &t, [], []).1[0]
            .name
            .starts_with("wet_")
    );
}
#[test]
fn sorting_desk_stamps_only_the_middle_rebound() {
    let (s, _, mut score) = board();
    let t = Theme::load("post_office").unwrap();
    let mut v = s.snapshot();
    v.features.sorting.push([2, 1]);
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Bounce;
    e.y = 1;
    for x in [0, 2, 4] {
        e.x = x;
        let (_, hits) = score.frame(&s, &v, &t, [&e], []);
        assert_eq!(hits[0].name, "bounce");
        assert_eq!(hits.iter().any(|h| h.name == "stamp"), x == 2);
    }
}
#[test]
fn a_strike_takes_the_place_of_a_footstep() {
    let (s, t, mut score) = board();
    let mut v = s.snapshot();
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Kick;
    v.actors[0].travel = 1.;
    v.actors[0].deed = Some((bomber_core::Deed::Kick, 0.02));
    let (_, h) = score.frame(&s, &v, &t, [&e], []);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].name, "kick");
    v.actors[0].deed = None;
    assert!(score.frame(&s, &v, &t, [], []).1.is_empty());
    v.actors[0].travel = 2.;
    let (_, h) = score.frame(&s, &v, &t, [], []);
    assert_eq!(h.len(), 1);
    assert!(h[0].name.starts_with("grass"));
}

#[test]
fn chain_uses_power_and_position_before_the_bomb_is_gone() {
    use crate::view::{BombView, Flight};
    let (s, t, mut score) = board();
    let mut v = s.snapshot();
    v.bombs.push(BombView {
        id: 21,
        owner: 0,
        quick: false,
        fire: 7,
        at: Vec2::ONE,
        left: 0.02,
        total: 2.5,
        triggered: true,
        flight: Flight::Rest,
    });
    score.frame(&s, &v, &t, [], []);
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Explode;
    e.id = Some(21);
    e.px = v.unit as i32;
    e.py = v.unit as i32;
    let (_, h) = score.frame(&s, &s.snapshot(), &t, [&e], []);
    assert_eq!(h.len(), 2);
    assert_eq!(h[0].name, "chain");
    assert!(h[1].name.starts_with("blast_2"));
    assert!(h[1].pan < -0.75);
    e.quick = Some(true);
    e.px = (v.size[0] - 1) * v.unit as i32;
    let (_, h) = score.frame(&s, &s.snapshot(), &t, [&e], []);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].name, "pollen");
    assert!(h[0].pan > 0.75);
}
