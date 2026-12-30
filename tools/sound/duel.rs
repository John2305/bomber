//! Action and clock cues shared by every board.
use crate::synth::{Sound, hz, wave};
use std::path::Path;
pub fn render(dir: &Path) {
    let save = |name: &str, mut s: Sound, peak| {
        s.finish(peak);
        wave(&dir.join(format!("{name}.wav")), 1, &s.data);
    };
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

    // A dry escapement click, followed by a second tooth for the final three.
    // Short, inharmonic transients don't become a note in the backing track.
    for n in 1..=2 {
        let mut s = Sound::new(0.236, 7710);
        for (t, k) in [(0., 1.), (0.094, 1.29)].into_iter().take(n) {
            s.air(t, 0.068, 1400., 8100., 0.0006, 0.013, 1.7);
            s.tone(t, 0.072, 2950. * k, 2480. * k, 0.0004, 0.012, 0.85);
            s.tone(t + 0.004, 0.09, 1450. * k, 1280. * k, 0.0008, 0.019, 0.62);
            s.shell(t + 0.012, 498. * k, 0.106, 0.68);
            s.air(t + 0.015, 0.044, 800., 5100., 0.0005, 0.009, 0.86);
        }
        save(if n == 2 { "duel_final" } else { "duel_tick" }, s, 0.68);
    }
    let mut s = Sound::new(0.88, 7712);
    for (i, key) in [57, 64, 69].into_iter().enumerate() {
        let t = i as f32 * 0.106;
        s.bell(t, hz(key), 0.605, 0.84);
        s.shell(t, hz(key) * 0.5, 0.255, 0.45);
    }
    save("duel_extra", s, 0.59);

    // One crystalline strike over the blast. Keep its low end free.
    let mut s = Sound::new(0.465, 7714);
    for (a, f, v) in [(0., 1240., 0.63), (0.008, 1766., 0.42), (0.034, 908., 0.77)] {
        s.tone(a, 0.38, f * 1.13, f, 0.0009, 0.063, v);
        s.tone(a, 0.3, f * 2.33, f * 2.4, 0.001, 0.032, v * 0.46);
    }
    s.air(0., 0.11, 1700., 6800., 0.001, 0.023, 0.64);
    save("prism", s, 0.78);

    // Valve, arriving stream, falling pressure, latch. The two advance
    // signals have opposite contours so the states stay clear in mono.
    for (i, warning) in [true, false].into_iter().enumerate() {
        let mut s = Sound::new(0.52, 7720 + i as u32);
        let notes = if warning { [64, 71, 76] } else { [73, 66, 61] };
        for (j, key) in notes.into_iter().enumerate() {
            let a = 0.094 * j as f32;
            let f = hz(key);
            s.tone(a, 0.28, 0.62 * f, 1.73 * f, 0.003, 0.050, 0.95);
            s.bell(a + 0.016, f, 0.23, 0.3);
            s.grains(a, 0.044, 1300., 4, 0.17);
        }
        save(
            if warning {
                "spray_warning"
            } else {
                "spray_fade"
            },
            s,
            0.54,
        );
    }
    let mut s = Sound::new(0.72, 7722);
    s.air(0., 0.645, 517., 4400., 0.06, 0.252, 1.21);
    s.air(0.031, 0.63, 117., 1380., 0.042, 0.185, 1.30);
    for i in 0..6 {
        let f = 408. + (i * 137 % 321) as f32;
        s.tone(0.051 * i as f32, 0.106, f, f * 1.8, 0.008, 0.035, 0.29);
    }
    save("spray_on", s, 0.56);
    let mut s = Sound::new(0.253, 7723);
    s.shell(0., 292., 0.12, 0.63);
    s.air(0.006, 0.21, 500., 2600., 0.012, 0.037, 1.01);
    save("spray_off", s, 0.57);
    // The fuse is spent without an explosion or a chain hit.
    let mut s = Sound::new(0.445, 7725);
    s.tone(0., 0.123, 245., 66., 0.003, 0.046, 0.77);
    s.air(0.008, 0.31, 600., 5260., 0.018, 0.069, 1.32);
    for (t, f) in [(0.018, 385.), (0.054, 538.), (0.126, 309.)] {
        s.tone(t, 0.16, f * 0.66, f * 1.72, 0.004, 0.039, 0.61);
    }
    save("fizzle", s, 0.64);
}
