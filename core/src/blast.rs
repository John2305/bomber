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
        let mut blocked = Vec::new();
        let mut bricks = Vec::new();
        for (j, b) in self.bombs.iter().enumerate() {
            if b.fuse != 0 || !b.grounded() {
                continue;
            }
            let origin = self.at(b.pos);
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
                    let from = d.offset(origin, n - 1);
                    let screen = self
                        .features
                        .screens
                        .iter()
                        .position(|s| s.crosses(from, d));
                    if screen.is_some() || self.features.curtain(from, d) {
                        blocked.push((from, d, b.owner, b.id, b.quick, screen));
                        break;
                    }
                    let p = d.offset(origin, n);
                    let t = self.tile(p);
                    if matches!(t, Tile::Wall | Tile::Pillar | Tile::Thorn) {
                        break;
                    }
                    let through =
                        matches!(t, Tile::Box | Tile::Burning) && self.features.cheese.contains(&p);
                    if t == Tile::Box {
                        if through {
                            bricks.push((j, p, d, "cheese", true));
                        } else if let Some(face) = self.features.face(p) {
                            let open = face == d.opposite();
                            bricks.push((j, p, d, "shutter", open));
                            if !open {
                                break;
                            }
                        }
                    }
                    hits.push(flame(p, d, n));
                    length = n;
                    if t != Tile::Floor && !through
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
        for &(j, arms) in &blasts {
            let b = &self.bombs[j];
            let (pos, owner, id, quick) = (b.pos, b.owner, b.id, b.quick);
            let e = self.emit(EventKind::Explode, pos);
            (e.seat, e.id, e.quick, e.arms) = (Some(owner), Some(id), Some(quick), Some(arms));
        }
        for (from, dir, owner, id, quick, screen) in blocked {
            let duration = self.rules.flame;
            let hinge = screen.map(|i| {
                self.features.screens[i].left = duration;
                self.features.screens[i].pillar
            });
            let e = self.emit_cell(EventKind::Feature, from);
            if let Some(pillar) = hinge {
                e.feature = Some("screen".into());
                e.land = Some(pillar);
                e.ticks = Some(duration);
            } else {
                e.feature = Some("steam".into());
            }
            (e.id, e.seat, e.quick, e.dir) = (Some(id), Some(owner), Some(quick), Some(dir));
        }
        for (j, p, dir, kind, open) in bricks {
            let b = &self.bombs[j];
            let (id, owner, quick) = (b.id, b.owner, b.quick);
            let e = self.emit_cell(EventKind::Feature, p);
            e.feature = Some(kind.into());
            e.land = open.then_some(p);
            (e.id, e.seat, e.quick, e.dir) = (Some(id), Some(owner), Some(quick), Some(dir));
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
        self.advance_screens();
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
                self.features.clear_brick(at);
                if let Some(kind) = self.hidden[i].take() {
                    self.items.push((at, kind));
                    self.emit_cell(EventKind::Reveal, at).item = Some(kind);
                } else if matches!(self.rules.map.goal, Some(Goal::Treasure { .. })) {
                    self.gem_under_crate(at);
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
