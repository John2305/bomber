use super::*;

// Feed the same complete XInput frames as the window, including empty ports.
const UP: u16 = 1;
const DOWN: u16 = 2;
const LEFT: u16 = 4;
const RIGHT: u16 = 8;
const START: u16 = 0x10;
const A: u16 = 0x1000;
const B: u16 = 0x2000;
const X: u16 = 0x4000;

fn sample(buttons: u16) -> PadSample {
    PadSample {
        buttons,
        ..Default::default()
    }
}

fn single(s: &mut Session, pad: PadSample) {
    s.gamepads([None, None, None, Some(pad)])
}

fn press(s: &mut Session, buttons: u16) {
    single(s, sample(buttons));
    single(s, sample(0));
}

fn pair(s: &mut Session, first: u16, second: u16) {
    s.gamepads([Some(sample(first)), None, None, Some(sample(second))])
}

#[test]
fn attached_pads_wait_for_input_and_do_not_claim_the_other_panel() {
    let mut s = Session::with(Rules::default(), Labels::new(), vec![], 7);
    pair(&mut s, A, 0);
    pair(&mut s, 0, 0);
    let drift = PadSample {
        lx: 1900,
        lt: 18,
        ..Default::default()
    };
    s.gamepads([Some(drift), None, None, Some(sample(0))]);
    assert!(!s.using_pad());
    assert_eq!(s.page(), Some(Page::Title));
    tap(&mut s, Enter);
    assert_eq!(s.page(), Some(Page::Setup));
    assert_eq!([s.pad_for(0), s.pad_for(1)], [None, None]);
    pair(&mut s, DOWN, 0);
    assert!(s.using_pad());
    assert_eq!([s.pad_for(0), s.pad_for(1)], [Some(0), None]);
    pair(&mut s, 0, 0);
    tap(&mut s, ArrowUp);
    assert!(!s.using_pad());
    assert_eq!(s.pad_for(0), None);
    s.gamepads([None; 4]);
    pair(&mut s, 0, 0);
    assert!(!s.using_pad());
    assert_eq!([s.pad_for(0), s.pad_for(1)], [None, None]);
}

#[test]
fn unplugging_an_unused_pad_does_not_interrupt_keyboard_play() {
    let mut s = open(80);
    pair(&mut s, 0, 0);
    pair(&mut s, RIGHT, 0);
    s.gamepads([Some(sample(RIGHT)), None, None, None]);
    assert!(!s.paused);
    assert_eq!(s.pad_lost(), None);
    s.advance(TICK);
    assert_eq!(last(&s)[0].dir, Dir::Right);
}

#[test]
fn workshop_field_guide_uses_the_same_cross_and_back_as_the_map_gallery() {
    let mut s = Session::with(Rules::default(), Labels::new(), vec![], 7);
    single(&mut s, sample(0));
    for key in [DOWN, DOWN, A, RIGHT] {
        press(&mut s, key);
    }
    assert_eq!(s.pages.last(), Some(&(Page::Help, 1)));
    press(&mut s, LEFT);
    assert_eq!(s.pages.last(), Some(&(Page::Help, 0)));
    press(&mut s, B);
    assert_eq!(s.row(), Some(Row::Help));
}

#[test]
fn quick_join_replaces_only_the_drivers_and_persists_local_seats() {
    let mut s = Session::with(Rules::default(), Labels::new(), vec![], 7);
    s.input[1] = 1;
    pair(&mut s, 0, 0);
    pair(&mut s, A, 0);
    pair(&mut s, 0, X);
    assert_eq!(s.input, [0, 0]);
    assert_eq!(s.roles, [0, 1]);
    assert_eq!(s.settings.last.opponents, ["", ""]);
    assert_eq!([s.pad_for(0), s.pad_for(1)], [Some(0), Some(3)]);
    assert_eq!(s.row(), Some(Row::Begin));
}

#[test]
fn one_pad_from_title_to_result_rematch_and_back() {
    let mut s = Session::with(Rules::default(), Labels::new(), vec![], 7);
    s.world.rules.wins = 1;
    s.staged = true;
    single(&mut s, sample(A));
    single(&mut s, sample(A));
    assert_eq!(s.page(), Some(Page::Title));
    single(&mut s, sample(0));
    press(&mut s, A);
    assert_eq!((s.page(), s.row()), (Some(Page::Setup), Some(Row::Begin)));
    press(&mut s, UP);
    press(&mut s, A);
    assert_eq!(s.page(), Some(Page::Maps));
    press(&mut s, B);
    press(&mut s, DOWN);
    single(&mut s, sample(A));
    s.advance(0.);
    assert_eq!(s.phase, Phase::Ready);
    // Hold through the full countdown and sixteen live ticks.
    for _ in 0..(LEAD / TICK).round() as usize + 16 {
        single(&mut s, sample(A));
        s.advance(TICK);
    }
    assert_eq!(s.phase, Phase::Play);
    assert!(s.world.bombs.is_empty());
    single(&mut s, sample(0));
    s.world.players[0].quick_left = 0;
    press(&mut s, A);
    for _ in 0..600 {
        s.advance(TICK);
        if s.page() == Some(Page::Result) {
            break;
        }
    }
    assert_eq!((s.page(), s.winner), (Some(Page::Result), Some(1)));
    assert_eq!(s.tally[0].charges, 1);
    press(&mut s, A);
    s.advance(0.);
    assert_eq!((s.phase, s.score[1]), (Phase::Ready, 0));
    press(&mut s, START);
    press(&mut s, UP);
    assert_eq!(s.row(), Some(Row::Leave));
    press(&mut s, A);
    assert_eq!(s.page(), Some(Page::Setup));
    press(&mut s, B);
    assert_eq!(s.page(), Some(Page::Title));
}

#[test]
fn two_confirms_share_one_menu_action_but_both_players_can_fire() {
    let mut s = Session::with(Rules::default(), Labels::new(), vec![], 7);
    pair(&mut s, 0, 0);
    pair(&mut s, A, A);
    pair(&mut s, A, A);
    assert_eq!(s.page(), Some(Page::Setup));
    pair(&mut s, 0, X);
    assert_eq!([s.pad_for(0), s.pad_for(1)], [Some(3), Some(0)]);
    pair(&mut s, A, A);
    s.advance(0.);
    pair(&mut s, START, START);
    assert!(s.paused);
    pair(&mut s, A, A);
    assert!(!s.paused);
    s.advance(TICK);
    assert_eq!(last(&s), [Action::default(); 2]);
    pair(&mut s, 0, 0);
    pair(&mut s, LEFT | A, RIGHT | A);
    s.advance(TICK);
    assert_eq!((last(&s)[0].dir, last(&s)[1].dir), (Dir::Right, Dir::Left));
    assert!(last(&s).iter().all(|a| a.bomb));
    assert_eq!(s.world.bombs.len(), 2);
}

#[test]
fn keyboard_and_pad_keep_independent_holds_and_hints() {
    let mut s = open(80);
    pair(&mut s, 0, 0);
    pair(&mut s, RIGHT, LEFT);
    s.advance(TICK);
    assert_eq!([s.pad_for(0), s.pad_for(1)], [Some(0), Some(3)]);
    down(&mut s, KeyS);
    tap(&mut s, Space);
    pair(&mut s, RIGHT, LEFT);
    s.advance(TICK);
    assert!(!s.using_pad());
    assert_eq!([s.pad_for(0), s.pad_for(1)], [None, Some(3)]);
    let a = last(&s)[0];
    assert_eq!((a.dir, a.alt, a.bomb), (Dir::Down, Some(Dir::Right), true));
    assert_eq!(last(&s)[1].dir, Dir::Left);
    up(&mut s, KeyS);
    pair(&mut s, RIGHT, UP);
    s.advance(TICK);
    assert!(s.using_pad());
    assert_eq!((last(&s)[0].dir, last(&s)[1].dir), (Dir::Right, Dir::Up));
    down(&mut s, KeyD);
    single(&mut s, sample(UP));
    assert!(!s.paused);
    s.advance(TICK);
    assert_eq!(last(&s)[0].dir, Dir::Right);
    up(&mut s, KeyD);
    s.advance(TICK);
    assert_eq!(last(&s)[0], Action::default());
}

#[test]
fn either_local_seat_can_use_both_layouts_and_both_pads() {
    for seat in 0..2 {
        let mut s = open(80);
        // Exercise routing with two local recording drivers, no bot process.
        s.input[1 - seat] = 1;
        pair(&mut s, 0, 0);
        for (a, b, port) in [(RIGHT, 0, 0), (0, RIGHT, 3)] {
            pair(&mut s, a, b);
            s.advance(TICK);
            assert_eq!(s.pad_for(seat), Some(port));
            assert_eq!(last(&s)[seat].dir, Dir::Right);
            assert_eq!(last(&s)[1 - seat], Action::default());
        }
        pair(&mut s, 0, 0);
        for key in [KeyS, ArrowDown] {
            tap(&mut s, key);
            s.advance(TICK);
            assert_eq!(s.pad_for(seat), None);
            assert_eq!(last(&s)[seat].dir, Dir::Down);
            assert_eq!(last(&s)[1 - seat], Action::default());
        }
    }
}

#[test]
fn either_stick_steers_with_a_dead_zone_and_diagonal_fallback() {
    let mut s = open(80);
    single(&mut s, sample(0));
    for right in [false, true] {
        let stick = |x, y| {
            if right {
                PadSample {
                    rx: x,
                    ry: y,
                    ..sample(0)
                }
            } else {
                PadSample {
                    lx: x,
                    ly: y,
                    ..sample(0)
                }
            }
        };
        for (x, y, dir, alt) in [
            (7000, -7000, Dir::Stay, None),
            (i16::MIN, 0, Dir::Left, None),
            (0, i16::MAX, Dir::Up, None),
            (0, i16::MIN, Dir::Down, None),
            (i16::MAX, 0, Dir::Right, None),
            (28000, 23000, Dir::Right, Some(Dir::Up)),
            (26000, 27000, Dir::Right, Some(Dir::Up)),
            (22000, 31000, Dir::Up, Some(Dir::Right)),
            (0, 10000, Dir::Up, None),
            (0, 0, Dir::Stay, None),
        ] {
            single(&mut s, stick(x, y));
            s.advance(TICK);
            let a = last(&s)[0];
            assert_eq!((a.dir, a.alt), (dir, alt), "right={right} x={x} y={y}");
        }
        let mut pad = stick(i16::MIN, 0);
        pad.buttons = RIGHT;
        single(&mut s, pad);
        s.advance(TICK);
        assert_eq!((last(&s)[0].dir, last(&s)[0].alt), (Dir::Right, None));
        single(&mut s, sample(0));
    }
}

#[test]
fn trigger_and_a_do_not_repeat_but_two_taps_between_ticks_survive() {
    let mut s = open(80);
    single(&mut s, sample(0));
    for (rt, buttons, bomb) in [
        (20, 0, false),
        (200, 0, true),
        (70, 0, false),
        (200, A, false),
        (0, A, false),
        (0, 0, false),
        (0, A, true),
        (0, A, false),
    ] {
        single(
            &mut s,
            PadSample {
                rt,
                ..sample(buttons)
            },
        );
        s.advance(TICK);
        assert_eq!(last(&s)[0].bomb, bomb);
    }
    single(&mut s, sample(0));
    press(&mut s, A);
    press(&mut s, A);
    for expected in [true, true, false] {
        s.advance(TICK);
        assert_eq!(last(&s)[0].bomb, expected);
    }
}

#[test]
fn unplug_keeps_the_other_seat_and_reconnect_needs_a_fresh_press() {
    for resume in [START, A] {
        let mut s = open(80);
        pair(&mut s, 0, 0);
        pair(&mut s, RIGHT, LEFT);
        s.advance(TICK);
        let tick = s.world.tick;
        // The other player's action cannot dismiss the new pause.
        single(&mut s, sample(LEFT | A));
        assert_eq!((s.paused, s.pad_lost()), (true, Some(0)));
        assert_eq!(s.pad_for(1), Some(3));
        s.advance(1.);
        assert_eq!(s.world.tick, tick);
        let reconnect = |s: &mut Session, buttons| {
            s.gamepads([None, Some(sample(buttons)), None, Some(sample(LEFT))])
        };
        reconnect(&mut s, A | START);
        reconnect(&mut s, A | START);
        assert!(s.paused);
        assert_eq!(s.pad_lost(), None);
        assert_eq!([s.pad_for(0), s.pad_for(1)], [Some(1), Some(3)]);
        reconnect(&mut s, 0);
        reconnect(&mut s, resume);
        assert!(!s.paused);
        s.advance(TICK);
        assert_eq!(last(&s)[0], Action::default());
        assert_eq!(last(&s)[1].dir, Dir::Left);
        assert!(!last(&s)[1].bomb);
        reconnect(&mut s, 0);
        reconnect(&mut s, A | DOWN);
        s.advance(TICK);
        assert!(last(&s)[0].bomb && last(&s)[0].dir == Dir::Down);
    }
}

#[test]
fn a_single_pad_swapped_to_seat_two_rejoins_the_same_seat() {
    let mut s = Session::with(Rules::default(), Labels::new(), vec![], 7);
    single(&mut s, sample(0));
    press(&mut s, A);
    press(&mut s, X);
    press(&mut s, A);
    s.advance(0.);
    single(&mut s, sample(LEFT));
    s.advance(TICK);
    assert_eq!(last(&s)[1].dir, Dir::Left);
    s.gamepads([None; 4]);
    assert_eq!(s.pad_lost(), Some(1));
    single(&mut s, sample(0));
    assert_eq!(s.pad_lost(), None);
    assert_eq!([s.pad_for(0), s.pad_for(1)], [None, Some(3)]);
    press(&mut s, START);
    down(&mut s, KeyD);
    press(&mut s, LEFT | A);
    s.advance(TICK);
    assert_eq!((last(&s)[0].dir, last(&s)[1].dir), (Dir::Right, Dir::Left));
    assert!(!last(&s)[0].bomb && last(&s)[1].bomb);
}

#[test]
fn focus_restore_accepts_held_motion_without_pausing_or_firing() {
    let mut s = open(80);
    single(&mut s, sample(0));
    single(&mut s, sample(RIGHT | A));
    s.poll_pads(false, 0.);
    s.advance(TICK);
    assert_eq!(last(&s)[0], Action::default());
    single(&mut s, sample(DOWN | START | A));
    assert!(!s.paused);
    s.advance(TICK);
    assert_eq!((last(&s)[0].dir, last(&s)[0].bomb), (Dir::Down, false));
    single(&mut s, sample(0));
    press(&mut s, A);
    s.advance(TICK);
    assert!(last(&s)[0].bomb);
}
