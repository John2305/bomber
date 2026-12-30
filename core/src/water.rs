//! Water uses the same solid surface as the outside wall. It cannot be
//! leaned on like a post, receive a throw or become a thorn.
use super::*;

impl Tile {
    pub(super) fn fixed(symbol: u8) -> Option<Self> {
        match symbol {
            b'#' => Some(Self::Pillar),
            b'~' => Some(Self::Wall),
            _ => None,
        }
    }
}

/// After the crates are cleared, every landing and refuge must be reachable.
pub(super) fn check_shores(w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
    if !cells.contains(&b'~') {
        return Ok(());
    }
    check_connected(w, h, cells)
}

pub(super) fn check_connected(w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
    let mut reached = vec![false; cells.len()];
    let mut open = vec![[0, 0]];
    reached[0] = true;
    while let Some(at) = open.pop() {
        for dir in DIRS {
            let [x, y] = dir.offset(at, 1);
            if (0..w).contains(&x) && (0..h).contains(&y) {
                let i = (y * w + x) as usize;
                if !reached[i] && Tile::fixed(cells[i]).is_none() {
                    reached[i] = true;
                    open.push([x, y]);
                }
            }
        }
    }
    if cells
        .iter()
        .zip(&reached)
        .any(|(&c, &seen)| !seen && Tile::fixed(c).is_none())
    {
        return Err("Water cuts off a playable cell".into());
    }
    Ok(())
}
