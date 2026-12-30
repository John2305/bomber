//! A small jazz combo in the hall. Swung eighths run against a walking bass.
//! Short rail and ball contacts use independent material sounds.
use crate::{
    music::{CHANGES, TUNE},
    synth::*,
};
use std::{f32::consts::TAU, path::Path};

fn reed(n: &mut Sound, f: f32, len: f32, g: f32) {
    let mut p = 0.;
    let mut air = 0.;
    n.add(0., len, |u, dice| {
        air = air * 0.76 + dice.range(-0.24, 0.24);
        let lift = 1. - 0.031 * (-51. * u).exp() + 0.004 * (31. * u).sin() * unit(u * 6.);
        p += TAU * f / SR as f32 * lift;
        let v = p.sin() + 0.45 * (p * 3.).sin() + 0.114 * (p * 5.).sin() + 0.072 * (p * 2.).sin();
        (v + 0.038 * air) * g * unit(u * 49.) * unit((len - u) * 13.) * (-1.22 * u / len).exp()
    });
    n.air(0., 0.19, 540., 3400., 0.012, 0.043, g * 0.36)
}

fn bars(n: &mut Sound, f: f32, len: f32, g: f32) {
    let mut p = 0.;
    n.add(0., len, |u, _| {
        let m = 0.87 + 0.13 * (33. * u).cos();
        p += TAU * f / SR as f32;
        let upper =
            (p * 4.008).sin() * 0.22 * (-8. * u).exp() + (p * 3.).sin() * 0.08 * (-7. * u).exp();
        (p.sin() + upper) * m * g * unit(u * 211.) * unit((len - u) * 10.) * (-3.65 * u / len).exp()
    });
    n.wood(0.006, f * 0.5, 0.115, g * 0.38)
}

fn band(bus: &mut Loop, bar: usize) {
    let t = bar as f32 * 4.;
    let row = CHANGES[bar % 8];
    let next = CHANGES[(bar + 1) % 8][0];
    let phrase = TUNE[bar / 2 % 4];
    let part = bar / 8;
    let solo = part == 2;
    let lead = part == 1 || part == 3 && bar % 2 == 1;
    for step in 0..8 {
        let k = phrase[bar % 2 * 8 + step];
        if k == 0 {
            continue;
        }
        let start = t + (step / 2) as f32 + (step % 2) as f32 * 0.652;
        let held = step == 7 || phrase[bar % 2 * 8 + step + 1] == 0;
        let f = hz(if solo || lead { k - 12 } else { k });
        let mut n = Sound::new(1.42, (bar * 8 + step + 210) as u32);
        if lead {
            reed(&mut n, f, if held { 0.49 } else { 0.262 }, 0.87);
            if step == 0 && part == 3 {
                bars(&mut n, f * 2., 1.1, 0.51)
            }
        } else if solo {
            n.string(0.006, f, if held { 0.88 } else { 0.42 }, 0.86);
            n.wood(0.008, f * 2., 0.125, 0.29);
        } else {
            bars(&mut n, f, if held { 1.32 } else { 0.88 }, 0.93);
            if part == 3 {
                reed(&mut n, f * 0.5, 0.24, 0.32)
            }
        }
        bus.place(
            start,
            if lead { -0.19 } else { 0.13 },
            if step == 0 { 0.72 } else { 0.58 },
            &n,
        );
        if !held && step == 2 && bar % 2 == 0 {
            bus.place(start + 0.32, -0.48, 0.063, &n);
        }
    }
    // Stop the walking line on a break; a chromatic pickup leads into the next bar.
    let line = if bar % 8 == 7 {
        [row[0], 0, 0, next + 1]
    } else if bar % 2 == 1 {
        [row[0], row[2] - 12, row[0] + 7, next + 1]
    } else {
        [row[0], row[0] + 7, row[0] + 12, next - 1]
    };
    for (j, key) in line.into_iter().enumerate() {
        if key == 0 {
            continue;
        }
        let mut n = Sound::new(0.91, (bar * 4 + j + 251) as u32);
        let f = hz(key);
        n.tone(0., 0.77, f * 1.017, f, 0.016, 0.184, 1.);
        n.tone(0.004, 0.46, f * 2.018, f * 2., 0.026, 0.141, 0.39);
        n.string(0., f, 0.61, 0.32);
        n.air(0.002, 0.096, 410., 1330., 0.004, 0.021, 0.29);
        bus.place(t + j as f32, -0.08, if j == 0 { 0.75 } else { 0.55 }, &n);
    }
    let pattern = if solo {
        [0.65, 1., 3.65]
    } else if bar % 2 == 0 {
        [0.65, 2., 3.65]
    } else {
        [0., 1.65, 2.65]
    };
    for (j, dt) in pattern.into_iter().enumerate() {
        let mut n = Sound::new(0.86, (bar * 3 + j + 125) as u32);
        for (i, key) in row[1..].iter().enumerate() {
            let f = hz(*key);
            let delay = 0.009 * i as f32;
            n.string(delay, f, 0.39, 0.49);
            n.tone(delay, 0.48, f * 0.998, f, 0.012, 0.097, 0.366);
        }
        bus.place(
            t + dt,
            if j == 1 { 0.36 } else { -0.37 },
            if j == 0 { 0.38 } else { 0.266 },
            &n,
        )
    }
}
fn swing(bus: &mut Loop, bar: usize, urgent: bool) {
    let start = bar as f32 * 4.;
    for j in 0..12 {
        let mut s = Sound::new(0.62, 1053 + (bar * 12 + j) as u32);
        let k = j % 3;
        if urgent {
            if j == 0 || j == 8 {
                s.drum(0.002, 76., 0.77);
            }
            if k == 2 || k == 0 {
                s.string(
                    0.,
                    hz(CHANGES[bar % 8][j / 3 + 1] + 12),
                    0.18,
                    if k == 0 { 0.24 } else { 0.49 },
                );
                s.air(0., 0.11, 2100., 5320., 0.003, 0.023, 0.38)
            }
            if matches!(j, 3 | 9) || (bar % 4 == 3 && j > 7) {
                s.drum(0.01, 186. - (j as f32 * 6.), 0.42);
                s.wood(0., 197., 0.106, 0.42);
            }
        } else {
            if matches!(j, 0 | 6) {
                s.drum(0., 64., if j == 0 { 0.86 } else { 0.52 });
            }
            if matches!(j, 3 | 9) {
                s.air(0., 0.24, 265., 1190., 0.012, 0.053, 0.52);
                s.air(0.017, 0.29, 1290., 4300., 0.069, 0.074, 0.83);
                s.tone(0.009, 0.141, 219., 171., 0.004, 0.035, 0.24);
            }
            if matches!(j, 0 | 3 | 5 | 6 | 9 | 11) {
                let g = if k == 2 { 0.17 } else { 0.27 };
                s.air(0.005, 0.17, 3040., 6240., 0.006, 0.04, g);
                s.grains(0.001, 0.056, 2870., 8, g * 0.42)
            }
            if bar % 4 == 3 && j == 11 {
                s.drum(0.001, 141., 0.48);
            }
        }
        bus.place(
            start + j as f32 / 3.,
            if k == 2 { -0.36 } else { 0.08 },
            0.74,
            &s,
        )
    }
}

pub fn render(dir: &Path) {
    for urgent in [false, true] {
        let mut bus = Loop::new(116., 32);
        for b in 0..32 {
            if !urgent {
                band(&mut bus, b)
            }
            swing(&mut bus, b, urgent)
        }
        bus.room(0.49);
        bus.master(if urgent { 0.067 } else { 0.107 });
        let layer = if urgent { "tense" } else { "battle" };
        wave(&dir.join(format!("cue_hall_{layer}.wav")), 2, &bus.data);
    }
    contacts(dir);
}

// Simulate a hard ball on a wooden rail, several balls separating on
// felt, and a muted sole. Keep rail ticks shorter than two adjacent bends.
fn ball(s: &mut Sound, a: f32, f: f32, g: f32) {
    s.wood(a, f * 0.42, 0.071, 0.82 * g);
    s.tone(a, 0.087, f * 1.03, f, 0.0007, 0.012, 0.82 * g);
    s.tone(
        a + 0.001,
        0.065,
        f * 2.093,
        f * 2.08,
        0.0005,
        0.008,
        0.56 * g,
    );
    s.air(a, 0.049, 1130., 4700., 0.0004, 0.008, 0.88 * g);
}
fn contacts(dir: &Path) {
    let save = |name: &str, s: &mut Sound, level: f32| {
        s.finish(level);
        wave(&dir.join(format!("{name}.wav")), 1, &s.data);
    };
    for (name, f) in [("rail", 760.), ("rail_light", 1070.)] {
        let mut s = Sound::new(0.284, 114);
        s.wood(0., 168., 0.255, 0.86);
        ball(&mut s, 0.004, f, 1.);
        ball(&mut s, 0.052, f * 0.77, 0.62);
        s.air(0.022, 0.174, 260., 1460., 0.031, 0.043, 0.62);
        save(name, &mut s, 0.93);
    }
    for (name, gold) in [("rack", false), ("rack_gold", true)] {
        let mut s = Sound::new(0.87, 257);
        s.shell(0.003, 147., 0.25, 0.87);
        for (a, f, g) in [
            (0.014, 1346., 0.81),
            (0.065, 740., 1.),
            (0.092, 1013., 0.59),
            (0.173, 825., 0.48),
            (0.286, 904., 0.31),
        ] {
            ball(&mut s, a, f, g);
        }
        s.air(0.09, 0.39, 285., 1210., 0.053, 0.15, 0.38);
        if gold {
            s.bell(0.044, hz(81), 0.76, 0.55);
            s.bell(0.093, hz(86), 0.73, 0.46);
        }
        save(name, &mut s, 0.83)
    }
    for j in 0..3 {
        let mut s = Sound::new(0.248, 811 + j);
        s.tone(0.004, 0.115, 133., 81. + 4. * j as f32, 0.011, 0.036, 0.51);
        s.air(0.001, 0.12, 142., 853., 0.009, 0.043, 1.);
        s.air(0.019, 0.161, 659., 2120., 0.021, 0.034, 0.71);
        s.grains(0.019, 0.084, 945., 9, 0.136);
        save(&format!("felt_{j}"), &mut s, 0.56)
    }
}
