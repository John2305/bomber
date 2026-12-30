//! A global, alternating current. Both corners get the same warning.
//! Translate from a single occupancy snapshot, including charges underfoot.
use super::*;
use std::sync::LazyLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Timing {
    period: u32,
    warning: u32,
    pub wet: u32,
    pub dry: u32,
    pub spray_warning: u32,
    pub fade: u32,
}

pub(super) static TIMING: LazyLock<Timing> = LazyLock::new(|| {
    let source = include_str!("../../config/switches.toml");
    let timing: Timing = toml::from_str(source).expect("Invalid switch timings");
    assert!((1..timing.period).contains(&timing.warning));
    timing
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Breeze {
    pub anchors: [Point; 2],
    pub dir: Dir,
    pub period: u32,
    pub warning: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindState {
    pub dir: Dir,
    pub left: u32,
}

impl Breeze {
    pub fn new(anchors: [Point; 2], dir: Dir) -> Self {
        Self {
            anchors,
            dir,
            period: TIMING.period,
            warning: TIMING.warning,
        }
    }

    /// The public tick counts completed steps. Left = 1 means next step.
    pub fn state(self, tick: u32) -> WindState {
        let period = self.period.max(1);
        WindState {
            dir: if (tick / period) % 2 == 0 {
                self.dir
            } else {
                self.dir.opposite()
            },
            left: period - tick % period,
        }
    }
}

impl Features {
    pub fn wind(&self) -> Option<WindState> {
        self.breeze.map(|wind| wind.state(self.wind_tick))
    }

    pub(super) fn validate_breeze(&self, w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
        let Some(b) = self.breeze else { return Ok(()) };
        let [a, z] = b.anchors;
        if b.dir == Dir::Stay
            || !(1..b.period).contains(&b.warning)
            || a == z
            || b.anchors.iter().any(|&p @ [x, y]| {
                !(0..w).contains(&x)
                    || !(0..h).contains(&y)
                    || cells[(y * w + x) as usize] != b'_'
                    || p == [0, 0]
                    || p == [w - 1, h - 1]
                    || self.reserved(p)
            })
            || z != [w - 1 - a[0], h - 1 - a[1]]
        {
            return Err(
                "Place two opposite wind markers on clear floor with advance notice".into(),
            );
        }
        Ok(())
    }
}

impl World {
    fn can_drift(&self, mut p: Point, dir: Dir) -> bool {
        loop {
            p = dir.offset(p, 1);
            if self.tile(p) != Tile::Floor {
                return false;
            }
            if self.bomb_at(p).is_none()
                && !self.players.iter().any(|v| v.alive && self.at(v.pos) == p)
            {
                return true;
            }
        }
    }

    pub(super) fn blow(&mut self) {
        let Some(b) = self.features.breeze else {
            return;
        };
        let next = self.tick + 1;
        self.features.wind_tick = next;
        let WindState { dir, left } = b.state(self.tick);
        if left != 1 && left - 1 != b.warning {
            return;
        }
        let event = self.emit_cell(
            EventKind::Feature,
            [self.rules.width / 2, self.rules.height / 2],
        );
        event.dir = Some(dir);
        if left > 1 {
            event.feature = Some("breeze_warning".into());
            event.ticks = Some(b.warning);
            return;
        }
        event.feature = Some("breeze".into());
        let moving: Vec<_> = self
            .players
            .iter()
            .map(|p| p.alive && self.can_drift(self.at(p.pos), dir))
            .collect();
        let drifting: Vec<_> = self
            .bombs
            .iter()
            .map(|b| b.grounded() && self.can_drift(self.at(b.pos), dir))
            .collect();
        let hits: Vec<_> = self
            .bombs
            .iter()
            .enumerate()
            .filter_map(|(j, b)| {
                let p = self.at(b.pos);
                (b.grounded() && self.features.prism(dir.offset(p, 1))).then_some((j, p))
            })
            .collect();
        self.contacts.wind |=
            moving.contains(&true) || drifting.contains(&true) || !hits.is_empty();
        self.contacts.wind_into_prism |= !hits.is_empty();
        for (j, p) in hits {
            self.pierce(j, p, dir);
        }
        let unit = self.rules.unit;
        for (i, moved) in moving.into_iter().enumerate() {
            if moved {
                let p = &mut self.players[i];
                p.pos = dir.offset(p.pos, unit);
                p.pushing = None;
                p.aligning = None;
                p.held_throw = None;
                if p.stance == Stance::Push {
                    self.take_stance(i, Stance::Stand);
                }
            }
        }
        for (j, moved) in drifting.into_iter().enumerate() {
            if !moved {
                continue;
            }
            let bomb = &mut self.bombs[j];
            let from = cell(bomb.pos, unit);
            bomb.pos = dir.offset(bomb.pos, unit);
            let to = cell(bomb.pos, unit);
            if self.flames.iter().any(|f| f.at == to) {
                bomb.fuse = 0;
            }
            if self.features.line(from, dir) {
                self.contacts.wind_over_line = true;
                let (id, owner, quick) = (bomb.id, bomb.owner, bomb.quick);
                let e = self.emit_cell(EventKind::Feature, from);
                e.feature = Some("wind_over_line".into());
                e.land = Some(to);
                (e.id, e.seat, e.quick, e.dir) = (Some(id), Some(owner), Some(quick), Some(dir));
            }
        }
    }
}
