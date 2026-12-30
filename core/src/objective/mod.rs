//! Score races have their own boards and never enter the elimination timer.
use super::*;
use std::cmp::Ordering;

mod sweep;
#[cfg(test)]
mod tests;
mod treasure;

/// Public board setup. Included in the replay checksum, absent in old games.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Goal {
    Treasure {
        target: u32,
        refill: u32,
        starts: [Point; 3],
    },
    Sweep {
        hop: u32,
        delay: u32,
        starts: [Point; 5],
    },
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gem {
    pub at: Point,
    pub value: u32,
    /// A scattered gem travels from this cell and becomes collectible at zero.
    pub from: Point,
    pub left: u32,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bug {
    pub id: u32,
    /// Seat responsible for this bank, independent of starting rotation.
    pub seat: usize,
    pub at: Point,
    pub to: Point,
    pub left: u32,
    /// A new arrival is visible but not yet vulnerable. Its hop clock waits.
    pub wake: u32,
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Objective {
    pub home: [Point; 2],
    /// Held points in Treasure, remaining targets in Sweep.
    pub score: [u32; 2],
    pub respawn: [u32; 2],
    pub shield: [u32; 2],
    pub gems: Vec<Gem>,
    pub bugs: Vec<Bug>,
}

impl Map {
    pub(crate) fn split_river(&self) -> bool {
        matches!(self.goal, Some(Goal::Sweep { .. }))
    }

    pub(crate) fn check_goal(&self, r: &Rules, cells: &[u8]) -> Result<(), String> {
        let err = || "Invalid objective board or starting cells".to_string();
        let Some(goal) = self.goal else {
            return if matches!(self.id.as_str(), "treasure" | "sweep") {
                Err(err())
            } else {
                Ok(())
            };
        };
        let (w, h) = (r.width, r.height);
        if r.spawns != [[0, 0], [w - 1, h - 1]]
            || r.teams.len() != 2
            || r.teams[0] == r.teams[1]
            || self.features != Features::default()
            || self.theme != self.id
            || self.wide
        {
            return Err(err());
        }
        let clear = |[x, y]: Point| {
            (0..w).contains(&x) && (0..h).contains(&y) && cells[(y * w + x) as usize] == b'_'
        };
        let check = |starts: &[Point]| {
            starts.iter().enumerate().all(|(i, &p)| {
                clear(p) && p != [0, 0] && p[1] * w + p[0] < w * h / 2 && !starts[..i].contains(&p)
            })
        };
        match goal {
            Goal::Treasure {
                target,
                refill,
                starts,
            } => {
                if self.id != "treasure"
                    || target != 22
                    || refill == 0
                    || !check(&starts)
                    || !clear([w / 2, h / 2])
                    || cells.iter().filter(|&&c| c == b'_').count() < 48
                {
                    return Err(err());
                }
                water::check_connected(w, h, cells)?;
            }
            Goal::Sweep { hop, delay, starts } => {
                if self.id != "sweep"
                    || !(24..=600).contains(&hop)
                    || !(1..=180).contains(&delay)
                    || !cells
                        .chunks_exact(w as usize)
                        .all(|row| row[w as usize / 2] == b'~')
                    || starts.iter().enumerate().any(|(i, &p)| {
                        !clear(p) || p[0] >= w / 2 || p == [0, 0] || starts[..i].contains(&p)
                    })
                {
                    return Err(err());
                }
                // Symmetry has already been checked. Each bank must be playable
                // on its own. The river is the only allowed disconnection.
                let bank: Vec<_> = cells
                    .chunks_exact(w as usize)
                    .flat_map(|row| row[..w as usize / 2].iter().copied())
                    .collect();
                if bank.iter().filter(|&&c| c == b'_').count() < 24 {
                    return Err(err());
                }
                water::check_connected(w / 2, h, &bank)?;
            }
        }
        Ok(())
    }
}

impl Rules {
    pub fn apply_goal_settings(&mut self) {
        if self.map.goal.is_some() {
            self.minutes = 3;
            self.eggs = false;
            self.shrink = false;
        }
    }

    pub(crate) fn crosses_river(&self, a: Point, b: Point) -> bool {
        self.map.split_river() && (a[0] < self.width / 2) != (b[0] < self.width / 2)
    }

    fn mirror(&self, [x, y]: Point) -> Point {
        [self.width - 1 - x, self.height - 1 - y]
    }
}

fn distance(a: Point, b: Point) -> i32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs()
}

impl World {
    pub(super) fn start_objective(&mut self) {
        let Some(goal) = self.rules.map.goal else {
            return;
        };
        let mut o = Objective {
            home: std::array::from_fn(|seat| self.at(self.players[seat].pos)),
            ..Default::default()
        };
        match goal {
            Goal::Treasure { starts, .. } => self.open_treasure(&mut o, starts),
            Goal::Sweep { starts, hop, .. } => self.open_sweep(&mut o, starts, hop),
        }
        self.objective = Some(o);
    }

    fn board_cells(&self) -> impl Iterator<Item = Point> {
        let w = self.rules.width;
        (0..self.rules.height).flat_map(move |y| (0..w).map(move |x| [x, y]))
    }

    fn quiet(&self, p: Point) -> bool {
        self.tile(p) == Tile::Floor
            && self.bomb_at(p).is_none()
            && !self.flames.iter().any(|f| f.at == p)
    }

    fn objective_event(&mut self, at: Point, seat: usize, name: &str) -> &mut Event {
        let e = self.emit_cell(EventKind::Feature, at);
        e.seat = Some(seat);
        e.feature = Some(name.into());
        e
    }

    pub(super) fn rejoin(&mut self) {
        let Some(mut o) = self.objective.take() else {
            return;
        };
        for seat in 0..2 {
            o.shield[seat] = o.shield[seat].saturating_sub(1);
            if o.respawn[seat] == 0 {
                continue;
            }
            if o.respawn[seat] > 1 {
                o.respawn[seat] -= 1;
                continue;
            }
            let home = o.home[seat];
            let at = self
                .board_cells()
                .filter(|&p| {
                    !self.rules.crosses_river(home, p)
                        && self.quiet(p)
                        && !self.players.iter().any(|q| q.alive && self.at(q.pos) == p)
                })
                .min_by_key(|&p| (distance(home, p), (home[0] - p[0]).abs()));
            // Keep the timer at one until there is an unoccupied cell.
            let Some(at) = at else { continue };
            let pos = self.middle(at);
            let p = &mut self.players[seat];
            p.pos = pos;
            p.dir = if home[0] == 0 { Dir::Right } else { Dir::Left };
            p.alive = true;
            p.moving = false;
            p.pushing = None;
            p.self_kill = false;
            p.deed = None;
            p.aligning = None;
            p.held_throw = None;
            p.retry = 0;
            p.coast = 0;
            self.take_stance(seat, Stance::Stand);
            o.respawn[seat] = 0;
            o.shield[seat] = self.rules.tick_rate * 3 / 2;
            self.objective_event(at, seat, "respawn").ticks = Some(o.shield[seat]);
        }
        self.objective = Some(o);
    }

    pub(super) fn play_objective(&mut self) {
        let Some(mut o) = self.objective.take() else {
            return;
        };
        let goal = self.rules.map.goal.expect("Objective without a board");
        for seat in 0..2 {
            if !self.players[seat].alive && o.respawn[seat] == 0 {
                o.respawn[seat] = self.rules.tick_rate * 3;
                o.shield[seat] = 0;
                if o.score[seat] > 0 && matches!(goal, Goal::Treasure { .. }) {
                    self.spill(&mut o, seat);
                }
            }
        }
        match goal {
            Goal::Treasure { refill, .. } => self.play_treasure(&mut o, refill),
            Goal::Sweep { hop, delay, .. } => self.play_sweep(&mut o, hop, delay),
        }
        self.objective = Some(o);
    }

    pub(super) fn objective_result(&self) -> Option<ResultInfo> {
        let [a, b] = self.objective.as_ref()?.score;
        let (order, done, cause) = match self.rules.map.goal? {
            Goal::Treasure { target, .. } => (a.cmp(&b), a.max(b) >= target, "treasure"),
            Goal::Sweep { .. } => (b.cmp(&a), a.min(b) == 0, "sweep"),
        };
        if !done && self.tick < self.rules.limit() {
            return None;
        }
        let winner = match order {
            Ordering::Greater => Some(0),
            Ordering::Less => Some(1),
            Ordering::Equal => None,
        };
        Some(ResultInfo {
            winner,
            reason: if !done {
                "time"
            } else if winner.is_none() {
                "draw"
            } else {
                cause
            },
        })
    }
}
