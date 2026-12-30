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
fn objective_loops_keep_the_menu_and_accept_custom_music() {
    let (_, mut t, _) = board();
    for (name, old) in [("treasure", "letterpress"), ("sweep", "kite_hill")] {
        t.id = name.into();
        t.music.battle = format!("{old}_battle");
        t.music.tense = format!("{old}_tense");
        let [menu, play, tense] = tracks(&t);
        assert_eq!(menu, "jungle_menu");
        assert_eq!(play, format!("{name}_battle"));
        assert_eq!(tense, format!("{name}_tense"));
        t.music.tense = "custom_tense".into();
        assert_eq!(tracks(&t)[2], "custom_tense");
    }
}

#[test]
fn objective_contacts_follow_the_bank_and_only_the_actual_landing() {
    let (mut s, t, mut score) = board();
    s.world.objective = Some(bomber_core::Objective {
        home: [[10, 8], [0, 0]],
        score: [2, 6],
        ..Default::default()
    });
    let v = s.snapshot();
    let hit = mechanism(&s, "bug_hit", 1);
    let arrival = mechanism(&s, "bug_in", 9);
    let hits = score.frame(&s, &v, &t, [&hit, &hit], []).1;
    assert_eq!(hits.len(), 1);
    assert!(hits[0].pan < 0. && hits[0].name == "bug_hit");
    assert!(score.frame(&s, &v, &t, [], []).1.is_empty());
    let hits = score.frame(&s, &v, &t, [&arrival], []).1;
    assert_eq!(hits.len(), 1);
    assert!(hits[0].pan > 0. && hits[0].name == "bug_in");
    for name in ["gem1", "gem2", "gem3", "spill", "respawn"] {
        let e = mechanism(&s, name, 3);
        assert_eq!(score.frame(&s, &v, &t, [&e], []).1[0].name, name);
    }
    let mut e = hit;
    e.seat = Some(0);
    e.kind = EventKind::Death;
    assert_eq!(score.frame(&s, &v, &t, [&e], []).1[0].name, "knocked");
    e.kind = EventKind::End;
    assert!(score.frame(&s, &v, &t, [&e], []).1[0].pan > 0.);
}

#[test]
fn workshop_bricks_replace_breaks_only_at_the_same_place_and_tick() {
    let (s, _, mut score) = board();
    let t = Theme::load("mosaic").unwrap();
    let v = s.snapshot();
    let left = mechanism(&s, "cheese", 1);
    let right = mechanism(&s, "cheese", 11);
    let back = mechanism(&s, "shutter", 4);
    let mut front = back.clone();
    front.land = Some([front.x, front.y]);
    let mut normal = left.clone();
    normal.kind = EventKind::Break;
    normal.feature = None;
    let mut other = normal.clone();
    other.tick += 1;
    let mut door = normal.clone();
    door.x = front.x;
    let hits = score
        .frame(
            &s,
            &v,
            &t,
            [&normal, &left, &left, &right, &back, &front, &door, &other],
            [],
        )
        .1;
    let names: Vec<_> = hits.iter().map(|h| h.name.as_str()).collect();
    assert_eq!(names, ["cheese", "cheese", "shutter", "mosaic_break"]);
    assert!(hits[0].pan < -0.4 && hits[1].pan > 0.4);
    assert_eq!(
        score.frame(&s, &v, &t, [&back], []).1[0].name,
        "shutter_stop"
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
fn workshop_spike_slide_and_impact_are_distinct_and_keep_the_blast() {
    let (s, mut t, mut score) = board();
    t.id = "windsock".into();
    assert_eq!(tracks(&t)[1..], ["mosaic_battle", "mosaic_tense"]);
    let v = s.snapshot();
    let push = mechanism(&s, "spike", 1);
    let hit = mechanism(&s, "spike_hit", 10);
    let mut explosion = hit.clone();
    explosion.kind = EventKind::Explode;
    explosion.feature = None;
    let hits = score.frame(&s, &v, &t, [&push, &hit, &explosion], []).1;
    assert_eq!(hits.len(), 3);
    assert_eq!(&hits[0].name, "spike");
    assert_eq!(&hits[1].name, "spike_hit");
    assert!(hits[2].name.starts_with("blast_"));
    assert!(hits[0].pan < 0. && hits[1].pan > 0.);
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
#[ignore = "needs installed config/maps and assets"]
fn installed_roofs_only_splash_on_horizontal_stops_in_the_two_open_lanes() {
    use bomber_core::Dir;
    let (mut s, _, mut score) = board();
    let theme = Theme::load("rooftops").unwrap();
    for wide in [false, true] {
        s.phase = Phase::Menu;
        s.select_map("rooftops", wide).unwrap();
        s.phase = Phase::Play;
        let v = s.snapshot();
        let mut e = s.world.events[0].clone();
        for y in 0..9 {
            for dir in [Dir::Left, Dir::Right, Dir::Up, Dir::Down] {
                for quick in [true, false] {
                    e.dir = Some(dir);
                    e.y = y;
                    e.quick = Some(quick);
                    e.kind = EventKind::Stop;
                    let hits = score.frame(&s, &v, &theme, [&e], []).1;
                    assert_eq!(hits.len(), 1);
                    let expected = if matches!(y, 2 | 6) && matches!(dir, Dir::Left | Dir::Right) {
                        if quick { "ridge_light" } else { "ridge_stop" }
                    } else {
                        "stop"
                    };
                    assert_eq!(hits[0].name, expected);
                }
            }
        }
        e.kind = EventKind::Place;
        e.y = 2;
        assert_eq!(score.frame(&s, &v, &theme, [&e], []).1[0].name, "place");
    }
}

#[test]
fn rapid_rooftop_blasts_leave_room_for_splashes() {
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
