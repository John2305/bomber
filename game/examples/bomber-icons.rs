//! Takes the small pictures of the interface from the models themselves.
//!
//! `bomber-icons [FOLDER] [--gpu]` writes them to `assets/ui`. Run it again
//! after a model has changed. No window, and the processor draws unless the
//! graphics card is asked for.
use bevy::{
    app::ScheduleRunnerPlugin,
    prelude::*,
    render::{
        RenderPlugin,
        render_resource::{PollType, TextureFormat, TextureUsages},
        renderer::{RenderAdapterInfo, RenderDevice},
        settings::{Backends, WgpuSettings},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    time::TimeUpdateStrategy,
    window::ExitCondition,
    winit::WinitPlugin,
};
use bomber_game::{
    actors::{Moves, stand},
    scene::{self, Frame, Kit, Lens, Look, Props, Rig, Target},
    session::Session,
    shade::{self, ShadePlugin},
    theme::{self, Theme},
};
use std::time::Duration;

/// Name, middle of the picture, its height in tiles, and how far from above.
const SHOTS: [(&str, [f32; 3], f32, f32); 9] = [
    ("face_tide", [0., 1.0, 0.], 1.12, 8.),
    ("face_star", [0., 1.08, 0.], 1.2, 8.),
    ("item_bomb", [0.05, 0.58, 0.], 1.12, 35.),
    ("item_fire", [0., 0.58, 0.], 1.05, 35.),
    ("item_speed", [0., 0.58, 0.], 1.05, 35.),
    ("pod", [0., 0.42, 0.], 1.1, 35.),
    ("bomb", [0., 0.42, 0.], 1.1, 35.),
    ("kick", [0.4, 0.68, 0.], 2.3, 25.),
    ("throw", [0.1, 0.95, 0.], 2.3, 25.),
];

#[derive(Resource, Default)]
struct Work {
    index: usize,
    frame: u32,
    saved: usize,
    shown: Vec<Entity>,
}

fn gallery() -> bool {
    std::env::args().any(|s| s == "--gallery")
}

fn contact_sheet(props: &mut Props, lens: &mut Lens) {
    let mut names: Vec<_> = props.kit.library.models.keys().cloned().collect();
    names.sort();
    let width = (names.len() as f32).sqrt().ceil();
    let pitch = 46f32.to_radians();
    lens.stage = Some(Frame {
        pitch: pitch.to_degrees(),
        target: Vec3::ZERO,
        height: width,
        width,
    });
    for (i, name) in names.iter().enumerate() {
        let m = props.kit.library.model(name);
        let mut low = Vec3::MAX;
        let mut high = Vec3::MIN;
        for (k, p) in m.parts.iter().enumerate() {
            let base = m.rest(k) - p.pivot;
            low = low.min(base);
            high = high.max(base + IVec3::from(p.size).as_vec3());
        }
        let size = high - low;
        let scale = 0.88 / size.x.max(size.y * pitch.cos() + size.z * pitch.sin());
        let x = i as f32 % width + 0.5 - width * 0.5;
        let z = (i as f32 / width).floor() + 0.5 - width * 0.5;
        let at = Vec3::new(x, 0., z / pitch.sin()) - (low + high) * 0.5 * scale;
        let place = Transform::from_translation(at)
            .with_scale(Vec3::splat(scale * bomber_game::voxel::TILE));
        if name.starts_with("ground_") || name.starts_with("wild_") {
            props.thing(name, 0, Look::FLOOR, place);
        } else {
            props.rig(name, Look::LIVE, place);
        }
    }
}

fn pose(mut props: Props, moves: Res<Moves>, mut work: ResMut<Work>, mut lens: ResMut<Lens>) {
    if gallery() {
        if work.frame == 1 {
            contact_sheet(&mut props, &mut lens);
        }
        return;
    }
    let Some(&(name, at, height, pitch)) = SHOTS.get(work.index) else {
        return;
    };
    lens.stage = Some(Frame {
        pitch,
        target: Vec3::from(at),
        height,
        width: height,
    });
    if work.frame != 1 {
        return;
    }
    for e in std::mem::take(&mut work.shown) {
        props.despawn(e)
    }
    let mut show = |props: &mut Props, model: &str, place: Transform| {
        let rig = props.rig(model, Look::LIVE, place);
        work.shown.push(rig.root);
        rig
    };
    let mut act: Option<(Rig, usize, &str, f32)> = None;
    match name {
        "face_tide" => {
            let rig = show(&mut props, "tide", stand(Vec3::ZERO, 12., 0.));
            act = Some((rig, 0, "idle", 0.));
        }
        "face_star" => {
            let rig = show(&mut props, "star", stand(Vec3::ZERO, -12., 0.));
            act = Some((rig, 1, "idle", 0.));
        }
        "kick" => {
            let turn = Quat::from_rotation_z(-0.6);
            let place = Transform::from_xyz(1., 0.12, 0.).with_rotation(turn);
            show(&mut props, "bomb_1", place);
            let rig = show(&mut props, "tide", stand(Vec3::ZERO, 72., 0.));
            act = Some((rig, 0, "kick", 5.));
        }
        "throw" => {
            show(&mut props, "bomb_1", Transform::from_xyz(0.62, 1.35, 0.));
            let rig = show(&mut props, "star", stand(Vec3::X * -0.3, 60., 0.));
            act = Some((rig, 1, "throw", 3.));
        }
        _ => {
            let model = match name {
                "pod" => "pod_1",
                "bomb" => "bomb_1",
                item => item,
            };
            let rig = show(&mut props, model, Transform::default());
            if name.starts_with("item") {
                let pose = props.kit.clip("item").sample(30.);
                props.pose(&rig, &pose);
            }
        }
    }
    if let Some((rig, role, clip, tick)) = act {
        let clips = &moves.0[role];
        let mut pose = clips.get("idle").sample(0.);
        pose.cover(&clips.get(clip).sample(tick));
        props.pose(&rig, &pose);
    }
}
fn capture(
    mut commands: Commands,
    target: Res<Target>,
    mut work: ResMut<Work>,
    adapter: Res<RenderAdapterInfo>,
    device: Res<RenderDevice>,
    mut exit: MessageWriter<AppExit>,
) {
    let kind = format!("{:?}", adapter.device_type);
    assert_eq!(kind != "Cpu", on_card(), "Drawing on {}", adapter.name);
    work.frame += 1;
    if work.frame == 6 && work.index < SHOTS.len() {
        let name = if gallery() {
            "gallery"
        } else {
            SHOTS[work.index].0
        };
        commands
            .spawn(Screenshot::image(target.0.clone().unwrap()))
            .observe(move |e: On<ScreenshotCaptured>, mut work: ResMut<Work>| {
                let mut image = e.image.clone().try_into_dynamic().unwrap().into_rgba8();
                // Edges are mixed with nothing: take that out of the color.
                for p in image.pixels_mut() {
                    let a = p.0[3] as f32 / 255.;
                    for v in &mut p.0[..3] {
                        *v = (*v as f32 / a.max(0.05).powf(0.4545)).min(255.) as u8;
                    }
                }
                let folder = std::env::args()
                    .skip(1)
                    .find(|a| !a.starts_with("--"))
                    .unwrap_or("assets/ui".into());
                std::fs::create_dir_all(&folder).unwrap();
                image.save(format!("{folder}/{name}.png")).unwrap();
                work.saved += 1;
                work.index += 1;
                work.frame = 0;
            });
    }
    device
        .poll(PollType::wait_indefinitely())
        .expect("Software readback");
    if work.saved == if gallery() { 1 } else { SHOTS.len() } {
        exit.write(AppExit::Success);
    }
}

/// The processor draws unless the graphics card is asked for.
fn on_card() -> bool {
    std::env::args().any(|a| a == "--gpu")
}

fn valid(args: impl Iterator<Item = String>) -> bool {
    let mut folder = false;
    for arg in args {
        match arg.as_str() {
            "--gpu" | "--gallery" => (),
            s if s.starts_with('-') || s.is_empty() || folder => return false,
            _ => folder = true,
        }
    }
    true
}

#[test]
fn reject_bad_options_before_initializing_or_writing() {
    let ok = |a: &[&str]| valid(a.iter().map(|s| s.to_string()));
    assert!(ok(&[]) && ok(&["icons", "--gpu", "--gallery"]));
    assert!(!ok(&["--dry-run"]));
    assert!(!ok(&["icons", "--gup"]));
    assert!(!ok(&["a", "b"]));
}

fn main() {
    if !valid(std::env::args().skip(1)) {
        eprintln!("Usage: bomber-icons [FOLDER] [--gpu] [--gallery]");
        std::process::exit(2)
    }
    let settings = WgpuSettings {
        backends: Some(Backends::DX12),
        force_fallback_adapter: !on_card(),
        ..default()
    };
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<bevy::audio::AudioPlugin>()
            .set(RenderPlugin {
                render_creation: settings.into(),
                synchronous_pipeline_compilation: true,
                ..default()
            }),
    )
    .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO));
    let size = if gallery() { 3840 } else { 192 };
    let mut image = Image::new_target_texture(size, size, TextureFormat::Bgra8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let mut session = Session::new(None);
    session.settings = default();
    let kit = Kit::load().unwrap();
    let moves = Moves::load(&kit).unwrap();
    app.add_plugins(ShadePlugin)
        .insert_resource(ClearColor(Color::NONE))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            16,
        )))
        .insert_resource(Target(Some(handle)))
        .insert_resource(session.snapshot())
        .insert_resource(session)
        .insert_resource(kit)
        .insert_resource(moves)
        .insert_resource(Theme::load("jungle").unwrap())
        .init_resource::<Lens>()
        .init_resource::<Work>()
        .add_systems(Startup, scene::setup)
        .add_systems(
            Update,
            (
                scene::quality,
                theme::follow,
                // An empty ground, whatever the map has behind it.
                |mut back: ResMut<ClearColor>| back.0 = Color::NONE,
                pose,
                scene::film,
                shade::paint,
            )
                .chain(),
        )
        .add_systems(Last, capture)
        .run();
}
