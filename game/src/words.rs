//! Screen-space lettering for the title, countdown and winners.
use crate::{
    menu::Page,
    scene::{Frame, View},
    session::{BEAT, Phase, Session},
    stage,
    view::Snapshot,
    voxel::{self, TILE},
};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    text::FontWeight,
};
use std::{collections::HashMap, path::PathBuf, sync::Arc};
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source},
    zeno::Format,
};

/// The font of all labels.
#[derive(Resource, Clone)]
pub struct Letters {
    data: Arc<Vec<u8>>,
    pub font: Handle<Font>,
    /// Weight for labels. A font with a single weight uses that one.
    pub weight: FontWeight,
}
impl Letters {
    /// A font shipped with the game goes first, then bold ones of the system.
    pub fn load(fonts: &mut Assets<Font>) -> Self {
        let system = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_default()).join("Fonts");
        let own = voxel::assets().join("font").join("NotoSansSC.ttf");
        let names = [
            "NotoSansSC-VF.ttf",
            "msyhbd.ttc",
            "msyh.ttc",
            "simhei.ttf",
            "simsun.ttc",
        ];
        let data = std::iter::once(own)
            .chain(names.map(|n| system.join(n)))
            .find_map(|p| {
                std::fs::read(p)
                    .ok()
                    .filter(|d| FontRef::from_index(d, 0).is_some())
            })
            .unwrap_or_default();
        let font = if data.is_empty() {
            Handle::default()
        } else {
            fonts.add(Font::from_bytes(data.clone()))
        };
        Self {
            data: Arc::new(data),
            font,
            weight: FontWeight::BOLD,
        }
    }
    /// The font has non-uniform advances. Reserve extra space for bold.
    pub fn width(&self, text: &str) -> f32 {
        let Some(font) = FontRef::from_index(&self.data, 0) else {
            return text.chars().count() as f32;
        };
        let map = font.charmap();
        let metrics = font.glyph_metrics(&[]).scale(1.);
        text.chars()
            .map(|ch| metrics.advance_width(map.map(ch)) + 0.055)
            .sum()
    }
    pub fn fit(&self, text: &str, em: f32, available: f32) -> f32 {
        em.min(available / self.width(text).max(1.))
    }
    pub fn shorten(&self, text: &str, limit: f32) -> String {
        if self.width(text) <= limit {
            return text.to_owned();
        }
        let mut line = String::new();
        for c in text.chars() {
            line.push(c);
            if self.width(&line) + 1.1 > limit {
                line.pop();
                break;
            }
        }
        line.push('…');
        line
    }
    /// Render the actual ink extents, retaining coverage at fractional edges.
    /// In particular, the punctuation in a localized heading need not have
    /// symmetric side bearings.
    fn mask(&self, text: &str, size: f32, weight: f32) -> Option<Mask> {
        let font = FontRef::from_index(&self.data, 0)?;
        let map = font.charmap();
        let metrics = font.glyph_metrics(&[]).scale(size);
        let mut context = ScaleContext::new();
        let mut scaler = context
            .builder(font)
            .size(size)
            .variations(&[("wght", weight)])
            .build();
        let mut pen = 0.0_f32;
        let mut glyphs = vec![];
        let (mut min, mut max) = (IVec2::splat(i32::MAX), IVec2::splat(i32::MIN));
        for c in text.chars() {
            let g = map.map(c);
            if let Some(image) = Render::new(&[Source::Outline])
                .format(Format::Alpha)
                .render(&mut scaler, g)
            {
                let p = image.placement;
                let at = IVec2::new(pen.round() as i32 + p.left, -p.top);
                min = min.min(at);
                max = max.max(at + IVec2::new(p.width as i32, p.height as i32));
                glyphs.push((at, image));
            }
            pen += metrics.advance_width(g) + size * 0.035;
        }
        if glyphs.is_empty() {
            return None;
        }
        let pad = (size * 0.09).ceil() as i32 + 2;
        let depth = (size * 0.058).round() as i32;
        let w = (max.x - min.x + 2 * pad) as usize;
        let h = (max.y - min.y + 2 * pad + depth) as usize;
        let mut alpha = vec![0_u8; w * h];
        for (at, image) in glyphs {
            let start = at - min + IVec2::splat(pad);
            let stride = image.placement.width as usize;
            for y in 0..image.placement.height as usize {
                let i = (start.y as usize + y) * w + start.x as usize;
                for x in 0..stride {
                    alpha[i + x] = alpha[i + x].max(image.data[y * stride + x]);
                }
            }
        }
        Some(Mask {
            w,
            h,
            pad: pad as usize,
            depth: depth as usize,
            alpha,
        })
    }
}

struct Mask {
    w: usize,
    h: usize,
    pad: usize,
    depth: usize,
    alpha: Vec<u8>,
}

impl Mask {
    /// A signed distance in texels, negative inside the stroke. Fractional
    /// coverage seeds each contour. Two linear sweeps reach the whole rim
    /// regardless of its thickness at the current screen resolution.
    fn distance(&self) -> Vec<f32> {
        let w = self.w;
        let a = &self.alpha;
        let mut d: Vec<f32> = a
            .iter()
            .map(|&v| match v {
                0 | 255 => 1e4,
                _ => (v as f32 / 255. - 0.5).abs(),
            })
            .collect();
        for y in 1..self.h - 1 {
            for i in y * w + 1..(y + 1) * w - 1 {
                // A vertical or horizontal edge can land exactly between pixels.
                if [a[i - 1], a[i + 1], a[i - w], a[i + w]].contains(&(255 - a[i])) {
                    d[i] = d[i].min(0.5);
                }
            }
        }
        for _ in 0..2 {
            for i in w + 1..d.len() - 1 {
                let straight = d[i - 1].min(d[i - w]) + 1.;
                let diagonal = d[i - w - 1].min(d[i - w + 1]) + std::f32::consts::SQRT_2;
                d[i] = d[i].min(straight.min(diagonal));
            }
            d.reverse();
        }
        for (v, &cover) in d.iter_mut().zip(a) {
            if cover > 127 {
                *v = -*v;
            }
        }
        d
    }

    fn paint(&self, em: f32, style: Style) -> Image {
        // The same upper-left key light across the warm and cool finishes.
        let (top, middle, bottom, rim, side) = match style {
            Style::Title => (0xfffbd5, 0xffd04a, 0xf98225, 0x302022, 0x974526),
            Style::Bright => (0xffffff, 0xffefac, 0xffb83b, 0x312021, 0xb55521),
            Style::Role(0) => (0xfff1b6, 0xffad50, 0xf85d2c, 0x331d24, 0xa1341e),
            Style::Role(_) => (0xf6ffff, 0x8eeeff, 0x569afa, 0x132134, 0x2d5089),
        };
        let rgb = |v: u32| Vec3::new((v >> 16) as f32, (v >> 8 & 255) as f32, (v & 255) as f32);
        let [top, middle, bottom, rim, side] = [top, middle, bottom, rim, side].map(rgb);
        let (w, h) = (self.w, self.h);
        let distance = self.distance();
        let radius = em * 0.036;
        let bevel = em * 0.013;
        let shadow = (em * 0.018).round() as usize;
        let height = (h - 2 * self.pad - self.depth) as f32;
        let mut pixels = vec![0; w * h * 4];
        let unit = |x: f32| x.clamp(0., 1.);
        for y in 1..h - 1 {
            let t = (y as f32 - self.pad as f32) / height;
            let face = top
                .lerp(middle, unit(t * 2.))
                .lerp(bottom, unit(t * 2. - 1.));
            let wall = side.lerp(rim, unit(t) * 0.6);
            for x in 1..w - 1 {
                let i = x + y * w;
                let d = distance[i];
                let base = y.saturating_sub(self.depth) * w + x;
                let back = distance[base];
                let half = y.saturating_sub(self.depth / 2) * w + x;
                let body = d.min(back).min(distance[half]);
                let edge = body - radius;
                let offset = y.saturating_sub(self.depth + shadow) * w + x;
                let shade = distance[offset] - radius;
                if edge > 1. && shade > 2. * bevel {
                    continue;
                }
                let light =
                    (distance[i - 1] - distance[i + 1] + distance[i - w] - distance[i + w]) * 0.35;
                let glint = unit(1. + d / bevel) * light;
                let enamel = face
                    .lerp(Vec3::splat(255.), unit(glint) * 0.86)
                    .lerp(side, unit(-glint) * 0.72);
                let wall_mix = unit(d - radius + bevel) * unit(-edge - 0.65 * bevel);
                let border = rim.lerp(wall, wall_mix);
                let coverage = self.alpha[i] as f32 / 255.;
                let color = border.lerp(enamel, coverage);
                let alpha = unit(0.5 - edge).max(0.42 * unit(1. - shade / (2. * bevel)));
                pixels[4 * i..4 * i + 4].copy_from_slice(&[
                    color.x as u8,
                    color.y as u8,
                    color.z as u8,
                    (alpha * 255.) as u8,
                ]);
            }
        }
        let mut image = Image::new(
            Extent3d {
                width: w as u32,
                height: h as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::linear();
        image
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Style {
    Title,
    Bright,
    Role(usize),
}

/// What stands above the field right now, and for how long.
fn word(s: &Session) -> Option<(String, Style, f32, f32)> {
    let t = &s.language;
    let rate = s.world.rules.tick_rate as f64;
    let won = |i: usize, how: &str| {
        let who = &s.characters[s.roles[i]];
        (format!("{who}{}", t[how]), Style::Role(s.roles[i]))
    };
    let after = (s.after / rate) as f32;
    match s.phase {
        Phase::Ready => {
            let (n, age) = s.count();
            Some((n.to_string(), Style::Bright, 18., age))
        }
        Phase::Play if s.start_signal() => {
            Some((t["go"].clone(), Style::Bright, 14., (s.now() / rate) as f32))
        }
        Phase::Break | Phase::Over if !s.playback || s.world.result.is_some() => {
            let (text, style) = match s.winner {
                Some(i) if s.phase == Phase::Break => won(i, "roundwon"),
                Some(i) => won(i, "victory"),
                None => (t["draw"].clone(), Style::Bright),
            };
            Some((text, style, 38., after))
        }
        _ => None,
    }
}
type Word = (String, Style, u32);

#[derive(Default)]
pub struct Headings {
    cache: HashMap<Word, (Handle<Image>, Vec2)>,
    displayed: Option<(Word, Entity)>,
    clock: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    s: Res<Session>,
    snapshot: Res<Snapshot>,
    letters: Res<Letters>,
    view: Res<View>,
    camera: Query<&Camera>,
    time: Res<Time<Real>>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut shown: Local<Headings>,
) {
    let page = s.page();
    let next = match page {
        Some(Page::Title) => Some((s.language["title"].clone(), Style::Title, 44., 0.)),
        Some(Page::Result) => {
            let (text, style) = match s.winner {
                Some(i) => {
                    let role = s.roles[i];
                    let text = format!("{}{}", s.characters[role], s.language["victory"]);
                    (text, Style::Role(role))
                }
                None => (s.language["draw"].clone(), Style::Bright),
            };
            Some((text, style, 27., 0.))
        }
        None if !s.paused => word(&s),
        _ => None,
    };
    let Some((text, style, dots, age)) = next else {
        if let Some((_, e)) = shown.displayed.take() {
            commands.entity(e).despawn();
        }
        return;
    };
    let Some(size) = camera
        .get(view.camera)
        .ok()
        .and_then(Camera::physical_target_size)
        .filter(|size| size.x > 0 && size.y > 0)
    else {
        return;
    };
    let aspect = size.x as f32 / size.y as f32;
    let stage = page.is_some();
    let frame = if stage {
        stage::FRAME
    } else {
        Frame::field(snapshot.size, aspect)
    };
    let unit = 100. / frame.height.max(frame.width / aspect);
    let height = dots / TILE * unit * if stage { 1. } else { 1.25 };
    // Render at the screen's pixel density, with headroom for the bounce.
    // A long custom title shrinks to fit before it is rasterized.
    let signal = !stage && s.start_signal();
    let limit = if signal {
        54. * unit / TILE
    } else {
        frame.width * unit * if stage { 0.84 } else { 0.62 }
    };
    let width: f32 = text
        .chars()
        .map(|c| if c.is_ascii() { 0.73 } else { 1.04 })
        .sum();
    let pixels = height.min(limit / width.max(1.)) * size.y as f32 / 100.;
    let em = (pixels * if stage { 1. } else { 1.5 })
        .ceil()
        .clamp(16., 1024.) as u32;
    let key = (text, style, em);
    if !shown.cache.contains_key(&key) {
        let weight = if style == Style::Title { 900. } else { 820. };
        let Some(mask) = letters.mask(&key.0, em as f32, weight) else {
            if let Some((_, e)) = shown.displayed.take() {
                commands.entity(e).despawn();
            }
            return;
        };
        let size = Vec2::new(mask.w as f32, mask.h as f32) / em as f32;
        let image = images.add(mask.paint(em as f32, style));
        // Bound memory if the window is repeatedly resized.
        if shown.cache.len() >= 12 {
            shown.cache.clear();
        }
        shown.cache.insert(key.clone(), (image, size));
    }
    let (image, measured) = shown.cache[&key].clone();
    let extent = measured * height.min(limit / measured.x);
    let entity = match &shown.displayed {
        Some((current, e)) if *current == key => *e,
        _ => {
            if let Some((_, e)) = shown.displayed.take() {
                commands.entity(e).despawn();
            }
            let e = commands
                .spawn((
                    ImageNode::new(image),
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(50),
                        top: percent(50),
                        width: vh(extent.x),
                        height: vh(extent.y),
                        ..default()
                    },
                    UiTargetCamera(view.camera),
                    GlobalZIndex(if signal { 3 } else { 1 }),
                ))
                .id();
            shown.displayed = Some((key, e));
            shown.clock = 0.;
            e
        }
    };
    shown.clock += time.delta_secs().min(0.1);
    let (up, scale, angle) = if stage {
        let clock = shown.clock;
        let fall = (1. - clock / 0.26).clamp(0., 1.);
        let t = (clock - 0.26).max(0.);
        let swing = (t * 15.).sin() * (-t * 5.).exp();
        let breath = 0.012 * (clock * 1.3).sin();
        let center = if style == Style::Title { 1.48 } else { 1.89 };
        let up = center - fall * fall * 0.38 + 0.07 * swing + breath;
        (up, 1. - 0.19 * fall * fall + 0.03 * swing, 0.015 * swing)
    } else {
        let number = s.phase == Phase::Ready;
        let land = (age / 0.16).min(1.);
        let ring = ((age - 0.16).max(0.) * 24.).sin() * (-(age - 0.16).max(0.) * 9.).exp();
        let bounce = if signal { 0.1 } else { 0.36 };
        let mut grow = 1. + bounce * (1. - land) * (1. - land) + 0.09 * ring;
        let end = if number { BEAT as f32 } else { 0.48 };
        let up = if signal {
            grow *= ((end - age) / 0.08).clamp(0.001, 1.);
            50. / unit - crate::interface::signal_y(aspect) / TILE
        } else {
            grow *= 1. + 0.015 * (age * 2.6).sin();
            1.7
        };
        (
            up,
            grow.min(frame.width * unit * 0.94 / extent.x),
            0.05 * ring,
        )
    };
    let mut pose = UiTransform {
        scale: Vec2::splat(scale),
        rotation: Rot2::radians(angle),
        ..default()
    };
    pose.translation.x = vh(-extent.x * 0.5);
    pose.translation.y = vh(-extent.y * 0.5 - up * unit);
    commands.entity(entity).insert(pose);
}
