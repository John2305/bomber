use super::*;

fn enter() -> Session {
    let mut s = Session::with(Rules::default(), Labels::new(), vec![], 410);
    s.random_map = true;
    s.world.rules.wins = 4;
    s.remember();
    for k in [ArrowUp, ArrowUp, ArrowUp, Enter] {
        tap(&mut s, k)
    }
    assert_eq!(s.page(), Some(Page::Editor));
    s
}

#[test]
fn workshop_guide_opens_from_title_and_keeps_a_match_paused() {
    let mut s = Session::with(Rules::default(), Labels::new(), vec![], 7);
    for k in [ArrowDown, ArrowDown, Enter, ArrowLeft] {
        tap(&mut s, k);
    }
    assert_eq!(s.pages.last(), Some(&(Page::Help, 1)));
    tap(&mut s, KeyD);
    assert_eq!(s.pages.last(), Some(&(Page::Help, 0)));
    tap(&mut s, Enter);
    assert_eq!(s.row(), Some(Row::Help));
    s.pages.clear();
    s.phase = Phase::Play;
    s.pause();
    s.point(Row::Help);
    for k in [Enter, ArrowRight] {
        tap(&mut s, k);
    }
    assert_eq!(s.pages.last(), Some(&(Page::Help, 1)));
    tap(&mut s, Escape);
    assert_eq!(s.page(), Some(Page::Pause));
    assert!(s.paused);
    assert_eq!(s.world.tick, 0);
}

#[test]
fn a_duel_preview_keeps_the_selected_length_and_never_shrinks() {
    let mut s = enter();
    s.switch_mode();
    s.world.rules.minutes = 2;
    tap(&mut s, Space);
    tap(&mut s, Enter);
    assert!(s.testing_map() && s.world.duel.is_some());
    assert_eq!(
        (
            s.world.rules.minutes,
            s.world.rules.shrink,
            s.world.rules.wins
        ),
        (2, false, 1)
    );
}

#[test]
fn previews_borrow_the_seats_and_preserve_an_unfinished_drawing() {
    let mut s = enter();
    let before = s.settings.last.clone();
    let normal = s.world.rules.clone();
    tap(&mut s, Space);
    tap(&mut s, Enter);
    assert!(s.testing_map());
    assert_eq!(s.theme_id(), "mosaic");
    assert_eq!(s.chosen_map(), "custom_preview");
    assert_eq!(s.world.rules.wins, 1);
    let draft = s.world.rules.blueprint().unwrap();
    assert_eq!(draft.layout[2].as_bytes()[2], b'+');
    assert_eq!(draft.layout[8].as_bytes()[10], b'+');
    let serial = s.serial;
    tap(&mut s, F5);
    assert_eq!(s.serial, serial);
    s.remember();
    tap(&mut s, Escape);
    tap(&mut s, ArrowUp);
    tap(&mut s, Enter);
    assert!(!s.testing_map());
    assert_eq!(s.page(), Some(Page::Editor));
    assert_eq!(s.settings.last, before);
    assert_eq!(s.world.rules, normal);
    assert_eq!(s.chosen_map(), "random");
    assert_eq!(s.seed, 410);
    tap(&mut s, Escape);
    assert_eq!(s.row(), Some(Row::Editor));
    tap(&mut s, Enter);
    tap(&mut s, Enter);
    assert_eq!(s.world.rules.blueprint(), Some(draft));
    s.end_screen();
    assert_eq!(s.page(), Some(Page::Editor));
}

#[test]
fn pointer_placement_erase_and_undo_work_in_a_letterboxed_view() {
    let mut s = enter();
    let size = [1800., 900.];
    s.editor_pointer([900., 450.], size, false);
    assert_eq!(s.cues.last(), Some(&Cue::Editor("editor_paint")));
    s.editor_pointer([900., 450.], size, true);
    assert_eq!(s.cues.last(), Some(&Cue::Editor("editor_erase")));
    tap(&mut s, KeyZ);
    tap(&mut s, Enter);
    assert!(s.testing_map());
    assert_eq!(
        s.world.rules.blueprint().unwrap().layout[5].as_bytes()[6],
        b'E'
    );
    s.to_menu();
    tap(&mut s, KeyY);
    tap(&mut s, Enter);
    assert_eq!(
        s.world.rules.blueprint().unwrap().layout[5].as_bytes()[6],
        b'_'
    );
}

#[test]
fn pad_chords_do_not_leave_the_editor_or_paint_over_a_resized_map() {
    let mut s = enter();
    let mut send = |buttons, lt, rt| {
        s.gamepads([
            Some(PadSample {
                buttons,
                lt,
                rt,
                ..Default::default()
            }),
            None,
            None,
            None,
        ])
    };
    for bits in [0, 0x0020, 0x1020, 0, 0x1000, 0] {
        send(bits, 0, 0);
    }
    send(0, 140, 0);
    send(0, 0, 0);
    send(0, 0, 180);
    send(0, 0, 0);
    send(0x10, 0, 0);
    assert!(s.testing_map());
    assert_eq!(s.world.rules.width, 17);
    assert_eq!(s.world.rules.boxes, 2);
}

#[test]
fn seeded_rounds_change_while_replaying_keeps_the_recorded_drawing() {
    let mut s = Session::with(Rules::default(), Labels::new(), vec![], 2026);
    let mut r = s.world.rules.clone();
    r.select_mosaic(0).unwrap();
    s.world.rules = r;
    s.map = "mosaic".into();
    s.begin();
    assert_eq!(
        s.world.rules.blueprint().unwrap(),
        bomber_core::mosaic::Blueprint::generate(2027).unwrap()
    );
    let first = s.world.rules.clone();
    s.next_round(first.clone(), false);
    let second = s.world.rules.clone();
    assert_eq!(
        second.blueprint().unwrap(),
        bomber_core::mosaic::Blueprint::generate(2028).unwrap()
    );
    assert_ne!(first.blueprint(), second.blueprint());
    s.playback = true;
    s.seed = 91;
    s.again();
    assert_eq!(s.world.rules, second);
}

#[test]
#[ignore = "needs an isolated installation with writable maps and replays"]
fn saved_workshop_maps_play_from_the_catalogue_and_from_an_embedded_replay() {
    let mut s = enter();
    s.maps = boards::installed(&s.world.rules);
    let old = s.maps.clone();
    assert!(old.contains(&"mosaic".into()));
    for key in [
        KeyQ, KeyQ, KeyQ, KeyQ, Space, // prism
        KeyQ, KeyR, ArrowRight, ArrowRight, ArrowDown, ArrowDown, Space, // wind
    ] {
        tap(&mut s, key);
    }
    tap(&mut s, F5);
    assert_eq!(s.cues.last(), Some(&Cue::Editor("editor_save")));
    let id = s.maps.iter().find(|id| !old.contains(id)).unwrap().clone();
    let board = bomber_core::workshop::load(&id).unwrap();
    assert_eq!(board.features.prisms.len(), 2);
    assert_eq!(board.features.breeze.unwrap().dir, Dir::Right);
    tap(&mut s, Tab);
    tap(&mut s, F9);
    tap(&mut s, Enter);
    assert_eq!(s.cues.last(), Some(&Cue::Editor("editor_load")));
    tap(&mut s, Enter);
    assert_eq!(s.world.rules.blueprint(), Some(board.clone()));
    s.to_menu();
    tap(&mut s, Escape);
    s.select_map(&id, false).unwrap();
    assert_eq!(s.theme_id(), "mosaic");
    s.begin();
    assert_eq!(s.world.rules.blueprint(), Some(board.clone()));
    let path = s
        .record
        .save(Path::new("replays"), &s.world.rules, 0, 1)
        .unwrap();
    let own = format!("maps/{}.toml", id.strip_prefix("custom_").unwrap());
    std::fs::remove_file(own).unwrap();
    let mut r = Rules::default();
    Replay::read(&path, &mut r).unwrap();
    assert_eq!(r.blueprint(), Some(board));
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "needs an isolated installation with Basic"]
fn workshop_basic_can_join_a_test_and_each_published_board() {
    use std::time::{Duration, Instant};
    let mut s = Session::for_recording();
    assert_eq!(
        s.map_cards().take(4).collect::<Vec<_>>(),
        ["jungle", "jungle_pixel", "windsock", "mosaic"]
    );
    let basic = s.bots.iter().position(|bot| bot.name == "Basic").unwrap() + 1;
    s.input = vec![0, basic];
    for name in [
        "custom_preview",
        "windsock",
        "mosaic",
        "pinwheel",
        "cloudstep",
        "shuttle",
    ] {
        assert!(s.language.contains_key(&format!("map_{name}")));
        if name == "custom_preview" {
            s.open(Page::Editor);
            tap(&mut s, Space);
            tap(&mut s, Enter);
        } else {
            assert!(s.maps.iter().any(|m| m == name));
            s.select_map(name, false).unwrap();
            s.begin();
        }
        assert_eq!(s.world.rules.map_id(), name);
        let start = Instant::now();
        while s.phase == Phase::Loading && start.elapsed() < Duration::from_secs(32) {
            s.advance(1. / 60.);
            std::thread::sleep(Duration::from_millis(2));
        }
        eprintln!("{name}: {:?} after {:?}", s.phase, start.elapsed());
        assert_eq!(s.phase, Phase::Ready);
        s.play();
        for _ in 0..18 {
            s.advance(1. / 60.);
            std::thread::sleep(Duration::from_millis(8));
        }
        assert!(s.world.tick > 0);
        let stats = s.driver_stats();
        assert_eq!((stats[1].invalid, stats[1].crashes), (0, 0));
        s.to_menu();
    }
}
