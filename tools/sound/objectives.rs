//! The number of clear contacts tells the value before the score settles.
//! A beetle's two contacts are separate cues: the river crossing can be delayed.
use crate::synth::{Sound, hz, wave};
use std::path::Path;

fn pebble(s: &mut Sound, at: f32, key: i32, g: f32) {
    let f = hz(key);
    for (ratio, amount, tail) in [
        (1., 0.96, 0.103),
        (1.008, 0.24, 0.12),
        (2.04, 0.19, 0.038),
        (3.82, 0.08, 0.028),
    ] {
        let p = f * ratio;
        s.tone(at, 0.41, p * 1.003, p, 0.0017, tail, g * amount);
    }
    s.wood(at, f * 0.5, 0.098, 0.56 * g);
    s.grains(at, 0.016, 1690., 4, 0.21 * g);
}

pub fn render(dir: &Path) {
    let save = |name: &str, mut s: Sound, peak| {
        s.finish(peak);
        wave(&dir.join(format!("{name}.wav")), 1, &s.data);
    };
    for (i, name) in ["gem1", "gem2", "gem3"].into_iter().enumerate() {
        let mut s = Sound::new(0.43 + 0.062 * i as f32, 731 + i as u32);
        for (j, key) in [76, 81, 86].into_iter().take(i + 1).enumerate() {
            pebble(&mut s, 0.062 * j as f32, key, 0.9 + 0.088 * j as f32);
        }
        save(name, s, 0.54);
    }
    let mut spill = Sound::new(0.86, 7331);
    spill.air(0., 0.30, 260., 2400., 0.046, 0.068, 1.2);
    for (i, (t, key)) in [
        (0.012, 90),
        (0.076, 86),
        (0.128, 81),
        (0.183, 78),
        (0.219, 73),
        (0.265, 69),
        (0.306, 81),
        (0.369, 76),
        (0.44, 69),
    ]
    .into_iter()
    .enumerate()
    {
        pebble(&mut spill, t, key, 1. - i as f32 * 0.078);
    }
    save("spill", spill, 0.68);

    let mut out = Sound::new(0.49, 7403);
    out.shell(0.008, 161., 0.24, 0.8);
    out.tone(0.019, 0.366, 472., 116., 0.025, 0.14, 0.88);
    out.air(0.026, 0.352, 410., 2690., 0.017, 0.083, 0.95);
    save("knocked", out, 0.59);
    let mut back = Sound::new(0.68, 7407);
    back.air(0., 0.46, 720., 3900., 0.056, 0.116, 0.84);
    for (i, key) in [57, 66, 69, 74].into_iter().enumerate() {
        let t = [0., 0.088, 0.149, 0.19][i];
        back.string(t, hz(key), 0.43, 0.83);
        back.bell(t + 0.009, hz(key), 0.45, 0.36);
    }
    save("respawn", back, 0.55);

    let mut hit = Sound::new(0.459, 7410);
    hit.shell(0., 411., 0.129, 0.77);
    hit.grains(0.013, 0.119, 1150., 11, 0.63);
    hit.tone(0.017, 0.156, 325., 756., 0.012, 0.08, 0.92);
    hit.tone(0.067, 0.228, 570., 1323., 0.016, 0.064, 0.52);
    for i in 0..6 {
        let t = 0.082 + i as f32 * 0.043;
        hit.air(t, 0.062, 1150., 2990., 0.012, 0.015, 0.83);
    }
    save("bug_hit", hit, 0.65);

    let mut land = Sound::new(0.41, 7412);
    land.tone(0., 0.118, 757., 320., 0.004, 0.051, 0.7);
    land.wood(0.023, 211., 0.25, 0.81);
    land.shell(0.073, 503., 0.117, 0.63);
    land.shell(0.128, 447., 0.075, 0.35);
    land.grains(0.038, 0.201, 1030., 15, 0.34);
    save("bug_in", land, 0.52);
}
