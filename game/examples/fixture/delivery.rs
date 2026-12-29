//! Four five-second shots. Arrange an open middle path and two entrants at
//! the edge of it, then let the real board choose a target and resolve all
//! movement, fire, landings and pickups. No fabricated presentation events.
use super::{KeyCode, Rules, Script, Session, board};
use bomber_core::{Dir, EventKind, Tile, World};
use bomber_game::session::Phase;

pub fn shot(name: &str, seed: u64) -> (Session, Script, f64) {
    use KeyCode::*;
    let mut s = board(Rules::default(), seed);
    s.staged = false;
    s.advance(0.);
    assert_eq!(s.phase, Phase::Play);
    let mut rules = s.world.rules.clone();
    rules.boxes = 24;
    rules.egg_pairs = 0;
    let schedule = rules.egg_timing.expect("Egg timing");
    let x = rules.width / 2
        + match name {
            "egg_floor" | "egg_race" => -2,
            _ => 2,
        };
    let y = (rules.height / 2
        + if matches!(name, "egg_race" | "egg_catch") {
            0
        } else {
            1
        })
        / 2
        * 2;
    let cell = [x, y];
    let seek = (schedule.first_seconds - schedule.notice_seconds) * rules.tick_rate - 1;
    for n in seed..seed + 16000 {
        let mut w = World::new(rules.clone(), n, 0);
        // Require an open row in a sparse layout. A real charge in the
        // last take must be able to strike the destination from two cells out.
        if (1..rules.width - 1).any(|i| w.tile([i, y]) != Tile::Floor) {
            continue;
        }
        if w.tile([x, y - 1]) == Tile::Egg {
            continue;
        }
        for (i, d) in [-3, 3].into_iter().enumerate() {
            w.players[i].pos = w.middle([x + d, y]);
            w.players[i].dir = if i == 0 { Dir::Right } else { Dir::Left };
            w.players[i].quick_left = 0;
        }
        w.tick = seek;
        let mut probe = w.clone();
        probe.step(&[]);
        if probe.eggs.first().map(|e| e.at) != Some(cell) {
            continue;
        }
        w.events.clear();
        s.events.clear();
        s.cues.clear();
        s.previous = w.clone();
        s.world = w;
        let keys = match name {
            "egg_floor" => vec![
                (0.60, KeyD, 0.95),
                (0.9, ArrowLeft, 1.12),
                (1.6, ArrowRight, 1.94),
                (3.66, KeyA, 4.19),
            ],
            "egg_catch" => vec![
                (1.63, KeyD, 2.36),
                (0.9, ArrowLeft, 1.18),
                (3.47, KeyA, 4.22),
            ],
            "egg_race" => vec![
                (1.77, KeyD, 2.45),
                (1.88, ArrowLeft, 2.56),
                (3.37, KeyA, 4.18),
                (3.46, ArrowRight, 4.23),
            ],
            "egg_fry" => vec![
                (0.04, KeyD, 0.29),
                (0.40, Space, 0.47),
                (0.62, KeyA, 1.49),
                (1.8, ArrowLeft, 2.0),
                (2.48, ArrowRight, 2.88),
            ],
            _ => unreachable!(),
        };
        let mut check = s.world.clone();
        let mut report = Vec::new();
        for frame in 1..=300 {
            let t = frame as f64 / 60.;
            let mut actions = [bomber_core::Action::default(); 2];
            for &(a, key, b) in &keys {
                if t < a || t >= b {
                    continue;
                }
                match key {
                    KeyD => actions[0].dir = Dir::Right,
                    KeyA => actions[0].dir = Dir::Left,
                    ArrowRight => actions[1].dir = Dir::Right,
                    ArrowLeft => actions[1].dir = Dir::Left,
                    Space => actions[0].bomb = t < a + 1. / 60.,
                    _ => unreachable!(),
                }
            }
            check.step(&actions);
            report.extend(check.events.iter().filter_map(|e| {
                matches!(
                    e.kind,
                    EventKind::EggWarning
                        | EventKind::EggFry
                        | EventKind::EggLand
                        | EventKind::Pickup
                )
                .then_some((e.tick, e.kind, e.seat, e.item))
            }));
        }
        println!("Egg scene {name}, seed {n}, cell {cell:?}, events {report:?}");
        let pickups = report.iter().filter(|v| v.1 == EventKind::Pickup).count();
        assert_eq!(
            pickups,
            match name {
                "egg_catch" => 1,
                "egg_race" => 2,
                _ => 0,
            }
        );
        assert!(report.iter().any(|v| v.1
            == if name == "egg_fry" {
                EventKind::EggFry
            } else {
                EventKind::EggLand
            }));
        return (s, keys, 0.);
    }
    panic!("No suitable clearing");
}

// Four continuous five-second takes, keeping the score playing over the cuts.
#[derive(bevy::prelude::Resource)]
pub struct Takes {
    worlds: std::collections::VecDeque<World>,
    index: u32,
}

impl Takes {
    pub fn prepare(script: &mut Script, seed: u64) -> Self {
        let mut worlds = std::collections::VecDeque::new();
        for (i, scene) in ["egg_catch", "egg_race", "egg_fry"].into_iter().enumerate() {
            let shift = (i + 1) as f64 * 5.;
            let (s, keys, _) = shot(scene, seed + (i + 1) as u64 * 2001);
            worlds.push_back(s.world);
            script.extend(keys.into_iter().map(|(a, k, b)| (a + shift, k, b + shift)));
        }
        Self { worlds, index: 0 }
    }
}
pub fn cut(
    takes: Option<bevy::prelude::ResMut<Takes>>,
    mut s: bevy::prelude::ResMut<Session>,
    frame: bevy::prelude::Res<super::Film>,
) {
    let Some(mut takes) = takes else { return };
    if frame.clock + 0.5 / frame.rate >= 5. * (takes.index + 1) as f64
        && let Some(next) = takes.worlds.pop_front()
    {
        println!(
            "Take {} complete at tick {}: {:?}",
            takes.index, s.world.tick, s.tally
        );
        s.serial += 1;
        s.world = next.clone();
        s.previous = next;
        s.events.clear();
        s.tally.fill(Default::default());
        takes.index += 1;
    }
}
