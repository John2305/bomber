use super::*;
use std::collections::BTreeSet;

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

fn mechanisms(f: &Features) -> [bool; 10] {
    [
        !f.sorting.is_empty(),
        !f.grooves.is_empty(),
        !f.curtains.is_empty(),
        f.letterpress.is_some(),
        !f.screens.is_empty(),
        !f.lines.is_empty(),
        !f.cheese.is_empty(),
        !f.shutters.is_empty(),
        f.breeze.is_some(),
        !f.spikes.is_empty(),
    ]
}

#[test]
fn diverse_fixed_geometry_is_playable_and_repeatable() {
    let mut sizes = BTreeSet::new();
    let mut layouts = BTreeSet::new();
    let mut pieces = [false; 10];
    let mut solo = [false; 10];
    let mut mixed = [false; 10];
    let mut counts = [false; 4];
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
        let features = mechanisms(&b.features);
        let count = features.iter().filter(|&&v| v).count();
        counts[count] = true;
        let group = if count == 1 { &mut solo } else { &mut mixed };
        for (found, hit) in group.iter_mut().zip(features) {
            *found |= hit;
        }
        for (any, hit) in pieces.iter_mut().zip(features) {
            *any |= hit;
        }
        assert!(r.shrink);
        assert!(access::issues(&b.layout, &b.features).is_empty());
        let a = World::new(r.clone(), seed, 0);
        let other = World::new(r.clone(), seed.wrapping_add(1), 1);
        assert_eq!(a.tiles, other.tiles);
        assert!(a.tiles.iter().eq(a.tiles.iter().rev()));
        assert_eq!(a.at(a.players[0].pos), other.at(other.players[1].pos));
        assert_eq!(a.at(a.players[1].pos), other.at(other.players[0].pos));
    }
    assert_eq!(sizes.len(), SIZES.len());
    assert!(pieces.into_iter().all(|v| v));
    assert!(solo.into_iter().all(|v| v));
    assert!(mixed.into_iter().all(|v| v));
    assert!(counts.into_iter().all(|v| v));
    assert!(densities.into_iter().all(|d| d.len() >= 4));
}

#[test]
fn a_packed_type_case_still_has_room_for_loose_boxes() {
    let mut r = Rules::default();
    for seed in [11538, 13379] {
        r.select_mosaic(seed).unwrap();
        let Some(tracks) = r.map.features.letterpress else {
            continue;
        };
        let loose = r
            .map
            .layout
            .iter()
            .flat_map(|s| s.bytes())
            .enumerate()
            .filter(|&(i, c)| {
                c == b'+' && !tracks.contains([i as i32 % r.width, i as i32 / r.width])
            })
            .count();
        assert!(loose >= 4);
    }
    assert_ne!(
        Blueprint::generate(11538).unwrap().layout,
        Blueprint::generate(13379).unwrap().layout
    );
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
