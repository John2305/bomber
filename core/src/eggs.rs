//! Neutral deliveries have their own random stream. A warning exposes the
//! landing cell only. Contents are chosen when the egg reaches the board.
use super::*;
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EggTiming {
    pub first_seconds: u32,
    pub gap_seconds: [u32; 2],
    pub notice_seconds: u32,
    pub min_distance: i32,
    pub max_difference: i32,
}
impl EggTiming {
    pub(super) fn valid(self, hz: u32) -> bool {
        self.notice_seconds > 0
            && self.first_seconds > self.notice_seconds
            && self.gap_seconds[0] > self.notice_seconds
            && self.gap_seconds[0] <= self.gap_seconds[1]
            && self.min_distance >= 0
            && self.max_difference >= 0
            && self
                .first_seconds
                .max(self.gap_seconds[1])
                .checked_mul(hz)
                .is_some()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FallingEgg {
    pub at: Point,
    pub left: u32,
}
#[derive(Clone)]
pub(super) struct Clock {
    due: u32,
    deck: arena::Deck,
}
impl Clock {
    pub(super) fn new(r: &Rules, seed: u64) -> Self {
        Self {
            due: r
                .egg_timing
                .map_or(u32::MAX, |t| t.first_seconds.saturating_mul(r.tick_rate)),
            deck: arena::Deck(seed ^ 0x5c485950_4f535421),
        }
    }
}
impl World {
    fn available(&self, kind: Kind) -> bool {
        let r = &self.rules;
        self.players.iter().any(|p| {
            (p.alive || self.duel.is_some())
                && match kind {
                    Kind::Bomb => p.bombs < r.capacity_limit,
                    Kind::Fire => p.fire < r.fire_limit,
                    Kind::Speed => p.speed < r.speed + r.speed_gain * r.speed_limit,
                }
        })
    }
    fn distances(&self, start: Point) -> Vec<i32> {
        let mut queue = VecDeque::from([start]);
        let mut d = vec![-1; self.tiles.len()];
        d[self.index(start)] = 0;
        while let Some(p) = queue.pop_front() {
            let step = d[self.index(p)] + 1;
            for q in DIRS.map(|dir| dir.offset(p, 1)) {
                if self.tile(q) == Tile::Floor && d[self.index(q)] < 0 && self.bomb_at(q).is_none()
                {
                    d[self.index(q)] = step;
                    queue.push_back(q);
                }
            }
        }
        d
    }
    fn landing_candidates(&self, timing: EggTiming) -> Vec<Point> {
        let mut alive = self
            .players
            .iter()
            .filter(|p| p.alive)
            .map(|p| self.at(p.pos));
        let (Some(a), Some(b)) = (alive.next(), alive.next()) else {
            return vec![];
        };
        let da = self.distances(a);
        let db = self.distances(b);
        let connected = da.iter().zip(&db).any(|(&a, &b)| a >= 0 && b >= 0);
        let mut best = (2, i32::MAX);
        let mut out = Vec::new();
        let w = self.rules.width;
        for (i, tile) in self.tiles.iter().enumerate() {
            if *tile != Tile::Floor {
                continue;
            }
            let p = [i as i32 % w, i as i32 / w];
            if self.rules.map.features.occupies(p)
                || self.bomb_at(p).is_some()
                || self
                    .bombs
                    .iter()
                    .any(|b| matches!(b.motion, Motion::Air { land, .. } if land == p))
                || self.items.iter().any(|v| v.0 == p)
                || self.eggs.iter().any(|e| e.at == p)
                || self.growth[self.grown..]
                    .iter()
                    .take_while(|v| v.0 < self.egg_clock.due)
                    .any(|v| v.1 == p)
            {
                continue;
            }
            let manhattan = |q: Point| (p[0] - q[0]).abs() + (p[1] - q[1]).abs();
            let (u, v) = if connected {
                (da[i], db[i])
            } else {
                (manhattan(a), manhattan(b))
            };
            if u < 0 || v < 0 {
                continue;
            }
            let diff = (u - v).abs();
            let rank = if diff <= timing.max_difference && u.min(v) >= timing.min_distance {
                (0, 0)
            } else {
                (1, diff)
            };
            if rank < best {
                best = rank;
                out.clear();
            }
            if rank == best {
                out.push(p);
            }
        }
        out
    }
    pub(super) fn deliver(&mut self) {
        if self.ending.is_some() {
            return;
        }
        let Some(timing) = self.rules.egg_timing else {
            return;
        };
        let now = self.tick + 1;
        let notice = timing.notice_seconds * self.rules.tick_rate;
        if now == self.egg_clock.due.saturating_sub(notice) {
            if !self.rules.drops.iter().any(|&kind| self.available(kind)) {
                self.egg_clock.due = u32::MAX;
                return;
            }
            let cells = self.landing_candidates(timing);
            if !cells.is_empty() {
                let at = cells[self.egg_clock.deck.pick(cells.len())];
                self.eggs.push(FallingEgg { at, left: notice });
                self.emit_cell(EventKind::EggWarning, at).ticks = Some(notice);
            }
        } else if let Some(egg) = self.eggs.first_mut() {
            egg.left -= 1;
        }
        if now != self.egg_clock.due {
            return;
        }
        let [min, max] = timing.gap_seconds;
        let gap = min + self.egg_clock.deck.pick((max - min + 1) as usize) as u32;
        self.egg_clock.due = now.saturating_add(gap * self.rules.tick_rate);
        let Some(FallingEgg { at, .. }) = self.eggs.pop() else {
            return;
        };
        if self.flames.iter().any(|f| f.at == at) {
            self.emit_cell(EventKind::EggFry, at);
            return;
        }
        let kinds: Vec<_> = self
            .rules
            .drops
            .iter()
            .copied()
            .filter(|&k| self.available(k))
            .collect();
        if self.tile(at) != Tile::Floor || kinds.is_empty() || self.items.iter().any(|v| v.0 == at)
        {
            self.emit_cell(EventKind::EggLand, at);
            return;
        }
        let item = kinds[self.egg_clock.deck.pick(kinds.len())];
        self.items.push((at, item));
        self.emit_cell(EventKind::EggLand, at).item = Some(item);
    }
}
