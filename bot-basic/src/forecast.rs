//! What the board will look like, tick by tick, if nobody adds a charge.
//! Times are ticks from the current observation.
use bomber_core::{DIRS, Dir, Point, Rules, cell, center};
use bomber_protocol::{BombView, PlayerView, State};

pub const NEVER: u32 = u32::MAX;

#[derive(Clone)]
pub struct Charge {
    pub at: Point,
    /// First step on which a gust can move this charge.
    pub ground: u32,
    pub power: i32,
    pub time: u32,
    pub quick: bool,
}

pub struct Forecast<'a> {
    rules: &'a Rules,
    /// When each cell can be entered. Boxes open once a blast has burnt them.
    open: Vec<u32>,
    /// Cells closed by a charge, until it is gone.
    shut: Vec<(Point, u32, u32)>,
    gust: Option<bomber_core::WindState>,
    /// Fire per cell with its first and last tick and whether it is deadly.
    fire: Vec<Vec<(u32, u32, bool)>>,
    /// Errors in the estimated walking times that a walk must tolerate.
    margin: u32,
    /// Walking can retain a shield. Attacks always use an unshielded board.
    shield: u32,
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
            gust: s.features.as_ref().and_then(|f| f.breeze),
            margin,
            shield: 0,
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
            let p = [v.x, v.y];
            if let Some(end) = dry_through(s, rules, p, 0, v.left) {
                f.burn(p, 0, end, !v.quick);
            }
        }
        f.blast(s, charges.to_vec());
        f
    }
    pub fn shielded(mut self, ticks: u32) -> Self {
        self.shield = ticks;
        self
    }
    fn blast(&mut self, s: &State, mut charges: Vec<Charge>) {
        let mut gust = self.gust;
        // Always take the next charge to go off. It may hurry others along.
        while let Some(i) = (0..charges.len()).min_by_key(|&i| charges[i].time) {
            if let Some(wind) = gust
                && wind.left <= charges[i].time
            {
                self.sweep(&mut charges, wind);
                gust = None;
                continue;
            }
            let c = charges.swap_remove(i);
            let gone = c.time + self.rules.flame;
            self.end = self.end.max(gone);
            let start = if let Some(w) = self.gust
                && c.ground == w.left
            {
                w.left
            } else {
                0
            };
            self.shut.push((c.at, start, c.time));
            // A wet charge still occupies its cell until its fuse runs out.
            if wet(s, self.rules, c.at, c.time) {
                continue;
            }
            let mut cells = vec![c.at];
            for d in DIRS {
                for n in 1..=c.power {
                    let p = d.offset(c.at, n);
                    let Some(k) = self.id(p) else { break };
                    let solid = self.open[k] > c.time;
                    if solid && matches!(tile(s, p), b'#' | b'^' | b'~')
                        || wet(s, self.rules, p, c.time)
                    {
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
                if let Some(end) = dry_through(s, self.rules, p, c.time, gone) {
                    self.burn(p, c.time, end, !c.quick);
                }
            }
        }
    }
    // The next gust is within the fuse horizon. Resolve any touching
    // charges together before tracing the first blast on that step.
    fn sweep(&mut self, charges: &mut [Charge], wind: bomber_core::WindState) {
        let tick = wind.left;
        let moving: Vec<_> = charges
            .iter()
            .map(|c| {
                let mut p = c.at;
                if c.ground > tick {
                    return false;
                }
                loop {
                    p = wind.dir.offset(p, 1);
                    if self.id(p).is_none_or(|i| self.open[i] > tick) {
                        return false;
                    }
                    if !charges
                        .iter()
                        .any(|other| other.at == p && other.ground <= tick)
                    {
                        return true;
                    }
                }
            })
            .collect();
        for (c, moved) in charges.iter_mut().zip(moving) {
            // Lines snare rolling charges only. A prism still punctures one
            // pressed against it by the wind, even across a string.
            if c.ground <= tick && self.rules.map.features.prism(wind.dir.offset(c.at, 1)) {
                c.time = tick;
            } else if moved {
                self.shut.push((c.at, 0, tick.saturating_sub(1)));
                c.at = wind.dir.offset(c.at, 1);
                c.ground = tick;
                // A movement margin is for footwork only. It must not
                // ignite a charge after a jet has already put the fire out.
                if self.id(c.at).is_some_and(|i| {
                    self.fire[i]
                        .iter()
                        .any(|&(a, b, _)| (a..=b).contains(&tick))
                }) {
                    c.time = tick;
                }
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
            && !self
                .shut
                .iter()
                .any(|&(q, start, until)| q == p && (start..=until).contains(&time))
    }
    /// Whether standing in a cell is harmless during the whole span.
    pub fn safe(&self, p: Point, from: u32, to: u32) -> bool {
        if self.burns(p, from, to, true) {
            return false;
        }
        if let Some(w) = self.gust
            && from <= w.left
            && w.left <= to
        {
            let q = w.dir.offset(p, 1);
            // A blocker may disappear before the gust. Allow for both outcomes.
            if self.id(q).is_some_and(|i| self.open[i] <= w.left) {
                return !self.burns(q, w.left, to, true);
            }
        }
        true
    }
    /// Whether a new charge would be set off at once. Harmless fire does that too.
    pub fn lit(&self, p: Point, time: u32) -> bool {
        self.burns(p, time, time, false)
    }
    fn burns(&self, p: Point, mut from: u32, to: u32, only_deadly: bool) -> bool {
        if only_deadly && self.shield > 0 {
            if to <= self.shield {
                return false;
            }
            from = from.max(self.shield + 1);
        }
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
pub fn wet(s: &State, r: &Rules, p: Point, time: u32) -> bool {
    r.map
        .features
        .spray
        .as_ref()
        .is_some_and(|spray| spray.covers(p, s.tick.saturating_add(time)))
}

/// A jet cuts short a flame already in progress. It never grows back.
fn dry_through(s: &State, r: &Rules, p: Point, from: u32, to: u32) -> Option<u32> {
    let Some(spray) = &r.map.features.spray else {
        return Some(to);
    };
    let mut t = from;
    loop {
        let phase = spray.state(s.tick.saturating_add(t));
        if phase.wet
            && spray
                .groups
                .get(phase.group)
                .is_some_and(|g| g.contains(&p))
        {
            return (t > from).then(|| t - 1);
        }
        if phase.left == 0 || phase.left > to - t {
            return Some(to);
        }
        t += phase.left;
    }
}

/// Cells threatened at detonation, using only visible obstacles.
pub fn reach(s: &State, r: &Rules, at: Point, power: i32, time: u32) -> Vec<Point> {
    if wet(s, r, at, time) {
        return vec![];
    }
    let mut out = vec![at];
    for d in DIRS {
        for n in 1..=power {
            let p = d.offset(at, n);
            if matches!(tile(s, p), b'#' | b'^' | b'~') || wet(s, r, p, time) {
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
    let mut d = if ahead <= 0 {
        r.map.features.exit(p, d)
    } else {
        d
    };
    // Distance to the border of the next cell.
    let mut way = r.unit / 2 - ahead;
    loop {
        let q = d.offset(p, 1);
        let time = start + (way / r.slide) as u32 + 1;
        if r.map.features.prism(q) && !r.map.features.line(p, d) {
            // Contact is resolved at the center before entering the solid.
            let steps = ((way - r.unit / 2).max(0) as u32).div_ceil(r.slide as u32);
            return (p, b.fuse.min(start + steps.max(1)));
        }
        let charge = |o: &BombView| o.land.is_none() && [o.x, o.y] == q;
        let player = |v: &PlayerView| v.alive && cell([v.px, v.py], r.unit) == q;
        if r.map.features.line(p, d)
            || tile(s, q) != b'.'
            || s.bombs.iter().any(charge)
            || s.players.iter().any(player)
            || time > b.fuse
        {
            return (p, b.fuse);
        }
        // Rolling into any fire sets it off at once.
        if s.flames.iter().any(|f| {
            [f.x, f.y] == q && f.left >= time && dry_through(s, r, q, 0, time) == Some(time)
        }) {
            return (q, time);
        }
        p = q;
        d = r.map.features.exit(p, d);
        way += r.unit;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::{Groove, World};
    #[test]
    fn a_string_is_a_stop_for_rolling_only() {
        let mut r = Rules::default();
        r.map.features.lines.push(bomber_core::Edge {
            at: [3, 0],
            dir: Dir::Right,
            len: 11,
        });
        let w = World::new(r.clone(), 12, 0);
        let mut s = State::read(&w, 0, vec![], vec![]);
        s.grid = vec![".".repeat(13); 11];
        let [px, py] = center([1, 2], r.unit);
        let b = BombView {
            id: 1,
            x: 1,
            y: 2,
            px,
            py,
            owner: 0,
            fire: 3,
            fuse: 100,
            quick: false,
            state: "rest".into(),
            dir: None,
            land: None,
        };
        assert_eq!(slide(&s, &r, &b, Dir::Right, 0), ([3, 2], 100));
        let b = BombView {
            x: 3,
            px: px + 2 * r.unit,
            ..b
        };
        assert_eq!(slide(&s, &r, &b, Dir::Right, 0), ([3, 2], 100));
        assert!(reach(&s, &r, [3, 2], 3, 100).contains(&[6, 2]));
    }

    #[test]
    fn water_never_opens_or_transmits_fire() {
        let r = Rules::default();
        let w = World::new(r.clone(), 10, 0);
        let mut s = State::read(&w, 0, vec![], vec![]);
        s.grid = vec![".".repeat(13); 11];
        s.grid[2].replace_range(3..4, "~");
        let f = Forecast::new(
            &s,
            &r,
            &[Charge {
                at: [2, 2],
                ground: 0,
                time: 40,
                power: 6,
                quick: false,
            }],
            0,
        );
        assert!(!f.ever_open(f.id([3, 2]).unwrap()));
        assert!(f.safe([4, 2], 30, 70) && !f.lit([3, 2], 40));
        assert!(!reach(&s, &r, [2, 2], 4, 40).contains(&[3, 2]));
    }

    #[test]
    fn jets_stop_rays_and_quench_flames_without_relighting_or_pausing_fuses() {
        let mut r = Rules::default();
        let mut s = State::read(&World::new(r.clone(), 80, 0), 0, vec![], vec![]);
        s.grid = vec![".".repeat(13); 11];
        let wet = [2, 2];
        let dry = [1, 2];
        let spray = bomber_core::Spray::new(vec![vec![wet, [10, 8]], vec![[2, 3], [10, 7]]]);
        let end = spray.wet + 3;
        s.tick = spray.dry - 3;
        r.map.features.spray = Some(spray);
        let charge = |at, time| Charge {
            at,
            ground: 0,
            time,
            power: 4,
            quick: false,
        };
        for (time, covered) in [(2, false), (3, true), (end - 1, true), (end, false)] {
            let fire = Forecast::new(&s, &r, &[charge(wet, time)], 0);
            assert_eq!(fire.safe(dry, time, time), covered);
            assert!(!fire.enter(wet, time) && fire.enter(wet, time + 1));
            let incoming = Forecast::new(&s, &r, &[charge(dry, time)], 0);
            assert_eq!(incoming.safe([3, 2], time, time), covered);
            assert_eq!(reach(&s, &r, dry, 4, time).contains(&[3, 2]), !covered);
            assert_eq!(reach(&s, &r, wet, 4, time).is_empty(), covered);
        }
        let f = Forecast::new(&s, &r, &[charge(dry, 2)], 0);
        assert!(f.lit(wet, 2) && !f.lit(wet, 3) && f.lit([3, 2], 3));
        s.flames.push(bomber_protocol::Fire {
            x: 2,
            y: 2,
            left: end + 5,
            quick: false,
        });
        let f = Forecast::new(&s, &r, &[], 0);
        assert!(f.lit(wet, 2) && f.safe(wet, 3, end + 5));
        let f = Forecast::new(&s, &r, &[charge(dry, 3), charge(wet, end)], 0);
        assert!(!f.safe([2, 1], end, end));
    }

    #[test]
    fn the_kick_forecast_follows_both_marked_turns_and_respects_a_block() {
        let mut r = Rules::default();
        r.map.features.grooves = vec![
            Groove {
                at: [2, 2],
                ends: [Dir::Left, Dir::Down],
            },
            Groove {
                at: [2, 6],
                ends: [Dir::Up, Dir::Right],
            },
        ];
        let w = World::new(r.clone(), 10, 0);
        let mut s = State::read(&w, 0, vec![], vec![]);
        s.grid = vec![".".repeat(13); 11];
        s.grid[6].replace_range(4..5, "+");
        let [px, py] = center([1, 2], r.unit);
        let b = BombView {
            id: 1,
            x: 1,
            y: 2,
            px,
            py,
            owner: 0,
            fire: 2,
            fuse: 60,
            quick: true,
            state: "rest".into(),
            dir: None,
            land: None,
        };
        assert_eq!(slide(&s, &r, &b, Dir::Right, 0), ([3, 6], 60));
        s.grid[3].replace_range(2..3, "+");
        assert_eq!(slide(&s, &r, &b, Dir::Right, 0), ([2, 2], 60));
        let stopped = BombView {
            x: 2,
            px: px + r.unit,
            ..b
        };
        assert_eq!(slide(&s, &r, &stopped, Dir::Right, 0), ([2, 2], 60));
    }
}
