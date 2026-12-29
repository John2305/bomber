//! Spans between cells. Their normal points right or down and their length
//! runs along the other axis, towards increasing coordinates.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub at: Point,
    pub dir: Dir,
    pub len: i32,
}

impl Edge {
    pub fn near(self, n: i32) -> Point {
        let mut p = self.at;
        p[1 - self.dir.axis()] += n;
        p
    }

    pub fn crosses(self, p: Point, travel: Dir) -> bool {
        let axis = self.dir.axis();
        travel != Dir::Stay
            && travel.axis() == axis
            && p[axis] == self.at[axis] + i32::from(travel != self.dir)
            && (self.at[1 - axis]..self.at[1 - axis] + self.len).contains(&p[1 - axis])
    }

    pub fn touches(self, p: Point) -> bool {
        self.crosses(p, self.dir) || self.crosses(p, self.dir.opposite())
    }

    pub(super) fn validate_all(edges: &[Self], w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
        for (i, &edge) in edges.iter().enumerate() {
            let [x, y] = edge.at;
            if !matches!(edge.dir, Dir::Right | Dir::Down)
                || !(0..w).contains(&x)
                || !(0..h).contains(&y)
                || !(1..=w.max(h)).contains(&edge.len)
            {
                return Err("Invalid edge origin, direction or span".into());
            }
            for n in 0..edge.len {
                let a = edge.near(n);
                for [x, y] in [a, edge.dir.offset(a, 1)] {
                    if x >= w || y >= h || Tile::fixed(cells[(y * w + x) as usize]).is_some() {
                        return Err("An edge needs two playable sides".into());
                    }
                }
                if edges[..i].iter().any(|e| e.crosses(a, edge.dir)) {
                    return Err("Overlapping edges".into());
                }
            }
            let [x, y] = edge.dir.offset(edge.near(edge.len - 1), 1);
            if !edges.contains(&Self {
                at: [w - 1 - x, h - 1 - y],
                ..edge
            }) {
                return Err("An edge needs its reflected partner".into());
            }
        }
        Ok(())
    }
}

impl Features {
    /// Test the edge before leaving the last cell of a ray.
    pub fn curtain(&self, p: Point, travel: Dir) -> bool {
        self.curtains.iter().any(|e| e.crosses(p, travel))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gap_has_two_sides_and_a_reflection() {
        let a = Edge {
            at: [0, 1],
            dir: Dir::Down,
            len: 3,
        };
        let b = Edge { at: [4, 2], ..a };
        let check = |edges: &[Edge]| Edge::validate_all(edges, 7, 5, &[b'_'; 35]);
        assert!(check(&[a, b]).is_ok());
        assert!(check(&[a]).is_err());
        assert!(check(&[a, b, a]).is_err());
        assert!(check(&[Edge { len: i32::MAX, ..a }, b]).is_err());
        for x in 0..3 {
            assert!(a.crosses([x, 1], Dir::Down));
            assert!(a.crosses([x, 2], Dir::Up));
            assert!(!a.crosses([x, 1], Dir::Up));
            assert!(!a.crosses([x, 1], Dir::Right));
        }
        assert!(!a.touches([3, 1]));
        assert!(!a.touches([2, 0]));
    }
}
