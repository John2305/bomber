//! A global, alternating current. Both corners get the same warning.
//! Translate from a single occupancy snapshot, including charges underfoot.
use super::*;
use std::sync::LazyLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Timing {
    period: u32,
    warning: u32,
    pub hold: u32,
}

pub(super) static TIMING: LazyLock<Timing> = LazyLock::new(|| {
    let source = include_str!("../../config/switches.toml");
    let timing: Timing = toml::from_str(source).expect("Invalid switch timings");
    assert!(timing.hold > 0 && (1..timing.period).contains(&timing.warning));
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
        for (bomb, moved) in self.bombs.iter_mut().zip(drifting) {
            if moved {
                bomb.pos = dir.offset(bomb.pos, unit);
                if self.flames.iter().any(|f| f.at == cell(bomb.pos, unit)) {
                    bomb.fuse = 0;
                }
            }
        }
    }
}
