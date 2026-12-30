use super::*;
use crate::view::{Flight, Pose};
use bevy::prelude::KeyCode::*;
use bomber_core::{Action, Dir, EventKind, Motion, Stance};

#[path = "arena_tests.rs"]
mod arena_tests;
#[path = "controls.rs"]
mod controls;
#[path = "custom.rs"]
mod custom;
#[path = "../../examples/fixture/handling.rs"]
mod handling;
#[path = "pad_tests.rs"]
mod pad_tests;
#[path = "rhythm.rs"]
mod rhythm;
#[path = "workshop_tests.rs"]
mod workshop_tests;

#[test]
fn wet_prism_only_splashes_but_a_simultaneous_dry_contact_still_rings() {
    let mut s = open(96);
    let feature = |id, name: &str| {
        let mut e = s.world.events[0].clone();
        e.kind = EventKind::Feature;
        e.feature = Some(name.to_owned());
        e.id = Some(id);
        e
    };
    s.world.events = vec![
        feature(8, "prism"),
        feature(9, "prism"),
        feature(8, "fizzle"),
    ];
    s.events.clear();
    s.collect();
    assert_eq!(s.world.events.len(), 3);
    assert_eq!(s.events, s.world.events[1..]);
}

struct Dice(u64);
impl Dice {
    /// From 0 to 1.
    fn roll(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as f64 / (1u64 << 31) as f64
    }
    fn between(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.roll()
    }
}
/// Two keyboard players on an open board, already playing.
fn open(speed: i32) -> Session {
    let rules = Rules {
        boxes: 0,
        speed,
        ..Rules::default()
    };
    let language = toml::from_str(include_str!("../../../config/zh.toml")).unwrap();
    let mut s = Session::with(rules, language, vec![], 7);
    start(&mut s);
    s.advance(0.);
    assert_eq!(s.phase, Phase::Play);
    s
}
/// Through the menu with the keyboard.
fn start(s: &mut Session) {
    tap(s, Enter);
    assert_eq!((s.page(), s.row()), (Some(Page::Setup), Some(Row::Begin)));
    tap(s, Enter);
}
fn down(s: &mut Session, key: KeyCode) {
    s.key(key, true, false)
}
fn up(s: &mut Session, key: KeyCode) {
    s.key(key, false, false)
}
fn tap(s: &mut Session, key: KeyCode) {
    down(s, key);
    up(s, key);
}
const TICK: f64 = 1. / 60.;
fn last(s: &Session) -> &[Action] {
    s.record.actions.last().unwrap()
}

#[test]
fn first_frame_acknowledges_and_next_tick_commits_the_press() {
    for hz in [60., 90., 120., 144., 240.] {
        let mut s = open(80);
        let before = s.snapshot().actors[0].at;
        tap(&mut s, KeyD);
        tap(&mut s, Space);
        s.advance(1. / hz);
        let view = s.snapshot();
        if s.world.tick == 0 {
            assert_eq!(view.actors[0].intent, (Dir::Right, true));
            assert_eq!(view.actors[0].at, before);
            assert!(view.bombs.is_empty());
        } else {
            assert_eq!(view.actors[0].pose, Pose::Place);
            assert_eq!(view.bombs.len(), 1);
        }
        while s.world.tick < 1 {
            s.advance(1. / hz)
        }
        assert_eq!(s.record.actions[0][0].dir, Dir::Right);
        assert!(s.record.actions[0][0].bomb);
        assert_eq!(s.snapshot().actors[0].intent, (Dir::Stay, false));
    }
}

#[test]
fn every_press_reaches_the_very_next_tick() {
    let keys = [
        (KeyW, 0, Dir::Up),
        (KeyA, 0, Dir::Left),
        (KeyD, 0, Dir::Right),
        (Space, 0, Dir::Stay),
        (ArrowUp, 1, Dir::Up),
        (ArrowLeft, 1, Dir::Left),
        (Enter, 1, Dir::Stay),
    ];
    let mut dice = Dice(3);
    for rate in [30., 60., 75., 143., 240.] {
        let mut s = open(80);
        let mut presses = 0;
        // Out of reach of any harm, so that the round goes on.
        s.world.rules.fuse = 1_000_000;
        s.world.rules.quick_fuse = 1_000_000;
        while s.world.tick < 5000 {
            // One tap somewhere between two frames, often within a single tick.
            let mut expected = None;
            if dice.roll() < 0.3 {
                let k = keys[(dice.roll() * 7.) as usize];
                tap(&mut s, k.0);
                expected = Some(k);
                presses += 1;
            }
            let before = s.record.actions.len();
            // Go on until a tick has run.
            while s.record.actions.len() == before {
                s.advance(1. / rate)
            }
            if let Some((_, seat, d)) = expected {
                let a = &s.record.actions[before][seat];
                assert!(if d == Dir::Stay { a.bomb } else { a.dir == d });
            }
        }
        assert!(presses > 500);
    }
}
#[test]
fn a_quick_tap_steers_ahead_of_a_held_key() {
    let mut s = open(80);
    down(&mut s, KeyD);
    s.advance(TICK);
    tap(&mut s, KeyS);
    s.advance(TICK);
    let a = last(&s)[0];
    assert_eq!((a.dir, a.alt), (Dir::Down, Some(Dir::Right)));
    s.advance(TICK);
    let a = last(&s)[0];
    assert_eq!((a.dir, a.alt), (Dir::Right, None));
    // Two keys in one tick arrive together, the newer one first.
    down(&mut s, KeyW);
    down(&mut s, KeyA);
    s.advance(TICK);
    let a = last(&s)[0];
    assert_eq!((a.dir, a.alt), (Dir::Left, Some(Dir::Up)));
}
#[test]
fn held_keys_survive_pause_rounds_and_focus() {
    let mut s = open(80);
    down(&mut s, KeyD);
    s.advance(TICK);
    assert_eq!(last(&s)[0].dir, Dir::Right);
    // A pause alone.
    tap(&mut s, KeyP);
    tap(&mut s, KeyX);
    s.advance(TICK);
    assert_eq!(s.world.tick, 1);
    tap(&mut s, KeyP);
    s.advance(TICK);
    assert_eq!(
        last(&s)[0],
        Action {
            dir: Dir::Right,
            ..default()
        }
    );
    // Changing keys during a pause.
    tap(&mut s, KeyP);
    up(&mut s, KeyD);
    down(&mut s, KeyS);
    tap(&mut s, KeyP);
    assert!(!s.paused && s.pages.is_empty());
    s.advance(TICK);
    assert_eq!(last(&s)[0].dir, Dir::Down);
    // A new round.
    s.next_round(s.world.rules.clone(), false);
    s.advance(0.);
    s.advance(TICK);
    assert_eq!((s.world.tick, last(&s)[0].dir), (1, Dir::Down));
    // Another window: nothing is held there, whatever is held on return counts.
    s.keys.sync(|_| false);
    s.advance(TICK);
    assert_eq!(last(&s)[0].dir, Dir::Stay);
    s.keys.sync(|k| k == KeyD || k == Space);
    s.advance(TICK);
    assert_eq!(
        last(&s)[0],
        Action {
            dir: Dir::Right,
            ..default()
        }
    );
    // A repeat of a key that went down elsewhere also brings it back.
    s.keys.sync(|_| false);
    s.key(KeyA, true, true);
    s.key(Space, true, true);
    s.advance(TICK);
    assert_eq!(
        last(&s)[0],
        Action {
            dir: Dir::Left,
            ..default()
        }
    );
}
#[test]
fn starting_with_enter_does_not_place_a_charge() {
    let mut s = open(80);
    s.to_menu();
    down(&mut s, Enter);
    s.advance(0.);
    for _ in 0..10 {
        s.advance(TICK)
    }
    assert!(s.world.bombs.is_empty());
    up(&mut s, Enter);
    tap(&mut s, Enter);
    s.advance(TICK);
    assert_eq!(s.world.bombs[0].owner, 1);
}
#[test]
fn a_hitch_skips_time_instead_of_rushing() {
    let mut s = open(80);
    s.advance(1.);
    assert_eq!(s.world.tick, 5);
    s.advance(TICK);
    assert_eq!(s.world.tick, 6);
    s.speed = 4;
    s.advance(1.);
    assert_eq!(s.world.tick, 26);
}
#[test]
fn reload_discards_only_unfinished_round_statistics() {
    let mut s = open(80);
    s.world.rules.wins = 2;
    let r = s.world.rules.clone();
    for _ in 0..3 {
        tap(&mut s, Space);
        s.advance(TICK);
        assert_eq!(s.tally[0].charges, 1);
        s.reload(r.clone());
        s.advance(0.);
        assert_eq!(s.tally[0], Tally::default());
    }
    tap(&mut s, Space);
    while s.phase == Phase::Play {
        s.advance(TICK)
    }
    assert_eq!(s.phase, Phase::Break);
    assert_eq!(s.tally[0].charges, 1);
    let previous = s.tally.clone();
    s.reload(r.clone());
    s.advance(0.);
    assert_eq!(s.phase, Phase::Play);
    assert_eq!(s.tally, previous);
    tap(&mut s, Space);
    s.advance(TICK);
    assert_eq!(s.tally[0].charges, 2);
    s.reload(r);
    assert_eq!(s.tally, previous);
}
#[test]
fn reloading_keeps_menu_choices_and_takes_new_values() {
    let mut s = open(80);
    s.to_menu();
    s.world.rules.wins = 5;
    s.world.rules.fuse = 120;
    let mut file = Rules::default();
    file.speed = 90;
    file.minutes = 2;
    s.reload(file.clone());
    let r = &s.world.rules;
    assert_eq!((r.wins, r.fuse, r.speed, r.minutes), (5, 120, 90, 2));
    s.new_round(s.world.rules.clone(), true);
    s.advance(0.);
    s.advance(TICK);
    file.speed = 100;
    s.reload(file);
    let r = &s.world.rules;
    assert_eq!((r.wins, r.fuse, r.speed, s.world.tick), (5, 120, 100, 0));
}
#[test]
fn a_match_can_be_left_and_rounds_show_their_result() {
    let mut s = open(80);
    s.world.rules.wins = 2;
    tap(&mut s, Escape);
    tap(&mut s, KeyQ);
    assert_eq!(s.phase, Phase::Menu);
    assert_eq!(s.world.rules.wins, 2);
    tap(&mut s, Enter);
    s.advance(0.);
    let round = s.serial;
    let mut seen = vec![];
    // The left player blows up in the corner.
    s.world.players[0].quick_left = 0;
    tap(&mut s, Space);
    while s.phase == Phase::Play {
        s.advance(TICK)
    }
    seen.append(&mut s.events);
    assert_eq!((s.phase, s.winner), (Phase::Break, Some(1)));
    let v = s.snapshot();
    assert_eq!(v.actors[0].pose, Pose::Dead);
    assert_eq!(v.actors[1].pose, Pose::Win);
    s.advance(0.5);
    assert!((s.snapshot().actors[1].age - v.actors[1].age - 0.5).abs() < 1e-3);
    s.advance(2.);
    assert_eq!((s.phase, s.serial), (Phase::Loading, round + 1));
    s.advance(0.);
    let kinds: Vec<_> = seen.iter().map(|e| e.kind).collect();
    for k in [
        EventKind::Place,
        EventKind::Explode,
        EventKind::Death,
        EventKind::End,
    ] {
        assert_eq!(kinds.iter().filter(|v| **v == k).count(), 1);
    }
    assert_eq!(s.events[0].kind, EventKind::Start);
}
#[test]
#[ignore = "needs installed config/maps and assets"]
fn respawning_keeps_play_at_speed_and_never_glides_across_the_board() {
    for id in ["jungle", "windsock"] {
        let mut s = Session::with(Rules::default(), Labels::new(), vec![], 42);
        s.select_map(id, false).unwrap();
        s.switch_mode();
        start(&mut s);
        s.advance(0.);
        s.staged = true;
        s.world.players[0].pos = s.world.middle([1, 0]);
        s.world.players[0].quick_left = 0;
        tap(&mut s, Space);
        for _ in 0..240 {
            s.advance(TICK);
            if !s.world.players[0].alive {
                break;
            }
        }
        assert!(!s.world.players[0].alive);
        assert_eq!(s.phase, Phase::Play);
        assert!(s.decided.is_none());
        let then = s.world.tick;
        for _ in 0..120 {
            s.advance(TICK);
        }
        assert_eq!(s.world.tick, then + 120);
        assert!(s.world.players[0].alive && !s.previous.players[0].alive);
        assert_eq!(s.snapshot().actors[0].at, Vec2::splat(0.5));
        let d = s.world.duel.as_ref().unwrap();
        assert_eq!(d.shield[0], 90);
        assert_eq!(d.score, [0, 1]);
        assert_eq!(d.self_kills, [1, 0]);
        assert_eq!(s.score, [0, 0]);
    }
}

#[test]
fn events_arrive_once_at_any_frame_rate() {
    for rate in [20., 60., 143.] {
        let mut s = open(80);
        let mut log = vec![];
        let mut dice = Dice(9);
        while s.world.tick < 600 && s.phase == Phase::Play {
            let k = [KeyD, KeyS, KeyA, Space, ArrowLeft, Enter][(dice.roll() * 6.) as usize];
            s.key(k, dice.roll() < 0.5, false);
            s.advance(1. / rate);
            log.append(&mut s.events);
        }
        // Everything the rules reported, in order, nothing twice.
        let mut w = Arena::new(s.world.rules.clone(), s.seed, s.rotation);
        let mut direct = w.events.clone();
        for a in &s.record.actions {
            w.step(a);
            direct.extend(w.events.clone());
        }
        assert!(log.len() > 10);
        assert_eq!(log, direct);
    }
}
#[test]
fn danger_matches_active_cells_between_ticks() {
    for quick in [false, true] {
        for hz in [60., 144.] {
            let mut s = open(80);
            s.world.players[0].quick_left = u32::from(quick);
            tap(&mut s, Space);
            let mut active = 0;
            let mut blast = None;
            for _ in 0..(hz * 3.) as usize {
                s.advance(1. / hz);
                let view = s.snapshot();
                let visual: Vec<_> = view
                    .flames
                    .iter()
                    .map(|f| (f.at, f.quick, f.dir, f.tip))
                    .collect();
                let real: Vec<_> = s
                    .world
                    .flames
                    .iter()
                    .map(|f| (f.at, f.quick, f.dir, f.tip))
                    .collect();
                if s.world.events.iter().any(|e| e.kind == EventKind::Explode) && blast.is_none() {
                    assert_eq!(real.len(), 5);
                    blast = Some((s.world.tick, real.clone()));
                }
                if let Some((start, arms)) = &blast
                    && s.world.tick - *start < s.world.rules.flame
                {
                    assert_eq!(&visual, arms, "frame {} at {hz}", s.world.tick);
                    assert!(visual.iter().all(|(_, q, _, _)| *q == quick));
                    active += 1;
                } else {
                    assert!(visual.is_empty(), "lingering fire at tick {}", s.world.tick);
                }
            }
            let wanted = hz * s.world.rules.flame as f64 / s.world.rules.tick_rate as f64;
            assert!((active as f64 - wanted).abs() < 1.);
            println!("quick {quick}, {hz} Hz: {active} active frames");
            assert!(s.snapshot().flames.is_empty());
            assert_eq!(s.world.players[0].alive, quick);
        }
    }
}

#[test]
fn dying_on_the_last_step_still_shows_what_hit_you() {
    let mut s = open(80);
    s.world.players[0].quick_left = 0;
    tap(&mut s, Space);
    for _ in 0..190 {
        s.advance(TICK);
        if s.world.flames.iter().any(|f| f.left == 1) {
            break;
        }
    }
    let f = s
        .world
        .flames
        .iter()
        .find(|f| f.left == 1 && f.dir == Dir::Right && f.tip)
        .unwrap();
    let p = f.at;
    let mut at = s.world.middle(p);
    at[0] += s.world.rules.unit / 2 + 20;
    s.world.players[1].pos = at;
    assert!(s.world.players[1].alive);
    down(&mut s, ArrowLeft);
    s.advance(TICK);
    assert!(!s.world.players[1].alive && s.world.flames.is_empty());
    assert!(s.snapshot().flames.iter().any(|f| f.at == p && !f.quick));
    s.advance(TICK);
    assert!(s.snapshot().flames.is_empty());
}

#[test]
fn views_move_smoothly_between_ticks() {
    let mut s = open(80);
    s.world.players[0].bombs = 3;
    // Walk to the pillar, throw over it, then walk on.
    let frame = |s: &mut Session, frames: usize| {
        let mut views = vec![];
        for _ in 0..frames {
            s.advance(1. / 143.);
            views.push(s.snapshot());
        }
        views
    };
    down(&mut s, KeyD);
    let mut all = frame(&mut s, 37);
    up(&mut s, KeyD);
    down(&mut s, KeyS);
    all.extend(frame(&mut s, 8));
    assert_eq!(all.last().unwrap().actors[0].stance, Stance::Push);
    tap(&mut s, Space);
    all.extend(frame(&mut s, 80));
    assert!(all.iter().any(|v| v.actors[0].pose == Pose::Throw));
    for v in all.windows(2) {
        let (a, b) = (&v[0], &v[1]);
        let step = b.actors[0].at.distance(a.actors[0].at);
        assert!(step <= 4. / 143. * 1.6 + 1e-4, "{step}");
        assert!(b.now >= a.now);
        if a.actors[0].pose == b.actors[0].pose {
            assert!(b.actors[0].age >= a.actors[0].age);
        }
        for (p, q) in a.bombs.iter().zip(&b.bombs) {
            assert!(q.left < p.left && q.at.distance(p.at) < 0.06);
            if let (Flight::Air { progress: x, .. }, Flight::Air { progress: y, .. }) =
                (p.flight, q.flight)
            {
                assert!(y > x && y <= 1.);
            }
        }
    }
    let flown: Vec<_> = all
        .iter()
        .flat_map(|v| &v.bombs)
        .filter_map(|b| match b.flight {
            Flight::Air { progress, .. } => Some(progress),
            _ => None,
        })
        .collect();
    assert!(flown[0] < 0.05 && *flown.last().unwrap() > 0.95);
    assert!(matches!(s.world.bombs[0].motion, Motion::Rest));
}

/// One attempt to turn at a junction with a human hand.
struct Attempt {
    run: Dir,
    turn: Dir,
    fps: f64,
    /// Where the run begins, in subunits before the junction.
    ahead: i32,
    /// Moment of the first key within a frame.
    phase: f64,
}
const JUNCTION: [i32; 2] = [8, 6];
fn key(d: Dir) -> KeyCode {
    match d {
        Dir::Up => KeyW,
        Dir::Left => KeyA,
        Dir::Down => KeyS,
        _ => KeyD,
    }
}
impl Attempt {
    /// Play the keys at their times. Calls back after every frame.
    fn play(
        &self,
        s: &mut Session,
        mut keys: Vec<(f64, KeyCode, bool)>,
        until: f64,
        mut each: impl FnMut(f64, &Session) -> bool,
    ) {
        // Reset the same seeded keyboard round for each attempt. Do not
        // reread the menu and language files twice per junction.
        s.keys = Keyboard::default();
        s.new_round(s.world.rules.clone(), true);
        s.advance(0.);
        assert_eq!(s.phase, Phase::Play);
        let mid = s.world.middle(JUNCTION);
        s.world.players[0].pos = self.run.offset(mid, -self.ahead);
        s.previous = s.world.clone();
        keys.push((self.phase, key(self.run), true));
        keys.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut keys = keys.into_iter().peekable();
        let mut now = 0.;
        while now < until {
            now += 1. / self.fps;
            // A frame sees every key change that came before it.
            while let Some(k) = keys.next_if(|k| k.0 <= now) {
                s.key(k.1, k.2, false)
            }
            s.advance(1. / self.fps);
            if !each(now, s) {
                return;
            }
        }
    }
    /// When the runner crosses the junction on the display.
    fn crossing(&self, s: &mut Session) -> f64 {
        let axis = self.run.axis();
        let mut old = (0., f64::MIN);
        let mut found = None;
        self.play(s, vec![], 3., |now, s| {
            let q = s.previous.players[0].pos[axis] as f64;
            let p = s.world.players[0].pos[axis] as f64;
            let at = q + (p - q) * s.alpha as f64;
            let mid = s.world.middle(JUNCTION)[axis] as f64;
            let rest = (at - mid) * self.run.sign() as f64;
            if rest >= 0. {
                // Between the last two frames.
                let part = rest / (rest - old.1).max(1.);
                found = Some(now - (now - old.0) * part);
            }
            old = (now, rest);
            found.is_none()
        });
        found.unwrap()
    }
    /// Press the new key and release the old one with the given errors.
    fn turns(&self, s: &mut Session, press: f64, release: Option<f64>) -> bool {
        let t = self.crossing(s);
        let mut keys = vec![(t + press, key(self.turn), true)];
        if let Some(r) = release {
            keys.push((t + r, key(self.run), false))
        }
        let goal = self.turn.offset(JUNCTION, 1);
        let mut done = false;
        self.play(s, keys, t + 0.6, |_, s| {
            done = s.world.at(s.world.players[0].pos) == goal;
            !done
        });
        done
    }
}
/// Share of successful turns for errors up to `error` seconds.
fn success(speed: i32, error: f64, trials: usize, dice: &mut Dice) -> f64 {
    let turns = [
        (Dir::Right, [Dir::Up, Dir::Down]),
        (Dir::Left, [Dir::Up, Dir::Down]),
        (Dir::Down, [Dir::Left, Dir::Right]),
        (Dir::Up, [Dir::Left, Dir::Right]),
    ];
    let mut good = 0;
    let mut session = open(speed);
    for i in 0..trials {
        let (run, sides) = turns[i % 4];
        let a = Attempt {
            run,
            turn: sides[i / 4 % 2],
            fps: [60., 143., 240.][i / 8 % 3],
            ahead: dice.between(2200., 3400.) as i32,
            phase: dice.between(0., 0.05),
        };
        // Both hands are off independently. Every fourth time the first key
        // simply stays down.
        let press = dice.between(-error, error);
        let release = (dice.roll() > 0.25).then(|| dice.between(-error, error));
        good += usize::from(a.turns(&mut session, press, release));
    }
    good as f64 / trials as f64
}
#[test]
fn a_hasty_or_tardy_hand_still_turns() {
    let mut dice = Dice(1);
    for speed in [80, 96, 112, 128] {
        let rates: Vec<_> = [0.06, 0.1, 0.12, 0.15]
            .into_iter()
            .map(|e| success(speed, e, 2400, &mut dice))
            .collect();
        println!(
            "speed {speed}: 60 ms {:.2}%, 100 ms {:.2}%, 120 ms {:.2}%, 150 ms {:.2}%",
            rates[0] * 100.,
            rates[1] * 100.,
            rates[2] * 100.,
            rates[3] * 100.
        );
        assert!(rates[0] >= 0.995 && rates[1] >= 0.995);
    }
}

/// Everything a person sees, with nothing but the keyboard.
#[test]
fn a_match_runs_from_the_title_to_the_result_and_back() {
    let mut s = open(80);
    s.to_menu();
    s.staged = true;
    s.world.rules.wins = 1;
    tap(&mut s, Escape);
    assert_eq!(s.page(), Some(Page::Title));
    // Up from the first row leads to the last one and back.
    tap(&mut s, ArrowUp);
    assert_eq!(s.row(), Some(Row::Quit));
    tap(&mut s, ArrowDown);
    start(&mut s);
    s.cues.clear();
    s.advance(0.);
    assert_eq!(s.phase, Phase::Ready);
    // Pausing holds the countdown.
    s.advance(0.5);
    tap(&mut s, Escape);
    assert!(s.paused);
    s.advance(5.);
    assert_eq!(s.phase, Phase::Ready);
    tap(&mut s, Enter);
    assert!(!s.paused);
    while s.phase == Phase::Ready {
        s.advance(TICK)
    }
    let counts: Vec<_> = s
        .cues
        .iter()
        .filter(|c| matches!(c, Cue::Count(_)))
        .collect();
    assert_eq!(
        counts,
        [3, 2, 1, 0].map(Cue::Count).iter().collect::<Vec<_>>()
    );
    // The left player falls in the corner. Time slows down, then goes on.
    s.world.players[0].quick_left = 0;
    tap(&mut s, Space);
    let mut frames = 0;
    while s.phase == Phase::Play {
        s.advance(TICK);
        frames += 1;
    }
    assert!(frames > s.world.tick as usize + 10);
    assert_eq!(
        (s.phase, s.winner, s.tally[0].charges),
        (Phase::Over, Some(1), 1)
    );
    // Enter at once does nothing, the result opens by itself.
    tap(&mut s, Enter);
    assert_eq!(s.page(), None);
    s.advance(3.);
    assert_eq!(s.page(), Some(Page::Result));
    assert_eq!(s.snapshot().phase, Phase::Menu);
    tap(&mut s, Enter);
    assert_eq!((s.phase, s.page(), s.score[1]), (Phase::Loading, None, 0));
    // Leaving through the pause leads to the settings of the match.
    s.advance(0.);
    tap(&mut s, KeyP);
    tap(&mut s, ArrowUp);
    assert_eq!(s.row(), Some(Row::Leave));
    tap(&mut s, Enter);
    assert_eq!((s.phase, s.page()), (Phase::Menu, Some(Page::Setup)));
}
#[test]
fn time_between_pictures_is_evened_out_but_never_lost() {
    let mut even = Even::default();
    let mut dice = Dice(4);
    let (mut real, mut shown) = (0., 0.);
    let mut widest: f64 = 0.;
    for i in 0..4000 {
        let mut dt = 1. / 143. * (1. + dice.between(-0.3, 0.3));
        if i == 2000 {
            dt = 0.3;
        }
        let step = even.step(dt);
        real += dt;
        shown += step;
        if (500..2000).contains(&i) {
            widest = widest.max((step * 143. - 1.).abs());
        }
    }
    assert!(widest < 0.17, "{widest}");
    assert!((real - shown).abs() < 0.02, "{}", real - shown);
}

/// Needs the working directory of an installation: `config/`, `bots/basic/`.
#[test]
#[ignore]
fn installed_bots_play_a_match_on_display() {
    let play = |seats: Vec<usize>, frame: f64, real: bool| {
        let mut s = Session::new(None);
        s.store = None;
        assert_eq!((s.error, s.bots.is_empty()), (None, false));
        s.input = seats;
        s.world.rules.wins = 1;
        s.world.rules.minutes = 1;
        start(&mut s);
        let mut waited = 0;
        while s.phase != Phase::Over {
            if s.phase == Phase::Loading {
                waited += 1
            }
            s.advance(frame);
            s.events.clear();
            std::thread::sleep(std::time::Duration::from_secs_f64(if real {
                frame
            } else {
                0.0002
            }));
        }
        let host = s.host.as_mut().unwrap().get_mut().unwrap();
        let stats: Vec<_> = host.seats.iter().map(|v| v.stats).collect();
        println!(
            "winner {:?} after {} ticks, {waited} frames of waiting, {stats:?}",
            s.winner, s.world.tick
        );
        assert!(stats.iter().all(|v| v.crashes + v.invalid + v.late == 0));
        s
    };
    // Two bots, then a person who does nothing against one of them.
    let watched = play(vec![1, 1], 1. / 60., false);
    play(vec![0, 1], 1. / 60., true);
    // The saved replay shows the same end.
    let r = &watched.world.rules;
    let root = std::env::current_dir().unwrap().join("replays/check");
    let path = watched.record.save(&root, r, watched.rotation, 1).unwrap();
    let mut again = Session::new(Some(&path));
    assert!(again.playback && again.error.is_none());
    while again.phase != Phase::Over {
        again.advance(TICK)
    }
    assert_eq!(again.world.tick, watched.world.tick);
    assert_eq!(again.world.result, watched.world.result);
}
