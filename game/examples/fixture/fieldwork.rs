//! A sparring pair resting in the middle of the board. The two players
//! then approach a gift, leave a bomb and return for the reward.
use super::{KeyCode, Rules, Script, Session, board};
use bomber_core::{Dir, Tile, World};
pub fn visit(seed: u64) -> (Session, Script, f64) {
    use KeyCode::*;
    let mut s = board(Rules::default(), seed);
    s.staged = false;
    s.advance(0.);
    let mut r = s.world.rules.clone();
    r.boxes = 12;
    r.egg_pairs = 0;
    r.quick = 0;
    let x = r.width / 2;
    let y = r.height / 2;
    let gift = [x, y];
    let goals = [[x - 2, y - 1], [x + 2, y + 1]];
    for n in seed..seed + 2000 {
        let mut w = World::new(r.clone(), n, 0);
        if w.tile(gift) != Tile::Egg
            || [y - 1, y + 1]
                .into_iter()
                .any(|l| (x - 3..=x + 3).any(|i| w.tile([i, l]) != Tile::Floor))
        {
            continue;
        }
        for (i, cell) in goals.into_iter().enumerate() {
            w.players[i].pos = w.middle(cell);
            w.players[i].dir = Dir::Down;
        }
        s.world = w.clone();
        s.previous = w;
        s.events.clear();
        s.cues.clear();
        println!("Fieldwork scene at {gift:?} seed {n}.");
        let script = vec![
            (13.05, KeyD, 13.55),
            (13.25, ArrowLeft, 13.50),
            (13.70, Space, 13.78),
            (13.97, KeyA, 14.21),
            (15.72, KeyA, 16.32),
            (16.37, ArrowLeft, 16.62),
            (16.69, ArrowUp, 17.0),
            (17.5, ArrowDown, 17.83),
            (17.90, ArrowRight, 18.61),
            (19.10, KeyD, 20.40),
            (20.70, KeyS, 21.36),
        ];
        return (s, script, 0.);
    }
    panic!("No suitable clearing");
}
