//! Build the two halves together. Keep the chosen interaction playable from
//! the first frame, then vary the surrounding posts without cutting a route.
use super::*;
use crate::arena::Deck;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pair {
    Plain,
    BendPrism,
    WindPrism,
    WindLine,
    SprayBend,
    SprayPrism,
    WindBend,
    LinePrism,
}

impl Pair {
    fn pick(rng: &mut Deck) -> Self {
        use Pair::*;
        const PAIRS: [Pair; 7] = [
            BendPrism, WindPrism, WindLine, SprayBend, SprayPrism, WindBend, LinePrism,
        ];
        if rng.pick(3) == 0 {
            Plain
        } else {
            PAIRS[rng.pick(PAIRS.len())]
        }
    }
}

struct Canvas {
    w: i32,
    h: i32,
    cells: Vec<u8>,
    f: Features,
}

impl Canvas {
    fn new([w, h]: Point) -> Self {
        let mut c = Self {
            w,
            h,
            cells: vec![b'?'; (w * h) as usize],
            f: Features::default(),
        };
        for y in (1..h).step_by(2) {
            for x in (1..w).step_by(2) {
                c.pair([x, y], b'#');
            }
        }
        c.pair([w / 2, h / 2], b'E');
        // Either opening run can turn after two steps. Only '?' may become a crate.
        for p in [[0, 0], [1, 0], [2, 0], [0, 1], [2, 1], [0, 2], [1, 2]] {
            c.pair(p, b'_');
        }
        c
    }

    fn flip(&self, [x, y]: Point) -> Point {
        [self.w - 1 - x, self.h - 1 - y]
    }

    fn xy(&self, i: usize) -> Point {
        [i as i32 % self.w, i as i32 / self.w]
    }

    fn index(&self, [x, y]: Point) -> usize {
        (y * self.w + x) as usize
    }

    fn pair(&mut self, p: Point, tile: u8) {
        let i = self.index(p);
        let j = self.cells.len() - 1 - i;
        self.cells[i] = tile;
        self.cells[j] = tile;
    }

    fn prism(&mut self, p: Point) {
        self.pair(p, b'#');
        self.f.prisms = vec![p, self.flip(p)];
    }

    fn spray(&mut self, a: Point, b: Point) {
        self.f.spray = Some(Spray::new(vec![
            vec![a, self.flip(a)],
            vec![b, self.flip(b)],
        ]));
    }

    fn wind(&mut self, p: Point, d: Dir) {
        self.f.breeze = Some(Breeze::new([p, self.flip(p)], d));
    }

    fn line(&mut self, at: Point, dir: Dir) {
        let edge = Edge { at, dir, len: 3 };
        let other = Edge {
            at: self.flip(dir.offset(edge.near(edge.len - 1), 1)),
            ..edge
        };
        self.f.lines = vec![edge, other];
    }

    fn stamp(&mut self, pair: Pair, rng: &mut Deck) -> Dir {
        use Pair::*;
        // Work in either orientation. Both outer lanes remain long kick routes.
        let (right, down, w) = if rng.pick(2) == 0 {
            (Dir::Right, Dir::Down, self.w)
        } else {
            (Dir::Down, Dir::Right, self.h)
        };
        let at = |x, y| down.offset(right.offset([0, 0], x), y);
        // A pocket at each non-starting corner.
        self.pair(at(w - 1, 1), b'#');
        let column = |first, rng: &mut Deck| {
            let choices: Vec<_> = (first..w - 2).step_by(2).filter(|&x| x != w / 2).collect();
            choices[rng.pick(choices.len())]
        };
        match pair {
            Plain => {}
            BendPrism | SprayBend | WindBend => {
                let x = column(3, rng);
                let step = if x == 3 || (x != w - 4 && rng.pick(2) == 0) {
                    1
                } else {
                    -1
                };
                let exit = if step > 0 { right } else { right.opposite() };
                let bend = at(x, 2);
                let inlet = at(x, 3);
                let outlet = at(x + step, 2);
                let stop = at(x + 2 * step, 2);
                // Shift the two flanking posts to open a perpendicular run-up.
                for p in [at(x - 1, 3), at(x + 1, 3), stop] {
                    self.pair(p, b'#');
                }
                for p in [bend, inlet, outlet, at(x, 4)] {
                    self.pair(p, b'_');
                }
                self.f.grooves = vec![
                    Groove {
                        at: bend,
                        ends: [down, exit],
                    },
                    Groove {
                        at: self.flip(bend),
                        ends: [down.opposite(), exit.opposite()],
                    },
                ];
                // One tile after turning, the bomb strikes the prism or comes
                // to rest on the outlet, where the spray can quench it.
                match pair {
                    BendPrism => self.prism(stop),
                    SprayBend => self.spray(outlet, inlet),
                    _ => self.wind(at(x, 4), down.opposite()),
                }
            }
            WindLine => {
                let x = 3 + rng.pick((w - 6) as usize) as i32;
                for i in x - 2..=x + 2 {
                    self.pair(at(i, 2), b'_');
                }
                self.line(at(x, 1), right);
                self.wind(at(x - 1, 2), right);
            }
            WindPrism | SprayPrism | LinePrism => {
                let x = column(2, rng);
                self.prism(at(x, 3));
                for y in [1, 2, 4, 5] {
                    self.pair(at(x, y), b'_');
                }
                match pair {
                    WindPrism => self.wind(at(x, 2), down),
                    SprayPrism => self.spray(at(x, 2), at(x, 4)),
                    _ => {
                        // The line covers one face, plus a gap two cells along
                        // the span. A kick from the other side still detonates.
                        self.pair(at(x, 6), b'_');
                        let gap = if x < w / 2 { x - 2 } else { x + 2 };
                        self.pair(at(gap, 3), b'_');
                        self.pair(at(gap, 4), b'_');
                        self.line(at(x.min(gap), 3), down);
                    }
                }
            }
        }
        down
    }

    fn open(&self, p @ [x, y]: Point) -> bool {
        (0..self.w).contains(&x)
            && (0..self.h).contains(&y)
            && Tile::fixed(self.cells[self.index(p)]).is_none()
    }

    fn playable(&self) -> bool {
        // Symmetry lets us count in one half. The central tile cannot
        // have exactly one exit, and is never a throw post.
        let mut dead = 0;
        let mut throws = 0;
        for (i, &tile) in self.cells[..self.cells.len() / 2].iter().enumerate() {
            let p @ [x, y] = self.xy(i);
            if tile == b'#' && !self.f.prism(p) {
                if [Dir::Right, Dir::Down]
                    .into_iter()
                    .any(|d| self.open(d.offset(p, -1)) && self.open(d.offset(p, 1)))
                {
                    throws += 1;
                }
            } else if self.open(p) && DIRS.iter().filter(|d| self.open(d.offset(p, 1))).count() == 1
            {
                if x + y <= 3 || self.w + self.h - 2 - x - y <= 3 {
                    return false;
                }
                dead += 1;
            }
        }
        (1..=3).contains(&dead)
            && throws >= 4
            && water::check_connected(self.w, self.h, &self.cells).is_ok()
    }

    fn target(&self, rng: &mut Deck, [min, max]: [usize; 2]) -> usize {
        let pct = min + rng.pick(max - min + 1);
        (self.cells.len() / 2 * pct + 50) / 100
    }

    fn stagger(&mut self, rng: &mut Deck, range: [usize; 2], down: Dir) {
        let goal = self.target(rng, range);
        let mut posts = self.cells.iter().filter(|&&c| c == b'#').count() / 2;
        let mut shifts = Vec::new();
        for i in 0..self.cells.len() / 2 {
            let p @ [x, y] = self.xy(i);
            if x % 2 == 1 && y % 2 == 1 {
                for d in [Dir::Right, Dir::Down] {
                    let axis = d.axis();
                    if d != down || (p[axis] > 1 && self.flip(p)[axis] > 1) {
                        shifts.push((p, d));
                    }
                }
            }
        }
        rng.shuffle(&mut shifts);
        // Replacing one post by its two neighbors keeps a solid tile in
        // every 2x2 block. Never shift a mechanism or a reserved approach.
        for (p, d) in shifts {
            if posts >= goal {
                break;
            }
            let a = d.offset(p, -1);
            let b = d.offset(p, 1);
            let old = [a, b].map(|q| self.cells[self.index(q)]);
            if self.cells[self.index(p)] != b'#'
                || old.iter().any(|&c| !matches!(c, b'?' | b'#'))
                || !old.contains(&b'?')
            {
                continue;
            }
            self.pair(p, b'?');
            self.pair(a, b'#');
            self.pair(b, b'#');
            if self.playable() {
                posts += usize::from(old == [b'?', b'?']);
            } else {
                self.pair(p, b'#');
                self.pair(a, old[0]);
                self.pair(b, old[1]);
            }
        }
    }

    fn water(&mut self, rng: &mut Deck, range: [usize; 2]) {
        let mut goal = self.target(rng, range).min(self.cells.len() / 16);
        let mut posts: Vec<_> = (0..self.cells.len() / 2)
            .filter(|&i| self.cells[i] == b'#' && !self.f.occupies(self.xy(i)))
            .collect();
        rng.shuffle(&mut posts);
        for i in posts {
            if goal == 0 {
                break;
            }
            let p = self.xy(i);
            self.pair(p, b'~');
            if self.playable() {
                goal -= 1;
            } else {
                self.pair(p, b'#');
            }
        }
    }

    fn finish(mut self, rng: &mut Deck, range: [usize; 2]) -> Blueprint {
        let count = self.target(rng, range);
        let layout = opening::plan(
            &self.cells,
            self.w,
            &self.f,
            opening::drawing_zone(self.w, self.h, &self.f),
            count,
            opening::drawing_pairs(count, self.w),
            rng,
        );
        for i in layout.eggs.into_iter().chain(layout.plain) {
            self.pair(self.xy(i), b'+');
        }
        for cell in &mut self.cells {
            if *cell == b'?' {
                *cell = b'_';
            }
        }
        Blueprint {
            layout: self
                .cells
                .chunks(self.w as usize)
                .map(|row| String::from_utf8(row.to_vec()).unwrap())
                .collect(),
            features: self.f,
        }
    }
}

pub(super) fn draw(seed: u64, recipe: &Recipe) -> Result<Blueprint, String> {
    let mut rng = Deck(seed ^ 0x36ab_0945_c195_8763);
    let mut c = Canvas::new(SIZES[rng.pick(SIZES.len())]);
    let pair = Pair::pick(&mut rng);
    let down = c.stamp(pair, &mut rng);
    c.stagger(&mut rng, recipe.pillars, down);
    if pair == Pair::LinePrism {
        c.water(&mut rng, recipe.water);
    }
    if !c.playable() {
        return Err("Unable to connect the field".into());
    }
    Ok(c.finish(&mut rng, recipe.boxes))
}
