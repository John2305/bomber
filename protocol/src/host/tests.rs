use super::*;

// This executable also serves as a set of disposable peers. The banner that the
// test harness prints first stands for any runtime that is chatty at startup.
fn serve(mut answer: impl FnMut(u32, usize) -> String) {
    let mut rounds = 0;
    for line in io::stdin().lock().lines() {
        match serde_json::from_str(&line.unwrap()).unwrap() {
            FromHost::Hello { .. } => {
                println!("{}", json!({"type":"ready","name":"Peer","version":"1"}))
            }
            FromHost::Round {} => rounds += 1,
            FromHost::State(s) => println!("{}", answer(s.tick, rounds)),
            FromHost::RoundEnd {} => (),
            FromHost::MatchEnd {} => break,
        }
    }
}
fn act(tick: u32, note: impl ToString) -> String {
    json!({"type":"act","tick":tick,"move":"right","bomb":false,"note":note.to_string()})
        .to_string()
}
#[test]
#[ignore]
fn peer_steady() {
    serve(act)
}
#[test]
#[ignore]
fn peer_slow() {
    thread::sleep(Duration::from_millis(600));
    serve(|t, n| {
        thread::sleep(Duration::from_millis(20));
        act(t, n)
    })
}
#[test]
#[ignore]
fn peer_extra_line() {
    serve(|t, n| {
        if t == 8 {
            format!("\nnot-json\n{}", act(t, n))
        } else {
            act(t, n)
        }
    })
}
#[test]
#[ignore]
fn peer_hung() {
    serve(|t, _| {
        if t > 0 {
            thread::park()
        }
        "not-json".into()
    })
}

fn peer(name: &str) -> Option<Bot> {
    let file = std::env::current_exe().unwrap();
    Some(Bot {
        name: "Peer".into(),
        author: String::new(),
        version: "1".into(),
        folder: file.parent().unwrap().into(),
        command: vec![
            file.display().to_string(),
            "--ignored".into(),
            "--exact".into(),
            format!("host::tests::{name}"),
            "--nocapture".into(),
            "--quiet".into(),
        ],
    })
}
fn versus(name: &str, mode: Mode) -> (Match, World) {
    let r = Rules::default();
    let w = World::new(r.clone(), 1, 0);
    let mut host = Match::new(vec![peer(name), None], mode, "logs/fault".into());
    host.begin(&r);
    (host, w)
}
fn wait(host: &mut Match, w: &World) {
    let limit = Instant::now() + Duration::from_secs(20);
    while !host.ready(w) {
        assert!(Instant::now() < limit);
        thread::sleep(Duration::from_millis(1))
    }
}

#[test]
fn invalid_hung_and_killed_processes() {
    let (mut host, mut w) = versus("peer_hung", Mode::Strict);
    w.rules.reply_ms = 200;
    for _ in 0..4 {
        host.step(&mut w, &[]);
    }
    assert!(!host.ready(&w));
    assert!(!host.ready(&w));
    assert_eq!(host.seats[0].stats.invalid, 1);
    assert_eq!(host.seats[0].stats.late, 1);
    assert_eq!(w.tick, 4);
    let child = &mut host.seats[0].pipe.as_mut().unwrap().child;
    child.kill().unwrap();
    child.wait().unwrap();
    host.step(&mut w, &[]);
    assert_eq!(w.result.unwrap().winner, Some(1));
    assert_eq!(host.seats[0].stats.crashes, 1);
}
#[test]
fn late_batch_reply_is_drained_before_another_tick() {
    let (mut host, mut w) = versus("peer_slow", Mode::Offline);
    w.rules.offline_ms = 1;
    assert!(!host.ready(&w));
    assert_eq!(host.seats[0].stats.late, 1);
    wait(&mut host, &w);
    assert!(host.seats[0].waiting.is_none());
    assert_eq!(w.tick, 0);
    w.rules.offline_ms = 30_000;
    for t in 0..16 {
        let dir = host.step(&mut w, &[])[0].dir;
        assert_eq!(dir, if t < 12 { Dir::Stay } else { Dir::Right });
    }
    assert_eq!(host.seats[0].stats.late, 1);
    assert_eq!(host.seats[0].stats.crashes, 0);
}
#[test]
fn one_superfluous_line_costs_one_decision() {
    let (mut host, mut w) = versus("peer_extra_line", Mode::Offline);
    let mut moves = vec![];
    for _ in 0..40 {
        moves.push(host.step(&mut w, &[])[0].dir);
    }
    let stats = host.seats[0].stats;
    assert_eq!((stats.invalid, stats.late, stats.crashes), (1, 0, 0));
    let expected: Vec<_> = (0..40)
        .map(|t| match t {
            0..8 | 16..20 => Dir::Stay,
            _ => Dir::Right,
        })
        .collect();
    assert_eq!(moves, expected);
}
#[test]
fn a_new_round_keeps_the_process() {
    let (mut host, mut w) = versus("peer_steady", Mode::Live);
    let r = w.rules.clone();
    let id = host.seats[0].pipe.as_ref().unwrap().child.id();
    for round in 1..=12 {
        wait(&mut host, &w);
        // End with a question still open, right after it was asked.
        while w.tick < 4 * round + 1 {
            host.step(&mut w, &[]);
        }
        w = World::new(r.clone(), round as u64, 0);
        host.begin(&r);
    }
    // The peer remembers all rounds and answers questions of the new one.
    let limit = Instant::now() + Duration::from_secs(5);
    while host.seats[0].note != "13" && Instant::now() < limit {
        host.step(&mut w, &[]);
        thread::sleep(Duration::from_millis(5));
    }
    let seat = &host.seats[0];
    assert_eq!(seat.note, "13");
    assert_eq!(seat.pipe.as_ref().unwrap().child.id(), id);
    assert_eq!((seat.stats.invalid, seat.stats.crashes), (0, 0));
}
#[test]
fn new_geometry_gets_a_fresh_handshake_while_scores_survive() {
    let (mut host, w) = versus("peer_steady", Mode::Offline);
    wait(&mut host, &w);
    let mut r = w.rules.clone();
    host.score[1] = 2;
    for seed in 1..=5 {
        r.select_mosaic(seed).unwrap();
        host.begin(&r);
        assert_eq!(host.announced.as_ref(), Some(&r));
        let w = World::new(r.clone(), seed, 0);
        wait(&mut host, &w);
        assert_eq!(host.seats[0].note, "1");
        assert_eq!(host.seats[0].stats.crashes, 0);
        assert_eq!(host.score, [0, 2]);
        assert_eq!(host.round, seed as u32 + 1);
    }
}

#[test]
fn drawings_restore_independent_of_round_seed_and_check_the_digest() {
    let root = std::path::PathBuf::from("logs/test-drawing");
    let mut r = Rules::default();
    for seed in 0..24 {
        r.select_mosaic(seed).unwrap();
        let tape = replay::Replay::new(3, &r);
        let path = tape.save(&root, &r, 1, seed as u32).unwrap();
        let mut restored = Rules::default();
        let (read, side) = replay::Replay::read(&path, &mut restored).unwrap();
        assert_eq!(side, 1);
        assert_eq!(read.seed, 3);
        assert_eq!(r, restored);
        restored.fuse += 1;
        restored.speed += 1;
        assert!(replay::Replay::read(&path, &mut restored).is_err());
    }
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn live_play_starts_when_the_bot_is_ready() {
    let (mut host, w) = versus("peer_slow", Mode::Live);
    let start = Instant::now();
    assert!(!host.ready(&w));
    wait(&mut host, &w);
    assert!(start.elapsed() >= Duration::from_millis(600));
    assert_eq!(host.seats[0].stats.late, 0);
}
#[test]
fn bots_on_display_are_waited_for() {
    let play = |mode| {
        let (mut host, mut w) = versus("peer_slow", mode);
        let mut log = vec![];
        for _ in 0..60 {
            if matches!(mode, Mode::Watch) {
                wait(&mut host, &w);
            }
            log.push(host.step(&mut w, &[]));
        }
        assert_eq!(host.seats[0].stats.late, 0);
        log
    };
    assert_eq!(play(Mode::Watch), play(Mode::Offline));
}
#[test]
fn broken_descriptions_are_reported() {
    let root = std::path::PathBuf::from("logs/test-bot");
    std::fs::create_dir_all(&root).unwrap();
    assert!(Bot::read(&root).is_err());
    std::fs::write(root.join("bot.toml"), "name = 1").unwrap();
    assert!(Bot::read(&root).unwrap_err().contains("name"));
    let good = "name = \"A\"\ncommand = [\"a.cmd\"]\nauthor = \"\"\nversion = \"1\"";
    std::fs::write(root.join("bot.toml"), good).unwrap();
    let b = Bot::read(&root).unwrap();
    assert!(!b.folder.display().to_string().starts_with(r"\\?\"));
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn replays_refuse_other_rules() {
    let root = std::path::PathBuf::from("logs/test-replay");
    let r = Rules::default();
    let mut replay = replay::Replay::new(5, &r);
    replay.actions.push(vec![Action::default(); 2]);
    let path = replay.save(&root, &r, 1, 3).unwrap();
    let mut same = r.clone();
    same.wins = 5;
    assert_eq!(replay::Replay::read(&path, &mut same).unwrap().1, 1);
    let mut other = r.clone();
    other.speed += 1;
    assert!(replay::Replay::read(&path, &mut other).is_err());
    std::fs::remove_dir_all(root).unwrap();
}
