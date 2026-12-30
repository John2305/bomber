//! Pictures and films of the game without a window, on the processor or, with
//! `--gpu`, on the graphics card.
//!
//! `bomber-frames SCENE [--at SECONDS] [--frames N] [--rate 30] [--size 1280x720] [--out FOLDER]
//! [--every N] [--gpu]`
//!
//! `--every` keeps only each Nth picture. The names of the scenes stand in
//! `scene` below, `replay --file REPLAY` shows a saved round.
//!
//! The real game runs on a clock of its own and with prepared inputs, so
//! that every picture is the one a player would see at that moment.
//! `visit --file inputs.txt` accepts keyboard and virtual gamepad controls.
use bevy::{
    app::ScheduleRunnerPlugin,
    input::{ButtonState, keyboard::KeyboardInput},
    prelude::*,
    render::{
        Render, RenderApp, RenderPlugin, RenderSystems,
        render_resource::{PollType, TextureFormat, TextureUsages},
        renderer::{RenderAdapterInfo, RenderDevice, RenderQueue},
        settings::{Backends, WgpuSettings},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    time::TimeUpdateStrategy,
    window::ExitCondition,
    winit::WinitPlugin,
};
use bomber_core::Rules;
use bomber_game::sound::Print;
#[path = "fixture/delivery.rs"]
mod delivery;
#[path = "fixture/duel.rs"]
mod duel;
#[path = "fixture/fieldwork.rs"]
mod fieldwork;
#[path = "fixture/handling.rs"]
mod handling;
#[path = "fixture/raw.rs"]
mod raw;
#[path = "fixture/stress.rs"]
mod stress;
#[path = "fixture/visit.rs"]
mod visit;
use bomber_game::{DisplayPlugin, Target, menu::Page, menu::Row, session::Session};
use std::{path::PathBuf, time::Duration};

/// Pictures before the clock starts, while fonts and models arrive.
const WARM: u32 = 18;

/// Keys with the time they go down and come up.
type Script = Vec<(f64, KeyCode, f64)>;

#[derive(Resource)]
struct Film {
    visit: Option<visit::Steps>,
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
    start: std::time::Instant,
    previous: Option<std::time::Instant>,
    bench: usize,
    trials: usize,
    wave: Option<PathBuf>,
    times: Vec<f64>,
    raw: Option<raw::Raw>,
    finish: bool,
    result: u32,
}

fn rules(change: impl FnOnce(&mut Rules)) -> Rules {
    let mut r = Rules::default();
    change(&mut r);
    r
}
/// Apply the selected board before a driver sees its first round message.
fn choose_board(s: &mut Session) {
    let args: Vec<_> = std::env::args().collect();
    if let Some(pair) = args.windows(2).find(|p| p[0] == "--map") {
        match pair[1].as_str() {
            // The original fixture can override box counts and pickups.
            "jungle" | "jungle_pixel" => s.map.clone_from(&pair[1]),
            id => s
                .select_map(id, args.iter().any(|a| a == "--wide"))
                .expect("Installed map"),
        }
    }
}
/// A match between two people, starting with the countdown.
fn board(r: Rules, seed: u64) -> Session {
    let text = std::fs::read_to_string("config/zh.toml").expect("Run it from an installation");
    let mut s = Session::with(r, toml::from_str(&text).unwrap(), vec![], seed - 1);
    choose_board(&mut s);
    s.staged = true;
    s.pages = vec![(Page::Title, 0), (Page::Setup, 0)];
    s.point(Row::Begin);
    s.key(KeyCode::Enter, true, false);
    s.key(KeyCode::Enter, false, false);
    s
}
/// Seconds until the round starts, a little more than the countdown.
const GO: f64 = 2.6;

fn scene(name: &str, option: &str, seed: u64) -> (Session, Script, f64) {
    use KeyCode::*;
    let menu = |keys: &[KeyCode]| {
        let mut s = Session::for_recording();
        choose_board(&mut s);
        for &k in keys {
            s.key(k, true, false);
            s.key(k, false, false);
        }
        s
    };
    let open = |r: &mut Rules| r.boxes = 0;
    // Down the left column, then to the right.
    match name {
        "visit" => {
            let installed = std::env::args().any(|arg| arg == "--installed");
            (
                if installed {
                    Session::new(None)
                } else {
                    Session::for_recording()
                },
                vec![],
                0.,
            )
        }
        "title" => (menu(&[]), vec![], 1.5),
        "setup" => (menu(&[Enter]), vec![], 1.5),
        "maps" => {
            let mut s = menu(&[Enter, ArrowUp, Enter]);
            let mut script = vec![];
            let mut time = 0.85;
            for _ in 0..s.map_cards().count() {
                script.push((time, ArrowRight, time + 0.06));
                time += 1.17;
            }
            for key in [ArrowLeft, Enter] {
                script.push((time, key, time + 0.06));
                time += 0.72;
            }
            s.cues.clear();
            (s, script, 0.)
        }
        "bindings" => {
            let mut s = menu(&[ArrowDown, Enter]);
            s.point(Row::Bindings);
            s.open(Page::Bindings);
            (s, vec![], 1.5)
        }
        "customize" => {
            let mut s = menu(&[ArrowDown, Enter]);
            s.point(Row::Language);
            s.cues.clear();
            let events = [
                (0.9, ArrowRight),
                (2.1, ArrowRight),
                (3.3, ArrowRight),
                (4.2, ArrowDown),
                (4.7, Enter),
                (5.7, Enter),
                (6.2, KeyP),
                (7.35, KeyI),
                (7.9, ArrowRight),
                (8.35, Enter),
                (8.95, KeyI),
                (9.75, ArrowUp),
                (10.1, Enter),
                (10.55, KeyE),
                (11.4, Escape),
                (11.75, Escape),
                (12.1, ArrowDown),
                (12.5, Enter),
            ];
            (
                s,
                events.into_iter().map(|(t, k)| (t, k, t + 0.05)).collect(),
                0.,
            )
        }
        "paused" => (board(rules(|_| ()), 5), vec![(3.0, Escape, 3.05)], 3.8),
        "options" => (menu(&[ArrowDown, Enter]), vec![], 1.5),
        "help" => (menu(&[ArrowDown, ArrowDown, Enter]), vec![], 1.5),
        "count" => (board(rules(|_| ()), 5), vec![], 1.1),
        "opening" => (board(rules(|_| ()), 5), vec![], GO + 0.2),
        "replay" => (Session::new(Some(option.as_ref())), vec![], GO),
        // Both players use the two nearest cushions. Only key events are
        // scripted. The referee decides the path and emits each bend.
        "bank" => {
            let mut s = board(Rules::default(), 73);
            assert_eq!(s.world.rules.map_id(), "cue_hall");
            s.staged = false;
            s.advance(0.);
            s.events.clear();
            s.cues.clear();
            let mut keys = Vec::new();
            for (a, b, left, right) in [
                (8, 36, KeyS, ArrowUp),
                (36, 48, KeyD, ArrowLeft),
                (48, 56, KeyA, ArrowRight),
                (48, 51, Space, Enter),
                (56, 72, KeyD, ArrowLeft),
            ] {
                for (offset, code) in [(30, left), (102, right)] {
                    keys.push(((a + offset) as f64 / 60., code, (b + offset) as f64 / 60.))
                }
            }
            keys.sort_by(|a, b| a.0.total_cmp(&b.0));
            (s, keys, 0.)
        }
        // Cross each water curtain immediately after planting. Each player
        // tries the near side, then the opposite side of the same edge.
        "jets" => {
            let mut s = board(Rules::default(), 73);
            assert_eq!(s.world.rules.map_id(), "bathhouse");
            s.staged = false;
            s.advance(0.);
            s.events.clear();
            s.cues.clear();
            let keys = [
                (30, KeyD, 75),
                (60, Space, 63),
                (78, ArrowLeft, 123),
                (123, Enter, 126),
                (123, ArrowRight, 138),
                (158, Space, 161),
                (158, KeyA, 173),
                (222, Enter, 225),
                (222, ArrowLeft, 237),
                // After four harmless charges the next two leave live fire.
                (260, Space, 263),
                (260, KeyD, 275),
                (330, Enter, 333),
                (330, ArrowRight, 345),
                (358, Space, 361),
                (358, KeyA, 373),
                (428, Enter, 431),
                (428, ArrowLeft, 443),
                (456, Space, 459),
                (456, KeyD, 471),
                (526, Enter, 529),
                (526, ArrowRight, 541),
                (656, Space, 659),
                (656, KeyA, 671),
                (742, Enter, 745),
                (742, ArrowLeft, 757),
            ]
            .into_iter()
            .map(|(a, code, b)| (a as f64 / 60., code, b as f64 / 60.))
            .collect();
            (s, keys, 0.)
        }
        "fieldwork" => fieldwork::visit(seed),
        "eggs" => delivery::shot("egg_floor", seed),
        "egg_floor" | "egg_catch" | "egg_race" | "egg_fry" => delivery::shot(name, seed),
        "stress" => (stress::session(), vec![], 0.),
        "keys80" | "keys96" | "keys112" | "keys128" => {
            let (r, script) = handling::route(name[4..].parse().unwrap(), GO);
            (board(r, 5), script, GO - 0.2)
        }
        "basic" | "duel" => duel::round(name == "duel", seed),
        // First to five, with alternate winners and one simultaneous fall.
        "series" | "skip" => {
            let mut script = Vec::new();
            for i in 0..10 {
                let t = GO + i as f64 * 4.95;
                for key in [Space, Enter] {
                    if i == 0 || (key == Space) == (i % 2 == 0) {
                        script.push((t, key, t + 0.05));
                    }
                }
            }
            if name == "skip" {
                script.push((GO + 2.86, Enter, GO + 3.45));
            }
            let r = rules(|r| {
                r.quick = 0;
                r.fuse = 120;
                r.wins = 5;
            });
            (board(r, 5), script, 0.)
        }
        "thirty" | "timeout" => {
            let r = rules(|r| {
                r.minutes = 1;
                r.shrink = false;
            });
            (
                board(r, 5),
                vec![],
                if name == "thirty" { 31.8 } else { 61.85 },
            )
        }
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
    mut s: ResMut<Session>,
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
    let mut due: Vec<_> = film.script.iter().filter(|k| k.0 <= now).copied().collect();
    let frame = film.shown - WARM;
    if let Some(walk) = film.visit.as_mut() {
        walk.visit(&mut s, frame, now, &mut due)
    }
    due.sort_by(|a, b| a.0.total_cmp(&b.0));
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
/// Limit the headless render queue to the desktop's one in-flight frame.
/// Retire the preceding frame after this one has been submitted, so that its
/// GPU work overlaps CPU preparation without hiding a growing submission lag.
fn pace(device: Res<RenderDevice>, queue: Res<RenderQueue>, mut last: Local<Option<PollType>>) {
    let fence = PollType::Wait {
        submission_index: Some(queue.submit([])),
        timeout: None,
    };
    if let Some(previous) = last.replace(fence) {
        device.poll(previous).expect("Complete the previous frame");
    }
}

fn capture(
    mut commands: Commands,
    target: Res<Target>,
    s: Res<Session>,
    mut events: MessageReader<bomber_game::view::Happening>,
    mut film: ResMut<Film>,
    adapter: Res<RenderAdapterInfo>,
    device: Res<RenderDevice>,
    mut print: Option<ResMut<Print>>,
    mut exit: MessageWriter<AppExit>,
) {
    if film.shown == 0 {
        let kind = format!("{:?}", adapter.device_type);
        assert_eq!(kind != "Cpu", on_card(), "Drawing on {}", adapter.name);
    }
    film.shown += 1;
    if film.shown == 1 {
        println!(
            "{:?} first update in {:.3}s",
            adapter.backend,
            film.start.elapsed().as_secs_f32()
        );
    }
    if film.shown == WARM {
        println!(
            "{} / {WARM} initial frames in {:.3}s",
            adapter.name,
            film.start.elapsed().as_secs_f32()
        );
    }
    let running = film.shown > WARM && film.clock >= film.from;
    if running {
        film.passed += 1;
        if film.finish && s.page() == Some(Page::Result) {
            film.result += 1;
            if film.result as f64 >= film.rate * 0.9 && film.ordered < film.frames {
                film.frames = film.ordered + 1;
            }
        }
    }
    if film.raw.is_some() && running {
        for e in events.read() {
            println!(
                "{:.3} {:?} {:?} {:?}",
                film.passed as f64 / film.rate,
                e.event.kind,
                e.event.seat,
                e.event.id
            );
        }
    }
    if let Some(print) = print.as_deref_mut()
        && film.shown > WARM
    {
        let record = film.bench == 0 && running && film.ordered < film.frames;
        print.advance(1. / film.rate, record);
    }
    if film.bench > 0 {
        if running && film.passed > 48 {
            let now = std::time::Instant::now();
            if let Some(old) = film.previous.replace(now) {
                film.times
                    .push(now.duration_since(old).as_secs_f64() * 1000.);
            }
            if film.times.len() >= film.bench {
                let n = film.times.len();
                let mut worst = film.times.iter().enumerate().collect::<Vec<_>>();
                worst.sort_unstable_by(|a, b| b.1.total_cmp(a.1));
                println!(
                    "Slowest intervals (index, milliseconds): {:.2?}",
                    &worst[..n.min(6)]
                );
                film.times.sort_unstable_by(f64::total_cmp);
                println!(
                    "{} {} frames mean {:.3} p99 {:.3} ms",
                    film.name,
                    n,
                    film.times.iter().sum::<f64>() / n as f64,
                    film.times[(n * 99).div_ceil(100) - 1]
                );
                device
                    .poll(PollType::wait_indefinitely())
                    .expect("Drain final frame");
                if film.trials > 1 {
                    // Discard a fresh 48-tick cycle for each sample. Count the
                    // current boundary so every trial starts at the same tick.
                    film.trials -= 1;
                    film.previous = None;
                    film.passed = 1;
                    film.times.clear();
                    return;
                }
                exit.write(AppExit::Success);
            }
        }
        return;
    }
    if running && (film.passed - 1) % film.every == 0 && film.ordered < film.frames {
        let index = film.ordered;
        film.ordered += 1;
        commands
            .spawn(Screenshot::image(target.0.clone().unwrap()))
            .observe(move |e: On<ScreenshotCaptured>, mut film: ResMut<Film>| {
                let image = e.image.clone().try_into_dynamic().unwrap().into_rgb8();
                if let Some(raw) = film.raw.as_mut() {
                    raw.picture(index, image.into_raw())
                } else {
                    let name = if film.frames == 1 {
                        format!("{}.png", film.name)
                    } else {
                        format!("{}-{index:04}.png", film.name)
                    };
                    image.save(film.folder.join(name)).unwrap();
                }
                film.saved += 1;
            });
    }
    if film.ordered > 0 {
        device
            .poll(PollType::wait_indefinitely())
            .expect("Software readback");
    }
    if film.saved == film.frames {
        let n = film.saved;
        if let Some(raw) = film.raw.as_mut() {
            raw.finish(n);
            println!(
                "{n} pictures, phase {:?}, page {:?}, tick {}, tally {:?}",
                s.phase,
                s.page(),
                s.world.tick,
                s.tally
            );
        }
        if film.raw.is_some() {
            println!("Driver stats {:?}", s.driver_stats());
        }
        if let (Some(voice), Some(path)) = (print.as_ref(), &film.wave) {
            voice.write(path);
        }
        exit.write(AppExit::Success);
    }
    assert!(film.shown < 40_000, "Capture timed out");
}

/// The processor draws unless the graphics card is asked for.
fn on_card() -> bool {
    std::env::args().any(|a| a == "--gpu")
}

fn main() {
    let start = std::time::Instant::now();
    assert!(std::env::var_os("WGPU_ADAPTER_NAME").is_none());
    let args: Vec<String> = std::env::args().skip(1).collect();
    let option = |name: &str| args.windows(2).find(|a| a[0] == name).map(|a| a[1].clone());
    let name = args.first().expect("Name a scene").clone();
    let (mut session, mut script, from) = scene(
        &name,
        &option("--file").unwrap_or_default(),
        option("--seed")
            .map(|n| n.parse().expect("seed"))
            .unwrap_or(120),
    );
    if let Some(tag) = option("--lang") {
        session.set_language(bomber_game::language::Language::detect(&tag));
    }
    let number = |name: &str| option(name).map(|v| v.parse::<f64>().expect("A number"));
    // A replay identifies its own board. Only the original has a second skin.
    if (name == "stress" || session.playback)
        && session.world.rules.map_id() == "jungle"
        && option("--map").as_deref() == Some("jungle_pixel")
    {
        session.map = "jungle_pixel".into()
    }
    if let Some(q) = option("--quality") {
        use bomber_game::settings::Quality;
        session.settings.quality = match q.as_str() {
            "low" => Quality::Low,
            "medium" => Quality::Medium,
            "high" => Quality::High,
            _ => panic!("Unknown quality"),
        };
    }
    let size = option("--size").unwrap_or("1280x720".into());
    let (w, h) = size.split_once('x').expect("Size as 1280x720");
    let folder = PathBuf::from(option("--out").unwrap_or("dist/frames".into()));
    std::fs::create_dir_all(&folder).unwrap();
    let id = option("--name").unwrap_or_else(|| name.clone());
    let raw = args
        .iter()
        .any(|a| a == "--raw")
        .then(|| raw::Raw::open(&folder.join(format!("{id}.rgb"))));
    let finish = args.iter().any(|a| a == "--through-result");
    assert!(
        (!finish && raw.is_none() && option("--wave").is_none())
            || number("--every").unwrap_or(1.) == 1.,
        "Films require consecutive frames"
    );
    let takes = (name == "eggs").then(|| {
        delivery::Takes::prepare(
            &mut script,
            option("--seed").map(|n| n.parse().unwrap()).unwrap_or(120),
        )
    });
    let film = Film {
        visit: (name == "visit")
            .then(|| visit::Steps::read(&option("--file").expect("Visit key sheet"))),
        finish,
        result: 0,
        raw,
        script: script
            .into_iter()
            .flat_map(|(a, k, b)| [(a, k, true), (b, k, false)])
            .collect(),
        from: number("--at").unwrap_or(from),
        frames: number("--frames").unwrap_or(1.) as u32,
        rate: number("--rate").unwrap_or(30.),
        every: number("--every").unwrap_or(1.).max(1.) as u32,
        folder,
        name: id,
        wave: option("--wave").map(PathBuf::from),
        shown: 0,
        passed: 0,
        ordered: 0,
        saved: 0,
        clock: 0.,
        start,
        previous: None,
        times: vec![],
        bench: number("--bench").unwrap_or_default() as usize,
        trials: option("--trials")
            .map(|v| v.parse().expect("Trial count"))
            .unwrap_or(1),
    };
    let settings = WgpuSettings {
        // Match the desktop renderer on a card. Software uses WARP.
        backends: if on_card() && !args.iter().any(|a| a == "--dx12") {
            WgpuSettings::default().backends
        } else {
            Some(Backends::DX12)
        },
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
    if let Some(takes) = takes {
        app.insert_resource(takes);
    }
    if name == "stress" {
        app.insert_resource(stress::Repeat::new(&session.world));
    }
    if film.bench > 0 {
        app.sub_app_mut(RenderApp)
            .add_systems(Render, pace.after(RenderSystems::Render));
    }
    let audio = film.wave.is_some() || film.bench > 0;
    app.insert_resource(Target(Some(handle)))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .insert_resource(session)
        .insert_resource(film)
        .add_plugins(DisplayPlugin)
        .add_systems(Startup, |film: Res<Film>| {
            println!("startup in {:.3}s", film.start.elapsed().as_secs_f32())
        })
        .add_systems(PreUpdate, (stress::repeat, delivery::cut, press).chain())
        .add_systems(Last, capture);
    if audio {
        Print::attach(&mut app);
    }
    app.run();
}
