//! Tack piano, bass and a pair of hand presses. The second press locks
//! into the spaces in the first one's pattern as the clock runs down.
use crate::{
    music::{CHANGES, TUNE},
    synth::*,
};
use std::path::Path;

fn key(s: &mut Sound, t: f32, f: f32, len: f32, g: f32) {
    s.wood(t, f * 2.59, 0.058, 0.16 * g);
    // Two strings on a hammer, damped at slightly different rates.
    for (ratio, amp, life) in [
        (1., 0.68, 0.29),
        (1.0034, 0.44, 0.247),
        (2.001, 0.42, 0.161),
        (3.004, 0.18, 0.086),
        (4.012, 0.12, 0.05),
        (6.019, 0.064, 0.037),
    ] {
        s.tone(t, len, f * ratio, f * ratio, 0.003, life, g * amp);
    }
}
fn slug(s: &mut Sound, t: f32, f: f32, g: f32) {
    s.wood(t, f * 0.62, 0.069, g * 0.82);
    s.bell(t + 0.003, f * 1.53, 0.128, g * 0.42);
    s.air(t, 0.031, 1710., 7200., 0.002, 0.014, 0.52 * g)
}
fn line(bus: &mut Loop, b: usize) {
    let at = (b * 4) as f32;
    let row = TUNE[b % 8 / 2];
    let home = CHANGES[b % 8];
    for step in 0..8 {
        let note = row[8 * (b % 2) + step];
        if note == 0 {
            continue;
        }
        let mut s = Sound::new(0.81, (b * 8 + step) as u32 + 1);
        let f = hz(if b / 8 == 2 { note - 12 } else { note });
        let len = if row[(8 * (b % 2) + step + 1) % 16] == 0 {
            0.58
        } else {
            0.219
        };
        key(&mut s, 0., f, len, 1.);
        if b / 8 == 1 || b / 8 == 3 && step % 2 == 0 {
            s.string(0.019, f * 0.5, len + 0.1, 0.49);
        }
        let swing = if step % 2 == 0 { 0. } else { 0.053 };
        bus.place(
            at + 0.5 * step as f32 + swing,
            -0.16,
            if step % 4 == 0 { 0.58 } else { 0.47 },
            &s,
        );
    }
    for off in [1., 3.] {
        if off == 3. && (b % 4 == 3 || b / 8 == 2) {
            continue;
        }
        let mut s = Sound::new(0.37, b as u32 + 44);
        for j in 1..4 {
            s.string(0.013 * j as f32, hz(home[j]), 0.204, 0.24);
        }
        bus.place(at + off + 0.011, 0.39, 0.67, &s);
    }
}
fn carriage(bus: &mut Loop, b: usize, urgent: bool) {
    let at = 4. * b as f32;
    let chord = CHANGES[b % 8];
    let k = chord[0];
    let mut s = Sound::new(2., b as u32 + 237);
    if !urgent {
        for (t, p) in [(0., k), (1., k + 7)] {
            let f = hz(p);
            s.tone(t, 0.571, f * 1.016, f, 0.004, 0.178, 0.695);
            s.string(t + 0.002, f, 0.409, 0.54);
            s.drum(t, 90., 0.26);
        }
        if b % 4 == 3 {
            s.wood(1.755, 231., 0.19, 0.41)
        }
    } else {
        for i in [0, 3, 6, 8, 11, 14] {
            let u = i as f32 * 0.125;
            s.drum(u, 113., if i % 8 == 0 { 0.77 } else { 0.54 });
            s.string(u + 0.011, hz(k + 12), 0.17, 0.35);
        }
    }
    bus.place(at, 0., 0.68, &s);
    let pattern = if urgent {
        &[1, 3, 7, 9, 11, 13, 15][..]
    } else {
        &[2, 4, 10, 12][..]
    };
    for &j in pattern {
        if !urgent && b / 8 == 2 && j % 4 != 0 {
            continue;
        }
        let mut p = Sound::new(0.331, (71 + 16 * b + j) as u32);
        let up = j % 4 != 0;
        if up {
            p.air(0., 0.161, 630., 4980., 0.017, 0.061, 0.4);
            slug(&mut p, 0.021, if j % 3 == 0 { 783. } else { 864. }, 0.24)
        } else {
            p.wood(0., 251., 0.184, 0.59);
            slug(&mut p, 0.029, 499., 0.33);
        }
        bus.place(
            at + j as f32 * 0.25 + if up { 0.053 } else { 0. },
            if j < 8 { -0.42 } else { 0.33 },
            0.42,
            &p,
        );
    }
    if !urgent && b % 8 == 7 {
        let mut ping = Sound::new(0.94, 927);
        ping.bell(0., hz(76), 0.83, 0.31);
        for i in 0..6 {
            slug(
                &mut ping,
                0.086 + 0.047 * i as f32,
                574. + 33. * i as f32,
                0.12,
            )
        }
        bus.place(at + 3., 0.45, 0.62, &ping)
    }
}
fn effects(dir: &Path) {
    let save = |id: &str, s: &mut Sound, level: f32| {
        s.finish(level);
        wave(&dir.join(format!("{id}.wav")), 1, &s.data)
    };
    for i in 0..3 {
        let mut foot = Sound::new(0.183, 721 + i);
        foot.wood(0.002, 156. + 9. * i as f32, 0.143, 0.64);
        foot.air(0.014, 0.119, 414., 2723., 0.008, 0.043, 0.58);
        foot.grains(0.021, 0.063, 834. + 117. * i as f32, 6, 0.124);
        save(&format!("proof_{i}"), &mut foot, 0.49)
    }
    let mut set = Sound::new(0.321, 731);
    set.shell(0.001, 177., 0.21, 0.79);
    slug(&mut set, 0.009, 629., 0.69);
    slug(&mut set, 0.077, 891., 0.56);
    save("typeset", &mut set, 0.81);
    for gilt in [false, true] {
        let mut s = Sound::new(0.718, 928);
        for (i, f) in [326., 624., 427., 738., 562., 607.].into_iter().enumerate() {
            let at = [0.009, 0.046, 0.091, 0.134, 0.211, 0.302][i];
            slug(&mut s, at, f, 0.92 - 0.124 * i as f32)
        }
        s.grains(0.01, 0.25, 1422., 17, 0.31);
        if gilt {
            s.bell(0.078, hz(79), 0.42, 0.59);
            s.bell(0.154, hz(86), 0.51, 0.49)
        }
        save(if gilt { "type_gilt" } else { "type_loose" }, &mut s, 0.85);
    }
    // Delay the weight of the bar until the explosion has started to die away.
    let mut bar = Sound::new(0.73, 264);
    bar.air(0.007, 0.161, 237., 1843., 0.052, 0.09, 0.8);
    bar.drum(0.114, 148., 0.86);
    bar.shell(0.117, 169., 0.318, 0.93);
    bar.wood(0.118, 277., 0.261, 0.75);
    slug(&mut bar, 0.143, 554., 0.54);
    for i in 0..5 {
        slug(
            &mut bar,
            0.228 + 0.035 * i as f32,
            713. - 28. * i as f32,
            0.26 - 0.034 * i as f32,
        )
    }
    save("platen", &mut bar, 0.88)
}
pub fn render(dir: &Path) {
    for urgent in [false, true] {
        let mut bus = Loop::new(120., 32);
        for b in 0..32 {
            if !urgent {
                line(&mut bus, b)
            }
            carriage(&mut bus, b, urgent)
        }
        bus.room(0.69);
        bus.master(if urgent { 0.056 } else { 0.097 });
        let layer = if urgent { "tense" } else { "battle" };
        wave(&dir.join(format!("letterpress_{layer}.wav")), 2, &bus.data)
    }
    effects(dir)
}
