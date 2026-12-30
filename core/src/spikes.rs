//! A spike is a movable solid. A continuous press moves it exactly one tile.
//! Determine all claims before changing either the tiles or the poses.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spike {
    pub at: Point,
    pub hold: u32,
    #[serde(skip)]
    pub push: Option<Pressure>,
}

impl Spike {
    pub fn new(at: Point) -> Self {
        Self {
            at,
            hold: breeze::TIMING.hold,
            push: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pressure {
    pub seat: usize,
    pub dir: Dir,
    pub ticks: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpikePose {
    pub at: Point,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push: Option<Pressure>,
}

impl Features {
    pub fn spike(&self, at: Point) -> bool {
        self.spikes.iter().any(|s| s.at == at)
    }

    // Never plug the mouth of another mechanism or cover a wind marker.
    fn protected(&self, p: Point) -> bool {
        self.occupies(p)
            || self
                .grooves
                .iter()
                .any(|g| g.ends.iter().any(|d| d.offset(g.at, 1) == p))
            || self
                .sorting
                .iter()
                .any(|&[x, y]| p[0] == x && (p[1] - y).abs() == 1)
            || self.shutters.iter().any(|s| s.dir.offset(s.at, 1) == p)
    }

    pub(super) fn validate_spikes(&self, w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
        if self.spikes.len() > cells.len() {
            return Err("Too many spikes".into());
        }
        let tile = |[x, y]: Point| {
            ((0..w).contains(&x) && (0..h).contains(&y)).then(|| cells[(y * w + x) as usize])
        };
        for (i, s) in self.spikes.iter().enumerate() {
            let [x, y] = s.at;
            if tile(s.at) != Some(b'#')
                || s.hold == 0
                || self.spikes[..i].iter().any(|v| v.at == s.at)
                || !self
                    .spikes
                    .iter()
                    .any(|v| v.at == [w - 1 - x, h - 1 - y] && v.hold == s.hold)
                || self.screens.iter().any(|v| v.pillar == s.at)
                || self
                    .sorting
                    .iter()
                    .any(|&[a, b]| b == y && (x - a).abs() == 1)
                || !DIRS.iter().any(|d| {
                    let target = d.offset(s.at, 1);
                    tile(target).is_some_and(|c| Tile::fixed(c).is_none())
                        && !self.protected(target)
                        && tile(d.offset(s.at, -1)).is_some_and(|c| Tile::fixed(c).is_none())
                })
            {
                return Err("Spikes need paired movable posts and an open push axis".into());
            }
        }
        Ok(())
    }
}

impl World {
    fn spike_target(&self, p: Point) -> bool {
        self.tile(p) == Tile::Floor
            && !self.features.protected(p)
            && self.bomb_at(p).is_none()
            && !self.players.iter().any(|v| v.alive && self.at(v.pos) == p)
            && !self
                .bombs
                .iter()
                .any(|b| matches!(b.motion,Motion::Air{land,..} if land==p))
            && !self.eggs.iter().any(|e| e.at == p)
            && !self.items.iter().any(|v| v.0 == p)
            && !self.flames.iter().any(|f| f.at == p)
    }

    fn press_against(&self, s: Spike) -> Option<Pressure> {
        let mut press = self.players.iter().filter_map(|p| {
            let dir = p.pushing?;
            (p.alive && dir.offset(self.at(p.pos), 1) == s.at).then_some((p.seat, dir))
        });
        let (seat, dir) = press.next()?;
        if press.any(|(_, d)| d != dir) || !self.spike_target(dir.offset(s.at, 1)) {
            return None;
        }
        let prev = s.push.filter(|v| v.seat == seat && v.dir == dir);
        Some(Pressure {
            seat,
            dir,
            ticks: prev.map_or(1, |v| v.ticks + 1),
        })
    }

    pub(super) fn push_spikes(&mut self) {
        if self.features.spikes.is_empty() {
            return;
        }
        let mut claims = Vec::new();
        for i in 0..self.features.spikes.len() {
            let s = self.features.spikes[i];
            let push = self.press_against(s);
            self.features.spikes[i].push = push;
            if let Some(v) = push
                && v.ticks >= s.hold
            {
                claims.push((i, s.at, v.dir.offset(s.at, 1), v));
                self.features.spikes[i].push = None;
            }
        }
        for &(i, from, to, v) in &claims {
            if claims.iter().any(|&(j, _, q, _)| j != i && q == to) {
                continue;
            }
            let (a, b) = (self.index(from), self.index(to));
            self.tiles[a] = Tile::Floor;
            self.tiles[b] = Tile::Pillar;
            self.features.spikes[i].at = to;
            // A just-moved post cannot serve as a launch point on the next tick.
            for p in &mut self.players {
                if p.pushing
                    .or(p.aligning)
                    .is_some_and(|d| d.offset(cell(p.pos, self.rules.unit), 1) == from)
                {
                    p.pushing = None;
                    p.aligning = None;
                    p.held_throw = None;
                }
            }
            let e = self.emit_cell(EventKind::Feature, from);
            e.feature = Some("spike".into());
            (e.land, e.dir, e.seat) = (Some(to), Some(v.dir), Some(v.seat));
        }
    }
}
