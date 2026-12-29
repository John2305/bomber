//! Fire shutters rotate around one corner of a pillar. The diagonal floor
//! cell is common to both stops, and both normals point toward the pillar.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    pub pillar: Point,
    pub at: Point,
    pub dir: Dir,
    #[serde(skip)]
    pub left: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenPose {
    pub dir: Dir,
    pub left: u32,
}

impl Screen {
    pub fn other(self) -> Dir {
        let a = 1 - self.dir.axis();
        Dir::toward(a, self.pillar[a] - self.at[a])
    }
    pub fn crosses(self, from: Point, travel: Dir) -> bool {
        (from == self.at && travel == self.dir)
            || (from == self.dir.offset(self.at, 1) && travel == self.dir.opposite())
    }
    pub(super) fn touches(self, p: Point) -> bool {
        p == self.at
            || [self.dir, self.other()]
                .iter()
                .any(|d| d.offset(self.at, 1) == p)
    }
    /// A second hit keeps this swing pending until *its* last hot tick.
    pub fn advance(&mut self, ticks: u32) -> bool {
        if self.left == 0 {
            return false;
        }
        self.left = self.left.saturating_sub(ticks);
        if self.left > 0 {
            return false;
        }
        self.dir = self.other();
        true
    }
}

impl Features {
    pub fn live_screens(&self, state: Option<&FeatureState>) -> Vec<Screen> {
        let mut screens = self.screens.clone();
        if let Some(state) = state {
            for (s, pose) in screens.iter_mut().zip(&state.screens) {
                (s.dir, s.left) = (pose.dir, pose.left);
            }
        }
        screens
    }
    pub(super) fn validate_screens(&self, w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
        let at = |[x, y]: Point| {
            ((0..w).contains(&x) && (0..h).contains(&y)).then(|| cells[(y * w + x) as usize])
        };
        let mirror = |[x, y]: Point| [w - 1 - x, h - 1 - y];
        for (i, &s) in self.screens.iter().enumerate() {
            if at(s.pillar) != Some(b'#')
                || at(s.at) != Some(b'_')
                || !(0..2).all(|a| (s.pillar[a] - s.at[a]).abs() == 1)
                || s.dir == Dir::Stay
                || s.dir.offset(s.at, 1)[s.dir.axis()] != s.pillar[s.dir.axis()]
            {
                return Err("Screen needs a diagonal pillar and an inward normal".into());
            }
            for d in [s.dir, s.other()] {
                if at(d.offset(s.at, 1)) != Some(b'_')
                    || self.curtain(s.at, d)
                    || self.screens[..i].iter().any(|&prev| {
                        prev.crosses(s.at, d)
                            || Screen {
                                dir: prev.other(),
                                ..prev
                            }
                            .crosses(s.at, d)
                    })
                {
                    return Err("Both screen stops must be clear".into());
                }
            }
            if !self.screens.contains(&Screen {
                at: mirror(s.at),
                pillar: mirror(s.pillar),
                dir: s.dir.opposite(),
                left: 0,
            }) {
                return Err("Screen needs its reflected partner".into());
            }
        }
        Ok(())
    }
}

impl World {
    pub(super) fn advance_screens(&mut self) {
        for i in 0..self.features.screens.len() {
            if self.features.screens[i].advance(1) {
                let s = self.features.screens[i];
                let e = self.emit_cell(EventKind::Feature, s.at);
                e.feature = Some("pivot".into());
                (e.dir, e.land) = (Some(s.dir), Some(s.pillar));
            }
        }
    }
}
