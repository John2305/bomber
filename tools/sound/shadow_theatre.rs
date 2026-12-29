//! The fiddle and the short lute take turns leading the stage band.
use crate::{
    music::{CHANGES, TUNE},
    synth::*,
};
use std::{f32::consts::TAU, path::Path};

fn bow(s: &mut Sound, f: f32, length: f32, bend: f32) {
    // The bow takes hold just before the finger slides into place.
    // The lower notes bring out more of the upper body resonances.
    let mut phase = 0.;
    let weight = |h: f32| {
        let near = |centre: f32| 1. / (1. + ((f * h - centre) / 210.).powi(2));
        (0.74 + near(782.) * 0.59 + near(1510.) * 0.71) / h
    };
    let body = [1., 2., 3., 4., 5., 6., 7., 8.].map(weight);
    s.add(0.008, length, |t, _| {
        let vibrato = 0.0064 * unit(t * 8.) * (TAU * 5.81 * t).sin();
        let head = 1. - bend * (-t * 38.).exp();
        phase += TAU * f / SR as f32 * (head + vibrato);
        let pressure = unit(t / 0.038) * unit((length - t) / 0.087);
        let mut y = 0.;
        for (h, gain) in body.iter().enumerate() {
            let touch = if h < 2 { 1. } else { pressure * 0.84 };
            y += gain * touch * (phase * (h + 1) as f32 + 0.41 * h as f32).sin();
        }
        y * pressure * (-0.94 * t).exp()
    });
    s.air(0.003, length, 1170., 3890., 0.021, 0.12, 0.21);
}

fn lead(bus: &mut Loop, b: usize) {
    let phrase = b / 8;
    let line = TUNE[b % 8 / 2];
    let start = (b * 4) as f32;
    for step in 0..8 {
        let pos = 8 * (b % 2) + step;
        let note = line[pos];
        if note == 0 {
            continue;
        }
        let span = (1..=3).find(|&i| line[(pos + i) % 16] != 0).unwrap_or(3);
        let long = span >= 2;
        let length = (span as f32 * 0.5 + 0.031) * bus.beat;
        let f = hz(if phrase == 2 { note - 12 } else { note });
        let mut s = Sound::new(1., (34 + b * 8 + step) as u32);
        let bowed = phrase != 1 && (phrase != 2 || b % 2 == 0);
        let (place, volume) = if bowed {
            bow(&mut s, f, length, if step == 0 { 0.092 } else { 0.028 });
            if phrase == 3 && long {
                s.string(0.027, f * 0.5, 0.45, 0.48)
            }
            (-0.18, 0.39)
        } else {
            s.string(0.004, f, length, 0.93);
            s.string(0.016, f * 1.003, length, 0.36);
            s.wood(0.003, f * 1.4, 0.057, 0.32);
            if long {
                for k in 1..span * 2 {
                    s.string(0.023 + k as f32 * 0.23 * bus.beat, f, 0.25, 0.41);
                }
            }
            (0.21, 0.53)
        };
        bus.place(start + step as f32 * 0.5, place, volume, &s);
    }
    let home = CHANGES[b % 8];
    for (n, offset) in [0., 1.5, 2., 3.5].into_iter().enumerate() {
        if phrase == 2 && n % 2 == 1 {
            continue;
        }
        let mut s = Sound::new(0.82, (b * 4 + n + 435) as u32);
        let key = if n % 2 == 0 {
            home[0] + if n == 2 { 7 } else { 0 }
        } else {
            home[1 + b % 3]
        };
        let f = hz(key);
        s.string(0.013, f, 0.62, 0.75);
        if n % 2 == 0 {
            s.tone(0., 0.72, f * 1.046, f, 0.01, 0.205, 0.99);
        } else {
            s.string(0.043, hz(home[4]), 0.24, 0.4);
        }
        bus.place(start + offset, if n % 2 == 0 { 0. } else { 0.38 }, 0.47, &s);
    }
}

fn gong(s: &mut Sound) {
    for (r, a) in [
        (1., 0.62),
        (1.031, 0.34),
        (1.637, 0.32),
        (2.179, 0.19),
        (3.46, 0.11),
        (4.33, 0.082),
    ] {
        s.tone(0.002, 1.43, 256. * r, 299. * r, 0.01, 0.4 / r, 0.72 * a);
    }
    s.air(0.001, 0.31, 1650., 6110., 0.013, 0.081, 0.4);
}
fn drums(bus: &mut Loop, b: usize, urgent: bool) {
    let at = (b * 4) as f32;
    let ending = b % 4 == 3;
    let strokes = match (urgent, ending) {
        (false, false) => &[0, 6, 8, 12][..],
        (false, true) => &[0, 4, 7, 8, 12, 14],
        (true, false) => &[2, 3, 5, 7, 10, 11, 14],
        (true, true) => &[2, 3, 5, 6, 9, 10, 11, 13, 15],
    };
    for &j in strokes {
        if !urgent && b / 8 == 2 && j == 6 {
            continue;
        }
        let mut s = Sound::new(0.52, (b * 16 + j + 807) as u32);
        let down = j % 8 == 0;
        if down || urgent {
            let f = if down {
                103.
            } else if j % 2 == 0 {
                154.
            } else {
                191.
            };
            s.drum(0., f, 0.63);
            s.shell(0.004, 1.43 * f, 0.24, 0.57);
            s.air(0.001, 0.062, 795., 3250., 0.003, 0.017, 0.75);
        } else {
            s.wood(0.002, 627., 0.11, 0.7);
            s.wood(0.018, 957., 0.075, 0.48);
            s.air(0.007, 0.11, 880., 4950., 0.002, 0.018, 0.66);
        }
        let spread = if down {
            -0.06
        } else if j < 8 {
            -0.46
        } else {
            0.43
        };
        let level = if down {
            0.57
        } else if urgent && j % 2 == 1 {
            0.36
        } else {
            0.45
        };
        bus.place(at + j as f32 * 0.25, spread, level, &s);
    }
    if !urgent && b % 8 == 0 {
        let mut s = Sound::new(1.5, 92);
        gong(&mut s);
        bus.place(at, 0.37, 0.51, &s);
    }
}

fn effects(dir: &Path) {
    let save = |name: &str, s: &mut Sound, level: f32| {
        s.finish(level);
        wave(&dir.join(format!("{name}.wav")), 1, &s.data)
    };
    for i in 0..3 {
        let mut s = Sound::new(0.25, 815 + i);
        let f = 124. + i as f32 * 7.;
        s.wood(0.005, f, 0.205, 0.51);
        s.wood(0.039, 1.72 * f, 0.15, 0.29);
        s.air(0.009, 0.115, 385., 2279., 0.013, 0.051, 0.67);
        save(&format!("stage_{i}"), &mut s, 0.39)
    }
    for quick in [true, false] {
        let mut s = Sound::new(0.425, 925);
        let f = if quick { 484. } else { 249. };
        s.air(0., 0.191, 600., 6070., 0.026, 0.074, 0.97);
        s.air(0.046, 0.18, 112., 1103., 0.006, 0.042, 0.95);
        s.shell(0.041, f, 0.139, 0.67);
        s.wood(0.057, f * 1.49, 0.166, 0.44);
        s.grains(0.084, 0.151, 1743., 15, 0.26);
        if !quick {
            s.drum(0.055, 134., 0.42)
        }
        save(
            if quick { "paper_tap" } else { "paper_thump" },
            &mut s,
            0.78,
        )
    }
    // Match the visible fifth-of-a-second quarter turn, ending on its stop.
    let mut hinge = Sound::new(0.518, 931);
    hinge.wood(0.002, 681., 0.071, 0.35);
    hinge.tone(0.004, 0.184, 423., 726., 0.051, 0.133, 0.12);
    hinge.air(0., 0.192, 582., 3862., 0.104, 0.126, 0.46);
    for (i, t) in [0.017, 0.053, 0.081, 0.104, 0.137].into_iter().enumerate() {
        hinge.wood(t, 790. + i as f32 * 36., 0.047, 0.18);
    }
    hinge.wood(0.183, 948., 0.083, 0.7);
    hinge.shell(0.199, 273., 0.164, 0.81);
    hinge.wood(0.203, 491., 0.169, 0.96);
    hinge.air(0.198, 0.072, 1227., 6904., 0.001, 0.013, 0.83);
    save("hinge", &mut hinge, 0.9);
    let mut case = Sound::new(0.54, 876);
    case.wood(0.001, 187., 0.247, 0.81);
    case.wood(0.042, 369., 0.16, 0.48);
    case.wood(0.131, 547., 0.14, 0.35);
    case.grains(0.023, 0.27, 1196., 23, 0.24);
    case.air(0.007, 0.183, 417., 3914., 0.012, 0.077, 0.74);
    save("lacquer", &mut case, 0.79);
    let mut paper = Sound::new(0.81, 721);
    paper.shell(0.003, 167., 0.33, 0.68);
    paper.air(0.012, 0.351, 764., 4553., 0.063, 0.106, 0.86);
    paper.grains(0.035, 0.26, 2154., 36, 0.24);
    paper.bell(0.11, hz(78), 0.5, 0.68);
    paper.bell(0.203, hz(81), 0.57, 0.46);
    save("lantern", &mut paper, 0.91)
}
pub fn render(dir: &Path) {
    for urgent in [false, true] {
        let mut bus = Loop::new(112., 32);
        for bar in 0..32 {
            if !urgent {
                lead(&mut bus, bar);
            }
            drums(&mut bus, bar, urgent);
        }
        bus.room(0.73);
        bus.master(if urgent { 0.051 } else { 0.095 });
        let layer = if urgent { "tense" } else { "battle" };
        wave(
            &dir.join(format!("shadow_theatre_{layer}.wav")),
            2,
            &bus.data,
        );
    }
    effects(dir)
}
