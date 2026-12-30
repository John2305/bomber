//! Camera, sun, models ready for use, and entities that live as long as the
//! game object they stand for.
use crate::{
    clip::{Clip, Clips, Pose},
    session::Session,
    settings::Quality,
    shade::{Cubes, Finish, Glow},
    theme::{Style, Theme},
    view::Snapshot,
    voxel::{self, Cut, Faces, Library, Model},
};
use bevy::{
    camera::{Hdr, RenderTarget, ScalingMode},
    core_pipeline::tonemapping::Tonemapping,
    ecs::system::SystemParam,
    light::{
        CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster,
        ShadowFilteringMethod,
    },
    post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter},
    prelude::*,
};
use std::{collections::HashMap, hash::Hash, sync::Arc};

/// Degrees between the ground and the line of sight during a round.
pub const PITCH: f32 = 55.;

#[derive(Resource, Default)]
pub struct Target(pub Option<Handle<Image>>);
#[derive(Resource)]
pub struct View {
    pub camera: Entity,
}

/// How a model is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub cut: Cut,
    pub shadow: bool,
}
impl Look {
    /// Moves and turns.
    pub const LIVE: Self = Self {
        cut: Cut::ALL,
        shadow: true,
    };
    /// Moves and turns, gives light or is too small for a shadow.
    pub const LIGHT: Self = Self {
        cut: Cut::ALL,
        shadow: false,
    };
    /// Stands on the ground for good.
    pub const STILL: Self = Self {
        cut: Cut {
            faces: Faces::Upright,
            grounded: true,
            sway: 0.,
        },
        shadow: true,
    };
    /// The ground itself.
    pub const FLOOR: Self = Self {
        cut: Cut {
            faces: Faces::Front,
            grounded: false,
            sway: 0.,
        },
        shadow: false,
    };
    /// Plants outside, moving in the wind.
    pub const WILD: Self = Self {
        cut: Cut {
            faces: Faces::Upright,
            grounded: true,
            sway: 1.,
        },
        shadow: true,
    };
}
type Key = (String, i32, Faces, bool, bool, Style, [u8; 3]);
fn key(kit: &Kit, name: &str, quarters: i32, cut: Cut) -> Key {
    let still = cut.faces != Faces::All;
    (
        name.into(),
        if still { quarters.rem_euclid(4) } else { 0 },
        cut.faces,
        cut.grounded,
        cut.sway > 0.,
        kit.style.for_model(name),
        if matches!(name, "mosaic_flower" | "break_mosaic_flower") {
            kit.enamel
        } else {
            [0; 3]
        },
    )
}

/// Beginnings of the names of all models that every map shares.
const COMMON: [&str; 17] = [
    "tide", "star", "bomb", "pod", "spark", "item", "halo", "landing", "fire", "pollen", "flame",
    "ember", "puff", "spore", "smoke", "dust", "wave",
];

#[derive(Resource)]
pub struct Kit {
    pub library: Library,
    pub style: Style,
    enamel: [u8; 3],
    /// Movements of things. Their parts are called main and nut.
    clips: Clips,
    meshes: HashMap<Key, Arc<Vec<Handle<Mesh>>>>,
    cubes: Handle<Cubes>,
}
impl Kit {
    pub fn load() -> Result<Self, String> {
        let root = voxel::assets();
        Ok(Self {
            library: Library::load(&root)?,
            style: Style::default(),
            enamel: voxel::rewards::enamel(""),
            clips: Clips::load(&root, "props.txt", &["main", "nut"])?,
            meshes: HashMap::new(),
            cubes: default(),
        })
    }
    pub fn clip(&self, name: &str) -> &Clip {
        self.clips.get(name)
    }
    fn make(&self, name: &str, quarters: i32, cut: Cut) -> Vec<Mesh> {
        let model = self.library.model(name);
        let build = match self.style.for_model(name) {
            Style::Smooth | Style::Letters => voxel::smooth_meshes,
            Style::Pixel => voxel::meshes,
        };
        let finish = self.library.palette.on_board(name, self.enamel);
        let palette = finish.as_ref().unwrap_or(&self.library.palette);
        if cut.faces == Faces::All {
            build(model, palette, cut)
        } else {
            build(&model.turned(quarters), palette, cut)
        }
    }
    /// Build everything a round on this map needs before it starts, on several
    /// threads.
    pub fn warm(&mut self, meshes: &mut Assets<Mesh>, theme: &Theme) {
        self.enamel = voxel::rewards::enamel(&theme.id);
        let pieces = theme.field.boxes.iter().chain(&theme.field.eggs);
        let pieces: Vec<_> = pieces.map(|b| format!("break_{b}")).collect();
        let common = self
            .library
            .models
            .keys()
            .filter(|n| COMMON.iter().any(|c| n.starts_with(c)));
        let mut jobs: Vec<(String, i32, Cut)> = common
            .chain(&pieces)
            .map(|n| (n.clone(), 0, Cut::ALL))
            .collect();
        for (name, look, turns) in theme.models() {
            jobs.extend((0..turns).map(|t| (name.to_owned(), t, look.cut)));
        }
        let mut needed = std::collections::HashSet::new();
        jobs.retain(|(n, t, cut)| {
            let k = key(self, n, *t, *cut);
            !self.meshes.contains_key(&k) && needed.insert(k)
        });
        if jobs.is_empty() {
            return;
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let kit = &*self;
        let done: Vec<_> = std::thread::scope(|s| {
            let count = std::thread::available_parallelism().map_or(2, |n| n.get().min(6));
            let hands: Vec<_> = (0..count)
                .map(|_| {
                    s.spawn(|| {
                        let mut out = vec![];
                        loop {
                            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some((name, t, cut)) = jobs.get(i) else {
                                return out;
                            };
                            out.push((key(kit, name, *t, *cut), kit.make(name, *t, *cut)));
                        }
                    })
                })
                .collect();
            hands
                .into_iter()
                .flat_map(|h| h.join().expect("Models could not be built"))
                .collect()
        });
        for (key, parts) in done {
            let parts = parts.into_iter().map(|m| meshes.add(m)).collect();
            self.meshes.insert(key, Arc::new(parts));
        }
    }
    fn meshes(
        &mut self,
        name: &str,
        quarters: i32,
        cut: Cut,
        meshes: &mut Assets<Mesh>,
    ) -> Arc<Vec<Handle<Mesh>>> {
        let key = key(self, name, quarters, cut);
        if let Some(m) = self.meshes.get(&key) {
            return m.clone();
        }
        let parts = self.make(name, quarters, cut);
        let parts = Arc::new(parts.into_iter().map(|m| meshes.add(m)).collect::<Vec<_>>());
        self.meshes.insert(key, parts.clone());
        parts
    }
}

/// A model made of moving parts.
#[derive(Clone)]
pub struct Rig {
    pub root: Entity,
    /// Below the root, for clips that move the whole model.
    body: Entity,
    parts: Vec<Entity>,
    pub model: Arc<Model>,
}

/// Spawns and moves models.
#[derive(SystemParam)]
pub struct Props<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub kit: ResMut<'w, Kit>,
    meshes: ResMut<'w, Assets<Mesh>>,
    places: Query<'w, 's, &'static mut Transform, Without<Camera3d>>,
    seen: Query<'w, 's, &'static mut Visibility>,
}
impl Props<'_, '_> {
    fn cube(&mut self, mesh: Handle<Mesh>, place: Transform, shadow: bool) -> Entity {
        let material = MeshMaterial3d(self.kit.cubes.clone());
        let mut e = self.commands.spawn((Mesh3d(mesh), material, place));
        if !shadow {
            e.insert(NotShadowCaster);
        }
        e.id()
    }
    /// One entity with a mesh made elsewhere.
    pub fn shape(&mut self, mesh: Mesh, place: Transform, shadow: bool) -> Entity {
        let mesh = self.meshes.add(mesh);
        self.cube(mesh, place, shadow)
    }
    /// A model that never changes its form, as one entity. Upright looks take
    /// quarter turns to the left into account.
    pub fn thing(&mut self, name: &str, quarters: i32, look: Look, place: Transform) -> Entity {
        self.piece(name, 0, quarters, look, place)
    }
    /// One part of a model by itself, around its pivot.
    pub fn piece(
        &mut self,
        name: &str,
        part: usize,
        quarters: i32,
        look: Look,
        place: Transform,
    ) -> Entity {
        let kit = &mut *self.kit;
        let mesh = kit.meshes(name, quarters, look.cut, &mut self.meshes)[part].clone();
        self.cube(mesh, place, look.shadow)
    }
    /// A model whose parts can be posed.
    pub fn rig(&mut self, name: &str, look: Look, place: Transform) -> Rig {
        let model = self.kit.library.model(name).clone();
        let kit = &mut *self.kit;
        let meshes = kit.meshes(name, 0, look.cut, &mut self.meshes);
        let base = (Transform::default(), Visibility::default());
        let body = self.commands.spawn(base.clone()).id();
        let root = self
            .commands
            .spawn((place, Visibility::default()))
            .add_child(body)
            .id();
        let mut parts: Vec<Entity> = vec![];
        for (p, mesh) in model.parts.iter().zip(meshes.iter()) {
            let at = Transform::from_translation(p.joint / voxel::TILE);
            let e = self.cube(mesh.clone(), at, look.shadow);
            self.commands.entity(e).insert(Visibility::default());
            let parent = p.parent.map_or(body, |i| parts[i]);
            self.commands.entity(parent).add_child(e);
            parts.push(e);
        }
        Rig {
            root,
            body,
            parts,
            model,
        }
    }
    /// An empty parent. Despawning it takes its children along.
    pub fn group(&mut self, children: &[Entity]) -> Entity {
        self.commands
            .spawn((Transform::default(), Visibility::default()))
            .add_children(children)
            .id()
    }
    pub fn put(&mut self, e: Entity, place: Transform) {
        if let Ok(mut old) = self.places.get_mut(e) {
            old.set_if_neq(place);
        } else {
            self.commands.entity(e).insert(place);
        }
    }
    pub fn show(&mut self, e: Entity, shown: bool) {
        let v = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Ok(mut old) = self.seen.get_mut(e) {
            old.set_if_neq(v);
        } else {
            self.commands.entity(e).insert(v);
        }
    }
    pub fn pose(&mut self, rig: &Rig, pose: &Pose) {
        self.put(rig.body, pose.root());
        for (i, &e) in rig.parts.iter().enumerate() {
            let place = pose.part(&rig.model, i);
            if let Some(place) = place {
                self.put(e, place)
            }
            if rig.model.parts[i].hidden {
                self.show(e, place.is_some_and(|p| p.scale.x > 0.01))
            }
        }
    }
    pub fn despawn(&mut self, e: Entity) {
        self.commands.entity(e).despawn()
    }
}

/// One group of entities per living game object, found again by its key. The
/// first entity is the root and takes the others along when it goes.
pub struct Roster<K, V>(HashMap<K, V>);
impl<K, V> Default for Roster<K, V> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}
/// Something with a root entity.
pub trait Rooted {
    fn root(&self) -> Entity;
}
impl Rooted for Entity {
    fn root(&self) -> Entity {
        *self
    }
}
impl Rooted for Rig {
    fn root(&self) -> Entity {
        self.root
    }
}
impl<K: Copy + Eq + Hash, V: Rooted> Roster<K, V> {
    pub fn sync(
        &mut self,
        props: &mut Props,
        keys: &[K],
        mut spawn: impl FnMut(&mut Props, K) -> V,
    ) {
        self.0.retain(|k, v| {
            let keep = keys.contains(k);
            if !keep {
                props.despawn(v.root())
            }
            keep
        });
        for &k in keys {
            self.0.entry(k).or_insert_with(|| spawn(props, k));
        }
    }
    pub fn has(&self, k: K) -> bool {
        self.0.contains_key(&k)
    }
    pub fn get(&self, k: K) -> &V {
        &self.0[&k]
    }
}

/// Where the camera looks from and how much it takes in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub pitch: f32,
    pub target: Vec3,
    /// Height and least width in tiles.
    pub height: f32,
    pub width: f32,
}
/// Room for the labels: beside the field on wide screens, above it otherwise.
pub fn beside(aspect: f32) -> bool {
    aspect > 1.66
}
impl Frame {
    /// The whole field with its border, and room for the labels.
    pub fn field(size: [i32; 2], aspect: f32) -> Self {
        let [w, h] = size.map(|v| v as f32);
        let slope = PITCH.to_radians().sin();
        // The border, and how far things rise above the ground.
        let deep = (h + 2.) * slope + 0.6;
        // Room for the time, or for all labels.
        let above = if beside(aspect) { 0.5 } else { 2.6 };
        Self {
            pitch: PITCH,
            target: Vec3::new(0., 0.25, 0.083 - above / 2. / slope),
            height: deep + if beside(aspect) { 0.72 } else { 0.72 + above },
            // Two border cells and two 68-dot panels with clear margins.
            // In the stacked layout, leave a gap for the clock at the top.
            width: if beside(aspect) {
                w + 8.25
            } else {
                (w + 2.6).max(17.)
            },
        }
    }
    pub fn place(&self) -> Transform {
        let a = self.pitch.to_radians();
        let back = Vec3::new(0., a.sin(), a.cos());
        Transform::from_translation(self.target + back * 30.).looking_to(-back, Vec3::Y)
    }
    pub fn lens(&self) -> Projection {
        Projection::Orthographic(OrthographicProjection {
            near: 4.,
            far: 56.,
            scaling_mode: ScalingMode::AutoMin {
                min_width: self.width,
                min_height: self.height,
            },
            ..OrthographicProjection::default_3d()
        })
    }
}

/// How the picture is shaken, faded and framed right now.
#[derive(Resource, Default)]
pub struct Lens {
    /// Strength of the shaking, falls off by itself.
    pub shake: f32,
    /// How gray, 0 to 1.
    pub gray: f32,
    /// How dark, 0 to 1.
    pub dark: f32,
    /// White flash, falls off by itself.
    pub flash: f32,
    /// Framing outside the field.
    pub stage: Option<Frame>,
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut kit: ResMut<Kit>,
    glow: Res<Glow>,
    target: Res<Target>,
    theme: Res<Theme>,
    s: Res<Session>,
) {
    kit.cubes = glow.material.clone();
    if s.phase != crate::session::Phase::Menu {
        kit.style = theme.style;
    }
    kit.warm(&mut meshes, &theme);
    let r = &s.world.rules;
    let frame = Frame::field([r.width, r.height], 16. / 9.);
    let mut cam = commands.spawn((
        Camera3d::default(),
        Hdr,
        Tonemapping::None,
        frame.lens(),
        frame.place(),
        Finish::default(),
        ShadowFilteringMethod::Gaussian,
    ));
    if let Some(image) = &target.0 {
        cam.insert(RenderTarget::Image(image.clone().into()));
    }
    let camera = cam.id();
    commands.insert_resource(View { camera });
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.012,
            shadow_normal_bias: 1.2,
            ..default()
        },
        Transform::default().looking_to(-theme.light.sun, Vec3::Y),
        // The eye is 30 tiles away from the middle of the ground.
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 18.,
            maximum_distance: 40.,
            ..default()
        }
        .build(),
    ));
}

// Keep the full output resolution. On dense displays use the final pass
// for coverage at edges, instead of keeping four HDR samples per pixel.
fn edge_step(q: Quality, cam: &Camera) -> Vec2 {
    if q == Quality::High
        && let Some(size) = cam.physical_target_size()
        && size.x >= 3200
        && size.y >= 1800
    {
        return Vec2::ONE / size.as_vec2();
    }
    Vec2::ZERO
}

/// Follow the chosen quality.
pub fn quality(
    s: Res<Session>,
    view: Res<View>,
    cameras: Query<&Camera>,
    mut commands: Commands,
    mut map: ResMut<DirectionalLightShadowMap>,
    mut last: Local<Option<(Quality, bool)>>,
) {
    let q = s.settings.quality;
    let dense = cameras
        .get(view.camera)
        .is_ok_and(|cam| edge_step(q, cam) != Vec2::ZERO);
    if last.replace((q, dense)) == Some((q, dense)) {
        return;
    }
    map.size = q.shadow();
    let mut cam = commands.entity(view.camera);
    cam.insert(match q {
        Quality::Low | Quality::Medium => (Msaa::Off, ShadowFilteringMethod::Hardware2x2),
        Quality::High if dense => (Msaa::Off, ShadowFilteringMethod::Gaussian),
        Quality::High => (Msaa::Sample4, ShadowFilteringMethod::Gaussian),
    });
    if q == Quality::Low {
        cam.remove::<Bloom>();
    } else {
        cam.insert(Bloom {
            intensity: 0.22,
            low_frequency_boost: 0.45,
            prefilter: BloomPrefilter {
                threshold: 1.05,
                threshold_softness: 0.2,
            },
            composite_mode: BloomCompositeMode::Additive,
            ..Bloom::NATURAL
        });
    }
}

/// Point the camera. Runs after everything that has a say in it.
pub fn film(
    s: Res<Session>,
    snapshot: Res<Snapshot>,
    view: Res<View>,
    time: Res<Time<Real>>,
    mut lens: ResMut<Lens>,
    mut camera: Query<(&Camera, &mut Transform, &mut Projection, &mut Finish)>,
) {
    let Ok((cam, mut place, mut projection, mut finish)) = camera.get_mut(view.camera) else {
        return;
    };
    let dt = time.delta_secs().min(0.1);
    let size = cam.logical_target_size().unwrap_or(Vec2::new(16., 9.));
    let mut frame = lens
        .stage
        .unwrap_or_else(|| Frame::field(snapshot.size, size.x / size.y));
    if lens.stage.is_none()
        && let Some((at, strength)) = s.close_up()
    {
        // HUD remains fixed. Keep even the opposite corner in view.
        let step = strength * 0.045;
        frame.width *= 1. - step;
        frame.height *= 1. - step;
        frame.target = frame.target.lerp(snapshot.ground(at, 0.5), step * 0.6);
    }
    let mut to = frame.place();
    if s.settings.shake && lens.shake > 0.002 && !s.paused {
        let t = time.elapsed_secs() * 31.;
        let by = Vec2::new(
            (t * 1.3).sin() + 0.5 * (t * 2.9).sin(),
            (t * 1.7 + 1.).sin(),
        );
        let by = by * lens.shake * 0.09;
        to.translation += to.right() * by.x + to.up() * by.y;
    }
    if !s.paused {
        lens.shake *= (-9. * dt).exp();
        lens.flash *= (-7. * dt).exp();
    }
    place.set_if_neq(to);
    let wanted = frame.lens();
    let same = match (&*projection, &wanted) {
        (Projection::Orthographic(a), Projection::Orthographic(b)) => {
            format!("{:?}", a.scaling_mode) == format!("{:?}", b.scaling_mode)
        }
        _ => false,
    };
    if !same {
        *projection = wanted;
    }
    finish.look = Vec4::new(lens.dark, lens.gray, 0.55, lens.flash);
    finish.edge = edge_step(s.settings.quality, cam).extend(0.).extend(0.);
}
