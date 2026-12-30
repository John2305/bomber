//! Positions for both picking and drawing, in a centered 1600 by 900 space.
use super::*;
pub const SIZE: [f32; 2] = [1600., 900.];
pub const ACTIONS: [Command; 8] = [
    Command::Turn,
    Command::Undo,
    Command::Redo,
    Command::Size,
    Command::Save,
    Command::Load,
    Command::Test,
    Command::Back,
];
pub const ROWS: usize = 7;

#[derive(Clone, Copy, Debug)]
pub struct Area(pub f32, pub f32, pub f32, pub f32);
impl Area {
    pub fn inside(self, [x, y]: [f32; 2]) -> bool {
        (self.0..self.0 + self.2).contains(&x) && (self.1..self.1 + self.3).contains(&y)
    }
    pub fn pad(self, n: f32) -> Self {
        Area(self.0 + n, self.1 + n, self.2 - n * 2., self.3 - n * 2.)
    }
    pub fn shift(self, x: f32, y: f32) -> Self {
        Area(self.0 + x, self.1 + y, self.2, self.3)
    }
    pub fn center(self) -> [f32; 2] {
        [self.0 + self.2 * 0.5, self.1 + self.3 * 0.5]
    }
}
pub fn fit([width, height]: [f32; 2]) -> Option<(f32, [f32; 2])> {
    if !width.is_finite() || !height.is_finite() || width <= 0. || height <= 0. {
        return None;
    }
    let k = (width / SIZE[0]).min(height / SIZE[1]);
    Some((
        k,
        [(width - SIZE[0] * k) * 0.5, (height - SIZE[1] * k) * 0.5],
    ))
}
pub fn tool(i: usize) -> Area {
    let height = 584. / TOOLS.len().div_ceil(2) as f32;
    Area(
        51. + 123. * (i % 2) as f32,
        133. + height * (i / 2) as f32,
        114.,
        height - 8.,
    )
}
// Use the free slot opposite the spray brush for direct group selection.
pub fn group(i: u8) -> Area {
    let Area(x, y, w, h) = tool(TOOLS.len());
    Area(x + w * f32::from(i) / 3., y + 30., w / 3., h - 30.)
}
pub fn button(i: usize) -> Area {
    Area(1312., 133. + 73. * i as f32, 236., 65.)
}
pub fn row(i: usize) -> Area {
    Area(468., 226. + 66. * i as f32, 664., 58.)
}
pub fn picker(i: usize) -> Area {
    Area(468. + 170. * i as f32, 703., 154., 56.)
}
pub fn page(i: usize) -> Area {
    Area(468. + 580. * i as f32, 148., 84., 50.)
}

pub struct Grid {
    size: Point,
    pub field: Area,
    pub side: f32,
}
impl Grid {
    pub fn new([w, h]: Point) -> Self {
        let side = (936. / w as f32).min(604. / h as f32);
        let (x, y) = (side * w as f32, side * h as f32);
        Grid {
            size: [w, h],
            field: Area(800. - x * 0.5, 425. - y * 0.5, x, y),
            side,
        }
    }
    pub fn cell(&self, [x, y]: Point) -> Area {
        Area(
            self.field.0 + self.side * x as f32,
            self.field.1 + self.side * y as f32,
            self.side,
            self.side,
        )
    }
    pub fn at(&self, p: [f32; 2]) -> Option<Point> {
        if !self.field.inside(p) {
            return None;
        }
        let [x, y] = [
            (p[0] - self.field.0) / self.side,
            (p[1] - self.field.1) / self.side,
        ];
        let at = [x as i32, y as i32];
        (at[0] < self.size[0] && at[1] < self.size[1]).then_some(at)
    }
}
