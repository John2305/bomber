//! Rooftop lanes are geometry, not a new surface type. Public layout rows
//! also give the renderer a stable place for the two strips of wet tiles.
use super::*;

impl Map {
    /// Rows which are guaranteed clear before the first box breaks.
    pub fn open_rows(&self) -> impl Iterator<Item = i32> + '_ {
        self.layout
            .iter()
            .enumerate()
            .filter_map(|(y, row)| row.bytes().all(|c| c == b'_').then_some(y as i32))
    }
}
