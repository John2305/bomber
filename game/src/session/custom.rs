use super::*;
use crate::{bindings, language::Language};

fn menu_with(names: &[&str]) -> Session {
    let bots = names
        .iter()
        .map(|name| Bot {
            name: name.to_string(),
            command: vec![],
            author: String::new(),
            version: String::new(),
            folder: PathBuf::new(),
        })
        .collect();
    Session::with(Rules::default(), Labels::new(), bots, 8)
}

#[test]
fn a_saved_one_minute_shrink_game_can_be_fixed_before_start() {
    let mut s = menu_with(&[]);
    s.settings.last.minutes = Some(1);
    s.settings.last.shrink = Some(true);
    s.restore();
    let seed = s.seed;
    assert!(s.thorns_at_start());
    start(&mut s);
    assert_eq!(s.page(), Some(Page::Setup));
    assert_eq!(s.row(), Some(Row::Shrink));
    assert_eq!(s.seed, seed);
    assert!(s.world.rules.shrink);
    tap(&mut s, ArrowLeft);
    assert!(!s.thorns_at_start());
    assert_eq!(s.settings.last.shrink, Some(false));
    s.point(Row::Begin);
    tap(&mut s, Enter);
    s.advance(0.);
    assert_eq!(s.phase, Phase::Play);
    for _ in 0..60 {
        s.advance(TICK);
    }
    assert_eq!(s.phase, Phase::Play);
}

#[test]
fn the_first_ring_uses_the_configured_clock() {
    let mut s = menu_with(&[]);
    tap(&mut s, Enter);
    s.world.rules.minutes = 1;
    s.world.rules.shrink = true;
    assert!(s.thorns_at_start());
    s.point(Row::Minutes);
    tap(&mut s, ArrowRight);
    assert_eq!(s.world.rules.minutes, 2);
    assert!(s.world.rules.shrink);
    assert!(!s.thorns_at_start());
    s.world.rules.rings[0] = 120;
    assert!(s.thorns_at_start());
    s.world.rules.minutes = 0;
    assert!(!s.thorns_at_start());
    s.world.rules.minutes = 1;
    s.world.rules.rings.clear();
    assert!(!s.thorns_at_start());
}

#[test]
fn layout_swap_reserved_keys_and_restore_in_pause() {
    let mut s = open(80);
    tap(&mut s, KeyP);
    tap(&mut s, ArrowDown);
    tap(&mut s, Enter);
    s.point(Row::Language);
    tap(&mut s, ArrowRight);
    assert_eq!(s.settings.language, Some(Language::En));
    tap(&mut s, ArrowDown);
    tap(&mut s, Enter);
    assert_eq!(s.page(), Some(Page::Bindings));
    tap(&mut s, Enter);
    assert_eq!(s.binding, Some(0));
    for key in [KeyP, F11, Digit1] {
        tap(&mut s, key);
        assert!(s.rejected && s.binding == Some(0) && s.settings.fullscreen && s.paused);
    }
    tap(&mut s, Escape);
    assert!(s.binding.is_none() && !s.rejected);
    tap(&mut s, Enter);
    tap(&mut s, ArrowRight);
    assert_eq!(s.key_name(0), "→");
    assert_eq!(s.key_name(8), "W");
    s.point(Row::Bind(4));
    tap(&mut s, Enter);
    tap(&mut s, KeyE);
    assert_eq!(s.key_name(4), "E");
    tap(&mut s, KeyP);
    s.advance(TICK);
    assert!(last(&s).iter().all(|a| *a == Action::default()));
    down(&mut s, KeyW);
    tap(&mut s, ArrowRight);
    tap(&mut s, KeyE);
    tap(&mut s, Space);
    s.advance(TICK);
    assert_eq!(last(&s)[0].dir, Dir::Up);
    assert!(last(&s)[0].bomb);
    assert_eq!(last(&s)[1].dir, Dir::Right);
    s.advance(TICK);
    assert!(!last(&s)[0].bomb);
    s.keys.sync(|k| k == KeyE || k == ArrowRight);
    s.advance(TICK);
    assert!(!last(&s)[0].bomb);
    assert_eq!(last(&s)[0].dir, Dir::Up);
    assert_eq!(last(&s)[1].dir, Dir::Stay);
    s.open(Page::Bindings);
    s.point(Row::Defaults);
    tap(&mut s, Enter);
    assert_eq!(s.settings.keys, bindings::defaults());
    assert_eq!(s.key_name(4), s.language["space"]);
}

#[test]
fn remember_by_id_skip_missing_entries_and_leave_replay_choices_alone() {
    let mut s = menu_with(&["Basic", "A", "B"]);
    tap(&mut s, Enter);
    for row in [
        Row::Role(0),
        Row::Wins,
        Row::Minutes,
        Row::Fuse,
        Row::Shrink,
        Row::Eggs,
        Row::Map,
    ] {
        s.point(row);
        tap(&mut s, ArrowRight);
    }
    assert_eq!(s.chosen_map(), "random");
    s.input = vec![2, 3];
    s.set_language(Language::Ja);
    s.settings.volume = 1;
    s.settings.music = 0;
    s.settings.effects = 7;
    s.settings.fullscreen = false;
    s.settings.shake = false;
    s.settings.quality = crate::settings::Quality::Low;
    s.binding = Some(4);
    tap(&mut s, ShiftRight);
    s.remember();
    let stored = toml::to_string(&s.settings).unwrap();
    let mut v = menu_with(&["B", "Basic", "A"]);
    v.settings = toml::from_str(&stored).unwrap();
    v.restore();
    assert_eq!(v.settings, s.settings);
    assert_eq!(v.input, [3, 1]);
    assert_eq!(v.roles, [1, 0]);
    assert_eq!(v.chosen_map(), "random");
    assert_eq!(v.language["language_name"], "日本語");
    assert_eq!(v.key_name(4), "RShift");
    assert_eq!(v.world.rules.wins, s.world.rules.wins);
    assert_eq!(v.world.rules.minutes, s.world.rules.minutes);
    assert_eq!(v.world.rules.fuse, s.world.rules.fuse);
    assert_eq!(v.world.rules.shrink, s.world.rules.shrink);
    assert!(!v.world.rules.eggs);
    v.playback = true;
    v.world.rules.wins = 1;
    v.random_map = false;
    v.remember();
    assert_eq!(v.settings, s.settings);
    v.to_menu();
    assert_eq!(v.chosen_map(), "random");
    assert_eq!(v.world.rules.wins, s.world.rules.wins);
    let mut w = menu_with(&["B"]);
    w.settings = toml::from_str(&stored).unwrap();
    w.settings.last.board = "retired".into();
    w.settings.last.minutes = Some(888);
    w.restore();
    assert_eq!(w.input, [0, 1]);
    assert_eq!(w.chosen_map(), "jungle");
    assert_eq!(w.world.rules.minutes, Rules::default().minutes);
    assert_eq!(w.world.rules.fuse, s.world.rules.fuse);
    assert_eq!(w.settings.volume, 1);
}
#[test]
fn switching_preserves_local_names_only_in_their_language() {
    let local = Labels::from([
        ("characters".into(), "A|B".into()),
        ("title".into(), "Local".into()),
    ]);
    let mut s = Session::with(Rules::default(), local, vec![], 0);
    s.set_language(Language::Ja);
    assert_ne!(s.characters[0], "A");
    s.set_language(Language::Zh);
    assert_eq!(s.characters, ["A", "B"]);
    assert_eq!(s.language["title"], "Local");
    s.set_language(Language::En);
    assert_eq!(s.language["title"], "BOMBER");
    let old: Settings = toml::from_str("volume = 2").unwrap();
    assert!(old.language.is_none());
    assert_eq!(old.keys, bindings::defaults());
}

/// Run in a disposable installation only. Never touch an existing profile.
#[test]
#[ignore = "needs a fresh installation"]
fn profile_survives_a_full_restart() {
    let file = Path::new(SETTINGS);
    assert!(!file.exists() && Path::new("config/rules.toml").is_file());
    let mut s = Session::new(None);
    assert_eq!(s.settings.language, Some(Language::system()));
    assert!(s.maps.contains(&"post_office".to_owned()));
    tap(&mut s, ArrowDown);
    tap(&mut s, Enter);
    for row in [
        Row::Volume,
        Row::Music,
        Row::Effects,
        Row::Fullscreen,
        Row::Shake,
        Row::Quality,
        Row::Language,
    ] {
        s.point(row);
        tap(&mut s, ArrowLeft);
    }
    s.point(Row::Bindings);
    tap(&mut s, Enter);
    s.point(Row::Bind(8));
    tap(&mut s, Enter);
    tap(&mut s, KeyL);
    for _ in 0..3 {
        tap(&mut s, Escape);
    }
    s.point(Row::Start);
    tap(&mut s, Enter);
    for row in [
        Row::Control(0),
        Row::Role(0),
        Row::Wins,
        Row::Minutes,
        Row::Fuse,
        Row::Shrink,
        Row::Eggs,
    ] {
        s.point(row);
        tap(&mut s, ArrowRight);
    }
    s.point(Row::Map);
    tap(&mut s, Enter);
    let index = s.maps.iter().position(|id| id == "post_office").unwrap();
    for _ in 0..index {
        tap(&mut s, ArrowRight);
    }
    tap(&mut s, Enter);
    assert_eq!(s.chosen_map(), "post_office");
    let (settings, roles, input) = (s.settings, s.roles, s.input);
    let s = Session::new(None);
    assert_eq!(s.chosen_map(), "post_office");
    assert_eq!(s.settings, settings);
    assert_eq!(s.roles, roles);
    assert_eq!(s.input, input);
    assert_eq!(s.key_name(8), "L");
    assert_eq!(s.settings.last.wins, Some(s.world.rules.wins));
    assert_eq!(s.settings.last.fuse, Some(s.world.rules.fuse));
    assert_eq!(s.settings.last.minutes, Some(s.world.rules.minutes));
    assert_eq!(s.settings.last.shrink, Some(s.world.rules.shrink));
    assert_eq!(s.settings.last.eggs, Some(false));
    assert!(!s.world.rules.eggs);
    std::fs::remove_file(file).unwrap();
}
