use super::*;
use crate::session::league::Stage;

fn lobby(names: &[&str]) -> Session {
    let bots = names
        .iter()
        .map(|name| Bot {
            name: (*name).into(),
            command: vec![],
            author: String::new(),
            version: String::new(),
            folder: PathBuf::new(),
        })
        .collect();
    let mut s = Session::with(Rules::default(), Labels::new(), bots, 23);
    s.maps = vec!["jungle".into(), "jungle_pixel".into(), "rooftops".into()];
    s.point(Row::League);
    tap(&mut s, Enter);
    assert_eq!(s.page(), Some(Page::League));
    s
}

#[test]
fn arena_lineup_and_map_pool_leave_local_matches_untouched() {
    let mut s = lobby(&["A", "B", "C"]);
    let regular = s.settings.last.clone();
    tap(&mut s, ArrowDown);
    tap(&mut s, ArrowLeft);
    assert_eq!(s.league.draft.count, 8);
    tap(&mut s, ArrowDown);
    tap(&mut s, ArrowRight);
    assert!(s.league.draft.knockout);
    tap(&mut s, ArrowDown);
    tap(&mut s, ArrowDown);
    tap(&mut s, ArrowLeft);
    assert_eq!(s.league.draft.target, 5);
    tap(&mut s, ArrowDown);
    tap(&mut s, Enter);
    assert_eq!(s.league.stage, Stage::Maps);
    tap(&mut s, ArrowDown);
    tap(&mut s, ArrowDown);
    tap(&mut s, Enter);
    assert!(s.league.draft.selected.is_empty());
    tap(&mut s, ArrowDown);
    tap(&mut s, ArrowRight);
    tap(&mut s, ArrowDown);
    tap(&mut s, ArrowRight);
    tap(&mut s, Escape);
    assert_eq!(s.league.draft.selected, ["jungle", "jungle_pixel"]);
    tap(&mut s, ArrowDown);
    tap(&mut s, ArrowRight);
    assert_eq!(s.league.draft.entries, [1, 1, 2, 0, 1, 2, 0, 1]);
    tap(&mut s, Escape);
    assert_eq!(s.page(), Some(Page::Title));
    assert_eq!(s.input, [0, 0]);
    assert_eq!(s.world.rules.wins, Rules::default().wins);
    assert_eq!(s.settings.last, regular);
}

#[test]
fn no_installed_bots_or_bad_selection_remains_recoverable() {
    let mut s = lobby(&[]);
    tap(&mut s, Enter);
    assert_eq!(s.error, Some("cup_no_bots"));
    tap(&mut s, ArrowUp);
    tap(&mut s, ArrowUp);
    tap(&mut s, Enter);
    assert_eq!(s.league.stage, Stage::Archive);
    tap(&mut s, Enter);
    assert_eq!(s.league.stage, Stage::Setup);
    let mut s = lobby(&["A"]);
    s.league.draft.selected.clear();
    tap(&mut s, Enter);
    assert_eq!(s.error, Some("cup_no_maps"));
    assert!(!s.league.active());
}

#[test]
fn arena_pad_chooses_format_and_restores_the_title() {
    let mut s = lobby(&["A"]);
    let mut send = |bits| {
        s.gamepads([
            Some(PadSample {
                buttons: bits,
                ..Default::default()
            }),
            None,
            None,
            None,
        ]);
    };
    for b in [0, 2, 0, 2, 0, 8, 0, 0x2000, 0] {
        send(b);
    }
    assert_eq!(s.page(), Some(Page::Title));
    assert_eq!(s.row(), Some(Row::League));
    assert!(s.league.draft.knockout);
}

#[test]
fn timed_cups_offer_all_three_lengths_without_touching_play() {
    let mut s = lobby(&["A", "B", "C"]);
    let saved = s.settings.last.clone();
    for _ in 0..3 {
        tap(&mut s, ArrowDown);
    }
    tap(&mut s, ArrowRight);
    assert!(s.league.draft.duel);
    assert_eq!(s.league.draft.minutes, 3);
    tap(&mut s, ArrowDown);
    for m in [5, 2, 3] {
        tap(&mut s, ArrowRight);
        assert_eq!(s.league.draft.minutes, m);
    }
    tap(&mut s, ArrowUp);
    tap(&mut s, ArrowLeft);
    assert!(!s.league.draft.duel);
    assert_eq!(s.league.draft.target, 1);
    assert_eq!(s.settings.last, saved);
}

#[test]
fn timed_draw_is_preserved_with_a_seeded_tiebreak_only_in_knockout() {
    use crate::session::bracket::Bracket;
    for knockout in [true, false] {
        let mut table = Bracket::new(3, knockout);
        let [a, b] = table.next().unwrap();
        table.record_score([7, 7]).unwrap();
        for row in table
            .standings()
            .into_iter()
            .filter(|r| r.player == a || r.player == b)
        {
            assert_eq!(
                (row.wins, row.draws, row.losses, row.won, row.lost),
                (0, 1, 0, 7, 7)
            );
        }
        if knockout {
            assert!(table.next().unwrap().contains(&a.min(b)));
            assert!(!table.next().unwrap().contains(&a.max(b)));
        } else {
            table.record_score([1, 1]).unwrap();
            table.record_score([0, 0]).unwrap();
            assert!(table.next().is_none());
            assert!(table.standings().iter().all(|r| r.draws == 2));
        }
    }
}

#[test]
#[ignore = "Needs an isolated installation of the game and its Basic bot"]
fn arena_installed_one_duel_reopens_with_the_same_clock_and_score() {
    let mut s = Session::for_recording();
    s.bots.retain(|b| b.name == "Basic");
    assert_eq!(s.bots.len(), 1);
    let root = PathBuf::from("replays").join(format!(
        "duel-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    assert!(!root.exists());
    s.store = Some(root.clone());
    s.seed = 365;
    s.enter_league();
    s.league.draft.selected = vec!["jungle".into()];
    for key in [
        ArrowDown, ArrowDown, ArrowDown, ArrowRight, ArrowDown, ArrowLeft, ArrowUp, ArrowUp,
        ArrowUp, ArrowUp, Enter,
    ] {
        tap(&mut s, key);
    }
    assert_eq!(
        (
            s.world.rules.duel,
            s.world.rules.minutes,
            s.world.rules.wins,
            s.world.rules.shrink
        ),
        (true, 2, 1, false)
    );
    tap(&mut s, KeyJ);
    finish(&mut s);
    assert!(!s.world.rules.duel);
    let season = s.league.season.as_ref().unwrap();
    let bout = season.bout().unwrap();
    assert!(!bout.forfeit && season.stored);
    assert_eq!(bout.rounds.len(), 1);
    let score = bout.score;
    let path = season
        .shelf
        .as_ref()
        .unwrap()
        .replay(&bout.rounds[0])
        .unwrap();
    let mut r = Rules::load().unwrap();
    let (rec, rot) = Replay::read(&path, &mut r).unwrap();
    let end = rec.run(&r, rot);
    assert_eq!(end.duel.unwrap().score, score);
    println!(
        "Deathmatch ended at {} with {:?}, one replay",
        end.tick, score
    );
    let mut viewer = Session::for_recording();
    viewer.bots.clear();
    viewer.store = Some(root);
    viewer.enter_league();
    for key in [ArrowUp, ArrowUp, Enter, Enter] {
        tap(&mut viewer, key);
    }
    let stored = viewer.league.season.as_ref().unwrap();
    assert_eq!(stored.album.duel_minutes, Some(2));
    assert_eq!(stored.bout().unwrap().score, score);
    for key in [ArrowDown, ArrowDown] {
        tap(&mut viewer, key);
    }

    // Exercise each reader with old headers, without changing the saved
    // round. The same archive must still play when we select the real file.
    let original = bout.rounds[0].clone();
    let shelf = season.shelf.as_ref().unwrap();
    for (revision, map, message) in [
        (0, None, "old_map_v2"),
        (0, Some("windsock"), "old_map"),
        (1, Some("windsock"), "old_map_v2"),
    ] {
        let mut old = Replay::new(365, &r);
        old.board_revision = revision;
        old.map = map.map(str::to_owned);
        let copy = old
            .save(&shelf.root(), &r, rot, 20 + u32::from(revision))
            .unwrap();
        let direct = Session::new(Some(&copy));
        assert_eq!(direct.error, Some(message));
        assert!(!direct.playback && direct.host.is_none());
        viewer.league.season.as_mut().unwrap().album.bouts[0].rounds[0] =
            shelf.relative(&copy).unwrap();
        tap(&mut viewer, Enter);
        assert_eq!(viewer.error, Some(message));
        assert!(!viewer.playback && viewer.host.is_none());
        assert_eq!(viewer.page(), Some(Page::League));
    }
    viewer.league.season.as_mut().unwrap().album.bouts[0].rounds[0] = original;
    tap(&mut viewer, Enter);
    assert!(viewer.playback && viewer.host.is_none() && viewer.world.rules.duel);
    assert_eq!(viewer.world.rules.minutes, 2);
    tap(&mut viewer, KeyJ);
    finish(&mut viewer);
}

fn finish(s: &mut Session) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(180);
    while s.league.active() {
        s.advance(TICK);
        s.cues.clear();
        s.events.clear();
        assert!(std::time::Instant::now() < until, "A bout should finish");
    }
    assert_eq!(s.error, None);
    assert_eq!(s.page(), Some(Page::League));
    assert_eq!(s.league.stage, Stage::Table);
}

#[test]
#[ignore = "Needs a fresh installation of the game and its Basic bot"]
fn arena_installed_live_skip_archive_and_replay() {
    let mut s = Session::for_recording();
    s.bots.retain(|bot| bot.name == "Basic");
    assert_eq!(s.bots.len(), 1);
    let before = s.input.clone();
    let root = PathBuf::from("replays").join(format!(
        "arena-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    assert!(!root.exists());
    s.store = Some(root.clone());
    s.seed = 333;
    s.point(Row::League);
    tap(&mut s, Enter);
    s.league.draft.selected = vec!["jungle".into(), "jungle_pixel".into(), "rooftops".into()];
    for game in 0..3 {
        tap(&mut s, Enter);
        assert!(s.league.active());
        assert_eq!(s.input, [1, 1]);
        assert_eq!(s.world.rules.wins, 1);
        for (key, n) in [(Digit2, 2), (Digit4, 4), (Digit1, 1)] {
            tap(&mut s, key);
            assert_eq!(s.speed, n);
        }
        tap(&mut s, KeyJ);
        assert!(s.league.skipping);
        tap(&mut s, KeyP);
        let tick = s.world.tick;
        s.advance(TICK);
        assert_eq!(tick, s.world.tick);
        tap(&mut s, KeyP);
        finish(&mut s);
        assert_eq!(s.input, before);
        let season = s.league.season.as_ref().unwrap();
        assert!(season.stored);
        assert_eq!(season.bracket.played(), game + 1);
        let b = season.bout().unwrap();
        assert!(!b.forfeit && !b.rounds.is_empty());
        println!(
            "Bout {} {} {:?} {:?} {} replays",
            game + 1,
            b.map,
            b.players,
            b.score,
            b.rounds.len()
        );
        assert_eq!(b.map, ["jungle", "jungle_pixel", "rooftops"][game]);
        let mut score = [0, 0];
        for name in &b.rounds {
            let path = season.shelf.as_ref().unwrap().replay(name).unwrap();
            let mut rules = Rules::load().unwrap();
            rules.wins = 1;
            let (record, rotation) = Replay::read(&path, &mut rules).unwrap();
            let end = record.run(&rules, rotation);
            let result = end.result.unwrap();
            if let Some(winner) = result.winner {
                score[winner] += 1;
            }
        }
        assert_eq!(score, b.score);
        if game == 1 {
            let seed = s.seed;
            tap(&mut s, ArrowDown);
            tap(&mut s, ArrowLeft);
            tap(&mut s, ArrowDown);
            tap(&mut s, ArrowDown);
            tap(&mut s, Enter);
            assert!(s.playback);
            tap(&mut s, KeyJ);
            finish(&mut s);
            assert_eq!(s.seed, seed);
            for _ in 0..3 {
                tap(&mut s, ArrowUp)
            }
        }
    }
    let standings = s.league.season.as_ref().unwrap().bracket.standings();
    let mut viewer = Session::for_recording();
    viewer.bots.clear();
    viewer.store = Some(root.clone());
    viewer.enter_league();
    tap(&mut viewer, ArrowUp);
    tap(&mut viewer, ArrowUp);
    tap(&mut viewer, Enter);
    tap(&mut viewer, Enter);
    assert_eq!(
        viewer.league.season.as_ref().unwrap().bracket.standings(),
        standings
    );
    for _ in 0..2 {
        tap(&mut viewer, ArrowDown)
    }
    tap(&mut viewer, Enter);
    assert!(viewer.playback && viewer.host.is_none());
    tap(&mut viewer, KeyJ);
    finish(&mut viewer);
    assert!(viewer.league.season.as_ref().unwrap().archive);
    assert!(
        root.parent() == Some(Path::new("replays"))
            && root
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("arena-test-")
    );
    std::fs::remove_dir_all(root).unwrap();
}
