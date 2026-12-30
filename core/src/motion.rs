use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Intent {
    Walk(Dir),
    /// Square up with whatever blocks the way.
    Align(Dir),
    /// Reach the center in order to kick from there.
    Approach(Dir),
    Kick(usize, Dir),
    /// The charge ahead is already rolling away. Stay behind it.
    Follow(Dir),
    Stop,
}

impl World {
    /// Probe the whole bounce path.
    fn can_throw(&self, mut p: Point, d: Dir) -> bool {
        loop {
            let next = d.offset(p, self.rules.stride);
            if self.tile(next) != Tile::Floor || self.rules.crosses_river(p, next) {
                return false;
            }
            p = next;
            if self.bomb_at(p).is_none() {
                return true;
            }
        }
    }
    /// The pillar a player leans on, provided this input still asks for it.
    fn lean(&self, p: &Player, a: &Action) -> Option<Dir> {
        let d = p.pushing.or(p.aligning)?;
        (a.dir == Dir::Stay || self.plan(p, a) == Intent::Align(d)).then_some(d)
    }
    pub(super) fn place(&mut self, actions: &[Action]) {
        let mut requests = Vec::new();
        for i in 0..self.players.len() {
            let a = actions.get(i).copied().unwrap_or_default();
            if !self.players[i].alive {
                continue;
            }
            let at = self.at(self.players[i].pos);
            if a.bomb {
                let lean = self
                    .lean(&self.players[i], &a)
                    .filter(|&d| !self.features.spike(d.offset(at, 1)))
                    .filter(|&d| self.can_throw(at, d));
                let p = &mut self.players[i];
                p.retry = self.rules.buffer + 1;
                p.held_throw = lean;
            }
            let p = &mut self.players[i];
            // A throw is only remembered while the press lasts and the player
            // keeps leaning on the same pillar.
            if p.retry == 0 || p.aligning.or(p.pushing) != p.held_throw {
                p.held_throw = None;
            }
            if p.retry == 0 || p.held_throw.is_some() && p.aligning.is_some() {
                continue;
            }
            p.retry -= 1;
            let throw = p.held_throw.filter(|&d| self.can_throw(at, d));
            if self.free(i) > 0 && (throw.is_some() || self.bomb_at(at).is_none()) {
                requests.push((i, at, throw));
            }
        }
        for &(i, at, throw) in &requests {
            let p = &mut self.players[i];
            p.retry = 0;
            p.held_throw = None;
            if requests.iter().any(|&(j, q, _)| j != i && q == at) {
                continue;
            }
            let r = &self.rules;
            let quick = p.quick_left > 0;
            p.quick_left = p.quick_left.saturating_sub(1);
            p.deed = Some((
                if throw.is_some() {
                    Deed::Throw
                } else {
                    Deed::Place
                },
                self.stamp,
            ));
            let id = self.next;
            self.next += 1;
            let motion = throw.map_or(Motion::Rest, |dir| Motion::Air {
                dir,
                land: dir.offset(at, r.stride),
                left: r.throw,
                total: r.throw,
            });
            let fuse = if quick { r.quick_fuse } else { r.fuse };
            let mut bomb = Bomb {
                id,
                pos: center(at, r.unit),
                owner: i,
                fire: p.fire,
                fuse,
                quick,
                motion,
                triggered: false,
                total: fuse,
                since: self.stamp,
                settling: false,
            };
            if throw.is_none() && self.flames.iter().any(|f| f.at == at) {
                bomb.triggered = true;
                bomb.fuse = bomb.fuse.min(r.chain + 1);
            }
            self.bombs.push(bomb);
            let kind = if throw.is_some() {
                EventKind::Throw
            } else {
                EventKind::Place
            };
            let (stride, ticks) = (self.rules.stride, self.rules.throw);
            let e = self.emit_cell(kind, at);
            (e.seat, e.id, e.quick) = (Some(i), Some(id), Some(quick));
            if let Some(d) = throw {
                e.dir = Some(d);
                e.land = Some(d.offset(at, stride));
                e.ticks = Some(ticks);
            }
        }
    }

    fn clear(&self, p: Point) -> bool {
        self.tile(p) == Tile::Floor && self.bomb_at(p).is_none()
    }
    fn vacant(&self, p: Point) -> bool {
        self.clear(p) && !self.players.iter().any(|v| v.alive && self.at(v.pos) == p)
    }
    fn kickable(&self, p: Point, d: Dir) -> bool {
        let exit = self.features.exit(p, d);
        self.bomb_at(p)
            .is_some_and(|j| self.bombs[j].motion == Motion::Rest)
            && !self.features.line(p, exit)
            && (self.vacant(exit.offset(p, 1)) || self.features.spike(exit.offset(p, 1)))
    }
    fn intent(&self, p: &Player, d: Dir) -> Intent {
        if d == Dir::Stay {
            return Intent::Stop;
        }
        let at = self.at(p.pos);
        let mid = self.middle(at);
        let next = d.offset(at, 1);
        let axis = d.axis();
        let cross = 1 - axis;
        let offset = p.pos[cross] - mid[cross];
        let forward = (p.pos[axis] - mid[axis]) * d.sign();
        let obstacle = self.tile(next);
        if obstacle == Tile::Pillar {
            if self.features.spike(next) {
                return Intent::Align(d);
            }
            // The nearer junction, or the one ahead from the exact middle.
            let side = if offset == 0 {
                p.dir
            } else {
                Dir::toward(cross, offset)
            };
            let running = p.coast > 0 && p.dir.axis() == cross;
            let window = if side == p.dir {
                self.rules.lookahead
            } else {
                self.rules.lookbehind
            };
            let wide = offset.abs() * 100 >= self.rules.turn_percent * self.rules.unit;
            let timely = running && self.rules.unit - offset.abs() <= p.speed * window;
            let mouth = side.offset(next, 1);
            if (wide || timely)
                && self.clear(side.offset(at, 1))
                && (self.clear(mouth) || self.kickable(mouth, d))
            {
                return Intent::Walk(side);
            }
            return Intent::Align(d);
        }
        if self.clear(next) {
            // Do not cut the corner of the cell behind the player.
            if offset != 0 && forward + p.speed >= self.rules.unit / 2 && offset.abs() > p.speed {
                return Intent::Walk(Dir::toward(cross, -offset));
            }
            return Intent::Walk(d);
        }
        if forward < 0 {
            return Intent::Walk(d);
        }
        if let Some(j) = self.bomb_at(next) {
            let b = &self.bombs[j];
            if b.motion == Motion::Slide(d) && !b.settling {
                return Intent::Follow(d);
            }
            let kick = self.kickable(next, d);
            if p.pos != mid {
                return if kick {
                    Intent::Approach(d)
                } else {
                    Intent::Align(d)
                };
            }
            if kick {
                return Intent::Kick(j, d);
            }
        }
        Intent::Stop
    }
    /// Combine the preferred direction with the second one still held.
    fn plan(&self, p: &Player, a: &Action) -> Intent {
        if !p.alive {
            return Intent::Stop;
        }
        if let Some(d) = p.held_throw
            && p.aligning.is_some()
            && self.free(p.seat) > 0
        {
            return Intent::Align(d);
        }
        let first = self.intent(p, a.dir);
        // Falling back to the opposite direction would only shuttle to and fro.
        let Some(alt) = a.alt.filter(|d| d.opposite() != a.dir) else {
            return first;
        };
        if !matches!(first, Intent::Stop | Intent::Align(_)) {
            return first;
        }
        let second = self.intent(p, alt);
        match second {
            Intent::Walk(_) | Intent::Kick(..) | Intent::Approach(_) => second,
            Intent::Align(_) if first == Intent::Stop => second,
            _ => first,
        }
    }
    pub(super) fn walk(&mut self, actions: &[Action]) {
        let mut kicks = Vec::new();
        // Resolve every kick against the same pre-movement occupancy.
        let mut plans = std::mem::take(&mut self.plans);
        plans.clear();
        for (i, p) in self.players.iter().enumerate() {
            let a = actions.get(i).copied().unwrap_or_default();
            let plan = self.plan(p, &a);
            if let Intent::Kick(j, d) = plan {
                kicks.push((j, d, i))
            }
            plans.push(plan);
        }
        for &(j, d, seat) in &kicks {
            if kicks.iter().any(|&(k, e, _)| k == j && d != e) {
                continue;
            }
            let b = &mut self.bombs[j];
            b.motion = Motion::Slide(d);
            let (id, pos, quick) = (b.id, b.pos, b.quick);
            self.players[seat].deed = Some((Deed::Kick, self.stamp));
            let e = self.emit(EventKind::Kick, pos);
            (e.seat, e.id, e.quick, e.dir) = (Some(seat), Some(id), Some(quick), Some(d));
        }
        let unit = self.rules.unit;
        for (i, &plan) in plans.iter().enumerate() {
            let p = &self.players[i];
            if !p.alive {
                continue;
            }
            let at = self.at(p.pos);
            let mid = self.middle(at);
            let mut pos = p.pos;
            let mut pushing = None;
            let mut aligning = None;
            let mut facing = p.dir;
            match plan {
                Intent::Walk(d) => {
                    facing = d;
                    let a = d.axis();
                    let c = 1 - a;
                    let delta = mid[c] - pos[c];
                    let diag = (p.speed * p.speed / 2).isqrt().max(1);
                    let lateral = delta.clamp(-diag, diag);
                    pos[c] += lateral;
                    let length = (p.speed * p.speed - lateral * lateral).isqrt();
                    pos[a] += d.sign() * length;
                    if !self.clear(d.offset(at, 1)) && (pos[a] - mid[a]) * d.sign() > 0 {
                        pos[a] = mid[a]
                    }
                    // A border belongs to the cell on its far side only for two of
                    // the four directions. Never rest exactly on it.
                    if pos[a].rem_euclid(unit) == 0 {
                        pos[a] -= d.sign()
                    }
                }
                Intent::Align(d) | Intent::Approach(d) => {
                    facing = d;
                    let mut budget = p.speed;
                    for a in [d.axis(), 1 - d.axis()] {
                        let n = (mid[a] - pos[a]).clamp(-budget, budget);
                        pos[a] += n;
                        budget -= n.abs();
                    }
                    if self.tile(d.offset(at, 1)) == Tile::Pillar {
                        if pos == mid {
                            pushing = Some(d)
                        } else {
                            aligning = Some(d)
                        }
                    }
                }
                Intent::Kick(_, d) | Intent::Follow(d) => facing = d,
                Intent::Stop => {
                    if let Some(a) = actions.get(i).filter(|a| a.dir != Dir::Stay) {
                        facing = a.dir
                    }
                }
            }
            let p = &mut self.players[i];
            let moved = pos != p.pos;
            p.moving = moved && aligning.is_none() && pushing.is_none();
            p.coast = if p.moving {
                self.rules.coast + 1
            } else {
                p.coast.saturating_sub(1)
            };
            p.travel += ((pos[0] - p.pos[0]).pow(2) + (pos[1] - p.pos[1]).pow(2)).isqrt();
            p.pos = pos;
            p.dir = facing;
            p.pushing = pushing;
            p.aligning = aligning;
            self.take_stance(
                i,
                if pushing.is_some() {
                    Stance::Push
                } else if moved {
                    Stance::Walk
                } else {
                    Stance::Stand
                },
            );
        }
        self.plans = plans;
    }
}

impl World {
    pub(super) fn transport(&mut self) {
        if self.bombs.is_empty() {
            return;
        }
        let u = self.rules.unit;
        let mut slides = Vec::new();
        let mut impacts = Vec::new();
        let mut arrivals = Vec::new();
        for (j, b) in self.bombs.iter().enumerate() {
            match b.motion {
                Motion::Rest => (),
                Motion::Slide(d) => {
                    let at = self.at(b.pos);
                    let mid = self.middle(at);
                    let a = d.axis();
                    let before = (mid[a] - b.pos[a]) * d.sign();
                    let exit = if !b.settling && (0..=self.rules.slide).contains(&before) {
                        self.features.exit(at, d)
                    } else {
                        d
                    };
                    let snag =
                        !b.settling && before <= self.rules.slide && self.features.line(at, exit);
                    if !b.settling
                        && !snag
                        && before <= self.rules.slide
                        && self.features.spike(exit.offset(at, 1))
                    {
                        impacts.push((j, at, exit));
                        continue;
                    }
                    let back = b.settling
                        || snag
                        || before <= self.rules.slide && !self.vacant(exit.offset(at, 1));
                    let dest = if back {
                        self.settle(b.pos)
                    } else if exit != d {
                        // Carry unused travel round the corner in this tick.
                        exit.offset(mid, self.rules.slide - before)
                    } else {
                        d.offset(b.pos, self.rules.slide)
                    };
                    slides.push((j, at, dest, back, exit, snag));
                }
                Motion::Air {
                    dir, land, left, ..
                } => {
                    if left <= 1 {
                        arrivals.push((j, dir, land));
                    }
                }
            }
        }
        for (j, at, dir) in impacts {
            let b = &mut self.bombs[j];
            b.fuse = 0;
            let (id, owner, quick) = (b.id, b.owner, b.quick);
            let e = self.emit_cell(EventKind::Feature, at);
            e.feature = Some("spike_hit".into());
            e.land = Some(dir.offset(at, 1));
            (e.id, e.seat, e.quick, e.dir) = (Some(id), Some(owner), Some(quick), Some(dir));
        }
        for &(j, at, dest, back, exit, snag) in &slides {
            let collision = slides
                .iter()
                .any(|&(k, _, q, ..)| k != j && cell(q, u) == cell(dest, u));
            let back = back || collision;
            let pos = if collision {
                self.settle(self.bombs[j].pos)
            } else {
                dest
            };
            let burning = at != cell(pos, u) && self.flames.iter().any(|f| f.at == cell(pos, u));
            let b = &mut self.bombs[j];
            b.pos = pos;
            b.settling = back;
            if burning {
                b.fuse = 0
            }
            if !back && b.motion != Motion::Slide(exit) {
                b.motion = Motion::Slide(exit);
                let (id, owner, quick) = (b.id, b.owner, b.quick);
                let e = self.emit_cell(EventKind::Feature, at);
                e.feature = Some("bend".into());
                (e.id, e.seat, e.quick, e.dir) = (Some(id), Some(owner), Some(quick), Some(exit));
                continue;
            }
            if back && pos == center(at, u) {
                let Motion::Slide(d) = b.motion else {
                    continue;
                };
                b.motion = Motion::Rest;
                b.settling = false;
                let (id, owner, quick) = (b.id, b.owner, b.quick);
                let e = self.emit(EventKind::Stop, pos);
                (e.seat, e.id, e.quick, e.dir) = (Some(owner), Some(id), Some(quick), Some(d));
                if snag {
                    self.snag(at, exit, id, owner, quick);
                }
            }
        }
        for b in &mut self.bombs {
            if let Motion::Air { left, .. } = &mut b.motion {
                *left = left.saturating_sub(1)
            }
        }
        for &(j, dir, land) in &arrivals {
            let conflict = arrivals.iter().any(|&(k, _, p)| k != j && p == land);
            let blocked = conflict || !self.clear(land);
            let next = dir.offset(land, self.rules.stride);
            let bounce =
                blocked && self.tile(next) == Tile::Floor && !self.rules.crosses_river(land, next);
            let ticks = self.rules.bounce;
            let b = &mut self.bombs[j];
            b.pos = center(land, u);
            let (id, owner, quick) = (b.id, b.owner, b.quick);
            if bounce {
                b.motion = Motion::Air {
                    dir,
                    land: next,
                    left: ticks,
                    total: ticks,
                };
            } else {
                b.motion = Motion::Rest;
                if blocked || self.flames.iter().any(|f| f.at == land) {
                    b.fuse = 0
                }
            }
            let kind = if bounce {
                EventKind::Bounce
            } else {
                EventKind::Land
            };
            let e = self.emit_cell(kind, land);
            (e.seat, e.id, e.quick, e.dir) = (Some(owner), Some(id), Some(quick), Some(dir));
            if bounce {
                (e.land, e.ticks) = (Some(next), Some(ticks));
            }
        }
    }
    /// One tick of rolling to the center of the current cell. A charge that is
    /// refused after its center rolls back instead of jumping.
    fn settle(&self, pos: Point) -> Point {
        let mid = self.middle(self.at(pos));
        let n = self.rules.slide;
        [0, 1].map(|a| pos[a] + (mid[a] - pos[a]).clamp(-n, n))
    }
}
