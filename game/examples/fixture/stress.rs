//! Deliberately loaded full board. Only the initial placements are synthetic.
//! Clone a real charge, then let the rules determine all fire and breakage.
use super::{Film, Session, board};
use bevy::prelude::*;
use bomber_core::{Action, Dir, EventKind, Rules, Tile, World as Board};
use bomber_game::session::Phase;

#[derive(Resource)]
pub struct Repeat {
    start: Board,
    cycles: usize,
}
impl Repeat {
    pub fn new(start: &Board) -> Self {
        Self {
            start: start.clone(),
            cycles: 0,
        }
    }
}
pub fn repeat(start: Option<ResMut<Repeat>>, frame: Res<Film>, mut s: ResMut<Session>) {
    let Some(mut start) = start else { return };
    if s.world.tick >= start.start.tick + 48 && frame.bench > 0 {
        s.world.clone_from(&start.start);
        s.previous.clone_from(&start.start);
        s.events.clear();
        s.phase = Phase::Play;
        s.after = 0.;
        start.cycles += 1;
    }
}
pub fn session() -> Session {
    let mut r = Rules {
        capacity: 5,
        quick: 0,
        fire: 5,
        ..Default::default()
    };
    let args: Vec<_> = std::env::args().collect();
    if let Some(pair) = args
        .windows(2)
        .find(|p| p[0] == "--map" && !matches!(p[1].as_str(), "jungle" | "jungle_pixel"))
    {
        r.select_map(&pair[1], args.iter().any(|arg| arg == "--wide"))
            .expect("Installed board");
    }
    for seed in 1..=4096 {
        let w = Board::new(r.clone(), seed, 0);
        let floor: Vec<_> = (0..r.height)
            .flat_map(|y| (0..r.width).map(move |x| [x, y]))
            .filter(|&p| w.tile(p) == Tile::Floor)
            .collect();
        for &root in &floor {
            let mut cells = vec![root];
            for j in 0..10 {
                if j >= cells.len() || cells.len() >= 10 {
                    break;
                }
                let from = cells[j];
                for dir in [Dir::Left, Dir::Right, Dir::Up, Dir::Down] {
                    // Walking through the jets is legal, but the next charge
                    // must be reachable by fire for this stress test.
                    if w.features.curtain(from, dir) {
                        continue;
                    }
                    let p = dir.offset(from, 1);
                    if w.tile(p) == Tile::Floor && !cells.contains(&p) {
                        cells.push(p)
                    }
                }
            }
            if cells.len() < 10 {
                continue;
            }
            let mut w = w.clone();
            w.step(&[
                Action {
                    bomb: true,
                    ..Default::default()
                },
                Action::default(),
            ]);
            let sample = w.bombs.pop().unwrap();
            for (i, p) in cells.iter().take(10).enumerate() {
                let mut b = sample.clone();
                b.id = i as u64 + 1;
                b.pos = w.middle(*p);
                b.owner = i % 2;
                b.fuse = if i == 0 { 7 } else { 73 };
                w.bombs.push(b)
            }
            // Keep the countdown overlay out of the stress view.
            w.tick = 120;
            let hazards = w.forecast();
            let safe: Vec<_> = floor
                .iter()
                .copied()
                .filter(|[x, y]| hazards[(y * r.width + x) as usize].is_none())
                .collect();
            if safe.len() < 2 {
                continue;
            }
            for (i, p) in [safe[0], *safe.last().unwrap()].into_iter().enumerate() {
                w.players[i].pos = w.middle(p);
                w.players[i].bombs = 5;
            }
            let mut probe = w.clone();
            let mut count = 0;
            let mut broken = 0;
            let mut peak = 0;
            for _ in 0..48 {
                probe.step(&[Action::default(); 2]);
                count += probe
                    .events
                    .iter()
                    .filter(|e| e.kind == EventKind::Explode)
                    .count();
                broken += probe
                    .events
                    .iter()
                    .filter(|e| e.kind == EventKind::Break)
                    .count();
                peak = peak.max(probe.flames.len());
            }
            if count != 10 {
                continue;
            }
            let boxes = (0..r.height)
                .flat_map(|y| (0..r.width).map(move |x| [x, y]))
                .filter(|&p| matches!(w.tile(p), Tile::Egg | Tile::Box))
                .count();
            println!(
                "Stress seed {seed}, intact boxes {boxes}, chain {count}, broken {broken}, peak fire {peak}"
            );
            let mut s = board(r, seed);
            s.world = w.clone();
            s.previous = w;
            s.lead = bomber_game::session::LEAD;
            s.phase = Phase::Play;
            s.cues.clear();
            return s;
        }
    }
    panic!("No dense layout")
}
