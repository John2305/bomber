use super::*;

// SplitMix64 with explicit wraparound and a fixed traversal order.
#[derive(Clone)]
pub(super) struct Deck(pub(super) u64);
impl Deck {
    pub(super) fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
    pub(super) fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.pick(i + 1))
        }
    }
}
impl World {
    pub fn new(mut r: Rules, seed: u64, rotation: usize) -> Self {
        r.apply_goal_settings();
        let (w, h) = (r.width, r.height);
        let mut rng = Deck(seed);
        let n = (w * h) as usize;
        let mut tiles = vec![Tile::Floor; n];
        let mut hidden = vec![None; n];
        let mut candidates = Vec::new();
        let mut fixed = Vec::new();
        let mut starters = Vec::new();
        let mut special = Vec::new();
        let [l, t, right, b] = r.egg_zone;
        for (i, tile) in tiles.iter_mut().enumerate() {
            let (x, y) = (i as i32 % w, i as i32 / w);
            let glyph = r.map.layout[y as usize].as_bytes()[x as usize];
            if let Some(fixed) = Tile::fixed(glyph) {
                *tile = fixed;
                continue;
            }
            if i >= n / 2
                || glyph == b'_'
                || r.spawns.iter().any(|&[sx, sy]| {
                    (sx - x).abs() + (sy - y).abs() <= 1
                        || (sx - (w - 1 - x)).abs() + (sy - (h - 1 - y)).abs() <= 1
                })
            {
                continue;
            }
            if glyph == b'G' {
                starters.push(i);
                continue;
            }
            if glyph == b'+' {
                fixed.push(i);
                continue;
            }
            if (l..=right).contains(&x) && (t..=b).contains(&y) {
                special.push(i)
            }
            candidates.push(i);
        }
        rng.shuffle(&mut special);
        special.truncate(r.egg_pairs.min(r.boxes / 2));
        let reserved = starters.len();
        special.splice(..0, starters);
        candidates.retain(|k| !special.contains(k));
        rng.shuffle(&mut candidates);
        candidates.truncate((r.boxes / 2).saturating_sub(special.len() + fixed.len()));
        candidates.extend(fixed);
        if r.map.layout[h as usize / 2].as_bytes()[w as usize / 2] == b'E' {
            tiles[n / 2] = Tile::Egg;
            hidden[n / 2] = Some(r.drops[rng.pick(r.drops.len())]);
        }
        for reverse in [false, true] {
            let mut bag: Vec<_> = r
                .drops
                .iter()
                .zip(&r.per_half)
                .flat_map(|(&v, &k)| std::iter::repeat_n(v, k))
                .collect();
            rng.shuffle(&mut bag);
            for i in 0..reserved {
                if let Some(j) = bag[i..].iter().position(|k| *k == Kind::Bomb) {
                    bag.swap(i, i + j);
                }
            }
            rng.shuffle(&mut candidates);
            for (j, &k) in special.iter().chain(&candidates).enumerate() {
                let i = if reverse { n - 1 - k } else { k };
                let egg = j < special.len();
                tiles[i] = if egg { Tile::Egg } else { Tile::Box };
                hidden[i] = bag
                    .get(j)
                    .copied()
                    .or_else(|| egg.then(|| r.drops[rng.pick(r.drops.len())]));
            }
        }
        let players = (0..r.spawns.len())
            .map(|seat| {
                let start = r.spawns[(seat + rotation) % r.spawns.len()];
                Player {
                    seat,
                    pos: center(start, r.unit),
                    dir: if start[0] == 0 { Dir::Right } else { Dir::Left },
                    moving: false,
                    alive: true,
                    bombs: r.capacity,
                    fire: r.fire,
                    speed: r.speed,
                    quick_left: r.quick,
                    pushing: None,
                    self_kill: false,
                    stance: Stance::Stand,
                    stance_since: 0,
                    deed: None,
                    travel: 0,
                    coast: 0,
                    aligning: None,
                    held_throw: None,
                    retry: 0,
                }
            })
            .collect();
        let mut growth = Vec::new();
        if r.shrink && r.limit() > 0 && !r.rings.is_empty() {
            // Peel opposite sides until the central 5 by 3 remains. A long
            // board keeps closing at the ends during the final wave.
            let (cols, rows) = ((w - 5) / 2, (h - 3) / 2);
            let mut due = 0;
            for i in 0..cols.max(rows) {
                let (a, b) = (i.min(cols), i.min(rows));
                let (x, y) = (w - 1 - a, h - 1 - b);
                let half = match (i < cols, i < rows) {
                    (true, true) => (a..x)
                        .map(|j| [j, b])
                        .chain((b..y).map(|j| [x, j]))
                        .collect::<Vec<_>>(),
                    (false, true) => (a..=x).map(|j| [j, b]).collect(),
                    _ => (b..=y).map(|j| [x, j]).collect(),
                };
                if let Some(&sec) = r.rings.get(i as usize) {
                    due = due.max(r.limit().saturating_sub(sec * r.tick_rate));
                }
                for p in half {
                    if matches!(tiles[(p[1] * w + p[0]) as usize], Tile::Pillar | Tile::Wall)
                        && !r.map.features.spike(p)
                    {
                        continue;
                    }
                    growth.push((due, p));
                    growth.push((due, [w - 1 - p[0], h - 1 - p[1]]));
                    due += r.growth;
                }
            }
            growth.sort_by_key(|v| v.0);
        }
        let mut world = Self {
            objective: None,
            objective_seed: seed,
            egg_clock: eggs::Clock::new(&r, seed),
            eggs: Vec::new(),
            features: r.map.features.clone(),
            rules: r,
            tick: 0,
            players,
            bombs: vec![],
            flames: vec![],
            items: vec![],
            events: vec![],
            result: None,
            plans: Vec::new(),
            tiles,
            hidden,
            growth,
            grown: 0,
            warned: 0,
            stamp: 0,
            next: 1,
            ending: None,
        };
        world.emit_cell(EventKind::Start, [w / 2, h / 2]);
        world.start_objective();
        world
    }

    pub(super) fn grow(&mut self) {
        while let Some(&(due, p)) = self.growth.get(self.grown)
            && due <= self.tick
        {
            self.grown += 1;
            let i = self.index(p);
            self.tiles[i] = Tile::Thorn;
            self.features.clear_brick(p);
            self.features.spikes.retain(|s| s.at != p);
            self.hidden[i] = None;
            self.items.retain(|v| v.0 != p);
            self.flames.retain(|f| f.at != p);
            self.bombs
                .retain(|b| !b.grounded() || cell(b.pos, self.rules.unit) != p);
            self.emit_cell(EventKind::Thorn, p);
            for seat in 0..self.players.len() {
                if self.players[seat].alive && self.at(self.players[seat].pos) == p {
                    self.kill(seat);
                }
            }
        }
        while let Some(&(due, p)) = self.growth.get(self.warned)
            && due <= self.tick + self.rules.warning
        {
            self.warned += 1;
            if due > self.tick {
                self.emit_cell(EventKind::Warning, p).ticks = Some(due - self.tick);
            }
        }
    }
    fn kill(&mut self, seat: usize) {
        let p = &mut self.players[seat];
        p.alive = false;
        p.moving = false;
        p.pushing = None;
        let pos = p.pos;
        self.take_stance(seat, Stance::Dead);
        self.emit(EventKind::Death, pos).seat = Some(seat);
    }
    pub(super) fn collect(&mut self) {
        if self.items.is_empty() {
            return;
        }
        for j in (0..self.items.len()).rev() {
            let (at, item) = self.items[j];
            let mut taken = false;
            for seat in 0..self.players.len() {
                let r = &self.rules;
                let p = &mut self.players[seat];
                if !p.alive || cell(p.pos, r.unit) != at {
                    continue;
                }
                match item {
                    Kind::Bomb => p.bombs = (p.bombs + 1).min(r.capacity_limit),
                    Kind::Fire => p.fire = (p.fire + 1).min(r.fire_limit),
                    Kind::Speed => {
                        p.speed =
                            (p.speed + r.speed_gain).min(r.speed + r.speed_limit * r.speed_gain)
                    }
                }
                taken = true;
                let pos = p.pos;
                let e = self.emit(EventKind::Pickup, pos);
                (e.seat, e.item) = (Some(seat), Some(item));
            }
            if taken {
                self.items.swap_remove(j);
            }
        }
    }
    pub(super) fn casualties(&mut self, actions: &[Action]) {
        for i in 0..self.players.len() {
            let p = &self.players[i];
            if !p.alive {
                continue;
            }
            let at = self.at(p.pos);
            let lethal = |f: &&Flame| f.at == at && !f.quick;
            if self.objective.as_ref().is_some_and(|o| o.shield[i] > 0)
                && !actions.get(i).is_some_and(|a| a.forfeit)
            {
                continue;
            }
            let own = self.flames.iter().filter(lethal).any(|f| f.owner == i);
            if own
                || self.flames.iter().filter(lethal).next().is_some()
                || actions.get(i).is_some_and(|a| a.forfeit)
            {
                self.players[i].self_kill = own;
                self.kill(i);
            }
        }
    }
    pub(super) fn finish(&mut self, actions: &[Action]) {
        let mut living = self.players.iter().filter(|p| p.alive);
        let first = living.next().map(|p| p.seat);
        let over =
            first.is_none_or(|i| living.all(|p| self.rules.teams[p.seat] == self.rules.teams[i]));
        if actions.iter().any(|a| a.forfeit) {
            let mut remaining =
                (0..self.players.len()).filter(|&s| !actions.get(s).is_some_and(|a| a.forfeit));
            let winner = remaining.next().filter(|_| remaining.next().is_none());
            self.result = Some(ResultInfo {
                winner,
                reason: "forfeit",
            });
        } else if self.objective.is_some() {
            self.result = self.objective_result();
        } else if over {
            if self.ending.is_none() {
                for j in 0..self.bombs.len() {
                    let b = &self.bombs[j];
                    if !b.triggered {
                        let (pos, owner, id, quick) = (b.pos, b.owner, b.id, b.quick);
                        let e = self.emit(EventKind::Dud, pos);
                        (e.seat, e.id, e.quick) = (Some(owner), Some(id), Some(quick));
                    }
                }
                self.bombs.retain(|b| b.triggered);
                self.ending = Some(self.tick + self.rules.settle);
            }
            if self.tick >= self.ending.unwrap() && self.flames.is_empty() && self.bombs.is_empty()
            {
                self.result = Some(ResultInfo {
                    winner: first,
                    reason: if first.is_none() { "draw" } else { "survival" },
                });
            }
        } else if self.rules.minutes != 0 && self.tick >= self.rules.limit() {
            self.result = Some(ResultInfo {
                winner: None,
                reason: "time",
            });
        }
        let Some(winner) = self.result.as_ref().map(|r| r.winner) else {
            return;
        };
        let at = match winner {
            Some(i) => self.players[i].pos,
            None => self.middle([self.rules.width / 2, self.rules.height / 2]),
        };
        self.emit(EventKind::End, at).seat = winner;
        if let Some(i) = winner {
            for seat in 0..self.players.len() {
                if self.players[seat].alive && self.rules.teams[seat] == self.rules.teams[i] {
                    self.take_stance(seat, Stance::Win)
                }
            }
        }
    }
}
