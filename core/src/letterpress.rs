//! A pair of rows and a pair of columns filled with movable type.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Letterpress {
    pub rows: [i32; 2],
    pub columns: [i32; 2],
}

impl Letterpress {
    pub fn contains(self, [x, y]: Point) -> bool {
        self.columns.contains(&x) || self.rows.contains(&y)
    }

    pub(super) fn validate(self, w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
        for ([a, b], extent) in [(self.rows, h), (self.columns, w)] {
            if !(2..extent / 2).contains(&a) || b != extent - a - 1 {
                return Err("Keep two reflected type tracks clear of the starts".into());
            }
        }
        for (i, &c) in cells.iter().enumerate() {
            if self.contains([i as i32 % w, i as i32 / w]) && !matches!(c, b'+' | b'G') {
                return Err("Fill a type track entirely with breakable boxes".into());
            }
        }
        Ok(())
    }
}
