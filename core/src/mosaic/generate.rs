//! Stamp complete, reflected mechanisms first. Then add solid tiles in
//! pairs, refusing any cut that would leave an isolated island.
use super::*;
use crate::arena::Deck;

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Piece {
    Tracks,
    Lane,
    Panel,
    Bend,
    Spray,
    Cord,
    Cheese,
    ShutterPair,
    Gust,
    Spikes,
}

struct Canvas {
    w: i32,
    h: i32,
    cells: Vec<u8>,
    occupied: Vec<bool>,
    f: Features,
}

impl Canvas {
    fn new([w, h]: Point) -> Self {
        let n = (w * h) as usize;
        let mut c = Self {
            w,
            h,
            cells: vec![b'?'; n],
            occupied: vec![false; n],
            f: Features::default(),
        };
        c.pair(n / 2, b'E');
        for i in [0, 1, w as usize] {
            c.pair(i, b'_')
        }
        c
    }
    fn flip(&self, [x, y]: Point) -> Point {
        [self.w - 1 - x, self.h - 1 - y]
    }
    fn xy(&self, i: usize) -> Point {
        [i as i32 % self.w, i as i32 / self.w]
    }
    fn pair(&mut self, i: usize, c: u8) {
        let j = self.cells.len() - 1 - i;
        self.cells[i] = c;
        self.cells[j] = c;
    }
    fn stamp(&mut self, tiles: &[(Point, u8)]) -> bool {
        let mut half = Vec::with_capacity(tiles.len());
        for &([x, y], tile) in tiles {
            if !(0..self.w).contains(&x) || !(0..self.h).contains(&y) {
                return false;
            }
            let i = (y * self.w + x) as usize;
            let k = i.min(self.cells.len() - 1 - i);
            if self.occupied[k]
                || half.contains(&k)
                || !matches!(self.cells[k], b'?' | b'_')
                || (self.cells[k] == b'_' && tile != b'_')
            {
                return false;
            }
            half.push(k);
        }
        for (i, &(_, tile)) in half.into_iter().zip(tiles) {
            self.pair(i, tile);
            self.occupied[i] = true;
        }
        true
    }

    fn tracks(&mut self, rng: &mut Deck, sorting: bool) {
        let a = if sorting {
            3
        } else {
            2 + rng.pick((self.h / 2 - 2) as usize) as i32
        };
        let b = if sorting && self.w >= 13 {
            5
        } else if sorting {
            2
        } else {
            2 + rng.pick((self.w / 2 - 2) as usize) as i32
        };
        let t = Letterpress {
            rows: [a, self.h - 1 - a],
            columns: [b, self.w - 1 - b],
        };
        for i in 0..self.cells.len() / 2 {
            if t.contains(self.xy(i)) {
                self.pair(i, b'+');
            }
        }
        self.f.letterpress = Some(t);
    }
    fn stamp_piece(&mut self, piece: Piece, p: Point, d: Dir, other: Dir, len: i32) -> bool {
        let [x, y] = p;
        let q = self.flip(p);
        match piece {
            Piece::Lane => {
                let mut tiles = vec![([x, y - 1], b'_'), ([x, y + 1], b'_')];
                tiles.extend(
                    b"_#_#_"
                        .iter()
                        .enumerate()
                        .map(|(i, &t)| ([x + i as i32 - 2, y], t)),
                );
                if !self.stamp(&tiles) {
                    return false;
                }
                self.f.sorting.extend([p, q]);
                if p == [2, 1] {
                    self.pair(2 * self.w as usize, b'G');
                }
            }
            Piece::Bend => {
                if !self.stamp(&[
                    (p, b'_'),
                    (d.offset(p, 1), b'_'),
                    (other.offset(p, 1), b'_'),
                ]) {
                    return false;
                }
                self.f.grooves.extend([
                    Groove {
                        at: p,
                        ends: [d, other],
                    },
                    Groove {
                        at: q,
                        ends: [d.opposite(), other.opposite()],
                    },
                ]);
            }
            Piece::Panel => {
                let pillar = d.offset(other.offset(p, 1), 1);
                if !self.stamp(&[
                    (p, b'_'),
                    (pillar, b'#'),
                    (d.offset(p, 1), b'_'),
                    (other.offset(p, 1), b'_'),
                ]) {
                    return false;
                }
                self.f.screens.extend([
                    Screen {
                        at: p,
                        pillar,
                        dir: d,
                        left: 0,
                    },
                    Screen {
                        at: q,
                        pillar: self.flip(pillar),
                        dir: d.opposite(),
                        left: 0,
                    },
                ]);
            }
            Piece::Spray | Piece::Cord => {
                let e = Edge {
                    at: p,
                    dir: if d.axis() == 0 { Dir::Right } else { Dir::Down },
                    len,
                };
                let mut tiles = Vec::new();
                for i in 0..len {
                    let a = e.near(i);
                    tiles.extend([(a, b'_'), (e.dir.offset(a, 1), b'_')]);
                }
                if !self.stamp(&tiles) {
                    return false;
                }
                let pair = Edge {
                    at: self.flip(e.dir.offset(e.near(len - 1), 1)),
                    ..e
                };
                if piece == Piece::Spray {
                    self.f.curtains.extend([e, pair]);
                } else {
                    self.f.lines.extend([e, pair]);
                }
            }
            Piece::Cheese => {
                // A clear square on both sides makes the first piercing shot possible.
                if !self.stamp(&[(p, b'+'), (d.offset(p, 1), b'_'), (d.offset(p, -1), b'_')]) {
                    return false;
                }
                self.f.cheese.extend([p, q]);
            }
            Piece::ShutterPair => {
                if !self.stamp(&[(p, b'+'), (d.offset(p, 1), b'_')]) {
                    return false;
                }
                self.f.shutters.extend([
                    Shutter { at: p, dir: d },
                    Shutter {
                        at: q,
                        dir: d.opposite(),
                    },
                ]);
            }
            Piece::Gust => {
                if x == 0
                    || y == 0
                    || x == self.w - 1
                    || y == self.h - 1
                    || !self.stamp(&[(p, b'_')])
                {
                    return false;
                }
                self.f.breeze = Some(Breeze::new([p, q], d));
            }
            Piece::Spikes => {
                // Save room to kick a charge against the post or push it instead.
                if !self.stamp(&[
                    (p, b'#'),
                    (d.offset(p, -2), b'_'),
                    (d.offset(p, -1), b'_'),
                    (d.offset(p, 1), b'_'),
                ]) {
                    return false;
                }
                self.f.spikes.extend([Spike::new(p), Spike::new(q)]);
            }
            Piece::Tracks => unreachable!(),
        }
        true
    }
    fn mechanism(&mut self, piece: Piece, rng: &mut Deck) -> bool {
        if piece == Piece::Lane && self.stamp_piece(piece, [2, 1], Dir::Right, Dir::Down, 1) {
            return true;
        }
        for i in 0..160 {
            let p = self.xy(rng.pick(self.cells.len()));
            let d = DIRS[rng.pick(4)];
            let other = DIRS[d.axis() + rng.pick(2) * 2];
            let len = if i < 40 {
                3 + rng.pick(3) as i32
            } else if i < 100 {
                2
            } else {
                1
            };
            if self.stamp_piece(piece, p, d, other, len) {
                return true;
            }
        }
        false
    }
    fn layout(&self) -> Vec<String> {
        self.cells
            .chunks(self.w as usize)
            .map(|row| String::from_utf8(row.to_vec()).unwrap())
            .collect()
    }
    fn clear(&self) -> bool {
        // In a partial drawing, an unassigned tile may still become a box.
        access::issues(&self.layout(), &self.f).is_empty()
    }
    fn fill(&mut self, rng: &mut Deck, range: [usize; 2], tile: u8) {
        let pct = range[0] + rng.pick(range[1] - range[0] + 1);
        let n = self.cells.len() / 2;
        let mut goal = (n * pct + 50) / 100;
        let mut placed = self.cells[..n]
            .iter()
            .filter(|&&c| c == tile || (tile == b'+' && c == b'G'))
            .count();
        // On a small field the four tracks can consume the entire box
        // budget. Leave room in the budget for two loose pairs as well.
        if tile == b'+' && self.f.letterpress.is_some() {
            goal = goal.max(placed + 2);
        }
        let mut spots: Vec<_> = (0..n).filter(|&i| self.cells[i] == b'?').collect();
        rng.shuffle(&mut spots);
        if tile == b'#' {
            // Favor spaced posts, keeping continuous kick and throw lanes.
            spots.sort_by_key(|&i| {
                let [x, y] = self.xy(i);
                x % 2 == 0 || y % 2 == 0
            });
        }
        for i in spots {
            if placed >= goal {
                break;
            }
            self.pair(i, tile);
            if tile != b'+' && !self.clear() {
                self.pair(i, b'?');
                continue;
            }
            placed += 1;
        }
    }
}

pub(super) fn draw(seed: u64, recipe: &Recipe) -> Result<Blueprint, String> {
    let mut rng = Deck(seed ^ 0x36ab_0945_c195_8763);
    let size = SIZES[rng.pick(SIZES.len())];
    use Piece::*;
    let mut bag = [
        Tracks,
        Lane,
        Panel,
        Bend,
        Spray,
        Cord,
        Cheese,
        ShutterPair,
        Gust,
        Spikes,
    ];
    rng.shuffle(&mut bag);
    let pieces = &mut bag[..rng.pick(4)];
    pieces.sort();
    for attempt in 0..24 {
        let mut c = Canvas::new(size);
        if attempt < 23 {
            if pieces.contains(&Tracks) {
                c.tracks(&mut rng, pieces.contains(&Lane));
            }
            if pieces.contains(&Lane) && !c.mechanism(Lane, &mut rng) {
                continue;
            }
        }
        // A short turn out of the first blast always stays unoccupied.
        let turn = (c.w + 1) as usize;
        if c.cells[turn] == b'?' {
            c.pair(turn, b'_')
        }
        if attempt < 23
            && !pieces
                .iter()
                .copied()
                .filter(|&p| p > Lane)
                .all(|p| c.mechanism(p, &mut rng))
        {
            continue;
        }
        if !c.clear() {
            continue;
        }
        c.fill(&mut rng, recipe.water, b'~');
        c.fill(&mut rng, recipe.pillars, b'#');
        c.fill(&mut rng, recipe.boxes, b'+');
        for b in &mut c.cells {
            if *b == b'?' {
                *b = b'_';
            }
        }
        if c.f.validate_grooves(c.w, c.h, &c.cells).is_err() || !c.clear() {
            continue;
        }
        return Ok(Blueprint {
            layout: c.layout(),
            features: c.f,
        });
    }
    Err("Unable to connect the field".into())
}
