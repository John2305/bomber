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
