//! A drawing desk. Rebuild the UI only after input, a resize, or a change
//! of device or language. Both the controls and the grid share hit boxes.
use super::{
    Editor, Notice, TOOLS, Tool, badges,
    geometry::{self, Area, Grid, ROWS},
};
use crate::{
    scene::View,
    session::{Labels, Session},
    words::Letters,
};
use bevy::{
    prelude::*,
    text::{FontSize, LineBreak},
};
use bomber_core::{Dir, Point, access::Problem, paint};
mod controls;
mod field;

type Current = fn(&Session) -> Option<(&Editor, bool)>;
#[derive(Resource)]
struct Open(Current);

pub fn mount(app: &mut App, current: Current) {
    app.insert_resource(Open(current))
        .add_systems(Update, draw.in_set(crate::MapFeatures));
}

const GOLD: u32 = 0xffcf6a;
const PAPER: u32 = 0xffeaca;
const MINT: u32 = 0x8ce5ce;
const RED: u32 = 0xff725b;
const INK: u32 = 0x362538;
const DARK: u32 = 0x201a28;
const WOOD: u32 = 0x663d39;
const COPPER: u32 = 0xb47750;
const SOIL: u32 = 0x432a32;

fn directional(tool: Tool) -> bool {
    matches!(
        tool,
        Tool::Groove | Tool::Screen | Tool::Curtain | Tool::Line | Tool::Shutter | Tool::Breeze
    )
}

fn rgb(v: u32) -> Color {
    Color::srgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
fn label<'a>(labels: &'a Labels, key: &str, spare: &'a str) -> &'a str {
    labels
        .get(key)
        .map(String::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(spare)
}
fn part<'a>(labels: &'a Labels, key: &str, index: usize, spare: &'a str) -> &'a str {
    label(labels, key, "")
        .split('|')
        .nth(index)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(spare)
}

#[derive(Default)]
struct Cache {
    current: Option<(u64, bool, UVec2, String)>,
    root: Option<Entity>,
    icons: Vec<Handle<Image>>,
}
#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    s: Res<Session>,
    open: Res<Open>,
    cameras: Query<&Camera>,
    view: Res<View>,
    letters: Res<Letters>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Local<Cache>,
) {
    let Some((edit, pad)) = (open.0)(&s) else {
        if let Some(root) = cache.root.take() {
            commands.entity(root).despawn();
            cache.current = None;
        }
        return;
    };
    let Some(size) = cameras
        .get(view.camera)
        .ok()
        .and_then(Camera::physical_target_size)
    else {
        return;
    };
    let Some((scale, [x, y])) = geometry::fit(size.as_vec2().to_array()) else {
        return;
    };
    let key = (
        edit.revision,
        pad,
        size,
        label(&s.language, "editor", "").to_owned(),
    );
    if cache.current.as_ref() == Some(&key) {
        return;
    }
    if let Some(root) = cache.root.take() {
        commands.entity(root).despawn();
    }
    if cache.icons.is_empty() {
        cache.icons = (0..TOOLS.len())
            .map(super::tool_badge)
            .chain((badges::REWARD..=badges::FAR_START).map(badges::image))
            .map(|image| images.add(image))
            .collect();
    }
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100.),
                height: percent(100.),
                ..default()
            },
            BackgroundColor(rgb(DARK)),
            UiTargetCamera(view.camera),
            GlobalZIndex(90),
        ))
        .id();
    cache.current = Some(key);
    cache.root = Some(root);
    let mut page = Canvas {
        root,
        commands: &mut commands,
        k: 100. * scale / size.y as f32,
        dx: x / scale,
        dy: y / scale,
        letters: &letters,
        icons: &cache.icons,
    };
    page.desk();
    page.board(edit);
    page.controls(edit, pad, &s.language);
    if edit.picker.is_some() {
        page.list(edit, pad, &s.language);
    }
}

struct Canvas<'a, 'w, 's> {
    root: Entity,
    commands: &'a mut Commands<'w, 's>,
    k: f32,
    dx: f32,
    dy: f32,
    letters: &'a Letters,
    icons: &'a [Handle<Image>],
}
impl Canvas<'_, '_, '_> {
    fn node(&self, a: Area, round: f32) -> Node {
        Node {
            position_type: PositionType::Absolute,
            left: vh((a.0 + self.dx) * self.k),
            top: vh((a.1 + self.dy) * self.k),
            width: vh(a.2 * self.k),
            height: vh(a.3 * self.k),
            border_radius: BorderRadius::all(vh(round * self.k)),
            ..default()
        }
    }
    fn child(&mut self, bundle: impl Bundle) -> Entity {
        let e = self.commands.spawn(bundle).id();
        self.commands.entity(self.root).add_child(e);
        e
    }
    fn block(&mut self, a: Area, r: f32, ink: u32) {
        self.child((self.node(a, r), BackgroundColor(rgb(ink))));
    }
    fn border(&mut self, a: Area, r: f32, w: f32, ink: u32) {
        let mut n = self.node(a, r);
        n.border = UiRect::all(vh(w * self.k));
        self.child((n, BorderColor::all(rgb(ink))));
    }
    fn chip(&mut self, a: Area, r: f32, face: u32, side: u32) {
        self.block(a.shift(0., 4.), r, side);
        self.block(a, r, face);
        self.block(
            Area(a.0 + r * 0.55, a.1 + 1.5, a.2 - r * 1.1, 1.6),
            1.,
            blend(face, 0xffffff, 0.33),
        );
    }
    fn icon(&mut self, i: usize, area: Area, turn: u8) {
        let image = ImageNode::new(self.icons[i].clone());
        let pose = UiTransform {
            rotation: Rot2::radians(std::f32::consts::FRAC_PI_2 * turn as f32),
            ..default()
        };
        self.child((self.node(area, 0.), image, pose));
    }
    fn text(&mut self, a: Area, text: &str, size: f32, ink: u32) {
        let size = self.letters.fit(text, size, a.2 - 4.);
        let mut n = self.node(a, 0.);
        n.align_items = AlignItems::Center;
        n.justify_content = JustifyContent::Center;
        let line = self.child(n);
        let e = self
            .commands
            .spawn((
                Text::new(text.to_owned()),
                TextFont {
                    font: self.letters.font.clone().into(),
                    font_size: FontSize::Vh(size * self.k),
                    weight: self.letters.weight,
                    ..default()
                },
                TextColor(rgb(ink)),
                TextLayout::new(Justify::Center, LineBreak::NoWrap),
            ))
            .id();
        self.commands.entity(line).add_child(e);
    }
    fn desk(&mut self) {
        self.block(Area(0., 0., 1600., 900.), 0., SOIL);
        for i in 0..16 {
            self.block(
                Area(1. + i as f32 * 100., 0., 98., 900.),
                0.,
                [0x503035, 0x553336, 0x4b2e34][i % 3],
            );
        }
        self.block(Area(19., 17., 1562., 865.), 25., DARK);
        self.border(Area(24., 22., 1552., 855.), 21., 2., COPPER);
        self.chip(Area(37., 36., 1526., 61.), 13., WOOD, SOIL);
        for x in [58., 1542.] {
            self.block(Area(x - 6., 60., 12., 12.), 6., COPPER);
            self.block(Area(x - 4., 61., 7., 6.), 4., GOLD);
        }
        for x in [37., 1298.] {
            self.chip(Area(x, 116., 265., 612.), 20., 0x56373b, SOIL);
            self.border(Area(x + 5., 121., 255., 602.), 16., 1.8, COPPER);
        }
        self.block(Area(37., 750., 1526., 61.), 12., 0x382c3e);
    }
}
fn blend(a: u32, b: u32, f: f32) -> u32 {
    let channel = |x: u32, s: u32| ((x >> s) & 255) as f32;
    [0, 8, 16]
        .into_iter()
        .map(|s| ((channel(a, s) * (1. - f) + channel(b, s) * f).round() as u32) << s)
        .sum()
}
