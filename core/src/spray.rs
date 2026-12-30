//! Static rows and a clock shared by the simulation, previews and bots.
//! The first interval is dry, so even the first target gets a full warning.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spray {
    pub groups: Vec<Vec<Point>>,
    pub wet: u32,
    pub dry: u32,
    pub warning: u32,
    pub fade: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SprayState {
    /// Index of the active group, or of the next one during the dry interval.
    pub group: usize,
    pub wet: bool,
    pub left: u32,
}

impl Spray {
    pub fn new(groups: Vec<Vec<Point>>) -> Self {
        let t = &*breeze::TIMING;
        Self {
            groups,
            wet: t.wet,
            dry: t.dry,
            warning: t.spray_warning,
            fade: t.fade,
        }
    }

    pub fn state(&self, tick: u32) -> SprayState {
        let cycle = self.dry.saturating_add(self.wet).max(1);
        let phase = tick % cycle;
        let wet = phase >= self.dry;
        SprayState {
            group: (tick / cycle) as usize % self.groups.len().max(1),
            wet,
            left: (if wet { cycle } else { self.dry }) - phase,
        }
    }

    pub fn covers(&self, at: Point, tick: u32) -> bool {
        let s = self.state(tick);
        s.wet && self.groups.get(s.group).is_some_and(|g| g.contains(&at))
    }
}

impl Features {
    pub fn prism(&self, at: Point) -> bool {
        self.prisms.contains(&at)
    }

    pub fn spray_state(&self) -> Option<SprayState> {
        self.spray.as_ref().map(|s| s.state(self.spray_tick))
    }

    pub fn wet(&self, at: Point) -> bool {
        self.spray
            .as_ref()
            .is_some_and(|s| s.covers(at, self.spray_tick))
    }

    pub(super) fn validate_targets(&self, w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
        let tile = |[x, y]: Point| {
            ((0..w).contains(&x) && (0..h).contains(&y)).then(|| cells[(y * w + x) as usize])
        };
        let mirror = |[x, y]: Point| [w - 1 - x, h - 1 - y];
        for (i, &p) in self.prisms.iter().enumerate() {
            if tile(p) != Some(b'#')
                || self.prisms[..i].contains(&p)
                || !self.prisms.contains(&mirror(p))
                || !DIRS
                    .iter()
                    .any(|d| tile(d.offset(p, 1)).is_some_and(|v| Tile::fixed(v).is_none()))
            {
                return Err("Prisms need opposite accessible posts".into());
            }
        }
        let Some(s) = &self.spray else { return Ok(()) };
        if !(2..=3).contains(&s.groups.len())
            || s.dry.checked_add(s.wet).is_none()
            || !(1..s.dry).contains(&s.warning)
            || !(1..s.wet).contains(&s.fade)
        {
            return Err("A spray needs two or three groups and advance warnings".into());
        }
        let mut seen = Vec::new();
        for group in &s.groups {
            if group.len() != 2 && !(w * h >= 143 && group.len() == 4) {
                return Err("A spray group needs one pair, or two on large boards".into());
            }
            for &p in group {
                if tile(p) != Some(b'_')
                    || seen.contains(&p)
                    || !group.contains(&mirror(p))
                    || self.breeze.is_some_and(|b| b.anchors.contains(&p))
                    || self.grooves.iter().any(|g| g.at == p)
                {
                    return Err("Reserve distinct opposite floor cells for each spray".into());
                }
                seen.push(p);
            }
        }
        Ok(())
    }
}

impl World {
    pub(super) fn sprinkle(&mut self) {
        let Some(s) = &self.features.spray else {
            return;
        };
        let now = self.tick + 1;
        self.features.spray_tick = now;
        let phase = s.state(now);
        let (name, group) = match (phase.wet, phase.left) {
            (false, n) if n == s.warning => ("spray_warning", phase.group),
            (true, n) if n == s.wet => {
                let wet = &s.groups[phase.group];
                let before = self.flames.len();
                self.flames.retain(|f| !wet.contains(&f.at));
                self.contacts.spray |= before != self.flames.len();
                ("spray_on", phase.group)
            }
            (true, n) if n == s.fade => ("spray_fade", phase.group),
            (false, n) if n == s.dry => (
                "spray_off",
                (phase.group + s.groups.len() - 1) % s.groups.len(),
            ),
            _ => return,
        };
        let p = s.groups[group][0];
        let e = self.emit_cell(EventKind::Feature, p);
        e.feature = Some(name.into());
        e.ticks = Some(phase.left);
    }

    pub(super) fn pierce(&mut self, j: usize, at: Point, dir: Dir) {
        self.contacts.prism = true;
        let pos = self.middle(at);
        let b = &mut self.bombs[j];
        b.pos = pos;
        b.motion = Motion::Rest;
        b.settling = false;
        b.fuse = 0;
        let (id, owner, quick) = (b.id, b.owner, b.quick);
        let e = self.emit_cell(EventKind::Feature, dir.offset(at, 1));
        e.feature = Some("prism".into());
        e.land = Some(at);
        (e.id, e.seat, e.quick, e.dir) = (Some(id), Some(owner), Some(quick), Some(dir));
    }
}
