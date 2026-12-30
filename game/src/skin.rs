//! Boards, key caps and small signs for the interface, painted from
//! square dots as large as the cubes on the field.
use crate::voxel::assets;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use bomber_core::{Dir, paint::Tool};
use std::collections::HashMap;
mod marks;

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
    /// Opaque backing for live scores and map cards over luminous props.
    Gauge,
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
        Board::Slate | Board::Gauge => {
            let alpha = if kind == Board::Gauge { 255 } else { 226 };
            p.fill(0, 0, w, h, [15, 24, 21], alpha);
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
            [[145, 153, 142], [38, 50, 49], [0; 3]],
        ),
        Sign::Pip(true) => (
            &["ooooo", "obbao", "obaao", "obaao", "obaao", "ooooo"],
            [[40, 60, 34], [123, 171, 73], [186, 220, 110]],
        ),
        Sign::Pip(false) => (
            &["ooooo", "oaaao", "oaaao", "oaaao", "oaaao", "ooooo"],
            [[145, 153, 142], [38, 50, 49], [0; 3]],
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
/// Bright rim and tapering kick strokes, tinted at draw time.
fn charge_mark(name: &str) -> Image {
    let mut p = Paint::new(96, 96);
    for y in 0..96 {
        for x in 0..96 {
            let q = Vec2::new(x as f32 - 47.5, y as f32 - 47.5);
            let opacity = if name == "roll_rim" {
                (3.6 - (q.length() - 41.).abs()).clamp(0., 1.)
            } else {
                let (u, v) = match name {
                    "kick_left" => (-q.x, -q.y),
                    "kick_up" => (-q.y, q.x),
                    "kick_down" => (q.y, -q.x),
                    _ => (q.x, q.y),
                };
                let t = ((u + 42.) / 84.).clamp(0., 1.);
                let curve = v - 5. * (1. - t * t);
                let sweep = (1. + 5.9 * t - curve.abs()).clamp(0., 1.);
                let tip = (5. - (u + curve.abs() * 1.17 - 36.).abs()).clamp(0., 1.)
                    * (23. - curve.abs()).clamp(0., 1.);
                let dash = (3.9 - (curve + 11.).abs()).clamp(0., 1.)
                    * (23. - (u + 9.).abs()).clamp(0., 1.);
                sweep.max(tip).max(dash) * (t * 3.).min(1.) * (42. - u).clamp(0., 1.)
            };
            p.dot(x, y, [255; 3], (255. * opacity) as u8);
        }
    }
    let mut image = p.image();
    image.sampler = ImageSampler::linear();
    image
}
fn egg_icon() -> Image {
    let mut icon = Paint::new(36, 36);
    for y in 0..36 {
        for x in 0..36 {
            let p = Vec2::new(x as f32 - 17.5, y as f32 - 17.5);
            let r = p.length();
            if (14.2..17.45).contains(&r) && (p.x.abs() - p.y.abs()).abs() > 2.4 {
                icon.dot(x, y, [37, 234, 244], 255);
            }
            let q = p / Vec2::new(8.2 + p.y * 0.145, 11.4);
            if q.length() <= 1. {
                icon.dot(x, y, [255, 243, 200], 255)
            }
            if (p - Vec2::Y * 2.).length() < 4.5 {
                icon.dot(x, y, [255, 168, 24], 255)
            }
        }
    }
    icon.image()
}
/// Pictures of the interface, made once and kept.
#[derive(Resource, Default)]
pub struct Skin {
    boards: HashMap<(Board, i32, i32), Handle<Image>>,
    signs: HashMap<Sign, Handle<Image>>,
    icons: HashMap<String, Handle<Image>>,
    stamps: Stamps,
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
    /// A picture of a model from `assets/ui`.
    pub fn icon(&mut self, images: &mut Assets<Image>, name: &str) -> Handle<Image> {
        self.icons
            .entry(name.into())
            .or_insert_with(|| {
                if let Some(symbol) = name.strip_prefix("sign_") {
                    return images.add(marks::render(symbol));
                }
                if matches!(
                    name,
                    "kick_left" | "kick_right" | "kick_up" | "kick_down" | "roll_rim"
                ) {
                    return images.add(charge_mark(name));
                }
                if name == "egg" {
                    return images.add(egg_icon());
                }
                if let Some(id) = name.strip_prefix("map_")
                    && bomber_core::mosaic::custom_id(id)
                {
                    let preview = bomber_core::workshop::load(id)
                        .map(|plan| sketch(&plan, &mut self.stamps))
                        .unwrap_or_else(|_| Paint::new(1, 1).image());
                    return images.add(preview);
                }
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

// Keep the workshop artwork in CPU memory once per tool. The render assets
// can leave the main world long before a saved map enters the carousel.
#[derive(Default)]
struct Stamps(HashMap<usize, Image>);

impl Stamps {
    fn get(&mut self, tool: Tool) -> &Image {
        self.0
            .entry(tool as usize)
            .or_insert_with(|| crate::features::editor::tool_badge(tool as usize))
    }
}

fn mark(f: &bomber_core::Features, at: bomber_core::Point) -> Option<(Tool, Dir)> {
    if f.spray
        .as_ref()
        .is_some_and(|s| s.groups.iter().any(|g| g.contains(&at)))
    {
        return Some((Tool::Spray, Dir::Up));
    }
    if f.prism(at) {
        return Some((Tool::Prism, Dir::Up));
    }
    if let Some(wind) = f.breeze.filter(|wind| wind.anchors.contains(&at)) {
        return Some((Tool::Breeze, wind.dir));
    }
    f.grooves.iter().find(|g| g.at == at).map(|g| {
        let [a, b] = g.ends;
        let [x, y] = a.offset([0, 0], 1);
        let first = if b.offset([0, 0], 1) == [-y, x] { a } else { b };
        (Tool::Groove, first)
    })
}

impl Paint {
    // Area-average the stamp over the actual tile colour. Sampling just the
    // centre loses narrow arrowheads on the wide board.
    fn stamp(&mut self, source: &Image, u: i32, v: i32, size: i32, dir: Dir) {
        let Some(bytes) = source.data.as_deref() else {
            return;
        };
        let width = source.width() as i32;
        if size <= 0
            || size > width
            || source.height() != source.width()
            || bytes.len() != (4 * width * width) as usize
        {
            return;
        }
        for j in 0..size {
            for i in 0..size {
                let (x, y) = match dir {
                    Dir::Right => (size - 1 - j, i),
                    Dir::Down => (size - 1 - i, size - 1 - j),
                    Dir::Left => (j, size - 1 - i),
                    _ => (i, j),
                };
                let pixel = &mut self.dots[((v + y) * self.w + u + x) as usize];
                let mut ink = [0u32; 3];
                let mut alpha = 0;
                let mut weight = 0;
                for sy in j * width / size..(j + 1) * width / size {
                    for sx in i * width / size..(i + 1) * width / size {
                        let offset = (4 * (sy * width + sx)) as usize;
                        let a = bytes[offset + 3] as u32;
                        for ch in 0..3 {
                            ink[ch] += bytes[offset + ch] as u32 * a;
                        }
                        alpha += a;
                        weight += 255;
                    }
                }
                for ch in 0..3 {
                    pixel[ch] = ((ink[ch] + (weight - alpha) * pixel[ch] as u32) / weight) as u8;
                }
            }
        }
    }
}

/// Build the card from the same safe file as the match. New drawings are
/// numbered on save, so each card can stay in the existing icon cache.
fn sketch(plan: &bomber_core::mosaic::Blueprint, stamps: &mut Stamps) -> Image {
    let [w, h] = plan.size();
    let mut p = Paint::new(392, 280);
    let size = (366 / w).min(254 / h);
    let x0 = (p.w - w * size) / 2;
    let y0 = (p.h - h * size) / 2;
    p.fill(0, 0, p.w, p.h, [76, 37, 47], 255);
    p.frame([252, 203, 138], [138, 84, 74]);
    p.fill(
        x0 - 4,
        y0 - 4,
        w * size + 8,
        h * size + 8,
        [42, 35, 51],
        255,
    );
    let f = &plan.features;
    for (y, row) in plan.layout.iter().enumerate() {
        for (x, tile) in row.bytes().enumerate() {
            let at = [x as i32, y as i32];
            let [u, v] = [x0 + at[0] * size, y0 + at[1] * size];
            let badge = mark(f, at);
            let c = match tile {
                _ if badge.is_some() => [255, 237, 192],
                b'#' => [67, 84, 91],
                b'~' => [45, 166, 194],
                b'+' | b'E' => [221, 119, 71],
                b'G' => [252, 175, 45],
                _ if f.letterpress.is_some_and(|press| press.contains(at)) => [197, 133, 179],
                _ if (x + y) % 2 == 0 => [247, 222, 174],
                _ => [229, 205, 160],
            };
            p.fill(u, v, size - 1, size - 1, shade(c, 0.70), 255);
            p.fill(u + 1, v + 1, size - 3, size - 5, c, 255);
            if let Some((tool, dir)) = badge {
                p.stamp(stamps.get(tool), u, v, size - 1, dir);
            } else if matches!(tile, b'+' | b'E' | b'G') {
                p.fill(u + 5, v + 4, size - 11, 3, [255, 217, 133], 255);
                p.fill(u + size / 2 - 2, v + size / 2 - 1, 4, 4, [121, 58, 40], 255);
            } else if tile == b'~' {
                p.fill(u + 4, v + size / 2, size - 11, 2, [154, 239, 250], 255);
            }
            let marker = if at == [0, 0] {
                Some(ROLES[0])
            } else if at == [w - 1, h - 1] {
                Some(ROLES[1])
            } else {
                None
            };
            if let Some(ink) = marker {
                p.fill(u + 3, v + 3, size - 7, size - 7, [73, 41, 47], 255);
                p.fill(u + 5, v + 5, size - 11, size - 11, ink, 255);
            }
        }
    }
    let mut edge = |[x, y]: [i32; 2], dir: bomber_core::Dir, ink: Ink| {
        let [a, b] = dir.offset([0, 0], 1);
        let (u, v) = (x0 + x * size, y0 + y * size);
        if a != 0 {
            p.fill(u + if a > 0 { size } else { 0 } - 2, v, 4, size, ink, 255);
        } else {
            p.fill(u, v + if b > 0 { size } else { 0 } - 2, size, 4, ink, 255);
        }
    };
    for link in &f.lines {
        for n in 0..link.len {
            edge(link.near(n), link.dir, [185, 52, 55]);
        }
    }
    let mut image = p.image();
    image.sampler = ImageSampler::linear();
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::{DIRS, mosaic::Blueprint, paint::paint};

    #[test]
    fn cards_mark_every_spray_outlet_even_before_the_first_warning() {
        let mut stamps = Stamps::default();
        let mut plan = Blueprint {
            layout: vec!["_".repeat(11); 9],
            features: Default::default(),
        };
        let plain = sketch(&plan, &mut stamps).data;
        let groups = vec![
            vec![[3, 1], [7, 7]],
            vec![[2, 4], [8, 4]],
            vec![[1, 2], [9, 6]],
        ];
        plan.features.spray = Some(bomber_core::Spray::new(groups.clone()));
        for p in groups.into_iter().flatten() {
            assert_eq!(mark(&plan.features, p), Some((Tool::Spray, Dir::Up)));
        }
        assert_eq!(mark(&plan.features, [0, 0]), None);
        assert_ne!(sketch(&plan, &mut stamps).data, plain);
        assert_eq!(stamps.0.len(), 1);
    }

    #[test]
    fn workshop_cards_preserve_the_prism_and_both_wind_directions() {
        let mut stamps = Stamps::default();
        let mut images = Vec::new();
        for tool in [Tool::Breeze, Tool::Prism] {
            for (turn, &dir) in DIRS.iter().enumerate() {
                let mut plan = Blueprint {
                    layout: vec!["_".repeat(17); 9],
                    features: Default::default(),
                };
                paint(&mut plan, tool, [3, 2], turn as u8).unwrap();
                let facing = tool == Tool::Breeze;
                let first = if facing { dir } else { Dir::Up };
                let second = first;
                assert_eq!(mark(&plan.features, [3, 2]), Some((tool, first)));
                assert_eq!(mark(&plan.features, [13, 6]), Some((tool, second)));
                let pixels = sketch(&plan, &mut stamps).data.unwrap();
                assert!(
                    !images.contains(&pixels),
                    "Repeated preview for {tool:?} {dir:?}"
                );
                images.push(pixels);
                if !facing {
                    break;
                }
            }
        }
        assert_eq!(stamps.0.len(), 2);
    }
}
