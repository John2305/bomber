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

fn mechanism(s: &Session, name: &str, x: i32) -> Event {
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Feature;
    e.feature = Some(name.to_owned());
    e.x = x;
    e.y = 2;
    [e.px, e.py] = s.world.middle([x, e.y]);
    e
}

#[test]
fn duel_knockouts_and_respawns_follow_the_correct_positions() {
    let (mut s, t, mut score) = board();
    s.world.duel = Some(bomber_core::Duel {
        home: [[10, 8], [0, 0]],
        left: 6000,
        ..Default::default()
    });
    let v = s.snapshot();
    let mut hit = mechanism(&s, "respawn", 1);
    let hits = score.frame(&s, &v, &t, [&hit], []).1;
    assert!(hits[0].pan < 0. && hits[0].name == "respawn");
    hit.seat = Some(0);
    hit.kind = EventKind::Death;
    assert_eq!(score.frame(&s, &v, &t, [&hit], []).1[0].name, "knocked");
    hit.kind = EventKind::End;
    assert!(score.frame(&s, &v, &t, [&hit], []).1[0].pan > 0.);
}

#[test]
fn last_ten_ticks_do_not_repeat_and_reset_in_overtime() {
    let (mut s, t, mut score) = board();
    let v = s.snapshot();
    s.world.duel = Some(bomber_core::Duel::default());
    for overtime in [false, true] {
        let mut ticks = Vec::new();
        let mut extra = 0;
        for n in (1..=660).rev() {
            let d = s.world.duel.as_mut().unwrap();
            d.left = n;
            d.overtime = overtime;
            for _ in 0..2 {
                for hit in score.frame(&s, &v, &t, [], []).1 {
                    match hit.name.as_str() {
                        "duel_tick" | "duel_final" => ticks.push((n, hit.name)),
                        "duel_extra" => extra += 1,
                        _ => {}
                    }
                }
            }
        }
        assert_eq!(ticks.len(), 10);
        assert_eq!(ticks[0], (600, "duel_tick".to_owned()));
        assert_eq!(ticks[7], (180, "duel_final".to_owned()));
        assert_eq!(extra, u32::from(overtime));
    }
}

#[test]
fn spray_and_prism_are_audible_on_every_theme() {
    let (s, t, mut score) = board();
    let v = s.snapshot();
    for name in [
        "prism",
        "spray_warning",
        "spray_on",
        "spray_fade",
        "spray_off",
        "fizzle",
    ] {
        let e = mechanism(&s, name, 1);
        let hits = score.frame(&s, &v, &t, [&e], []).1;
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, name);
        if name.starts_with("spray_") {
            assert_eq!(hits[0].pan, 0.);
        }
    }
}

#[test]
fn paired_contacts_keep_each_boards_material_and_wet_rules() {
    let (s, _, mut score) = board();
    let v = s.snapshot();
    for (id, kind, name) in [
        ("cue_hall", "prism", "cue_strike"),
        ("windsock", "prism", "prism"),
        ("bathhouse", "bend", "channel_bend"),
        ("pinwheel", "bend", "paper_bend"),
        ("cloudstep", "spray_on", "cloud_rain"),
        ("cloudstep", "spray_fade", "spray_fade"),
        ("cloudstep", "fizzle", "fizzle"),
        ("shuttle", "snag", "shuttle_catch"),
        ("shuttle", "prism", "shuttle_strike"),
        ("mosaic", "bend", "rail"),
    ] {
        let t = Theme::load(id).unwrap();
        let hits = score.frame(&s, &v, &t, [&mechanism(&s, kind, 4)], []).1;
        assert_eq!(hits.len(), 1, "{id} {kind}");
        assert_eq!(hits[0].name, name);
    }
}

#[test]
fn only_charges_carried_over_a_cord_get_the_rising_slide() {
    let (s, _, mut score) = board();
    let t = Theme::load("kite_hill").unwrap();
    let v = s.snapshot();
    let gust = mechanism(&s, "breeze", 0);
    let mut crossing = mechanism(&s, "wind_over_line", 1);
    crossing.land = Some([2, 2]);
    let hits = score.frame(&s, &v, &t, [&gust, &crossing], []).1;
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[2].name, "cord_lift");
    assert!(hits[2].pan < -0.25);
    assert!(
        score
            .frame(&s, &v, &t, [&gust], [])
            .1
            .iter()
            .all(|hit| hit.name != "cord_lift")
    );
}

#[test]
fn workshop_wind_warns_once_and_crosses_from_upwind_to_downwind() {
    use bomber_core::Dir;
    let (mut s, t, mut score) = board();
    let v = s.snapshot();
    for (dir, sign) in [(Dir::Right, 1.), (Dir::Left, -1.)] {
        let mut e = mechanism(&s, "breeze_warning", 0);
        e.dir = Some(dir);
        let warn = score.frame(&s, &v, &t, [&e, &e], []).1;
        assert_eq!(warn.len(), 1);
        assert_eq!((&*warn[0].name, warn[0].rate), ("breeze_warning", 1.));
        assert!(warn[0].pan * sign < 0.);
        assert!(score.frame(&s, &v, &t, [], []).1.is_empty());
        e.feature = Some("breeze".into());
        let gust = score.frame(&s, &v, &t, [&e, &e], []).1;
        assert_eq!(gust.len(), 2);
        assert_eq!(&gust[0].name, "breeze");
        assert_eq!(&gust[1].name, "breeze_tail");
        assert!(gust[0].pan * sign < -0.5 && gust[1].pan * sign > 0.5);
    }
    let e = mechanism(&s, "breeze_warning", 1);
    s.paused = true;
    assert!(score.frame(&s, &v, &t, [&e], []).1.is_empty());
    s.paused = false;
    s.league.skipping = true;
    assert!(score.frame(&s, &v, &t, [&e], []).1.is_empty());
}

#[test]
fn arena_skip_keeps_keys_and_music_but_not_skipped_actions() {
    let (mut s, t, mut score) = board();
    let mut v = s.snapshot();
    v.actors[0].stance = Stance::Push;
    s.league.skipping = true;
    let (bed, hits) = score.frame(&s, &v, &t, [], [Cue::Change, Cue::Count(0)]);
    assert!(bed.battle > 0. && !bed.pause);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].name, "change");
    s.league.skipping = false;
    let hits = score.frame(&s, &v, &t, [], []).1;
    assert!(hits.iter().any(|h| h.name == "push"));
}

#[test]
fn reserved_keys_and_actor_pushes_use_separate_cues() {
    let (mut s, t, mut score) = board();
    let mut v = s.snapshot();
    s.paused = true;
    let (bed, hits) = score.frame(&s, &v, &t, [], [Cue::Reserved]);
    assert!(bed.pause);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].name, "back");
    assert_eq!(hits[1].name, mix::RESERVED_PUSH);
    s.paused = false;
    v.actors[0].stance = Stance::Push;
    let hits = score.frame(&s, &v, &t, [], []).1;
    assert!(hits.iter().any(|h| h.name == "push"));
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
fn the_drum_layer_yields_to_the_end_of_a_round() {
    let (mut s, t, mut score) = board();
    let mut v = s.snapshot();
    s.score[0] = s.world.rules.wins - 1;
    assert!(score.frame(&s, &v, &t, [], []).0.tense > 0.);
    for phase in [Phase::Break, Phase::Over] {
        v.phase = phase;
        assert_eq!(score.frame(&s, &v, &t, [], []).0.tense, 0.);
    }
}

#[test]
fn roofs_use_tile_clay_and_gutter_recordings() {
    let (s, _, mut score) = board();
    let theme = Theme::load("rooftops").unwrap();
    let mut v = s.snapshot();
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Break;
    let jar = score.frame(&s, &v, &theme, [&e], []).1;
    assert_eq!(jar[0].name, "wet_jar");
    e.kind = EventKind::Kick;
    let kick = score.frame(&s, &v, &theme, [&e], []).1;
    assert_eq!(kick[0].name, "slate_kick");
    assert!(kick[0].gain > 2. * jar[0].gain);
    e.kind = EventKind::Break;
    e.egg = Some(true);
    assert_eq!(score.frame(&s, &v, &theme, [&e], []).1[0].name, "gold_lamp");
    v.actors[0].travel = 1.;
    assert!(
        score.frame(&s, &v, &theme, [], []).1[0]
            .name
            .starts_with("slate_")
    );
    for (at, name, pan) in [(0.4, "gutter_0", 1.), (4.1, "gutter_1", -1.)] {
        v.clock = at;
        let hits = score.frame(&s, &v, &theme, [], []).1;
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, name);
        assert!(hits[0].pan * pan > 0.5);
        assert!(score.frame(&s, &v, &theme, [], []).1.is_empty());
    }
}

#[test]
fn rapid_rooftop_blasts_stay_under_control() {
    let (s, _, mut score) = board();
    let theme = Theme::load("rooftops").unwrap();
    let mut v = s.snapshot();
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Explode;
    e.quick = Some(false);
    let mut blast = |t: f32| {
        v.clock = t;
        score.frame(&s, &v, &theme, [&e], []).1[0].gain
    };
    let first = blast(0.);
    assert!(blast(0.067) < first * 0.70);
    assert!(blast(0.134) < first * 0.70);
    assert_eq!(blast(0.34), first);
}

#[test]
fn cord_speaks_once_in_place_of_its_stop() {
    let (s, _, mut score) = board();
    let theme = Theme::load("kite_hill").unwrap();
    let v = s.snapshot();
    let mut stop = s.world.events[0].clone();
    stop.kind = EventKind::Stop;
    stop.id = Some(7);
    stop.px = s.world.middle([3, 0])[0];
    let mut caught = stop.clone();
    caught.kind = EventKind::Feature;
    caught.feature = Some("snag".into());
    let hits = score.frame(&s, &v, &theme, [&stop, &caught], []).1;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].name, "twang");
    assert!(hits[0].pan < -0.3);
    assert_eq!(score.frame(&s, &v, &theme, [&stop], []).1[0].name, "stop");
    caught.id = Some(8);
    caught.px = s.world.middle([9, 10])[0];
    caught.quick = Some(true);
    let pair = score.frame(&s, &v, &theme, [&stop, &caught], []).1;
    assert_eq!(pair.len(), 2);
    assert_eq!(pair[0].name, "stop");
    assert_eq!(pair[1].name, "twang_light");
    assert!(pair[1].pan > 0.3);
    assert!(score.frame(&s, &v, &theme, [], []).1.is_empty());
}

#[test]
fn nearby_chain_hits_yield_to_the_cord_then_recover() {
    let (s, _, mut score) = board();
    let theme = Theme::load("kite_hill").unwrap();
    let mut v = s.snapshot();
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Explode;
    e.quick = Some(false);
    let mut blast = |t: f32| {
        v.clock = t;
        score.frame(&s, &v, &theme, [&e], []).1[0].gain
    };
    let first = blast(0.);
    assert!(blast(4. / 60.) < first * 0.75);
    assert!(blast(6. / 60.) < first * 0.75);
    assert_eq!(blast(0.31), first);
}

#[test]
fn grass_paper_and_gold_spools_sound_different() {
    let (s, _, mut score) = board();
    let theme = Theme::load("kite_hill").unwrap();
    let mut v = s.snapshot();
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Break;
    assert_eq!(
        score.frame(&s, &v, &theme, [&e], []).1[0].name,
        "paper_fold"
    );
    e.egg = Some(true);
    assert_eq!(score.frame(&s, &v, &theme, [&e], []).1[0].name, "spool");
    v.actors[0].travel = 1.;
    assert!(
        score.frame(&s, &v, &theme, [], []).1[0]
            .name
            .starts_with("turf_")
    );
}

#[test]
fn dockyard_footfalls_crates_and_backwash_have_their_own_sources() {
    let (s, _, mut score) = board();
    let theme = Theme::load("dockyard").unwrap();
    let mut v = s.snapshot();
    let mut e = s.world.events[0].clone();
    e.kind = EventKind::Break;
    assert_eq!(
        score.frame(&s, &v, &theme, [&e], []).1[0].name,
        "fish_crate"
    );
    e.egg = Some(true);
    assert_eq!(score.frame(&s, &v, &theme, [&e], []).1[0].name, "buoy_bell");
    v.actors[0].travel = 1.;
    assert!(
        score.frame(&s, &v, &theme, [], []).1[0]
            .name
            .starts_with("plank_")
    );
    for (time, name, side) in [(0.35, "lapping_0", -1.), (4.62, "lapping_1", 1.)] {
        v.clock = s.lead as f32 + time - 0.02;
        assert!(score.frame(&s, &v, &theme, [], []).1.is_empty());
        v.clock = s.lead as f32 + time + 0.01;
        let hits = score.frame(&s, &v, &theme, [], []).1;
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, name);
        assert!(hits[0].pan * side > 0.3);
        assert!(score.frame(&s, &v, &theme, [], []).1.is_empty());
    }
}

#[test]
fn waves_wait_for_a_lull_and_stop_for_the_last_thirty_seconds() {
    let (mut s, _, mut score) = board();
    let theme = Theme::load("dockyard").unwrap();
    let mut v = s.snapshot();
    s.world.rules.minutes = 1;
    let halfway = s.world.rules.tick_rate * 30;
    v.clock = s.lead as f32 + 0.51;
    v.flames.push(crate::view::FlameView {
        bomb: 1,
        owner: 0,
        quick: false,
        at: [3, 1],
        dir: bomber_core::Dir::Right,
        reach: 1,
        tip: true,
        age: 0.02,
        left: 0.27,
    });
    assert!(score.frame(&s, &v, &theme, [], []).1.is_empty());
    v.flames.clear();
    v.clock += 0.3;
    assert_eq!(score.frame(&s, &v, &theme, [], []).1[0].name, "lapping_0");
    v.clock += 0.6;
    assert!(score.frame(&s, &v, &theme, [], []).1.is_empty());
    s.world.tick = halfway;
    let hits = score.frame(&s, &v, &theme, [], []).1;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].name, "thirty");
    s.world.tick += s.world.rules.tick_rate;
    v.clock = s.lead as f32 + 31.;
    assert!(score.frame(&s, &v, &theme, [], []).1.is_empty());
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
    e.feature = Some("fizzle".into());
    e.px = s.world.middle([2, 0])[0];
    let mut right = e.clone();
    right.px = s.world.middle([10, 10])[0];
    let hits = score.frame(&s, &v, &t, [&e, &e, &right, &right], []).1;
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(|h| h.name == "fizzle"));
    assert!(hits[0].pan < -0.4 && hits[1].pan > 0.4);
    assert_eq!(score.frame(&s, &v, &t, [&e], []).1.len(), 1);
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
