use super::*;

impl Objective {
    fn place_gem(&mut self, at: Point, value: u32) {
        self.gems.push(Gem {
            at,
            value,
            from: at,
            left: 0,
        });
    }
}

impl World {
    pub(super) fn open_treasure(&self, o: &mut Objective, starts: [Point; 3]) {
        for (p, value) in starts.into_iter().zip([1, 2, 1]) {
            o.place_gem(p, value);
            o.place_gem(self.rules.mirror(p), value);
        }
        o.place_gem([self.rules.width / 2, self.rules.height / 2], 3);
    }

    pub(super) fn spill(&mut self, o: &mut Objective, seat: usize) {
        let from = self.at(self.players[seat].pos);
        let mut remaining = std::mem::take(&mut o.score[seat]);
        let mut cells: Vec<_> = self
            .board_cells()
            .filter(|&p| self.tile(p) == Tile::Floor && !o.gems.iter().any(|g| g.at == p))
            .collect();
        let mut rng =
            arena::Deck(self.objective_seed ^ u64::from(self.tick) ^ self.index(from) as u64);
        rng.shuffle(&mut cells);
        // Prefer different nearby cells clear of fire and pickups. Even a
        // crowded corner must return every point to the board.
        cells.sort_by_key(|&p| {
            (
                !self.quiet(p) || self.items.iter().any(|i| i.0 == p),
                distance(from, p),
            )
        });
        for (i, p) in cells.into_iter().chain(std::iter::repeat(from)).enumerate() {
            let value = remaining.min([1, 2, 3][i % 3]);
            o.gems.push(Gem {
                at: p,
                value,
                from,
                left: 19,
            });
            remaining -= value;
            if remaining == 0 {
                break;
            }
        }
        self.objective_event(from, seat, "spill").ticks = Some(o.respawn[seat]);
    }

    pub(super) fn play_treasure(&mut self, o: &mut Objective, refill: u32) {
        o.gems.retain_mut(|gem| {
            gem.left = gem.left.saturating_sub(1);
            if gem.left > 0 {
                return true;
            }
            let center = self.middle(gem.at);
            // A contested stone goes to the closer player. Leave an exact
            // tie on the floor instead of giving seat zero priority.
            let closeness = |p: &Player| {
                if p.alive && self.at(p.pos) == gem.at {
                    distance(center, p.pos)
                } else {
                    i32::MAX
                }
            };
            let seat = match closeness(&self.players[0]).cmp(&closeness(&self.players[1])) {
                Ordering::Equal => return true,
                Ordering::Less => 0,
                Ordering::Greater => 1,
            };
            o.score[seat] += gem.value;
            let name = match gem.value {
                1 => "gem1",
                2 => "gem2",
                _ => "gem3",
            };
            self.objective_event(gem.at, seat, name);
            false
        });
        // Each new wave either contests the center or supplies the two
        // corners equally. Gems never block a charge, a player or a flame.
        if !(self.tick + 1).is_multiple_of(refill) || o.gems.len() >= 8 {
            return;
        }
        let wave = (self.tick + 1) / refill;
        let middle = [self.rules.width / 2, self.rules.height / 2];
        let free = |p| {
            self.quiet(p)
                && !o.gems.iter().any(|g| g.at == p)
                && !self.items.iter().any(|i| i.0 == p)
                && !self.players.iter().any(|q| q.alive && self.at(q.pos) == p)
        };
        if wave.is_multiple_of(3) && free(middle) {
            o.place_gem(middle, 3);
            return;
        }
        let mut rng =
            arena::Deck(self.objective_seed ^ u64::from(wave).wrapping_mul(0x520a5bd49237f107));
        let cells: Vec<_> = self
            .board_cells()
            .take(self.tiles.len() / 2)
            .filter(|&p| distance(p, [0, 0]) >= 3 && free(p) && free(self.rules.mirror(p)))
            .collect();
        if !cells.is_empty() {
            let p = cells[rng.pick(cells.len())];
            let value = [1, 2, 1, 2, 3][rng.pick(5)];
            o.place_gem(p, value);
            o.place_gem(self.rules.mirror(p), value);
        }
    }

    /// A crate without an upgrade can instead reveal a low-value stone.
    pub(crate) fn gem_under_crate(&mut self, p: Point) {
        let mut rng = arena::Deck(self.objective_seed ^ self.index(p) as u64);
        if let Some(o) = &mut self.objective
            && o.gems.len() < 9
            && rng.pick(3) != 0
        {
            o.place_gem(p, 1 + rng.pick(2) as u32);
        }
    }
}
