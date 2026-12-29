//! Walks through the forecast. Only walks that outlast every known blast count.
use crate::forecast::Forecast;
use bomber_core::{DIRS, Dir, Point, Rules, center};

pub struct Route<'a> {
    board: &'a Forecast<'a>,
    rules: &'a Rules,
    /// Subunits per tick.
    speed: i32,
    /// Order of preference among equally good directions.
    order: [Dir; 4],
}
/// What being in a cell is worth.
#[derive(Clone, Copy, Default)]
pub struct Goal {
    /// While a blast is still due there.
    pub hasty: i32,
    /// Once nothing threatens the cell any more.
    pub calm: i32,
    /// Time of a contested delivery and value for being there on time.
    pub delivery: Option<(u32, i32)>,
}
/// Price of the time it takes to walk one cell, in units of a goal's value.
/// Fine enough to tell a short wait from no wait at all.
const STEP: i32 = 2 * SCALE;
pub const SCALE: i32 = 16;

impl<'a> Route<'a> {
    pub fn new(board: &'a Forecast<'a>, rules: &'a Rules, speed: i32, order: [Dir; 4]) -> Self {
        Self {
            board,
            rules,
            speed,
            order,
        }
    }
    /// Whether somebody in a cell at a given time can outlast everything.
    pub fn survives(&self, cell: Point, time: u32) -> bool {
        self.explore(cell, time, &[]).is_some()
    }
    fn stride(&self) -> u32 {
        ((self.rules.unit + self.speed - 1) / self.speed) as u32
    }
    /// The best first move from an exact position at a given time, and what it
    /// leads to. Nothing if no first move survives.
    pub fn choose(&self, pos: Point, time: u32, goals: &[Goal]) -> Option<(Dir, i32)> {
        let unit = self.rules.unit;
        let here = pos.map(|v| v.div_euclid(unit));
        let middle = center(here, unit);
        let walk = |to: Point| {
            let way = (to[0] - pos[0]).abs() + (to[1] - pos[1]).abs();
            ((way + self.speed - 1) / self.speed) as u32
        };
        // A first move ends in the center of a cell at some time.
        let mut moves = vec![];
        let hold = self.rules.decide_every;
        if self.board.safe(here, time, time + hold) {
            // Waiting between two centers does not bring the next one closer.
            moves.push((Dir::Stay, here, time + hold + walk(middle)));
        }
        for d in self.order {
            let next = d.offset(here, 1);
            if self.board.enter(next, time) {
                let arrive = time + walk(center(next, unit));
                let border = arrive.saturating_sub(self.stride() / 2).max(time);
                if self.board.safe(here, time, border) && self.board.safe(next, border, arrive) {
                    moves.push((d, next, arrive));
                }
            }
            // The center of this cell may lie ahead. The next decision comes only
            // after some ticks, so a short way overshoots and has to come back.
            if (middle[d.axis()] - pos[d.axis()]) * d.sign() > 0 {
                let ticks = walk(middle);
                let arrive = time + ticks.max((2 * hold).saturating_sub(ticks));
                if self.board.safe(here, time, arrive) {
                    moves.push((d, here, arrive));
                }
            }
        }
        let mut best: Option<(Dir, i32)> = None;
        for (d, cell, arrive) in moves {
            let Some(value) = self.explore(cell, arrive, goals) else {
                continue;
            };
            let value = value - (arrive - time) as i32 * STEP / self.stride() as i32;
            if best.is_none_or(|b| value > b.1) {
                best = Some((d, value))
            }
        }
        best
    }
    /// Value of the best goal that can be reached alive, minus the way there.
    fn explore(&self, start: Point, time: u32, goals: &[Goal]) -> Option<i32> {
        let board = self.board;
        let stride = self.stride();
        // Time advances in small slices, so that a gap between two blasts can be
        // used at any moment. A walk to the next cell takes several of them.
        let slice = self.rules.decide_every;
        let cross = stride.div_ceil(slice) as usize;
        // Long enough to cross the board and to see the last known blast.
        // Keep the original minimum lookahead. Allow longer lanes on large boards.
        let span = (self.rules.width + self.rules.height - 4).max(20) as u32;
        let horizon = board.end.saturating_sub(time).max(span * stride);
        let layers = (horizon / slice) as usize + cross;
        let at = |n: usize| time + n as u32 * slice;
        let wait = |p: Point, n: usize| board.safe(p, at(n), at(n + 1));
        let walk = |p: Point, d: Dir, n: usize| {
            let q = d.offset(p, 1);
            let (from, border) = (at(n), at(n) + stride / 2);
            let fine = board.enter(q, from)
                && board.safe(p, from, border)
                && board.safe(q, border, from + stride);
            fine.then(|| board.id(q)).flatten()
        };
        // First find out from where the end can still be reached alive.
        let cells = board.cells();
        let start = board.id(start)?;
        let last = at(layers + cross);
        if goals.is_empty() && board.safe(board.point(start), time, last) {
            return Some(0);
        }
        // Waiting suffices on every cell without a scheduled lethal blast.
        // Only cells in danger need a backwards search, even on a wide board.
        let danger: Vec<usize> = (0..cells)
            .filter(|&i| board.ever_open(i) && !board.safe(board.point(i), time, last))
            .collect();
        let mut alive = vec![true; (layers + cross + 1) * cells];
        for n in (0..layers).rev() {
            for &i in &danger {
                let p = board.point(i);
                alive[n * cells + i] = wait(p, n) && alive[(n + 1) * cells + i]
                    || DIRS
                        .into_iter()
                        .any(|d| walk(p, d, n).is_some_and(|j| alive[(n + cross) * cells + j]));
            }
        }
        if !alive[start] {
            return None;
        }
        if goals.is_empty() {
            return Some(0);
        }
        // Then walk there and look at every cell on the way.
        let mut front = vec![false; alive.len()];
        front[start] = true;
        let floor: Vec<usize> = (0..cells).filter(|&i| board.ever_open(i)).collect();
        let ceiling = floor
            .iter()
            .map(|&i| {
                goals[i].calm.max(goals[i].hasty) + goals[i].delivery.map_or(0, |(_, value)| value)
            })
            .max()?;
        let mut best = i32::MIN;
        for n in 0..layers {
            if ceiling - n as i32 * STEP / cross as i32 <= best {
                break;
            }
            for &i in &floor {
                if !front[n * cells + i] {
                    continue;
                }
                let p = board.point(i);
                let calm = board.safe(p, at(n), board.end.max(at(n)));
                let mut value = if calm { goals[i].calm } else { goals[i].hasty };
                // A detour may be much longer than the straight-line estimate.
                // Check the actual arrival, a safe wait and escape after impact.
                if let Some((due, bonus)) = goals[i].delivery
                    && at(n) <= due + slice
                {
                    let landing = (due.saturating_sub(time).div_ceil(slice) as usize)
                        .max(n)
                        .min(layers);
                    if alive[landing * cells + i] && board.safe(p, at(n), at(landing).max(due)) {
                        value += bonus;
                    }
                }
                best = best.max(value - n as i32 * STEP / cross as i32);
                if wait(p, n) && alive[(n + 1) * cells + i] {
                    front[(n + 1) * cells + i] = true
                }
                for d in DIRS {
                    if let Some(j) = walk(p, d, n).filter(|&j| alive[(n + cross) * cells + j]) {
                        front[(n + cross) * cells + j] = true
                    }
                }
            }
        }
        Some(best)
    }
}
