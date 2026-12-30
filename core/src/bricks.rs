//! Special crates keep the ordinary pickup, movement and burning rules.
//! The marked side faces the source, opposite the direction of travel.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shutter {
    pub at: Point,
    pub dir: Dir,
}

impl Features {
    pub fn face(&self, at: Point) -> Option<Dir> {
        self.shutters.iter().find(|s| s.at == at).map(|s| s.dir)
    }

    pub fn opens(&self, at: Point, travel: Dir) -> bool {
        self.face(at).is_none_or(|dir| dir == travel.opposite())
    }

    pub(super) fn clear_brick(&mut self, at: Point) {
        self.cheese.retain(|&p| p != at);
        self.shutters.retain(|s| s.at != at);
    }

    pub(super) fn validate_bricks(&self, w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
        let tile = |[x, y]: Point| {
            ((0..w).contains(&x) && (0..h).contains(&y)).then(|| cells[(y * w + x) as usize])
        };
        let mirror = |[x, y]: Point| [w - 1 - x, h - 1 - y];
        let fixed = |p| tile(p) == Some(b'+') && !self.letterpress.is_some_and(|t| t.contains(p));
        if self.cheese.len() + self.shutters.len() > cells.len() {
            return Err("Too many special crates".into());
        }
        for (i, &p) in self.cheese.iter().enumerate() {
            if !fixed(p) || self.cheese[..i].contains(&p) || !self.cheese.contains(&mirror(p)) {
                return Err("Cheese needs a distinct pair of fixed crates".into());
            }
        }
        for (i, &s) in self.shutters.iter().enumerate() {
            if !fixed(s.at)
                || s.dir == Dir::Stay
                || self.cheese.contains(&s.at)
                || self.shutters[..i].iter().any(|prev| prev.at == s.at)
                || self.face(mirror(s.at)) != Some(s.dir.opposite())
                || tile(s.dir.offset(s.at, 1)).is_none_or(|c| Tile::fixed(c).is_some())
            {
                return Err("Point paired shutters toward accessible opposite sides".into());
            }
        }
        Ok(())
    }
}
