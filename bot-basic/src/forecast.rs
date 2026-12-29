//! What the board will look like, tick by tick, if nobody adds a charge.
//! Times are ticks from the current observation.
use bomber_core::{DIRS, Dir, Point, Rules, cell, center};
use bomber_protocol::{BombView, PlayerView, State};

pub const NEVER: u32 = u32::MAX;

#[derive(Clone)]
pub struct Charge {
    pub at: Point,
    pub power: i32,
    pub time: u32,
    pub quick: bool,
}

pub struct Forecast<'a> {
    rules: &'a Rules,
    /// When each cell can be entered. Boxes open once a blast has burnt them.
    open: Vec<u32>,
    /// Cells closed by a charge, until it is gone.
    shut: Vec<(Point, u32)>,
    /// Fire per cell with its first and last tick and whether it is deadly.
    fire: Vec<Vec<(u32, u32, bool)>>,
    /// Errors in the estimated walking times that a walk must tolerate.
    margin: u32,
    /// Nothing changes any more after this.
    pub end: u32,
}
impl<'a> Forecast<'a> {
    pub fn new(s: &State, rules: &'a Rules, charges: &[Charge], margin: u32) -> Self {
        let open = s
            .grid
            .iter()
            .flat_map(|row| row.bytes())
            .map(|b| if b == b'.' { 0 } else { NEVER })
            .collect::<Vec<_>>();
        let mut f = Self {
            rules,
            fire: vec![vec![]; open.len()],
            open,
            shut: vec![],
            margin,
            end: 0,
        };
        for b in &s.burning {
            let i = f.id([b.x, b.y]).unwrap();
            f.open[i] = b.left;
        }
        for t in &s.thorns {
            f.burn([t.x, t.y], t.r#in, NEVER, true);
        }
        for v in &s.flames {
            f.burn([v.x, v.y], 0, v.left, !v.quick);
        }
        f.blast(s, charges.to_vec());
        f
    }
    fn blast(&mut self, s: &State, mut charges: Vec<Charge>) {
        // Always take the next charge to go off. It may hurry others along.
        while let Some(i) = (0..charges.len()).min_by_key(|&i| charges[i].time) {
            let c = charges.swap_remove(i);
            let gone = c.time + self.rules.flame;
            self.end = self.end.max(gone);
            self.shut.push((c.at, c.time));
            let mut cells = vec![c.at];
            for d in DIRS {
                for n in 1..=c.power {
                    let p = d.offset(c.at, n);
                    let Some(k) = self.id(p) else { break };
                    let solid = self.open[k] > c.time;
                    if solid && matches!(tile(s, p), b'#' | b'^') {
                        break;
                    }
                    cells.push(p);
                    if solid {
                        self.open[k] = self.open[k].min(gone);
                        break;
                    }
                    // A pickup would stop the fire, but somebody may take it first.
                    if charges.iter().any(|o| o.at == p) {
                        break;
                    }
                }
            }
            for p in cells {
                for o in charges.iter_mut().filter(|o| o.at == p) {
                    o.time = o.time.min(c.time + self.rules.chain)
                }
                self.burn(p, c.time, gone, !c.quick)
            }
        }
    }
    fn burn(&mut self, p: Point, from: u32, to: u32, deadly: bool) {
        if let Some(i) = self.id(p) {
            self.fire[i].push((from, to, deadly))
        }
    }
    pub fn cells(&self) -> usize {
        self.open.len()
    }
    pub fn id(&self, [x, y]: Point) -> Option<usize> {
        let r = self.rules;
        ((0..r.width).contains(&x) && (0..r.height).contains(&y))
            .then(|| (y * r.width + x) as usize)
    }
    pub fn point(&self, id: usize) -> Point {
        [id as i32 % self.rules.width, id as i32 / self.rules.width]
    }
    pub fn ever_open(&self, id: usize) -> bool {
        self.open[id] != NEVER
    }
    /// Whether a cell can be entered at a given time.
    pub fn enter(&self, p: Point, time: u32) -> bool {
        self.id(p).is_some_and(|i| self.open[i] <= time)
            && !self.shut.iter().any(|&(q, until)| q == p && time <= until)
    }
    /// Whether standing in a cell is harmless during the whole span.
    pub fn safe(&self, p: Point, from: u32, to: u32) -> bool {
        !self.burns(p, from, to, true)
    }
    /// Whether a new charge would be set off at once. Harmless fire does that too.
    pub fn lit(&self, p: Point, time: u32) -> bool {
        self.burns(p, time, time, false)
    }
    fn burns(&self, p: Point, from: u32, to: u32, only_deadly: bool) -> bool {
        self.id(p).is_none_or(|i| {
            self.fire[i].iter().any(|&(start, stop, deadly)| {
                (deadly || !only_deadly)
                    && to + self.margin >= start
                    && from <= stop.saturating_add(self.margin)
            })
        })
    }
}

pub fn tile(s: &State, [x, y]: Point) -> u8 {
    s.grid
        .get(y as usize)
        .and_then(|row| row.as_bytes().get(x as usize))
        .copied()
        .unwrap_or(b'#')
}
/// Cells a charge would cover on the present board, center first.
pub fn reach(s: &State, at: Point, power: i32) -> Vec<Point> {
    let mut out = vec![at];
    for d in DIRS {
        for n in 1..=power {
            let p = d.offset(at, n);
            if matches!(tile(s, p), b'#' | b'^') {
                break;
            }
            out.push(p);
            let stops = tile(s, p) != b'.'
                || s.items.iter().any(|i| [i.x, i.y] == p)
                || s.bombs.iter().any(|b| b.land.is_none() && [b.x, b.y] == p);
            if stops {
                break;
            }
        }
    }
    out
}
/// Where a charge ends up that slides from a cell in some ticks from now, and
/// when it goes off there. The same cell means that it cannot move.
pub fn slide(s: &State, r: &Rules, b: &BombView, d: Dir, start: u32) -> (Point, u32) {
    let mut p = [b.x, b.y];
    let middle = center(p, r.unit);
    let ahead = ([b.px, b.py][d.axis()] - middle[d.axis()]) * d.sign();
    // Distance to the border of the next cell.
    let mut way = r.unit / 2 - ahead;
    loop {
        let q = d.offset(p, 1);
        let time = start + (way / r.slide) as u32 + 1;
        let charge = |o: &BombView| o.land.is_none() && [o.x, o.y] == q;
        let player = |v: &PlayerView| v.alive && cell([v.px, v.py], r.unit) == q;
        if tile(s, q) != b'.'
            || s.bombs.iter().any(charge)
            || s.players.iter().any(player)
            || time > b.fuse
        {
            return (p, b.fuse);
        }
        // Rolling into any fire sets it off at once.
        if s.flames.iter().any(|f| [f.x, f.y] == q && f.left >= time) {
            return (q, time);
        }
        p = q;
        way += r.unit;
    }
}
