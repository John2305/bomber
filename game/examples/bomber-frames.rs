//! Pictures and films of the game without a window, on the processor or, with
//! `--gpu`, on the graphics card.
//!
//! `bomber-frames SCENE [--at SECONDS] [--frames N] [--rate 30] [--size 1280x720] [--out FOLDER]
//! [--every N] [--gpu]`
//!
//! `--every` keeps only each Nth picture. The names of the scenes stand in
//! `scene` below, `replay --file REPLAY` shows a saved round.
//!
//! The real game runs on a clock of its own and with prepared key presses, so
//! that every picture is the one a player would see at that moment.
use bevy::{
    app::ScheduleRunnerPlugin,
    input::{ButtonState, keyboard::KeyboardInput},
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
use bomber_core::Rules;
use bomber_game::{DisplayPlugin, Target, menu::Page, menu::Row, session::Session};
use std::{path::PathBuf, time::Duration};

/// Pictures before the clock starts, while fonts and models arrive.
const WARM: u32 = 6;

/// Keys with the time they go down and come up.
type Script = Vec<(f64, KeyCode, f64)>;

#[derive(Resource)]
struct Film {
    script: Vec<(f64, KeyCode, bool)>,
    from: f64,
    frames: u32,
    rate: f64,
    every: u32,
    folder: PathBuf,
    name: String,
    /// Frames shown, and pictures ordered and saved so far.
    shown: u32,
    passed: u32,
    ordered: u32,
    saved: u32,
    clock: f64,
}

fn rules(change: impl FnOnce(&mut Rules)) -> Rules {
    let mut r = Rules::default();
    change(&mut r);
    r
}
/// A match between two people, starting with the countdown.
fn board(r: Rules, seed: u64) -> Session {
    let text = std::fs::read_to_string("config/zh.toml").expect("Run it from an installation");
    let mut s = Session::with(r, toml::from_str(&text).unwrap(), vec![], seed - 1);
    s.staged = true;
    s.pages = vec![(Page::Title, 0), (Page::Setup, 0)];
    s.point(Row::Begin);
    s.key(KeyCode::Enter, true, false);
    s.key(KeyCode::Enter, false, false);
    s
}
/// Seconds until the round starts, a little more than the countdown.
const GO: f64 = 2.6;

fn scene(name: &str, option: &str) -> (Session, Script, f64) {
    use KeyCode::*;
    let menu = |keys: &[KeyCode]| {
        let mut s = Session::new(None);
        s.settings = default();
        for &k in keys {
            s.key(k, true, false);
            s.key(k, false, false);
        }
        s
    };
    let open = |r: &mut Rules| r.boxes = 0;
    // Down the left column, then to the right.
    match name {
        "title" => (menu(&[]), vec![], 1.5),
        "setup" => (menu(&[Enter]), vec![], 1.5),
        "options" => (menu(&[ArrowDown, Enter]), vec![], 1.5),
        "help" => (menu(&[ArrowDown, ArrowDown, Enter]), vec![], 1.5),
        "count" => (board(rules(|_| ()), 5), vec![], 1.1),
        "opening" => (board(rules(|_| ()), 5), vec![], GO + 0.2),
        "replay" => (Session::new(Some(option.as_ref())), vec![], GO),
        // All four directions around a pillar, both characters.
        "walk" => {
            let lap = |t: f64, k: [KeyCode; 4]| {
                (0..4).map(move |i| (t + i as f64 * 0.5, k[i], t + i as f64 * 0.5 + 0.5))
            };
            let script = lap(GO, [KeyD, KeyS, KeyA, KeyW])
                .chain(lap(GO, [ArrowLeft, ArrowUp, ArrowRight, ArrowDown]))
                .collect();
            (board(rules(open), 5), script, GO)
        }
        // Push the pillar from above and throw.
        "throw" => {
            let script = vec![
                (GO, KeyD, GO + 0.25),
                (GO + 0.25, KeyS, GO + 1.),
                (GO + 0.7, Space, GO + 0.75),
                (GO + 1., KeyD, GO + 1.6),
                (GO, ArrowLeft, GO + 0.25),
                (GO + 0.25, ArrowUp, GO + 1.4),
                (GO + 0.6, Enter, GO + 0.65),
            ];
            (board(rules(open), 5), script, GO + 0.6)
        }
        "kick" => {
            let script = vec![
                (GO, KeyD, GO + 0.5),
                (GO + 0.52, Space, GO + 0.56),
                (GO + 0.52, KeyA, GO + 0.77),
                (GO + 0.8, KeyD, GO + 1.6),
            ];
            let r = rules(|r| {
                r.boxes = 0;
                r.quick = 0;
            });
            (board(r, 5), script, GO + 0.6)
        }
        // Boxes and pickups: blast, quick blast, then run.
        "blast" | "quick" | "die" | "fall" => {
            let quick = name == "quick";
            let r = rules(|r| {
                if !quick {
                    r.quick = 0;
                }
                r.fire = 4;
            });
            let away = GO + 0.06;
            let mut script = vec![(GO, Space, GO + 0.04), (GO, Enter, GO + 0.04)];
            if name != "die" {
                script.extend([(away, KeyD, away + 0.26), (away + 0.26, KeyS, away + 0.9)]);
            }
            if name != "fall" {
                script.extend([
                    (away, ArrowLeft, away + 0.26),
                    (away + 0.26, ArrowUp, away + 0.9),
                ]);
            }
            (board(r, 5), script, GO + if quick { 0.9 } else { 2.35 })
        }
        // Four charges set each other off.
        "chain" => {
            let r = rules(|r| {
                r.boxes = 0;
                r.quick = 0;
                r.capacity = 5;
                r.fire = 3;
            });
            let mut script = vec![(GO, KeyD, GO + 2.2), (GO + 2.2, KeyS, GO + 3.)];
            for i in 0..4 {
                let t = GO + 0.05 + i as f64 * 0.5;
                script.push((t, Space, t + 0.04));
            }
            (board(r, 5), script, GO + 2.4)
        }
        "thorns" => {
            let r = rules(|r| {
                r.shrink = true;
                r.minutes = 1;
            });
            (board(r, 5), vec![], GO + 4.)
        }
        "pause" => (
            board(rules(|_| ()), 5),
            vec![(GO + 0.3, Escape, GO + 0.4)],
            GO + 1.,
        ),
        // The left player falls to an own charge, again and again.
        "won" | "result" => {
            let r = rules(|r| {
                r.quick = 0;
                r.wins = if name == "won" { 3 } else { 1 };
            });
            let script = vec![(GO, Space, GO + 0.1)];
            (
                board(r, 5),
                script,
                GO + if name == "won" { 4. } else { 8. },
            )
        }
        _ => panic!("Unknown scene {name}"),
    }
}

fn press(
    mut film: ResMut<Film>,
    mut step: ResMut<TimeUpdateStrategy>,
    mut keys: MessageWriter<KeyboardInput>,
    mut cameras: Query<&mut Camera>,
) {
    if film.shown < WARM {
        return;
    }
    // Nothing is drawn on the way to the first picture.
    let near = film.clock + 3. / film.rate >= film.from;
    for mut camera in &mut cameras {
        if camera.is_active != near {
            camera.is_active = near;
        }
    }
    // The time of the picture that is about to be made.
    let dt = 1. / film.rate;
    *step = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(dt));
    film.clock += dt;
    let now = film.clock;
    let due: Vec<_> = film.script.iter().filter(|k| k.0 <= now).copied().collect();
    film.script.retain(|k| k.0 > now);
    for (_, key_code, down) in due {
        keys.write(KeyboardInput {
            key_code,
            logical_key: bevy::input::keyboard::Key::Dead(None),
            state: if down {
                ButtonState::Pressed
            } else {
                ButtonState::Released
            },
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }
}
fn capture(
    mut commands: Commands,
    target: Res<Target>,
    mut film: ResMut<Film>,
    adapter: Res<RenderAdapterInfo>,
    device: Res<RenderDevice>,
    mut exit: MessageWriter<AppExit>,
) {
    if film.shown == 0 {
        let kind = format!("{:?}", adapter.device_type);
        assert_eq!(kind != "Cpu", on_card(), "Drawing on {}", adapter.name);
    }
    film.shown += 1;
    let running = film.shown > WARM && film.clock >= film.from;
    if running {
        film.passed += 1;
    }
    if running && (film.passed - 1) % film.every == 0 && film.ordered < film.frames {
        let index = film.ordered;
        film.ordered += 1;
        commands
            .spawn(Screenshot::image(target.0.clone().unwrap()))
            .observe(move |e: On<ScreenshotCaptured>, mut film: ResMut<Film>| {
                let image = e.image.clone().try_into_dynamic().unwrap().into_rgb8();
                let name = if film.frames == 1 {
                    format!("{}.png", film.name)
                } else {
                    format!("{}-{index:04}.png", film.name)
                };
                image.save(film.folder.join(name)).unwrap();
                film.saved += 1;
            });
    }
    if film.ordered > 0 {
        device
            .poll(PollType::wait_indefinitely())
            .expect("Software readback");
    }
    if film.saved == film.frames {
        exit.write(AppExit::Success);
    }
    assert!(film.shown < 40_000, "Capture timed out");
}

/// The processor draws unless the graphics card is asked for.
fn on_card() -> bool {
    std::env::args().any(|a| a == "--gpu")
}

fn main() {
    assert!(std::env::var_os("WGPU_ADAPTER_NAME").is_none());
    let args: Vec<String> = std::env::args().skip(1).collect();
    let option = |name: &str| args.windows(2).find(|a| a[0] == name).map(|a| a[1].clone());
    let name = args.first().expect("Name a scene").clone();
    let (session, script, from) = scene(&name, &option("--file").unwrap_or_default());
    let number = |name: &str| option(name).map(|v| v.parse::<f64>().expect("A number"));
    let size = option("--size").unwrap_or("1280x720".into());
    let (w, h) = size.split_once('x').expect("Size as 1280x720");
    let folder = PathBuf::from(option("--out").unwrap_or("dist/frames".into()));
    std::fs::create_dir_all(&folder).unwrap();
    let film = Film {
        script: script
            .into_iter()
            .flat_map(|(a, k, b)| [(a, k, true), (b, k, false)])
            .collect(),
        from: number("--at").unwrap_or(from),
        frames: number("--frames").unwrap_or(1.) as u32,
        rate: number("--rate").unwrap_or(30.),
        every: number("--every").unwrap_or(1.).max(1.) as u32,
        folder,
        name: option("--name").unwrap_or(name),
        shown: 0,
        passed: 0,
        ordered: 0,
        saved: 0,
        clock: 0.,
    };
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
    let mut image = Image::new_target_texture(
        w.parse().unwrap(),
        h.parse().unwrap(),
        TextureFormat::Bgra8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    app.insert_resource(Target(Some(handle)))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .insert_resource(session)
        .insert_resource(film)
        .add_plugins(DisplayPlugin)
        .add_systems(PreUpdate, press)
        .add_systems(Last, capture)
        .run();
}
