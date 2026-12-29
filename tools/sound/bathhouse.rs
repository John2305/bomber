//! A breathy flute, tapped porcelain bowls and plucked bass.
//! The urgent layer keeps the same triplet grid as the water drops.
use crate::{
    music::{CHANGES, TUNE},
    synth::*,
};
use std::{f32::consts::TAU, path::Path};

fn drop(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.tone(t, 0.092, f * 0.45, f * 1.24, 0.0015, 0.018, 0.72 * g);
    s.tone(t + 0.007, 0.058, f * 0.81, f * 1.93, 0.002, 0.012, 0.37 * g);
    s.air(t, 0.081, 850., 3610., 0.0009, 0.012, 0.42 * g);
}
fn splash(s: &mut Sound, t: f32, len: f32, g: f32) {
    s.air(t, len, 291., 1870., len * 0.055, len * 0.16, 0.84 * g);
    s.air(
        t + 0.01,
        len * 0.82,
        1140.,
        4930.,
        len * 0.042,
        len * 0.19,
        0.64 * g,
    );
    s.grains(t + 0.002, len * 0.76, 2140., 29, 0.29 * g);
    for j in 0..10 {
        let u = s.rng.next();
        let f = s.rng.range(390., 1860.);
        drop(
            s,
            t + len * (0.04 + 0.72 * u * u),
            f,
            (1. - 0.59 * u) * g * 0.24,
        );
        if j == 1 {
            s.wood(t + 0.023, 188., 0.067, 0.12 * g);
        }
    }
}

fn bowl(s: &mut Sound, t: f32, f: f32, g: f32) {
    // Non-harmonic bell modes die off at different rates.
    for (r, d, k) in [
        (1., 0.22, 0.88),
        (1.006, 0.28, 0.5),
        (2.722, 0.102, 0.24),
        (5.31, 0.065, 0.13),
        (7.22, 0.042, 0.052),
    ] {
        if f * r < 9400. {
            s.tone(t, 1.16, f * r * 1.002, f * r, 0.0025, d, g * k)
        }
    }
    s.shell(t, 0.48 * f, 0.137, 0.26 * g)
}
fn flute(s: &mut Sound, f: f32, len: f32, g: f32) {
    let mut phase = 0.;
    let mut air = 0.;
    s.add(0., len, |u, rng| {
        air = 0.73 * air + rng.range(-0.24, 0.24);
        let rise = 1. - 0.042 * (-47. * u).exp();
        let shake = 0.005 * (u * 34.).sin() * unit((u - 0.1) * 6.);
        phase += TAU * f * rise * (1. + shake + 0.0017 * air) / SR as f32;
        let env = unit(u * 32.) * unit((len - u) * 11.) * (1. - 0.19 * u / len);
        let body = phase.sin() + 0.19 * (2. * phase).sin() + 0.052 * (3. * phase).sin();
        g * env * (body + 0.123 * air)
    });
    s.air(0., len, 680., 3780., 0.031, len * 0.37, 0.26 * g)
}
fn melody(bus: &mut Loop, bar: usize) {
    let base = 4. * bar as f32;
    let section = bar / 8;
    let voice = section == 1 || section == 3 && bar % 8 < 4;
    let notes = TUNE[(bar / 2) % 4];
    for j in 0..8 {
        let slot = bar % 2 * 8 + j;
        let key = notes[slot];
        if key == 0 {
            continue;
        }
        let beat = base + (j / 2) as f32 + (j % 2) as f32 * (2. / 3.);
        let space = slot == 15 || notes[slot + 1] == 0;
        let len = bus.beat
            * if space {
                0.947
            } else if j % 2 == 0 {
                0.655
            } else {
                0.334
            };
        let f = hz(if section == 2 { key - 12 } else { key });
        let mut n = Sound::new(1.37, (bar * 8 + j + 169) as u32);
        if voice {
            flute(&mut n, f, len, 0.65);
            if j == 0 {
                n.string(0.006, f * 0.5, 0.68, 0.28)
            }
        } else if section == 2 {
            n.string(0.005, f, 0.84, 0.89);
            n.wood(0.007, f * 2., 0.34, 0.29);
        } else {
            bowl(&mut n, 0., f, 0.68);
            if space {
                drop(&mut n, 0.019, f, 0.17)
            }
        }
        bus.place(
            beat,
            if voice { -0.15 } else { 0.14 },
            if j == 0 { 0.71 } else { 0.59 },
            &n,
        );
        // A short reply on the far side of the room.
        if space && j >= 3 && (bar + 1) % 4 != 0 {
            let mut reply = Sound::new(1.3, (bar + j + 10) as u32);
            if voice {
                bowl(&mut reply, 0., f * 0.5, 0.64)
            } else {
                flute(&mut reply, f * 0.5, 0.36, 0.44)
            }
            bus.place(
                beat + 1. / 3.,
                if voice { 0.57 } else { -0.55 },
                0.28,
                &reply,
            );
        }
    }
}
fn strum(bus: &mut Loop, bar: usize) {
    let chord = CHANGES[bar % 8];
    let t = bar as f32 * 4.;
    let breathe = bar % 8 == 7;
    for j in 0..4 {
        if breathe && j > 0 {
            break;
        }
        let f = hz(chord[0] + [0, 12, 7, 12][j]);
        let mut bass = Sound::new(0.97, (57 + bar * 4 + j) as u32);
        bass.string(0., f, 0.75, 0.66);
        bass.tone(0.006, 0.786, f * 1.013, f, 0.027, 0.21, 0.89);
        bass.air(0.017, 0.17, 97., 950., 0.006, 0.042, 0.41);
        bus.place(
            t + j as f32,
            -0.034,
            if j % 2 == 0 { 0.57 } else { 0.21 },
            &bass,
        );
    }
    let path = if bar % 2 == 0 {
        [1, 3, 2, 4, 3, 2]
    } else {
        [2, 3, 1, 2, 4, 3]
    };
    for (j, k) in path.into_iter().enumerate() {
        if breathe && (1..5).contains(&j) {
            continue;
        }
        let mut s = Sound::new(1.24, (141 + bar * 6 + j) as u32);
        let f = hz(chord[k]);
        let dt = [1., 2., 3., 5., 8., 10.][j] / 3.;
        s.string(0.009, f, 0.75, 0.82);
        if j == 2 || (bar / 8 == 2 && j == 4) {
            bowl(&mut s, 0.003, f * 2., 0.23)
        }
        bus.place(
            t + dt,
            if j % 2 == 1 { -0.32 } else { 0.28 },
            if j == 2 { 0.33 } else { 0.214 },
            &s,
        );
    }
}

fn rhythm(bus: &mut Loop, bar: usize, urgent: bool) {
    let start = 4. * bar as f32;
    let chord = CHANGES[bar % 8];
    for j in 0..12 {
        let mut n = Sound::new(1.25, 477 + (bar * 12 + j) as u32);
        if urgent {
            if j % 3 == 0 || j % 3 == 2 {
                n.wood(
                    0.001,
                    hz(chord[1 + j / 3]),
                    0.211,
                    if j % 3 == 0 { 0.31 } else { 0.47 },
                );
                n.air(0.008, 0.17, 1040., 4970., 0.011, 0.031, 0.39);
            }
            if j % 3 == 1 {
                drop(&mut n, 0.005, hz(chord[4 - j / 3] + 12), 0.37)
            }
            if j == 0 || j == 5 || j == 9 {
                n.drum(0.001, 92., if j == 0 { 0.58 } else { 0.34 });
            }
            if bar % 4 == 3 && j > 7 {
                n.shell(0., 161. + j as f32 * 9., 0.166, 0.29)
            }
        } else {
            if j % 6 == 0 {
                n.drum(0., 71., if j == 0 { 0.63 } else { 0.43 })
            }
            if j % 6 == 3 {
                n.wood(0.003, if j == 3 { 281. } else { 228. }, 0.187, 0.49);
                n.air(0.01, 0.17, 414., 2022., 0.012, 0.039, 0.52)
            }
            if j == 2 || j == 8 || j == 11 && bar % 2 == 0 {
                drop(&mut n, 0.008, hz(chord[(bar + j) % 4 + 1] + 12), 0.32)
            }
            if j == 8 && bar % 4 == 3 {
                splash(&mut n, 0.02, 0.51, 0.24)
            }
        }
        bus.place(
            start + j as f32 / 3.,
            if j % 3 == 0 {
                0.
            } else if j % 2 == 0 {
                0.43
            } else {
                -0.35
            },
            0.71,
            &n,
        )
    }
}
fn contacts(dir: &Path) {
    let save = |name: &str, s: &mut Sound, level: f32| {
        s.finish(level);
        wave(&dir.join(format!("{name}.wav")), 1, &s.data);
    };
    let mut s = Sound::new(0.542, 341);
    // Splash as the flame arrives. The hiss peaks just after the low impact.
    splash(&mut s, 0.004, 0.176, 0.76);
    s.air(0.038, 0.428, 1360., 6590., 0.052, 0.12, 1.43);
    s.air(0.066, 0.34, 3710., 7420., 0.029, 0.117, 0.83);
    s.air(0.08, 0.31, 760., 2830., 0.053, 0.111, 0.62);
    drop(&mut s, 0.273, 1122., 0.43);
    drop(&mut s, 0.316, 758., 0.39);
    save("steam", &mut s, 0.68);
    // A pollen puff on the curtain leaves a quieter spray, with two
    // different trails of droplets to keep consecutive hits distinct.
    for (i, name) in ["water_mist", "water_drop"].into_iter().enumerate() {
        let mut s = Sound::new(0.514, 294 + i as u32);
        splash(&mut s, 0.018, 0.138, 0.34);
        s.air(0.033, 0.28, 1180., 4740., 0.053, 0.085, 0.89);
        s.air(0.057, 0.26, 400., 1810., 0.062, 0.091, 0.84);
        if i == 0 {
            drop(&mut s, 0.194, 1261., 0.43);
            drop(&mut s, 0.297, 830., 0.31);
        } else {
            drop(&mut s, 0.135, 741., 0.39);
            drop(&mut s, 0.251, 1010., 0.31);
            drop(&mut s, 0.312, 1610., 0.29);
        }
        save(name, &mut s, 0.61)
    }
    let mut p = Sound::new(0.86, 619);
    p.shell(0.001, 132., 0.242, 0.86);
    for (j, f) in [183., 361., 232., 469., 277.].into_iter().enumerate() {
        let a = [0.048, 0.104, 0.181, 0.262, 0.311][j];
        p.wood(a, f, 0.22, 1.16 - 0.14 * j as f32);
    }
    p.grains(0.012, 0.366, 720., 39, 0.37);
    splash(&mut p, 0.081, 0.449, 0.79);
    save("pail", &mut p, 0.84);
    let mut d = Sound::new(0.856, 84);
    let mut phase = 0.;
    d.add(0.012, 0.291, |u, _| {
        let f = 641. + 327. * (1. - (-54. * u).exp()) - 371. * unit((u - 0.081) * 5.);
        phase += TAU * f / SR as f32;
        (phase.sin()
            + 0.61 * (phase * 2.).sin()
            + 0.35 * (phase * 3.).sin()
            + 0.13 * (phase * 5.).sin())
            * unit(u * 141.)
            * unit((0.291 - u) * 16.)
            * (-4.7 * u).exp()
    });
    d.shell(0.002, 298., 0.21, 0.74);
    splash(&mut d, 0.106, 0.513, 0.83);
    drop(&mut d, 0.344, 591., 0.66);
    save("duck", &mut d, 0.84);
    for j in 0..3 {
        let mut foot = Sound::new(0.261, 461 + j);
        foot.tone(0., 0.13, 171., 83. + 7. * j as f32, 0.004, 0.031, 0.65);
        foot.shell(0.009, 188. + 8. * j as f32, 0.123, 0.41);
        splash(&mut foot, 0.008, 0.162, 0.84);
        save(&format!("wet_{j}"), &mut foot, 0.59)
    }
}
pub fn render(dir: &Path) {
    for urgent in [false, true] {
        let mut bus = Loop::new(108., 32);
        for b in 0..32 {
            if !urgent {
                melody(&mut bus, b);
                strum(&mut bus, b);
            }
            rhythm(&mut bus, b, urgent);
        }
        bus.room(0.92);
        bus.master(if urgent { 0.058 } else { 0.099 });
        let layer = if urgent { "tense" } else { "battle" };
        wave(&dir.join(format!("bathhouse_{layer}.wav")), 2, &bus.data);
    }
    contacts(dir)
}
