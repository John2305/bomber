//! A groove connects two adjacent edges of one floor cell. Only a grounded
//! charge crossing its center in one of the two directions takes the bend.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Groove {
    pub at: Point,
    pub ends: [Dir; 2],
}

impl Features {
    pub fn exit(&self, at: Point, incoming: Dir) -> Dir {
        let Some(g) = self.grooves.iter().find(|g| g.at == at) else {
            return incoming;
        };
        let [a, b] = g.ends;
        match incoming.opposite() {
            v if v == a => b,
            v if v == b => a,
            _ => incoming,
        }
    }
    pub(super) fn validate_grooves(&self, w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
        let tile = |[x, y]: Point| {
            ((0..w).contains(&x) && (0..h).contains(&y)).then(|| cells[(y * w + x) as usize])
        };
        for (i, g) in self.grooves.iter().enumerate() {
            let [a, b] = g.ends;
            let [x, y] = g.at;
            if tile(g.at) != Some(b'_')
                || a == Dir::Stay
                || b == Dir::Stay
                || a.axis() == b.axis()
                || g.ends.iter().any(|d| {
                    tile(d.offset(g.at, 1)) != Some(b'_') && !self.prism(d.offset(g.at, 1))
                })
                || self.grooves[..i].iter().any(|other| other.at == g.at)
                || !self.grooves.iter().any(|other| {
                    other.at == [w - 1 - x, h - 1 - y]
                        && g.ends.iter().all(|d| other.ends.contains(&d.opposite()))
                })
            {
                return Err("Grooves need two open, adjacent mouths and opposite partners".into());
            }
        }
        // Test the fully opened board so breaking boxes can never create a loop.
        for g in &self.grooves {
            for mut d in g.ends {
                let mut p = g.at;
                let mut seen = Vec::new();
                loop {
                    if seen.contains(&(p, d)) {
                        return Err("Rolling path loops back into a groove".into());
                    }
                    seen.push((p, d));
                    p = d.offset(p, 1);
                    if tile(p).is_none_or(|c| Tile::fixed(c).is_some()) {
                        break;
                    }
                    d = self.exit(p, d);
                }
            }
        }
        Ok(())
    }
}
