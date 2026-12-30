//! Render the score and effects, or print a replay mix, with no audio device.
#[path = "../../tools/sound/bathhouse.rs"]
mod bathhouse;
#[path = "../../tools/sound/cue_hall.rs"]
mod cue_hall;
#[path = "../../tools/sound/dockyard.rs"]
mod dockyard;
#[path = "../../tools/sound/duel.rs"]
mod duel;
#[path = "../../tools/sound/effects.rs"]
mod effects;
#[path = "../../tools/sound/kite_hill.rs"]
mod kite_hill;
#[path = "../../tools/sound/letterpress.rs"]
mod letterpress;
#[path = "../../tools/sound/mechanisms.rs"]
mod mechanisms;
#[path = "../../tools/sound/mosaic.rs"]
mod mosaic;
#[path = "../../tools/sound/music.rs"]
mod music;
#[path = "../../tools/sound/pairings.rs"]
mod pairings;
#[path = "../../tools/sound/post_office.rs"]
mod post_office;
#[path = "../../tools/sound/rooftops.rs"]
mod rooftops;
#[path = "../../tools/sound/shadow_theatre.rs"]
mod shadow_theatre;
#[path = "../../tools/sound/synth.rs"]
mod synth;
#[path = "../../tools/sound/workshop.rs"]
mod workshop;
use bomber_game::{
    menu::Page,
    session::{Even, Session},
    sound::{
        Score,
        mix::{Bank, Mixer, RATE},
        tracks,
    },
    theme::Theme,
    voxel::assets,
};
use std::path::Path;

fn mix(input: &Path, output: &Path, seconds: Option<f64>) {
    let mut s = Session::new(Some(input));
    assert!(s.playback, "Cannot replay {}", input.display());
    let theme = Theme::load(s.theme_id()).unwrap();
    let bank = Bank::load(&assets().join("sound")).unwrap();
    for key in tracks(&theme) {
        if bank.clip(key).is_empty() {
            eprintln!("Missing {key}, using the original score");
        }
    }
    let mut bus = Mixer::new(bank.clone(), tracks(&theme));
    let mut score = Score::default();
    let mut samples = Vec::new();
    let mut end = 0;
    let mut clock = Even::default();
    let dt = std::time::Duration::from_secs_f64(1. / 60.).as_secs_f64();
    s.advance(0.);
    for n in 0..(seconds
        .unwrap_or(s.world.rules.limit() as f64 / s.world.rules.tick_rate as f64 + 15.)
        * 60.)
        .round() as usize
    {
        if n > 0 {
            s.advance(clock.step(dt));
        }
        let view = s.snapshot();
        let (bed, hits) = score.frame(&s, &view, &theme, &s.events, s.cues.iter().copied());
        for h in &hits {
            assert!(!bank.clip(&h.name).is_empty(), "Missing {}", h.name);
            if !h.name.starts_with("fuse")
                && !h.name.starts_with("soil")
                && !h.name.starts_with("grass")
            {
                println!(
                    "{:>6} {:>7.3} {:>12} {:>5.2}",
                    n,
                    n as f32 / 60.,
                    h.name,
                    h.pan
                );
            }
        }
        s.events.clear();
        s.cues.clear();
        bus.push(bed, hits);
        for _ in 0..RATE / 60 {
            samples.extend(bus.next_frame())
        }
        if s.page() == Some(Page::Result) && seconds.is_none() {
            end += 1;
            if end >= 45 {
                break;
            }
        }
    }
    let fade = (RATE / 12).min(samples.len() / 2);
    let count = samples.len();
    for (i, v) in samples[count - 2 * fade..].chunks_exact_mut(2).enumerate() {
        let scale = 1. - i as f32 / fade as f32;
        v[0] *= scale;
        v[1] *= scale;
    }
    synth::wave(output, 2, &samples);
    println!(
        "{} {:0.3}s peak {:0.3} rms {:0.4}",
        output.display(),
        count as f32 / (2 * RATE) as f32,
        samples.iter().copied().map(f32::abs).fold(0., f32::max),
        (samples.iter().map(|v| v * v).sum::<f32>() / count as f32).sqrt()
    );
}
/// Audition both loop boundaries, the late layer and a rapid ten-bomb chain.
fn monitor(output: &Path) {
    use bomber_game::sound::mix::{Bed, Hit};
    let theme = Theme::load("jungle").unwrap();
    let bank = Bank::load(&assets().join("sound")).unwrap();
    let mut bus = Mixer::new(bank, tracks(&theme));
    let [music, effects] = bomber_game::settings::Settings::default().gains();
    let mut pcm = Vec::new();
    for frame in 0..144 * 60 {
        let menu = frame < 75 * 60;
        let tense = frame >= 137 * 60;
        let bed = Bed {
            menu: f32::from(menu),
            battle: if menu {
                0.
            } else if tense {
                0.85
            } else {
                1.
            },
            tense: f32::from(tense),
            music,
            effects,
            pause: false,
        };
        let mut hits = Vec::new();
        if frame >= 141 * 60 && frame < 141 * 60 + 30 && frame % 3 == 0 {
            let i = (frame - 141 * 60) / 3;
            let pan = -0.92 + i as f32 * 1.84 / 9.;
            for name in [format!("blast_{}_{}", i % 3, i % 4), String::from("chain")] {
                hits.push(Hit {
                    name,
                    pan,
                    gain: 1.,
                    rate: 0.95 + i as f32 * 0.011,
                });
            }
        }
        bus.push(bed, hits);
        for _ in 0..RATE / 60 {
            let sample = bus.next_frame();
            if (70 * 60..76 * 60).contains(&frame) || frame >= 135 * 60 {
                pcm.extend(sample)
            }
        }
    }
    synth::wave(output, 2, &pcm)
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    match args.get(1).map(|s| s.as_str()) {
        Some("monitor") if args.len() == 3 => monitor(Path::new(&args[2])),
        Some("duel") if args.len() == 2 => {
            let dir = Path::new("assets/sound");
            std::fs::create_dir_all(dir).unwrap();
            duel::render(dir);
        }
        Some("pairings") if args.len() == 2 => {
            let dir = Path::new("assets/sound");
            std::fs::create_dir_all(dir).unwrap();
            pairings::render(dir);
        }
        Some("mechanisms") if args.len() == 2 => {
            let dir = Path::new("assets/sound");
            std::fs::create_dir_all(dir).unwrap();
            mechanisms::render(dir);
        }
        Some("mosaic") if args.len() == 2 => {
            let dir = Path::new("assets/sound");
            std::fs::create_dir_all(dir).unwrap();
            mosaic::render(dir);
            workshop::render(dir);
        }
        Some("cue_hall") if args.len() == 2 => {
            let dir = Path::new("assets/sound");
            std::fs::create_dir_all(dir).unwrap();
            cue_hall::render(dir);
        }
        Some("render") if args.len() == 2 => {
            let dir = Path::new("assets/sound");
            std::fs::create_dir_all(dir).unwrap();
            effects::render(dir);
            music::render(dir);
            post_office::render(dir);
            rooftops::render(dir);
            cue_hall::render(dir);
            dockyard::render(dir);
            kite_hill::render(dir);
            bathhouse::render(dir);
            letterpress::render(dir);
            shadow_theatre::render(dir);
            mosaic::render(dir);
            workshop::render(dir);
            mechanisms::render(dir);
            pairings::render(dir);
            duel::render(dir);
        }
        Some("mix") if (4..=5).contains(&args.len()) => mix(
            Path::new(&args[2]),
            Path::new(&args[3]),
            args.get(4).map(|s| s.parse().unwrap()),
        ),
        _ => panic!(
            "bomber-sound render | mosaic | mechanisms | pairings | duel | cue_hall | mix REPLAY OUTPUT.wav [seconds] | monitor OUTPUT.wav"
        ),
    }
}
