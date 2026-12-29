//! Words built from cubes: the name of the game, the countdown and results.
//! Any text of the language file can be cut from the font, so nothing here
//! has to be drawn again when a word changes.
use crate::{
    scene::{Frame, Kit, Props, View},
    session::{BEAT, LEAD, Phase, Session},
    view::Snapshot,
    voxel::{self, Cut, Faces, Model, Part, TILE},
};
use bevy::{prelude::*, text::FontWeight};
use std::{path::PathBuf, sync::Arc};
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
        let own = std::fs::read_dir(voxel::assets().join("font"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|f| f.path())
            .filter(|p| {
                p.extension()
                    .is_some_and(|e| e == "ttf" || e == "otf" || e == "ttc")
            });
        let names = [
            "NotoSansSC-VF.ttf",
            "msyhbd.ttc",
            "msyh.ttc",
            "simhei.ttf",
            "simsun.ttc",
        ];
        let data = own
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
    /// Which cells of a grid the text covers, top row first.
    fn cut(&self, text: &str, size: f32, weight: f32) -> (usize, usize, Vec<bool>) {
        let rows = (size * 1.15) as usize;
        let Some(font) = FontRef::from_index(&self.data, 0) else {
            return (1, 1, vec![true]);
        };
        let map = font.charmap();
        let metrics = font.glyph_metrics(&[]).scale(size);
        let mut context = ScaleContext::new();
        let mut scaler = context
            .builder(font)
            .size(size)
            .variations(&[("wght", weight)])
            .build();
        let glyphs: Vec<_> = text.chars().map(|c| map.map(c)).collect();
        let width: f32 = glyphs.iter().map(|&g| metrics.advance_width(g)).sum();
        let columns = width.ceil() as usize + 2;
        let mut cells = vec![false; rows * columns];
        let mut pen = 1.;
        for g in glyphs {
            let image = Render::new(&[Source::Outline])
                .format(Format::Alpha)
                .render(&mut scaler, g);
            if let Some(image) = image {
                let p = image.placement;
                for y in 0..p.height as i32 {
                    for x in 0..p.width as i32 {
                        let v = image.data[(x + y * p.width as i32) as usize];
                        let cx = pen as i32 + p.left + x;
                        let cy = (size * 0.94) as i32 - p.top + y;
                        let inside =
                            (0..columns as i32).contains(&cx) && (0..rows as i32).contains(&cy);
                        if v > 118 && inside {
                            cells[cx as usize + cy as usize * columns] = true;
                        }
                    }
                }
            }
            pen += metrics.advance_width(g);
        }
        (columns, rows, cells)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Style {
    /// Overgrown and burning from below, for the name of the game.
    Title,
    Bright,
    /// In the colors of a role.
    Role(usize),
}
/// Cut a text into cubes with a dark back plate, its middle in the origin.
pub fn build(letters: &Letters, text: &str, size: f32, style: Style) -> Model {
    let weight = if style == Style::Title { 900. } else { 800. };
    let (columns, rows, cells) = letters.cut(text, size, weight);
    const RIM: i32 = 2;
    let (w, h) = (columns as i32 + 2 * RIM, rows as i32 + 2 * RIM);
    let depth = if style == Style::Title { 9 } else { 6 };
    let on = |x: i32, y: i32| {
        let (x, y) = (x - RIM, y - RIM);
        x >= 0
            && y >= 0
            && x < columns as i32
            && y < rows as i32
            && cells[(x + y * columns as i32) as usize]
    };
    // Light, middle, low and edge color of the front.
    let ramp: [u8; 4] = match style {
        Style::Title => *b"wdca",
        Style::Bright => *b"wwdc",
        Style::Role(0) => *b"dcba",
        Style::Role(_) => *b"SSIJ",
    };
    let mut grid = vec![0u8; (w * h * depth) as usize];
    let mut set = |x: i32, y: i32, z: i32, c: u8| {
        if x >= 0 && y >= 0 && z >= 0 && x < w && y < h && z < depth {
            // Rows count from the top, the grid from the bottom.
            grid[(x + w * (z + depth * (h - 1 - y))) as usize] = c;
        }
    };
    let dice = |x: i32, y: i32| {
        let v = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)) as u32;
        (v ^ v >> 13).wrapping_mul(1_274_126_177) >> 24
    };
    for y in 0..h {
        for x in 0..w {
            let near = (-RIM..=RIM)
                .flat_map(|j| (-RIM..=RIM).map(move |i| (i, j)))
                .any(|(i, j)| i * i + j * j <= RIM * RIM + 1 && on(x + i, y + j));
            if near {
                for z in 0..depth - 3 {
                    let c = if dice(x / 3, y) < 90 { b'E' } else { b'D' };
                    set(x, y, z, if style == Style::Title { c } else { b'k' });
                }
            }
            if on(x, y) {
                let t = (y - RIM) as f32 / rows as f32 + (dice(x, y) as f32 / 255. - 0.5) * 0.08;
                let i = match style {
                    Style::Title => [0.34, 0.55, 0.76],
                    _ => [0.3, 0.62, 0.86],
                }
                .iter()
                .filter(|v| t > **v)
                .count();
                // The rim of a stroke is one step darker below and right.
                let edge = !on(x, y + 1) || !on(x + 1, y);
                let c = ramp[(i + usize::from(edge)).min(3)];
                for z in depth - 3..depth {
                    set(x, y, z, if z == depth - 1 { c } else { ramp[3] });
                }
            }
        }
    }
    if style == Style::Title {
        // Moss sits on the upper edges and hangs down here and there.
        for y in 1..h {
            for x in 0..w {
                if on(x, y) && !on(x, y - 1) && dice(x / 4, y / 5) < 128 {
                    let long = 1 + (dice(x, 7) % 4) as i32;
                    for j in -1..long {
                        let c = [b'B', b'C', b'B', b'A'][(dice(x, j) % 4) as usize];
                        for z in depth - 4..depth {
                            if j < 0 || on(x, y + j) {
                                set(x, y + j, z, c);
                            }
                        }
                    }
                }
            }
        }
    }
    Model {
        name: text.into(),
        parts: vec![Part {
            name: "main".into(),
            parent: None,
            joint: Vec3::ZERO,
            pivot: Vec3::new(w as f32 / 2., h as f32 / 2., depth as f32 / 2.),
            size: [w, h, depth],
            cells: grid,
            hidden: false,
        }],
    }
}
pub fn mesh(kit: &Kit, model: &Model, faces: Faces) -> Mesh {
    let cut = Cut { faces, ..Cut::ALL };
    voxel::meshes(model, &kit.library.palette, cut).remove(0)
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
            let left = LEAD - s.lead;
            let n = (left / BEAT).ceil();
            let age = (n * BEAT - left) as f32;
            (n <= 3.).then(|| (format!("{n}"), Style::Bright, 60., age))
        }
        Phase::Play if s.staged && s.now() < 0.7 * rate => {
            Some((t["go"].clone(), Style::Bright, 42., (s.now() / rate) as f32))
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
pub fn draw(
    s: Res<Session>,
    snapshot: Res<Snapshot>,
    letters: Res<Letters>,
    view: Res<View>,
    camera: Query<&Camera>,
    mut props: Props,
    mut shown: Local<Option<(Word, Entity, f32)>>,
) {
    let next = if s.paused || !s.pages.is_empty() {
        None
    } else {
        word(&s)
    };
    let key = next
        .as_ref()
        .map(|(text, style, size, _)| (text.clone(), *style, *size as u32));
    if shown.as_ref().map(|v| &v.0) != key.as_ref() {
        if let Some((_, e, _)) = shown.take() {
            props.despawn(e)
        }
        if let Some(key) = key {
            let model = build(&letters, &key.0, key.2 as f32, key.1);
            let mesh = mesh(&props.kit, &model, Faces::Front);
            let e = props.shape(mesh, Transform::from_scale(Vec3::splat(1e-3)), false);
            let wide = model.parts[0].size[0] as f32 / TILE;
            *shown = Some((key, e, wide));
        }
    }
    let (Some((_, e, wide)), Some((_, _, _, age))) = (&*shown, next) else {
        return;
    };
    let size = camera
        .get(view.camera)
        .ok()
        .and_then(|c| c.logical_target_size())
        .unwrap_or(Vec2::new(16., 9.));
    let frame = Frame::field(snapshot.size, size.x / size.y);
    let place = frame.place();
    let number = s.phase == Phase::Ready;
    // Drops in from the viewer, stops with a bounce, and leaves on time.
    let land = (age / 0.16).min(1.);
    let ring = ((age - 0.16).max(0.) * 24.).sin() * (-(age - 0.16).max(0.) * 9.).exp();
    let mut grow = 1. + 1.4 * (1. - land) * (1. - land) + 0.12 * ring;
    let end = if number { BEAT as f32 } else { 0.7 };
    if matches!(s.phase, Phase::Ready | Phase::Play) {
        grow *= ((end - age) / 0.1).clamp(0.001, 1.);
    } else {
        grow *= 1. + 0.015 * (age * 2.6).sin();
    }
    let fit = (frame.width * 0.62 / wide).min(1.25);
    let up = place.up()
        * if number || s.phase == Phase::Play {
            0.4
        } else {
            1.7
        };
    let mut at = Transform::from_translation(frame.target + place.back() * 7. + up);
    at.rotation = place.rotation * Quat::from_rotation_z(0.05 * ring);
    // Long words must not start wider than the screen.
    at.scale = Vec3::splat((fit * grow).min(frame.width * 0.94 / wide));
    props.put(*e, at);
}
