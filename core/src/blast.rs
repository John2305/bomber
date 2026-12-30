use super::*;

impl World {
    pub(super) fn detonate(&mut self) {
        let mut due = false;
        for b in &mut self.bombs {
            b.fuse = b.fuse.saturating_sub(1);
            due |= b.fuse == 0 && b.grounded();
        }
        if !due {
            return;
        }
        // Trace every arm first. The list is committed only after the last ray.
        let mut hits: Vec<Flame> = Vec::new();
        let mut blasts = Vec::new();
        let mut fizzles = Vec::new();
        let mut soaked = false;
        for (j, b) in self.bombs.iter().enumerate() {
            if b.fuse != 0 || !b.grounded() {
                continue;
            }
            let origin = self.at(b.pos);
            if self.features.wet(origin) {
                fizzles.push((j, origin));
                continue;
            }
            let flame = |at, dir, reach| Flame {
                at,
                left: self.rules.flame,
                quick: b.quick,
                owner: b.owner,
                bomb: b.id,
                dir,
                reach,
                tip: false,
            };
            hits.push(flame(origin, Dir::Stay, 0));
            let arms = DIRS.map(|d| {
                let mut length = 0;
                for n in 1..=b.fire {
                    let p = d.offset(origin, n);
                    let t = self.tile(p);
                    if self.features.wet(p) {
                        soaked = true;
                        break;
                    }
                    if matches!(t, Tile::Wall | Tile::Pillar | Tile::Thorn) {
                        break;
                    }
                    hits.push(flame(p, d, n));
                    length = n;
                    if t != Tile::Floor
                        || self.bomb_at(p).is_some()
                        || self.items.iter().any(|v| v.0 == p)
                    {
                        break;
                    }
                }
                if length > 0 {
                    hits.last_mut().unwrap().tip = true;
                }
                length
            });
            blasts.push((j, arms));
        }
        self.contacts.spray |= soaked || !fizzles.is_empty();
        for (j, at) in fizzles {
            let b = &self.bombs[j];
            let (owner, id, quick) = (b.owner, b.id, b.quick);
            let e = self.emit_cell(EventKind::Feature, at);
            e.feature = Some("fizzle".into());
            (e.seat, e.id, e.quick) = (Some(owner), Some(id), Some(quick));
        }
        for &(j, arms) in &blasts {
            let b = &self.bombs[j];
            let (pos, owner, id, quick) = (b.pos, b.owner, b.id, b.quick);
            let e = self.emit(EventKind::Explode, pos);
            (e.seat, e.id, e.quick, e.arms) = (Some(owner), Some(id), Some(quick), Some(arms));
        }
        self.bombs.retain(|b| b.fuse != 0 || !b.grounded());
        for f in hits {
            let (at, owner, quick) = (f.at, f.owner, f.quick);
            let i = self.index(at);
            if matches!(self.tiles[i], Tile::Box | Tile::Egg) {
                let egg = self.tiles[i] == Tile::Egg;
                self.tiles[i] = Tile::Burning;
                let e = self.emit_cell(EventKind::Break, at);
                (e.seat, e.quick, e.egg) = (Some(owner), Some(quick), Some(egg));
            }
            if let Some(j) = self.items.iter().position(|v| v.0 == at) {
                let (_, kind) = self.items.swap_remove(j);
                let e = self.emit_cell(EventKind::Burn, at);
                (e.seat, e.quick, e.item) = (Some(owner), Some(quick), Some(kind));
            }
            for b in &mut self.bombs {
                if b.grounded() && cell(b.pos, self.rules.unit) == at {
                    b.fuse = b.fuse.min(self.rules.chain);
                    b.triggered = true;
                }
            }
            self.flames.push(f);
        }
    }
    pub(super) fn cool(&mut self) {
        if self.flames.is_empty() {
            return;
        }
        let mut expired = Vec::new();
        for f in &mut self.flames {
            f.left -= 1;
            if f.left == 0 {
                expired.push(f.at)
            }
        }
        if expired.is_empty() {
            return;
        }
        self.flames.retain(|f| f.left > 0);
        for at in expired {
            let i = self.index(at);
            if self.tiles[i] == Tile::Burning && !self.flames.iter().any(|f| f.at == at) {
                self.tiles[i] = Tile::Floor;
                if let Some(kind) = self.hidden[i].take() {
                    self.items.push((at, kind));
                    self.emit_cell(EventKind::Reveal, at).item = Some(kind);
                }
            }
        }
    }

    /// Forecast visible hazards without consulting any concealed drops.
    pub fn forecast(&self) -> Vec<Option<u32>> {
        let mut view = self.clone();
        view.hidden.fill(None);
        let mut times = vec![None; self.tiles.len()];
        for f in &self.flames {
            times[self.index(f.at)] = Some(0)
        }
        let mut delay = 0;
        while !view.bombs.is_empty() {
            delay += 1;
            view.grow();
            view.sprinkle();
            view.blow();
            view.transport();
            view.detonate();
            for f in &view.flames {
                times[self.index(f.at)].get_or_insert(delay);
            }
            view.cool();
            view.tick += 1;
        }
        times
    }
}
