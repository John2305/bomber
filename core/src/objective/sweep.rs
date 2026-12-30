use super::*;

impl World {
    pub(super) fn open_sweep(&self, o: &mut Objective, starts: [Point; 5], hop: u32) {
        o.score = [starts.len() as u32; 2];
        let left = usize::from(o.home[0][0] != 0);
        for (i, p) in starts.into_iter().enumerate() {
            for side in 0..2 {
                let at = if side == 0 { p } else { self.rules.mirror(p) };
                o.bugs.push(Bug {
                    id: (2 * i + side) as u32,
                    seat: left ^ side,
                    at,
                    to: at,
                    left: hop - 8 + i as u32 * 10,
                    wake: 0,
                });
            }
        }
        for i in 0..o.bugs.len() {
            self.aim_bug(o, i, o.bugs[i].at);
        }
    }

    fn bug_deck(&self, id: u32) -> arena::Deck {
        // Equal decisions for mirrored targets remain mirrored until the
        // players actually change their banks.
        arena::Deck(
            self.objective_seed
                ^ u64::from(id / 2).wrapping_mul(0x8128c6be0354b99b)
                ^ u64::from(self.tick).wrapping_mul(0x204b2555d96b03cb),
        )
    }

    fn aim_bug(&self, o: &mut Objective, i: usize, from: Point) {
        let bug = o.bugs[i];
        let mut dirs = DIRS;
        self.bug_deck(bug.id).shuffle(&mut dirs);
        let mut back = bug.at;
        for d in dirs {
            let dir = if bug.at[0] < self.rules.width / 2 {
                d
            } else {
                d.opposite()
            };
            let p = dir.offset(bug.at, 1);
            if self.tile(p) != Tile::Floor
                || self.bomb_at(p).is_some()
                || o.bugs
                    .iter()
                    .any(|b| b.id != bug.id && (b.at == p || b.to == p))
            {
                continue;
            }
            back = p;
            if p != from {
                break;
            }
        }
        o.bugs[i].to = back;
    }

    fn send_bug(&self, o: &Objective, bug: Bug) -> Point {
        let across = self.rules.mirror(bug.at);
        let mut cells: Vec<_> = self
            .board_cells()
            .filter(|&p| {
                !self.rules.crosses_river(p, across)
                    && self.tile(p) == Tile::Floor
                    && !o.bugs.iter().any(|b| b.at == p || b.to == p)
            })
            .collect();
        self.bug_deck(bug.id).shuffle(&mut cells);
        // A bank always has at least 24 walkable cells for ten targets.
        cells
            .into_iter()
            .min_by_key(|&p| {
                (
                    !self.quiet(p),
                    self.players.iter().any(|q| q.alive && self.at(q.pos) == p),
                    distance(across, p),
                )
            })
            .unwrap_or(across)
    }

    pub(super) fn play_sweep(&mut self, o: &mut Objective, hop: u32, delay: u32) {
        let mut clear = Vec::new();
        for i in 0..o.bugs.len() {
            let bug = &mut o.bugs[i];
            if bug.wake > 0 {
                if bug.wake > 1 || self.quiet(bug.at) {
                    bug.wake -= 1;
                    if bug.wake == 0 {
                        self.objective_event(bug.at, bug.seat, "bug_in");
                    }
                }
                continue;
            }
            let from = bug.at;
            bug.left = bug.left.saturating_sub(1);
            // Fire catches a beetle on either end of its hop. A charge
            // placed in its path after the telegraph blocks the hop.
            if bug.left == 0 && !self.flames.iter().any(|f| f.at == from) {
                if self.tile(bug.to) == Tile::Floor && self.bomb_at(bug.to).is_none() {
                    bug.at = bug.to;
                }
                bug.left = hop - 8 + self.bug_deck(bug.id).pick(17) as u32;
                self.aim_bug(o, i, from);
            }
            let bug = o.bugs[i];
            if self.flames.iter().any(|f| f.at == bug.at) {
                clear.push(bug);
                o.score[bug.seat] -= 1;
            }
        }
        if clear.is_empty() {
            return;
        }
        // Decide an empty bank from the same snapshot on both sides. A
        // simultaneous clear is a draw, even if one seat acts first.
        let done = o.score.contains(&0);
        o.bugs.retain(|b| !clear.iter().any(|v| v.id == b.id));
        for bug in clear {
            self.objective_event(bug.at, bug.seat, "bug_hit");
            if done {
                continue;
            }
            let at = self.send_bug(o, bug);
            let seat = 1 - bug.seat;
            o.score[seat] += 1;
            let i = o.bugs.len();
            o.bugs.push(Bug {
                id: bug.id,
                seat,
                at,
                to: at,
                left: hop,
                wake: delay,
            });
            self.aim_bug(o, i, at);
            let e = self.events.last_mut().unwrap();
            e.land = Some(at);
            e.ticks = Some(delay);
        }
    }
}
