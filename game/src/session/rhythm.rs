use super::*;

fn decided() -> Session {
    let mut s = open(80);
    s.staged = true;
    s.world.rules.wins = 2;
    s.world.players[0].quick_left = 0;
    tap(&mut s, Space);
    for _ in 0..250 {
        s.advance(TICK);
        if s.close_up().is_some() {
            return s;
        }
    }
    panic!("No hit");
}

#[test]
fn focus_last_hit_then_race_the_countdown_at_five_rates() {
    for hz in [30., 60., 90., 143., 240.] {
        let mut s = decided();
        let mut beats = vec![];
        let mut peak = 0f32;
        let mut zoom = 0.;
        let mut elapsed = 0.;
        let mut ended = None;
        let mut ready = 0;
        while s.round() == 0 || s.phase != Phase::Play {
            if let Some((_, v)) = s.close_up() {
                peak = peak.max(v);
                zoom = elapsed;
            }
            ready += usize::from(s.phase == Phase::Ready);
            s.cues.clear();
            s.advance(1. / hz);
            elapsed += 1. / hz;
            for cue in &s.cues {
                if let Cue::Count(n) = cue {
                    beats.push(*n);
                }
            }
            if s.phase == Phase::Break {
                ended.get_or_insert(elapsed);
            }
            assert!(elapsed < 1.8 + LEAD);
        }
        assert_eq!(ready, (3. * hz) as usize);
        assert_eq!(beats, [3, 2, 1, 0]);
        assert_eq!(s.score, [0, 1]);
        assert!(crate::sound::point(&s));
        assert!(zoom <= 0.4 + 1e-7 && zoom >= 0.4 - 1.01 / hz && peak >= 0.99);
        eprintln!(
            "{hz} Hz: hit to Go {elapsed:.4} s, decision to Go {:.4} s, last zoom sample {zoom:.4}",
            elapsed - ended.unwrap()
        );
    }
}

#[test]
fn a_fresh_round_gives_three_whole_seconds_to_read_the_field() {
    for hz in [30, 60, 90, 143, 240] {
        let mut s = open(80);
        s.staged = true;
        s.to_menu();
        tap(&mut s, Escape);
        start(&mut s);
        s.cues.clear();
        s.advance(0.);
        for i in 0..3 * hz {
            let n = (3 - i / hz) as u8;
            assert_eq!((s.phase, s.world.tick, s.count().0), (Phase::Ready, 0, n));
            assert_eq!(s.cues.contains(&Cue::Count(n)), i % hz == 0);
            s.cues.clear();
            s.advance(1. / hz as f64);
        }
        assert_eq!(s.phase, Phase::Play);
        assert_eq!(s.cues, [Cue::Count(0)]);
    }
}

#[test]
fn skip_break_waits_for_ready_and_never_fires() {
    for k in [Space, Enter, NumpadEnter] {
        let mut s = decided();
        while s.phase != Phase::Break {
            s.advance(TICK);
        }
        down(&mut s, k);
        assert_eq!(s.phase, Phase::Loading);
        s.advance(TICK);
        assert_eq!(s.phase, Phase::Play);
        assert_eq!(s.round(), 1);
        assert_eq!(s.cues.last(), Some(&Cue::Count(0)));
        for _ in 0..40 {
            s.advance(TICK);
        }
        assert!(s.world.bombs.is_empty());
        up(&mut s, k);
    }
}

#[test]
fn each_single_round_replay_scores_once_even_on_repeat() {
    for (first, second, expected) in [
        (true, false, [0, 1]),
        (false, true, [1, 0]),
        (true, true, [0, 0]),
    ] {
        let mut s = open(80);
        s.playback = true;
        s.world.rules.quick = 0;
        s.record.actions = vec![vec![Action::default(); 2]; 300];
        s.record.actions[0][0].bomb = first;
        s.record.actions[0][1].bomb = second;
        for _ in 0..2 {
            s.again();
            assert_eq!(s.score, [0, 0]);
            for _ in 0..360 {
                s.advance(TICK);
                if s.phase == Phase::Over {
                    break;
                }
            }
            assert_eq!(s.phase, Phase::Over);
            assert_eq!(s.score, expected);
            assert_eq!(s.tally[0].charges, u32::from(first));
            assert_eq!(s.tally[1].charges, u32::from(second));
            assert_eq!(s.tally[0].chain, 0);
            assert_eq!(s.tally[1].chain, 0);
        }
    }
}

#[test]
fn points_follow_the_first_fuse_through_a_branch_and_late_placement() {
    let mut s = open(80);
    tap(&mut s, Space);
    s.advance(TICK);
    let prototype = s.world.bombs.pop().unwrap();
    // One branch each way. A simultaneous distant blast has its own owner.
    for (id, x, y, seat, fuse) in [
        (11, 4, 2, 0, 1),
        (12, 5, 2, 1, 60),
        (13, 3, 2, 1, 60),
        (14, 6, 2, 0, 60),
        (15, 2, 2, 1, 60),
        (16, 8, 8, 1, 1),
        (17, 9, 8, 1, 60),
    ] {
        let mut b = prototype.clone();
        b.id = id;
        b.owner = seat;
        b.pos = s.world.middle([x, y]);
        b.fuse = fuse;
        b.fire = 1;
        s.world.bombs.push(b)
    }
    for _ in 0..10 {
        s.advance(TICK);
    }
    assert_eq!([s.tally[0].chain, s.tally[1].chain], [5, 2]);
    assert!(s.world.bombs.is_empty());
    // A charge placed in the fading first flame belongs to the same run.
    s.world.players[1].pos = s.world.middle([4, 2]);
    tap(&mut s, Enter);
    for _ in 0..10 {
        s.advance(TICK);
    }
    assert_eq!([s.tally[0].chain, s.tally[1].chain], [6, 2]);
    assert_eq!(s.tally[1].charges, 1);
}
