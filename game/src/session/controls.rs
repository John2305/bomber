use super::*;

const SPEEDS: [i32; 4] = [80, 96, 112, 128];
const RATES: [f64; 5] = [60., 90., 120., 143., 240.];

#[test]
fn circle_place_run_kick_follow_throw_turn_and_pass_close() {
    for speed in SPEEDS {
        for hz in RATES {
            let (r, script) = handling::route(speed, 0.2);
            let mut s = Session::with(
                r,
                toml::from_str(include_str!("../../../config/zh.toml")).unwrap(),
                vec![],
                4,
            );
            start(&mut s);
            s.advance(0.);
            let mut keys: Vec<_> = script
                .into_iter()
                .flat_map(|(a, k, b)| [(a, k, true), (b, k, false)])
                .collect();
            keys.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut keys = keys.into_iter().peekable();
            let mut tiles = [vec![], vec![]];
            let mut now = 0.;
            let mut passed = false;
            let mut turned = false;
            let mut left = false;
            let mut shots = [0; 2];
            while now < 6. && s.phase == Phase::Play {
                now += 1. / hz;
                while let Some(k) = keys.next_if(|k| k.0 <= now) {
                    s.key(k.1, k.2, false);
                }
                let t = s.world.tick;
                s.advance(1. / hz);
                if s.world.tick == t {
                    continue;
                }
                for (i, p) in s.world.players.iter().enumerate() {
                    let at = s.world.at(p.pos);
                    if tiles[i].last() != Some(&at) {
                        tiles[i].push(at);
                    }
                    shots[i] += usize::from(last(&s)[i].bomb);
                }
                let a = &s.world.players[0];
                if s.world.events.iter().any(|e| e.kind == EventKind::Place) {
                    left = a.moving && a.dir == Dir::Left;
                }
                if s.world.bombs.iter().any(|b| {
                    b.owner == 1 && b.motion == Motion::Rest && s.world.at(b.pos) == [11, 8]
                }) {
                    passed |= s.world.at(s.world.players[1].pos) == [12, 8];
                }
                if s.world
                    .bombs
                    .iter()
                    .any(|b| b.owner == 1 && matches!(b.motion, Motion::Air { .. }))
                {
                    turned |= s.world.players[1].dir == Dir::Right;
                }
            }
            let check = [
                left,
                s.tally[0].kicks == 1,
                s.tally[1].throws == 1,
                passed,
                turned,
                s.world.players.iter().all(|p| p.alive),
                shots == [1, 1],
            ];
            assert_eq!(check, [true; 7], "speed {speed} at {hz} Hz {tiles:?}");
            let mut path = tiles[0].iter();
            for cell in [
                [2, 0],
                [2, 2],
                [0, 2],
                [0, 0],
                [2, 0],
                [1, 0],
                [3, 0],
                [4, 2],
                [6, 2],
            ] {
                assert!(
                    path.any(|&at| at == cell),
                    "{cell:?} missed at {speed} {hz} Hz"
                );
            }
        }
    }
}

#[test]
fn acknowledge_steering_on_the_first_frame_and_measure_until_displacement() {
    for hz in RATES {
        let mut longest = [0_f64; 3];
        for speed in SPEEDS {
            let mut s = open(speed);
            for offset in 0..48 {
                for _ in 0..offset % 9 {
                    s.advance(1. / hz);
                }
                s.world.players[0].pos = s.world.middle([4, 4]);
                s.previous = s.world.clone();
                let start = s.world.players[0].pos;
                let at = s.snapshot().actors[0].at;
                let first = s.world.tick;
                let when = (offset as f64 + 0.5) / 48. / hz;
                down(&mut s, KeyD);
                let mut stepped = false;
                let mut moved = false;
                for frame in 1..=12 {
                    s.advance(1. / hz);
                    let a = &s.snapshot().actors[0];
                    let time = frame as f64 / hz - when;
                    if frame == 1 {
                        assert!(
                            a.intent.0 == Dir::Right
                                || (a.facing == Dir::Right && a.stance == Stance::Walk)
                        );
                        longest[0] = longest[0].max(time);
                    }
                    if s.world.tick > first && !stepped {
                        assert_eq!(s.world.players[0].pos[0], start[0] + speed);
                        longest[1] = longest[1].max(time);
                        stepped = true;
                    }
                    if a.at.x > at.x + 1e-5 {
                        longest[2] = longest[2].max(time);
                        moved = true;
                        break;
                    }
                }
                assert!(
                    stepped && moved,
                    "{hz} Hz speed {speed} offset {offset} stepped {stepped}, tile {at:?} to {:?}",
                    s.snapshot().actors[0].at
                );
                up(&mut s, KeyD);
                while s.world.players[0].moving {
                    s.advance(1. / hz)
                }
            }
        }
        println!(
            "{hz} Hz, maximum ms for first pose, simulation, center: {:.3?}",
            longest.map(|n| n * 1000.)
        );
        assert!(
            longest[0] <= 1. / hz
                && longest[1] <= TICK + 1. / hz
                && longest[2] <= TICK + 1. / hz + 1e-7
        );
    }
}

#[test]
fn focus_restore_adopts_the_direction_without_a_phantom_shot() {
    let mut s = open(80);
    down(&mut s, KeyD);
    s.advance(TICK);
    s.input_frame(Some(false), |_| false, [(KeyD, false, false)].into_iter());
    s.advance(TICK);
    assert_eq!(last(&s)[0], Action::default());
    s.input_frame(
        Some(true),
        |k| matches!(k, KeyS | Space),
        [
            (KeyS, true, false),
            (Space, true, false),
            (Enter, true, false),
            (Enter, false, false),
        ]
        .into_iter(),
    );
    s.advance(TICK);
    assert_eq!(last(&s)[0].dir, Dir::Down);
    assert!(!last(&s)[0].bomb && last(&s)[1].bomb);
    tap(&mut s, KeyP);
    s.input_frame(Some(false), |_| false, std::iter::empty());
    s.input_frame(
        Some(true),
        |k| matches!(k, KeyA | Space | Enter),
        [
            (KeyA, true, false),
            (Space, true, false),
            (Enter, true, false),
        ]
        .into_iter(),
    );
    assert!(s.paused);
    tap(&mut s, KeyP);
    s.advance(TICK);
    assert_eq!(last(&s)[0].dir, Dir::Left);
    assert!(last(&s).iter().all(|a| !a.bomb));
    up(&mut s, Space);
    tap(&mut s, Space);
    s.advance(TICK);
    assert!(last(&s)[0].bomb);
}

#[test]
fn held_bomb_does_not_repeat_and_taps_between_ticks_are_distinct() {
    let mut s = open(80);
    s.world.players[0].bombs = 5;
    down(&mut s, Space);
    down(&mut s, KeyD);
    for _ in 0..31 {
        s.key(Space, true, true);
        s.advance(TICK)
    }
    assert_eq!(s.tally[0].charges, 1);
    up(&mut s, Space);
    for _ in 0..2 {
        tap(&mut s, Space)
    }
    for expected in [true, true, false] {
        s.advance(TICK);
        assert_eq!(last(&s)[0].bomb, expected)
    }
}

#[test]
fn last_instant_before_go_is_kept_but_the_menu_cannot_drop_a_bomb() {
    for hz in RATES {
        let mut s = open(80);
        s.to_menu();
        s.staged = true;
        tap(&mut s, Enter);
        s.advance(0.);
        tap(&mut s, Space);
        while s.lead < LEAD - 0.06 {
            s.advance(1. / hz)
        }
        tap(&mut s, KeyD);
        tap(&mut s, Enter);
        while s.world.tick == 0 {
            s.advance(1. / hz)
        }
        assert_eq!(last(&s)[0].dir, Dir::Right);
        assert!(!last(&s)[0].bomb && last(&s)[1].bomb);
        while s.world.tick < 2 {
            s.advance(1. / hz)
        }
        assert_eq!(last(&s), [Action::default(); 2]);
    }
}
