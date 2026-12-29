//! After the rain. Hammered bronze, a low clarinet and soft wire brushes.
use crate::{
    music::{CHANGES, TUNE},
    synth::*,
};
use std::{f32::consts::TAU, path::Path};

// The rim and the tone field ring at different rates. The second contact
// belongs to the finger coming off the rim, quieter than the first tap.
fn pan_drum(s: &mut Sound, at: f32, f: f32, level: f32, duration: f32) {
    for (k, a, d) in [
        (1., 0.91, 0.328),
        (1.004, 0.26, 0.27),
        (2.006, 0.34, 0.225),
        (3.012, 0.25, 0.152),
        (3.84, 0.144, 0.075),
        (5.35, 0.072, 0.045),
    ] {
        s.tone(at, duration, f * k * 1.009, f * k, 0.003, d, level * a)
    }
    s.air(at, 0.095, 431., 4114., 0.002, 0.012, level * 0.31);
    s.tone(at + 0.014, 0.131, 147., 113., 0.002, 0.04, level * 0.24);
}
fn clarinet(s: &mut Sound, f: f32, len: f32, rise: bool) {
    let mut p = 0.;
    let mut reed = 0.;
    s.add(0.003, len, |t, rng| {
        let h = unit(t / 0.043) * unit((len - t) / 0.073);
        let swell = if rise {
            0.78 + 0.22 * t / len
        } else {
            1. - 0.24 * t / len
        };
        let bend = 0.005 * unit((t - 0.09) / 0.16) * (TAU * 5.21 * t).sin();
        p += TAU * f / SR as f32 * (1. + bend - 0.023 * (-t * 33.).exp());
        reed = reed * 0.79 + rng.range(-0.013, 0.013);
        let body = p.sin()
            + h * (0.41 * (3. * p + 0.15).sin() + 0.158 * (5. * p).sin() + 0.061 * (7. * p).sin());
        h * swell * (body + 0.077 * (2. * p).sin() + reed)
    });
    s.air(0.001, len * 0.69, 710., 2664., 0.023, 0.16, 0.18);
    s.wood(0.002, 481., 0.08, 0.114);
}
fn eighth(tick: usize) -> f32 {
    (tick / 2) as f32 + if tick % 2 == 1 { 2. / 3. } else { 0. }
}
fn melody(bus: &mut Loop, bar: usize) {
    let head = 4. * bar as f32;
    let pass = bar / 8;
    let notes = TUNE[bar % 8 / 2];
    for step in 0..8 {
        let i = bar % 2 * 8 + step;
        let key = notes[i];
        if key == 0 {
            continue;
        }
        let mut line = Sound::new(1.36, (7001 + bar * 8 + step) as u32);
        let gap = (1..=3).find(|&k| notes[(i + k) % 16] != 0).unwrap_or(3);
        let len = (eighth(step + gap) - eighth(step)) * bus.beat;
        let f = hz(key);
        let start = head + eighth(step);
        if pass == 1 || (pass == 3 && bar % 2 == 0) || (pass == 0 && bar % 4 == 3) {
            clarinet(&mut line, f * 0.5, len * 0.985, bar % 2 == 0);
            if pass == 3 {
                pan_drum(&mut line, 0.017, f, 0.56, 0.61)
            }
            bus.place(start, 0.21, 0.334, &line);
        } else {
            pan_drum(&mut line, 0.003, f, 1., len + 0.385);
            if pass == 2 && gap > 1 {
                pan_drum(&mut line, len * 0.68, f * 0.5, 0.49, 0.51)
            }
            bus.place(start, -0.247, 0.474, &line)
        }
    }
}
fn bass(bus: &mut Loop, bar: usize) {
    let head = 4. * bar as f32;
    let notes = CHANGES[bar % 8];
    for tick in 0..4 {
        let mut s = Sound::new(0.98, (1604 + bar * 4 + tick) as u32);
        if tick % 2 == 0 {
            let f = hz(if tick == 0 {
                notes[0]
            } else if bar % 2 == 1 {
                notes[0] + 7
            } else {
                notes[0] + 12
            });
            s.string(0.005, f, 0.74, 0.52);
            s.tone(0.007, 0.89, 1.03 * f, f, 0.044, 0.36, 0.92);
            s.tone(0.003, 0.63, 2.07 * f, 2. * f, 0.014, 0.166, 0.36);
            s.drum(0.005, 91., 0.34);
            bus.place(head + tick as f32, -0.044, 0.39, &s)
        } else {
            for part in 0..3 {
                let pitch = if tick == 1 {
                    notes[part + 1]
                } else {
                    notes[4 - part]
                };
                let t = part as f32 * 0.021;
                s.string(t, hz(pitch), 0.257, 0.45);
                s.tone(t, 0.34, hz(pitch), hz(pitch), 0.035, 0.138, 0.224)
            }
            bus.place(head + tick as f32 - 0.33, 0.36, 0.27, &s);
        }
    }
    if bar % 4 == 3 {
        for (i, k) in [3, 2, 1].into_iter().enumerate() {
            let mut s = Sound::new(0.66, 613 + i as u32);
            pan_drum(&mut s, 0.003, hz(notes[k] + 12), 0.43, 0.643);
            bus.place(head + 3. + i as f32 / 3., 0.53 - 0.095 * i as f32, 0.39, &s)
        }
    }
}
fn brushes(bus: &mut Loop, bar: usize, urgent: bool) {
    let head = 4. * bar as f32;
    for tick in 0..12 {
        let mut s = Sound::new(0.58, (3341 + bar * 12 + tick) as u32);
        let beat = tick % 3;
        if urgent {
            if tick == 0 || tick == 6 {
                s.drum(0.001, 132., 0.74)
            } else if beat == 0 || tick == 5 || (bar % 4 == 3 && tick > 8) {
                s.shell(0.001, 228., 0.209, 0.47);
                s.air(0.001, 0.17, 533., 5344., 0.005, 0.037, 0.87);
                s.tone(0.003, 0.183, 274., 209., 0.002, 0.053, 0.53)
            } else if beat == 2 {
                s.grains(0.001, 0.119, 2004., 23, 0.22);
                s.air(0.002, 0.108, 1307., 6109., 0.007, 0.049, 0.67)
            } else {
                continue;
            }
        } else if beat == 0 {
            s.air(0.001, 0.389, 912., 5644., 0.111, 0.188, 0.61);
            s.air(0.109, 0.209, 385., 4302., 0.046, 0.092, 0.47);
            if tick == 3 || tick == 9 {
                s.wood(0.001, 297., 0.122, 0.48)
            }
        } else if beat == 2 {
            s.air(0.002, 0.17, 1012., 5706., 0.008, 0.044, 0.54);
            s.grains(0.002, 0.109, 2463., 24, 0.124)
        } else {
            continue;
        }
        let pan = if tick < 6 { -0.30 } else { 0.31 };
        bus.place(
            head + tick as f32 / 3.,
            pan,
            if urgent { 0.48 } else { 0.201 },
            &s,
        );
    }
}

// A bubble under a raindrop rises sharply. Keep the ring of the tile short.
fn drop(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.air(t, 0.097, 711., 6302., 0.001, 0.021, 0.61 * g);
    s.tone(t + 0.008, 0.126, 0.56 * f, f, 0.003, 0.029, g);
    s.tone(t + 0.011, 0.165, 1.33 * f, 1.99 * f, 0.003, 0.017, 0.22 * g);
    s.tone(t + 0.014, 0.183, 493., 485., 0.007, 0.055, 0.34 * g)
}
fn effects(dir: &Path) {
    let save = |n: &str, s: &mut Sound, peak: f32| {
        s.finish(peak);
        wave(&dir.join(format!("{n}.wav")), 1, &s.data)
    };
    for i in 0..3 {
        let f = 237. + i as f32 * 19.;
        let mut shoe = Sound::new(0.31, 4471 + i);
        shoe.shell(0.003, f, 0.156, 0.61);
        shoe.tone(0.01, 0.174, 138., 93., 0.004, 0.041, 0.52);
        shoe.air(0.009, 0.139, 473., 3775., 0.014, 0.041, 0.65);
        shoe.air(0.058, 0.125, 2378., 7057., 0.007, 0.047, 0.52);
        drop(&mut shoe, 0.035, 1346. + i as f32 * 101., 0.185);
        save(&format!("slate_{i}"), &mut shoe, 0.366)
    }
    // The toe scrapes wet slate before the shell starts turning. The rising
    // squeak clears the low note of a placement even in a quick exchange.
    let mut kick = Sound::new(0.37, 5979);
    kick.air(0., 0.116, 409., 3609., 0.013, 0.026, 0.91);
    kick.shell(0.013, 326., 0.147, 0.92);
    kick.drum(0.016, 128., 1.22);
    kick.tone(0.031, 0.111, 506., 1484., 0.012, 0.035, 0.51);
    kick.air(0.036, 0.149, 1240., 4226., 0.018, 0.045, 0.84);
    drop(&mut kick, 0.096, 1417., 0.31);
    save("slate_kick", &mut kick, 0.90);
    let mut jar = Sound::new(0.561, 4888);
    jar.shell(0.002, 361., 0.183, 0.65);
    jar.air(0.007, 0.174, 826., 5877., 0.003, 0.038, 0.82);
    jar.grains(0.015, 0.264, 1961., 39, 0.41);
    for (t, f, g) in [
        (0.013, 1223., 0.56),
        (0.072, 810., 0.41),
        (0.14, 1577., 0.32),
        (0.23, 1037., 0.29),
        (0.347, 693., 0.165),
    ] {
        jar.shell(t, f, 0.136, g);
        jar.tone(
            t + 0.004,
            0.164,
            f * 1.346,
            f * 1.33,
            0.002,
            0.032,
            g * 0.76,
        )
    }
    save("wet_jar", &mut jar, 0.84);
    let mut lamp = Sound::new(0.763, 8821);
    lamp.wood(0.004, 247., 0.25, 0.55);
    lamp.air(0.02, 0.29, 752., 4558., 0.038, 0.094, 0.76);
    lamp.air(0.061, 0.12, 1081., 5588., 0.003, 0.03, 0.65);
    lamp.string(0.087, 369.99, 0.416, 0.54);
    lamp.bell(0.135, 1108.7, 0.534, 0.62);
    lamp.bell(0.221, 1479.9, 0.46, 0.37);
    save("gold_lamp", &mut lamp, 0.93);
    for (name, f, amp) in [("ridge_stop", 187., 0.88), ("ridge_light", 297., 0.74)] {
        let mut foam = Sound::new(0.67, 4719);
        foam.shell(0.001, f, 0.213, 0.92);
        foam.tone(0.004, 0.247, 0.97 * f, 0.66 * f, 0.004, 0.053, 0.65);
        foam.air(0.018, 0.25, 251., 2603., 0.013, 0.073, 0.88);
        foam.air(0.014, 0.332, 1024., 7088., 0.027, 0.094, 0.83);
        for (t, p, g) in [
            (0.048, 4.6, 0.57),
            (0.106, 7.9, 0.37),
            (0.131, 3.8, 0.31),
            (0.223, 5.3, 0.33),
            (0.32, 6.5, 0.22),
        ] {
            drop(&mut foam, t, f * p, g)
        }
        save(name, &mut foam, amp)
    }
    for i in 0..2 {
        let mut drip = Sound::new(1.51, 702 + i);
        let offsets = if i == 0 {
            [
                (0., 855., 1.),
                (0.119, 1312., 0.41),
                (0.567, 914., 0.76),
                (0.838, 1769., 0.31),
            ]
        } else {
            [
                (0., 1263., 0.83),
                (0.341, 708., 0.67),
                (0.579, 1037., 0.75),
                (1.129, 865., 0.67),
            ]
        };
        for (t, f, g) in offsets {
            drop(&mut drip, t, f, g);
            drip.air(t, 0.264, 147., 1727., 0.023, 0.061, 0.28 * g)
        }
        save(&format!("gutter_{i}"), &mut drip, 0.61)
    }
}

pub fn render(dir: &Path) {
    for urgent in [false, true] {
        let mut bus = Loop::new(120., 32);
        for bar in 0..32 {
            if !urgent {
                melody(&mut bus, bar);
                bass(&mut bus, bar);
            }
            brushes(&mut bus, bar, urgent)
        }
        bus.room(0.72);
        bus.master(if urgent { 0.051 } else { 0.094 });
        let layer = if urgent { "tense" } else { "battle" };
        wave(&dir.join(format!("rooftops_{layer}.wav")), 2, &bus.data)
    }
    effects(dir)
}
