//! Night shift. A felt piano in front of brushed paper and low strings.
//! The piano pulls its upbeats behind the beat; the sorting mechanism doesn't.
use crate::{
    music::{CHANGES, TUNE},
    synth::*,
};
use std::path::Path;

fn piano(f: f32, len: f32, seed: u32) -> Sound {
    let mut s = Sound::new(len, seed);
    s.air(0., 0.075, 400., 1930., 0.002, 0.012, 0.24);
    for (k, d, g) in [
        (1., 0.34, 0.66),
        (2.002, 0.22, 0.22),
        (3.007, 0.13, 0.11),
        (4.017, 0.081, 0.052),
        (5.039, 0.048, 0.03),
    ] {
        let p = f * k;
        s.tone(0.003, len - 0.004, p * 1.002, p, 0.004, len * d, g);
        s.tone(
            0.005,
            len - 0.006,
            p * 0.997,
            p * 0.998,
            0.009,
            len * d * 0.85,
            g * 0.42,
        );
    }
    s
}

fn players(bus: &mut Loop, bar: usize) {
    let t = bar as f32 * 4.;
    let chord = CHANGES[bar % 8];
    let phrase = TUNE[(bar / 2) % 4];
    let answer = bar / 8 % 2 == 1;
    let bass = bar / 8 == 2;
    for j in 0..8 {
        let key = phrase[bar % 2 * 8 + j];
        if key == 0 {
            continue;
        }
        let slot = t + j as f32 * 0.5 + (j % 2) as f32 * 0.115;
        let f = hz(key - if bass { 12 } else { 0 });
        let mut note = piano(f, if j == 0 { 1.47 } else { 1.03 }, (bar * 8 + j) as u32);
        if answer {
            note.bell(0.009, f * 0.5, 0.96, 0.44);
            note.string(0.003, f * 0.5, 0.49, 0.38);
        }
        bus.place(
            slot,
            if answer { 0.18 } else { -0.11 },
            if j == 0 { 0.91 } else { 0.77 },
            &note,
        );
    }
    // Bow change each bar over a short double-bass reply.
    let mut swell = Sound::new(2.8, bar as u32);
    for (i, &key) in chord[1..].iter().enumerate() {
        let f = hz(key);
        let a = i as f32 * 0.018;
        swell.tone(a, 2.58, f * 0.994, f * 1.002, 0.32, 1.16, 0.23);
        swell.tone(a, 2.57, f * 2.004, f * 1.997, 0.27, 0.7, 0.093);
        swell.string(a, f, 0.49, 0.19);
    }
    bus.place(t, -0.35, 0.66, &swell);
    for (d, k, g) in [(0., 0, 0.85), (1.6, 7, 0.46), (2., 12, 0.55), (3.6, 7, 0.3)] {
        let f = hz(chord[0] + k);
        let mut pluck = Sound::new(0.93, bar as u32);
        pluck.string(0.0, f, 0.93, 0.76);
        pluck.tone(0., 0.93, f * 1.034, f, 0.012, 0.24, 0.66);
        pluck.tone(0., 0.71, f * 1.99, f * 2., 0.007, 0.12, 0.46);
        bus.place(t + d, 0., g, &pluck);
    }
    for k in 0..3 {
        let f = hz(chord[3 - k] + if bass { 12 } else { 0 });
        let mut tick = Sound::new(0.76, (bar * 3 + k) as u32);
        tick.string(0.0, f, 0.52, 0.68);
        if bar % 4 == 3 {
            tick.bell(0.004, f * 2., 0.7, 0.33);
        }
        bus.place(t + 1.6 + k as f32, 0.42, 0.38, &tick);
    }
}

fn sort(bus: &mut Loop, bar: usize, urgent: bool) {
    for j in 0..16 {
        let mut hit = Sound::new(0.55, (bar * 16 + j) as u32 + 27);
        if urgent {
            if j % 2 == 0 {
                hit.drum(
                    0.0,
                    if j % 4 == 0 { 82. } else { 137. },
                    if j % 4 == 0 { 0.85 } else { 0.44 },
                );
            }
            if matches!(j, 3 | 7 | 10 | 14) {
                hit.shell(0.002, if j == 7 { 309. } else { 197. }, 0.17, 0.52);
                hit.air(0.003, 0.11, 800., 3180., 0.005, 0.03, 0.25);
            }
            if j % 4 == 2 {
                hit.string(0.0, hz(CHANGES[bar % 8][1 + j / 4]), 0.28, 0.74);
            }
        } else {
            if j == 0 || j == 10 {
                hit.drum(0., 71., 0.87);
            }
            if j == 4 || j == 12 {
                hit.air(0.0, 0.17, 450., 2260., 0.019, 0.049, 0.69);
                hit.shell(0.012, 178., 0.102, 0.31);
                hit.grains(0.042, 0.086, 1730., 8, 0.13);
            }
            if j == 3 || j == 8 || j == 14 {
                hit.wood(0., if j == 8 { 354. } else { 234. }, 0.071, 0.23);
                hit.grains(0.017, 0.047, 1870., 5, 0.18);
            }
            if bar % 8 == 7 && j == 14 {
                hit.bell(0.0, hz(81), 0.54, 0.33);
            }
        }
        let pan = if j % 4 == 0 {
            0.
        } else if j % 3 == 0 {
            0.45
        } else {
            -0.46
        };
        bus.place((bar * 4) as f32 + j as f32 * 0.25, pan, 0.72, &hit);
    }
}

pub fn render(dir: &Path) {
    for urgent in [false, true] {
        let mut bus = Loop::new(108., 32);
        for bar in 0..32 {
            if !urgent {
                players(&mut bus, bar);
            }
            sort(&mut bus, bar, urgent);
        }
        bus.room(0.69);
        bus.master(if urgent { 0.073 } else { 0.109 });
        let layer = if urgent { "tense" } else { "battle" };
        wave(&dir.join(format!("post_office_{layer}.wav")), 2, &bus.data);
    }
}
