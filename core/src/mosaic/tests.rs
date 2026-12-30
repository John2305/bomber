use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn workshop_boards_keep_their_playtest_rules() {
    for (id, size) in [
        ("pinwheel", [11, 9]),
        ("cloudstep", [13, 11]),
        ("shuttle", [17, 9]),
        ("windsock", [11, 9]),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../config/maps/{id}.toml"));
        if !path.exists() {
            continue;
        }
        let mut saved = Rules::default();
        let text = std::fs::read_to_string(path).unwrap();
        saved.apply_map(id, false, &text).unwrap();
        assert_eq!(saved.map.theme, id);
        let drawing = Blueprint {
            layout: saved.map.layout.clone(),
            features: saved.map.features.clone(),
        };
        assert_eq!(drawing.size(), size);
        let mut trial = Rules::default();
        trial.apply_blueprint("custom_preview", &drawing).unwrap();
        trial.map.id = id.into();
        trial.map.theme = id.into();
        assert_eq!(saved, trial);
        let world = World::new(saved, 8, 0);
        assert!(world.tiles.iter().eq(world.tiles.iter().rev()));
    }
}

fn check_lanes(w: &World) {
    let (width, height) = (w.rules.width, w.rules.height);
    let open = |p| !matches!(w.tile(p), Tile::Pillar | Tile::Wall);
    let mut posts = 0;
    let mut lanes = 0;
    let mut ends = 0;
    for y in 0..height {
        for x in 0..width {
            let p = [x, y];
            if !open(p) {
                if w.tile(p) == Tile::Pillar
                    && !w.features.prism(p)
                    && [Dir::Right, Dir::Down]
                        .iter()
                        .any(|d| open(d.offset(p, -1)) && open(d.offset(p, 1)))
                {
                    posts += 1;
                }
                continue;
            }
            if DIRS.iter().filter(|d| open(d.offset(p, 1))).count() == 1 {
                ends += 1;
                assert!(x + y > 3 && width + height - 2 - x - y > 3);
            }
            assert!(!open([x + 1, y]) || !open([x, y + 1]) || !open([x + 1, y + 1]));
            for d in [Dir::Right, Dir::Down] {
                if !open(d.offset(p, -1))
                    && (1..=8).all(|i| {
                        let q = d.offset(p, i);
                        open(q)
                            && (i == 8 || (!w.features.line(q, d) && w.features.exit(q, d) == d))
                    })
                {
                    lanes += 1;
                }
            }
        }
    }
    assert!(posts >= 8 && lanes >= 2 && (2..=6).contains(&ends));
    let water = w.tiles.iter().filter(|&&t| t == Tile::Wall).count();
    assert!(water * 8 <= w.tiles.len());
    assert!(water == 0 || (!w.features.lines.is_empty() && !w.features.prisms.is_empty()));
}

fn place(w: &mut World, p: Point) {
    assert_eq!(w.tile(p), Tile::Floor);
    w.players[0].pos = w.middle(p);
    w.step(&[Action {
        bomb: true,
        ..Action::default()
    }]);
}

fn kick(w: &mut World, p: Point, dir: Dir) {
    let from = dir.offset(p, -1);
    assert_eq!(w.tile(from), Tile::Floor);
    assert!(w.bomb_at(p).is_some());
    w.players[0].pos = w.middle(from);
    w.step(&[Action {
        dir,
        ..Action::default()
    }]);
    assert!(w.events.iter().any(|e| e.kind == EventKind::Kick));
    for _ in 0..20 {
        w.step(&[]);
    }
}

// Use the actual opening layout, including crates. Only move the kicker and
// the clock to set up the shot; the simulation owns the bomb throughout.
fn check_interaction(mut w: World) {
    let f = w.features.clone();
    let g = f.grooves.first();
    let post = f.prisms.first();
    let edge = f.lines.first();
    let spray = f.spray.as_ref();
    match (g, post, edge, spray, f.breeze) {
        (None, None, None, None, None) => assert_eq!(f, Features::default()),
        (Some(g), Some(_), None, None, None) => {
            let p = g.ends[0].offset(g.at, 1);
            place(&mut w, p);
            kick(&mut w, p, g.ends[0].opposite());
            assert!(w.contacts.groove && w.contacts.prism && w.bombs.is_empty());
        }
        (None, Some(&p), None, None, Some(b)) => {
            w.tick = b.period - 1;
            place(&mut w, b.dir.offset(p, -1));
            assert!(w.contacts.wind_into_prism && w.bombs.is_empty());
        }
        (None, None, Some(e), None, Some(b)) => {
            let caught = e.near(1);
            let p = b.dir.offset(caught, -1);
            place(&mut w, p);
            kick(&mut w, p, b.dir);
            assert!(w.contacts.line && w.bomb_at(caught).is_some());
            w.tick = b.period - 1;
            w.step(&[]);
            assert!(w.contacts.wind_over_line && w.bomb_at(b.dir.offset(caught, 1)).is_some());
        }
        (Some(g), None, None, Some(s), None) => {
            w.tick = s.dry;
            let p = g.ends[0].offset(g.at, 1);
            place(&mut w, p);
            kick(&mut w, p, g.ends[0].opposite());
            let outlet = g.ends[1].offset(g.at, 1);
            assert!(w.contacts.groove && w.features.wet(outlet));
            assert!(w.bomb_at(outlet).is_some());
            for _ in 0..w.rules.quick_fuse {
                if w.bombs.is_empty() {
                    break;
                }
                w.step(&[]);
            }
            assert!(w.contacts.spray && w.flames.is_empty() && w.bombs.is_empty());
        }
        (None, Some(&post), None, Some(s), None) => {
            let p = s.groups[0][0];
            let dir = DIRS.into_iter().find(|d| d.offset(p, 1) == post).unwrap();
            for wet in [true, false] {
                let mut game = w.clone();
                game.tick = if wet { s.dry } else { 0 };
                place(&mut game, p);
                kick(&mut game, p, dir);
                assert!(game.contacts.prism && game.bombs.is_empty());
                assert_eq!(game.contacts.spray, wet);
            }
        }
        (Some(g), None, None, None, Some(b)) => {
            w.tick = b.period - 1;
            place(&mut w, b.dir.offset(g.at, -1));
            assert!(w.contacts.wind && w.bomb_at(g.at).is_some());
            kick(&mut w, g.at, b.dir);
            assert!(w.contacts.groove);
        }
        (None, Some(&post), Some(e), None, None) => {
            let mut exposed = w.clone();
            let p = e.dir.offset(post, 2);
            place(&mut w, p);
            kick(&mut w, p, e.dir.opposite());
            assert!(w.contacts.line && !w.contacts.prism);
            assert!(w.bomb_at(e.dir.offset(post, 1)).is_some());
            let p = e.dir.offset(post, -1);
            place(&mut exposed, p);
            kick(&mut exposed, p, e.dir);
            assert!(exposed.contacts.prism && !exposed.contacts.line);
        }
        _ => panic!("Unexpected combination: {f:?}"),
    }
}

#[test]
fn diverse_fixed_geometry_is_playable_and_repeatable() {
    let mut sizes = BTreeSet::new();
    let mut layouts = BTreeSet::new();
    let mut counts = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut walls = BTreeSet::new();
    let mut densities = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
    let mut r = Rules {
        shrink: true,
        ..Default::default()
    };
    r.select_map("mosaic", false).unwrap();
    for seed in (0..512).chain([u64::MAX]) {
        r.prepare_round(seed)
            .unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let b = r.blueprint().unwrap();
        assert_eq!(b, Blueprint::generate(seed).unwrap());
        sizes.insert(b.size());
        assert!(layouts.insert(b.layout.clone()));
        for (all, tile) in densities.iter_mut().zip([b'#', b'~', b'+']) {
            all.insert(
                b.layout
                    .iter()
                    .flat_map(|row| row.bytes())
                    .filter(|&c| c == tile)
                    .count(),
            );
        }
        let f = &b.features;
        let mix = [
            !f.grooves.is_empty(),
            !f.prisms.is_empty(),
            !f.lines.is_empty(),
            f.spray.is_some(),
            f.breeze.is_some(),
        ];
        assert!(f.letterpress.is_none());
        *counts.entry(mix).or_insert(0) += 1;
        walls.insert(
            b.layout
                .iter()
                .flat_map(|row| row.bytes())
                .map(|c| Tile::fixed(c).is_some())
                .collect::<Vec<_>>(),
        );
        assert!(r.shrink);
        assert!(access::issues(&b.layout, &b.features).is_empty());
        let a = World::new(r.clone(), seed, 0);
        check_lanes(&a);
        if seen.insert((b.size(), mix)) {
            check_interaction(a.clone());
            let saved = toml::to_string(&b).unwrap();
            let drawing = toml::from_str(&saved).unwrap();
            let mut replay = r.clone();
            replay.prepare_round(seed.wrapping_add(1)).unwrap();
            replay.apply_blueprint("mosaic", &drawing).unwrap();
            assert_eq!(r, replay);
        }
        let other = World::new(r.clone(), seed.wrapping_add(1), 1);
        // A repeated drawing keeps every crate. A different gameplay seed
        // can move the guarantees and the contents between those crates.
        let shape = |t: &Tile| if *t == Tile::Egg { Tile::Box } else { *t };
        assert!(a.tiles.iter().map(shape).eq(other.tiles.iter().map(shape)));
        assert_eq!(a.tiles, World::new(r.clone(), seed, 1).tiles);
        assert!(a.tiles.iter().eq(a.tiles.iter().rev()));
        assert_eq!(a.at(a.players[0].pos), other.at(other.players[1].pos));
        assert_eq!(a.at(a.players[1].pos), other.at(other.players[0].pos));
    }
    assert_eq!(sizes.len(), SIZES.len());
    assert!(walls.len() >= 100);
    assert_eq!(seen.len(), SIZES.len() * 8);
    assert_eq!(counts.len(), 8);
    assert!((110..=230).contains(&counts.remove(&[false; 5]).unwrap()));
    assert!(counts.values().all(|n| (15..=90).contains(n)));
    assert!(densities.into_iter().all(|d| d.len() >= 4));
}

#[test]
fn applying_a_drawing_is_atomic_and_preserves_original_choices() {
    let mut r = Rules::default();
    let before = r.clone();
    r.prepare_round(42).unwrap();
    assert_eq!(before, r);
    assert!(r.blueprint().is_none());
    let mut b = Blueprint::generate(15).unwrap();
    for id in [
        "jungle",
        "not_mosaic",
        "custom_",
        "custom_../file",
        "custom_x_wide",
    ] {
        assert!(r.apply_blueprint(id, &b).is_err());
    }
    b.layout[0].replace_range(0..1, "~");
    assert!(r.apply_blueprint("mosaic", &b).is_err());
    assert_eq!(r, before);
}

#[test]
fn movement_reaches_shelter_on_each_opening() {
    let mut r = Rules::default();
    for seed in 0..128 {
        r.select_mosaic(seed).unwrap();
        let mut w = World::new(r.clone(), seed, 0);
        let distance = if w.tile([1, 1]) == Tile::Floor { 1 } else { 2 };
        let run = distance * r.unit / r.speed;
        for t in 0..r.quick_fuse {
            let dir = if (t as i32) < run {
                Dir::Right
            } else if (t as i32) < run + r.unit / r.speed {
                Dir::Down
            } else {
                Dir::Stay
            };
            w.step(&[dir, dir.opposite()].map(|dir| Action {
                dir,
                bomb: t == 0,
                ..Action::default()
            }));
        }
        assert!(!w.flames.is_empty());
        for p in &w.players {
            let [x, y] = w.at(p.pos);
            assert!(
                x > 0 && x < r.width - 1 && y > 0 && y < r.height - 1,
                "seed {seed} at {x},{y}"
            );
            assert!(!w.flames.iter().any(|f| f.at == [x, y]));
        }
    }
}
