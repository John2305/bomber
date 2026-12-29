//! Boards, digits, key caps and small signs for the interface, painted from
//! square dots as large as the cubes on the field.
use crate::voxel::assets;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::collections::HashMap;

pub type Ink = [u8; 3];
pub const CREAM: Ink = [248, 244, 236];
pub const IVORY: Ink = [234, 220, 194];
pub const GOLD: Ink = [244, 188, 62];
pub const DIM: Ink = [138, 134, 116];
pub const RED: Ink = [240, 96, 66];
/// Main colors of the two characters.
pub const ROLES: [Ink; 2] = [[238, 132, 58], [134, 198, 236]];
pub fn color([r, g, b]: Ink) -> Color {
    Color::srgb_u8(r, g, b)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Board {
    /// Planks with moss on the upper edge.
    Wood,
    /// Dark glass in a stone frame.
    Slate,
    /// Behind a portrait, tinted for a role.
    Niche(usize),
    /// Behind the chosen row.
    Bar,
    /// A single key.
    Cap,
    /// Behind what somebody says.
    Note,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sign {
    /// A round that is won, or still open.
    Coin(bool),
    /// Step of a value, taken or not.
    Pip(bool),
    /// Points to the left or to the right.
    Arrow(bool),
}

struct Paint {
    w: i32,
    h: i32,
    dots: Vec<[u8; 4]>,
}
fn dice(x: i32, y: i32) -> f32 {
    let v = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)) as u32;
    let v = (v ^ v >> 13).wrapping_mul(1_274_126_177);
    ((v ^ v >> 16) & 1023) as f32 / 1023.
}
fn shade(c: Ink, k: f32) -> Ink {
    c.map(|v| (v as f32 * k).clamp(0., 255.) as u8)
}
impl Paint {
    fn new(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            dots: vec![[0; 4]; (w * h) as usize],
        }
    }
    fn dot(&mut self, x: i32, y: i32, [r, g, b]: Ink, a: u8) {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.dots[(x + y * self.w) as usize] = [r, g, b, a];
        }
    }
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink, a: u8) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, c, a)
            }
        }
    }
    /// A frame that catches the light from the upper left.
    fn frame(&mut self, light: Ink, dark: Ink) {
        let (w, h) = (self.w, self.h);
        self.fill(1, 1, w - 2, 1, light, 255);
        self.fill(1, 1, 1, h - 2, light, 255);
        self.fill(1, h - 2, w - 2, 1, dark, 255);
        self.fill(w - 2, 1, 1, h - 2, dark, 255);
    }
    fn outline(&mut self, c: Ink) {
        let (w, h) = (self.w, self.h);
        for (x, y, a, b) in [
            (0, 0, w, 1),
            (0, h - 1, w, 1),
            (0, 0, 1, h),
            (w - 1, 0, 1, h),
        ] {
            self.fill(x, y, a, b, c, 255);
        }
        // Blunt corners.
        for (x, y) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
            self.dot(x, y, [0; 3], 0);
        }
    }
    fn moss(&mut self, density: f32, salt: i32) {
        const GREENS: [Ink; 4] = [[44, 86, 55], [70, 125, 63], [70, 125, 63], [123, 171, 73]];
        for x in 1..self.w - 1 {
            if dice(x / 5 + salt, 3) > density {
                continue;
            }
            let long = 1 + (dice(x, salt) * 3.4) as i32;
            for y in 0..long {
                let c = GREENS[(dice(x + salt, y) * 3.99) as usize];
                self.dot(x, y, c, 255);
            }
        }
    }
    fn image(self) -> Image {
        let mut image = Image::new(
            Extent3d {
                width: self.w as u32,
                height: self.h as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.dots.into_iter().flatten().collect(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::nearest();
        image
    }
}
fn board(kind: Board, w: i32, h: i32) -> Image {
    let mut p = Paint::new(w, h);
    match kind {
        Board::Wood => {
            let plank = 11;
            for y in 0..h {
                for x in 0..w {
                    let row = y / plank;
                    let long = dice(x / 9 + row * 7, y) * 0.16 + dice(x / 3, y * 3) * 0.08;
                    let base = [[112, 72, 50], [122, 80, 54], [104, 66, 46]][row as usize % 3];
                    let k = match y % plank {
                        0 => 1.18,
                        v if v == plank - 1 => 0.55,
                        _ => 0.88 + long,
                    };
                    p.dot(x, y, shade(base, k), 255);
                }
            }
            p.frame([168, 116, 76], [58, 38, 32]);
            p.outline([34, 23, 20]);
            for (x, y) in [(3, 3), (w - 5, 3), (3, h - 5), (w - 5, h - 5)] {
                p.fill(x, y, 2, 2, [219, 178, 122], 255);
                p.dot(x + 1, y + 1, [120, 84, 56], 255);
            }
            p.moss(0.42, w + h);
        }
        Board::Slate => {
            p.fill(0, 0, w, h, [15, 24, 21], 226);
            for y in 0..h {
                for x in 0..w {
                    if x < 3 || y < 3 || x >= w - 3 || y >= h - 3 {
                        let stone = [[86, 91, 98], [123, 129, 132], [106, 112, 116]];
                        let c = stone[(dice(x / 4, y / 4) * 2.99) as usize];
                        p.dot(x, y, shade(c, 0.92 + 0.14 * dice(x, y)), 255);
                    }
                }
            }
            p.frame([160, 165, 161], [58, 62, 68]);
            p.outline([24, 28, 28]);
            p.moss(0.34, w * 3 + h);
        }
        Board::Niche(role) => {
            let c = ROLES[role % 2];
            for y in 0..h {
                let k = 0.30 + 0.28 * y as f32 / h as f32;
                p.fill(0, y, w, 1, shade(c, k), 255);
            }
            p.frame(shade(c, 1.1), shade(c, 0.6));
            p.outline([26, 24, 26]);
        }
        Board::Bar => {
            for y in 0..h {
                for x in 0..w {
                    let k = 1. - 0.32 * y as f32 / h as f32 + 0.06 * dice(x / 3, y);
                    p.dot(x, y, shade([214, 142, 48], k), 255);
                }
            }
            p.frame([255, 214, 116], [140, 82, 30]);
            p.outline([52, 32, 20]);
        }
        Board::Cap => {
            p.fill(0, 0, w, h, [234, 220, 194], 255);
            p.fill(0, h - 4, w, 4, [160, 138, 108], 255);
            p.frame([255, 250, 238], [150, 128, 100]);
            p.outline([44, 34, 30]);
        }
        Board::Note => {
            p.fill(0, 0, w, h, [16, 22, 20], 205);
            p.outline([16, 22, 20]);
        }
    }
    p.image()
}
fn sign(kind: Sign) -> Image {
    let (rows, inks): (&[&str], [Ink; 3]) = match kind {
        Sign::Coin(true) => (
            &[
                "..ooo..", ".oaaao.", "oaabbao", "oabbaao", "oabaaao", ".oaaao.", "..ooo..",
            ],
            [[92, 58, 22], GOLD, [255, 236, 158]],
        ),
        Sign::Coin(false) => (
            &[
                "..ooo..", ".oaaao.", "oaaaaao", "oaaaaao", "oaaaaao", ".oaaao.", "..ooo..",
            ],
            [[70, 76, 74], [30, 38, 36], [0; 3]],
        ),
        Sign::Pip(true) => (
            &["ooooo", "obbao", "obaao", "obaao", "obaao", "ooooo"],
            [[40, 60, 34], [123, 171, 73], [186, 220, 110]],
        ),
        Sign::Pip(false) => (
            &["ooooo", "oaaao", "oaaao", "oaaao", "oaaao", "ooooo"],
            [[70, 76, 74], [30, 38, 36], [0; 3]],
        ),
        Sign::Arrow(false) => (
            &[
                "....oo", "..ooao", ".oaaao", "oaaaao", ".oaaao", "..ooao", "....oo",
            ],
            [[52, 32, 20], CREAM, [0; 3]],
        ),
        Sign::Arrow(true) => (
            &[
                "oo....", "oaoo..", "oaaao.", "oaaaao", "oaaao.", "oaoo..", "oo....",
            ],
            [[52, 32, 20], CREAM, [0; 3]],
        ),
    };
    let mut p = Paint::new(rows[0].len() as i32, rows.len() as i32);
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            let i = match c {
                b'o' => 0,
                b'a' => 1,
                b'b' => 2,
                _ => continue,
            };
            p.dot(x as i32, y as i32, inks[i], 255);
        }
    }
    p.image()
}
/// Digits five wide and seven high.
fn digit(c: char) -> [&'static str; 7] {
    match c {
        '0' => [
            ".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.",
        ],
        '1' => [
            "..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###.",
        ],
        '2' => [
            ".###.", "#...#", "....#", "..##.", ".#...", "#....", "#####",
        ],
        '3' => [
            "####.", "....#", "....#", ".###.", "....#", "....#", "####.",
        ],
        '4' => [
            "...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#.",
        ],
        '5' => [
            "#####", "#....", "####.", "....#", "....#", "#...#", ".###.",
        ],
        '6' => [
            ".###.", "#....", "#....", "####.", "#...#", "#...#", ".###.",
        ],
        '7' => [
            "#####", "....#", "...#.", "..#..", "..#..", ".#...", ".#...",
        ],
        '8' => [
            ".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###.",
        ],
        '9' => [
            ".###.", "#...#", "#...#", ".####", "....#", "....#", ".###.",
        ],
        ':' => [".", "#", "#", ".", "#", "#", "."],
        '/' => ["...#", "...#", "..#.", "..#.", ".#..", "#...", "#..."],
        '-' => ["....", "....", "....", "####", "....", "....", "...."],
        'x' => [
            ".....", ".....", "#...#", ".#.#.", "..#..", ".#.#.", "#...#",
        ],
        '.' => [".", ".", ".", ".", ".", ".", "#"],
        '~' => [
            "........", "........", ".##..##.", "#..##..#", "#..##..#", ".##..##.", "........",
        ],
        _ => [".."; 7],
    }
}
fn digits(text: &str, ink: Ink) -> Image {
    let glyphs: Vec<_> = text.chars().map(digit).collect();
    let w: usize = glyphs.iter().map(|g| g[0].len() + 1).sum();
    let mut p = Paint::new(w as i32 + 1, 9);
    // First the dark edge, then the digit with a lit upper half.
    for pass in 0..2 {
        let mut pen = 1;
        for g in &glyphs {
            for (y, row) in g.iter().enumerate() {
                for (x, _) in row.bytes().enumerate().filter(|c| c.1 == b'#') {
                    let (x, y) = (pen + x as i32, 1 + y as i32);
                    if pass == 0 {
                        for (i, j) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1)] {
                            p.dot(x + i, y + j, [22, 18, 18], 255);
                        }
                    } else {
                        p.dot(x, y, shade(ink, if y < 4 { 1. } else { 0.86 }), 255);
                    }
                }
            }
            pen += g[0].len() as i32 + 1;
        }
    }
    p.image()
}

/// Pictures of the interface, made once and kept.
#[derive(Resource, Default)]
pub struct Skin {
    boards: HashMap<(Board, i32, i32), Handle<Image>>,
    signs: HashMap<Sign, Handle<Image>>,
    digits: HashMap<(String, Ink), Handle<Image>>,
    icons: HashMap<String, Handle<Image>>,
}
impl Skin {
    pub fn board(
        &mut self,
        images: &mut Assets<Image>,
        kind: Board,
        w: i32,
        h: i32,
    ) -> Handle<Image> {
        let make = || images.add(board(kind, w, h));
        self.boards.entry((kind, w, h)).or_insert_with(make).clone()
    }
    pub fn sign(&mut self, images: &mut Assets<Image>, kind: Sign) -> (Handle<Image>, Vec2) {
        let size = match kind {
            Sign::Coin(_) => Vec2::new(7., 7.),
            Sign::Pip(_) => Vec2::new(5., 6.),
            Sign::Arrow(_) => Vec2::new(6., 7.),
        };
        let make = || images.add(sign(kind));
        (self.signs.entry(kind).or_insert_with(make).clone(), size)
    }
    /// Picture of a number and its size in dots.
    pub fn digits(
        &mut self,
        images: &mut Assets<Image>,
        text: &str,
        ink: Ink,
    ) -> (Handle<Image>, Vec2) {
        let w: usize = text.chars().map(|c| digit(c)[0].len() + 1).sum();
        let make = || images.add(digits(text, ink));
        let key = (text.to_owned(), ink);
        let image = self.digits.entry(key).or_insert_with(make).clone();
        (image, Vec2::new(w as f32 + 1., 9.))
    }
    /// A picture of a model from `assets/ui`.
    pub fn icon(&mut self, images: &mut Assets<Image>, name: &str) -> Handle<Image> {
        self.icons
            .entry(name.into())
            .or_insert_with(|| {
                let path = assets().join("ui").join(format!("{name}.png"));
                let image = std::fs::read(&path).ok().and_then(|data| {
                    Image::from_buffer(
                        &data,
                        bevy::image::ImageType::Extension("png"),
                        default(),
                        true,
                        ImageSampler::linear(),
                        RenderAssetUsages::RENDER_WORLD,
                    )
                    .ok()
                });
                images.add(image.unwrap_or_else(|| Paint::new(1, 1).image()))
            })
            .clone()
    }
}
