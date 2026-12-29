//! A swinging crossing for two sets of concertina reeds, bass and guitar.
use crate::{
    music::{CHANGES, TUNE},
    synth::*,
};
use std::{f32::consts::TAU, path::Path};

// Two reeds under one key. They open at slightly different pressures and
// beat against one another. A release lets air out between the notes.
fn bellows(s: &mut Sound, f: f32, len: f32, draw: bool) {
    let mut phase = 0.;
    let mut other = 0.;
    let air = if draw { 0.036 } else { 0.018 };
    s.add(0.004, len, |t, _| {
        let head = unit(t / air);
        let tail = unit((len - t) / 0.074);
        let pressure = head * tail;
        let ff = TAU * f / SR as f32 * (1. - 0.012 * (-t * 44.).exp());
        phase += ff;
        other += ff + TAU * 2.65 / SR as f32;
        let voice = |p: f32| {
            p.sin()
                + pressure
                    * (0.42 * (2. * p + 0.3).sin()
                        + 0.27 * (3. * p).sin()
                        + 0.115 * (4. * p).sin()
                        + 0.098 * (5. * p - 0.9).sin()
                        + 0.056 * (7. * p).sin())
        };
        let air = if draw {
            1. - 0.24 * unit(t / len)
        } else {
            0.69 + 0.31 * unit(t / len)
        };
        pressure * air * (0.78 * voice(phase) + 0.37 * unit((t - 0.008) / 0.035) * voice(other))
    });
    s.air(0.005, len, 860., 4370., air, 0.15, 0.23);
    s.wood(0.002, 768., 0.04, 0.145);
}

fn sway(beat: usize) -> f32 {
    (beat / 2) as f32 + if beat % 2 == 0 { 0. } else { 0.596 }
}

fn melody(bus: &mut Loop, bar: usize) {
    let pass = bar / 8;
    let start = (bar * 4) as f32;
    let notes = TUNE[bar % 8 / 2];
    for tick in 0..8 {
        let i = (bar % 2) * 8 + tick;
        let key = notes[i];
        if key == 0 {
            continue;
        }
        let span = (1..=3).find(|&n| notes[(i + n) % 16] != 0).unwrap_or(3);
        let length = (sway(tick + span) - sway(tick)) * bus.beat;
        let f = hz(if pass == 1 { key - 12 } else { key });
        let mut s = Sound::new(1.22, (970 + bar * 8 + tick) as u32);
        let (pan, gain) = if pass == 2 || (pass == 1 && bar % 2 == 1) {
            // The second phrase echoes on the lower strings.
            s.string(0.004, f, length, 0.86);
            s.string(0.016, f * 1.0035, length, 0.65);
            s.wood(0.009, 2.1 * f, 0.061, 0.16);
            if span >= 2 {
                s.string(0.57 * bus.beat, f * 0.5, 0.38, 0.47)
            }
            (0.24, 0.56)
        } else {
            bellows(&mut s, f, length * 0.96, (bar + tick / 4) % 2 == 1);
            if pass == 3 && span > 1 {
                s.string(0.018, f * 0.5, 0.51, 0.43)
            }
            (-0.16, 0.37)
        };
        bus.place(start + sway(tick), pan, gain, &s);
    }
}
fn rhythm(bus: &mut Loop, bar: usize) {
    let from = (bar * 4) as f32;
    let chord = CHANGES[bar % 8];
    for step in 0..4 {
        let mut s = Sound::new(0.88, (267 + bar * 4 + step) as u32);
        let bass = step % 2 == 0;
        if bass {
            let f = hz(chord[0] + if step == 0 { 0 } else { 7 });
            s.string(0.006, f, 0.73, 0.83);
            s.tone(0.003, 0.82, 1.026 * f, f, 0.023, 0.32, 0.72);
            s.tone(0.009, 0.69, 2.01 * f, 2. * f, 0.018, 0.155, 0.37);
        } else {
            // Reverse direction on the answering strum.
            for n in 0..4 {
                let pos = if step == 1 { n + 1 } else { 4 - n };
                let t = (n as f32) * 0.013;
                s.string(t, hz(chord[pos]), 0.29, 0.31);
            }
            s.air(0.004, 0.12, 430., 2800., 0.015, 0.044, 0.49)
        }
        bus.place(
            from + step as f32,
            if bass { -0.04 } else { 0.37 },
            if bass { 0.46 } else { 0.38 },
            &s,
        );
    }
}
fn rigging(bus: &mut Loop, bar: usize, urgent: bool) {
    let at = (bar * 4) as f32;
    let fill = bar % 4 == 3;
    let hits = match (urgent, fill) {
        (false, false) => &[0, 2, 4, 6][..],
        (false, true) => &[0, 2, 4, 5, 6],
        (true, false) => &[1, 3, 5, 7],
        (true, true) => &[1, 2, 3, 5, 6, 7],
    };
    for &step in hits {
        let mut s = Sound::new(0.64, (9273 + bar * 8 + step) as u32);
        if urgent {
            let f = [171., 227., 194., 256.][step / 2];
            s.drum(0.001, f, 0.55);
            s.wood(0.01, f * 1.84, 0.175, 0.84);
            s.air(0.004, 0.12, 670., 4465., 0.004, 0.05, 0.59);
            if fill && step == 7 {
                s.drum(0.185 * bus.beat, 127., 0.5)
            }
        } else if step % 4 == 0 {
            s.drum(0.001, 115., 0.74);
            s.wood(0.014, 138., 0.183, 0.51);
        } else {
            s.wood(0.004, 322., 0.176, 0.47);
            s.wood(0.022, 573., 0.116, 0.34);
            s.air(0.02, 0.18, 876., 6132., 0.028, 0.047, 0.81)
        }
        let pan = if step % 2 == 0 {
            -0.19
        } else if step < 4 {
            -0.52
        } else {
            0.46
        };
        let amp = if urgent {
            if step == 3 || step == 7 { 0.5 } else { 0.37 }
        } else if bar / 8 == 2 {
            0.24
        } else {
            0.44
        };
        bus.place(at + sway(step), pan, amp, &s);
    }
    if urgent {
        let chord = CHANGES[bar % 8];
        for i in 0..4 {
            let mut s = Sound::new(0.42, 32);
            let root = hz(chord[0] + 12);
            s.string(0.003, root, 0.29, 0.77);
            s.wood(0.009, root, 0.086, 0.28);
            bus.place(
                at + i as f32,
                0.12,
                if i % 2 == 0 { 0.38 } else { 0.28 },
                &s,
            );
        }
    }
}
fn render_effects(dir: &Path) {
    let save = |id: &str, s: &mut Sound, level: f32| {
        s.finish(level);
        wave(&dir.join(format!("{id}.wav")), 1, &s.data)
    };
    for i in 0..3 {
        let mut s = Sound::new(0.38, 1006 + i);
        let f = 161. + (i as f32) * 9.;
        s.wood(0.002, f, 0.227, 0.59);
        s.wood(0.048, 0.69 * f, 0.276, 0.39);
        s.tone(0.008, 0.32, 0.72 * f, 0.57 * f, 0.019, 0.097, 0.37);
        s.wood(0.023, 2.3 * f, 0.069, 0.16);
        s.air(0.012, 0.185, 269., 1915., 0.017, 0.045, 0.62);
        s.tone(0.049, 0.125, f * 2.97, f * 2.46, 0.032, 0.041, 0.15);
        save(&format!("plank_{i}"), &mut s, 0.39);
    }
    let mut net = Sound::new(0.65, 790);
    net.wood(0.003, 216., 0.171, 0.82);
    net.wood(0.045, 328., 0.227, 0.48);
    net.air(0.018, 0.31, 231., 3428., 0.029, 0.097, 0.83);
    net.grains(0.014, 0.267, 1392., 26, 0.31);
    for (dt, f) in [(0.117, 523.), (0.177, 468.), (0.213, 287.)] {
        net.tone(dt, 0.11, f * 0.62, f, 0.009, 0.025, 0.27);
    }
    save("fish_crate", &mut net, 0.81);
    let mut bell = Sound::new(0.914, 692);
    bell.shell(0.003, 167., 0.243, 0.69);
    bell.air(0.012, 0.224, 433., 3605., 0.012, 0.093, 0.68);
    for (ratio, amp) in [
        (1., 0.48),
        (1.997, 0.2),
        (2.757, 0.23),
        (4.21, 0.135),
        (5.44, 0.07),
    ] {
        let f = 783.99 * ratio;
        bell.tone(0.103, 0.781, f, f, 0.003, 0.26 / ratio.sqrt(), amp);
        bell.tone(
            0.199,
            0.628,
            f * 1.501,
            f * 1.501,
            0.007,
            0.222 / ratio.sqrt(),
            amp * 0.64,
        )
    }
    save("buoy_bell", &mut bell, 0.92);
    // Small slaps below the boards, separate from the music fader.
    for k in 0..2 {
        let mut swell = Sound::new(1.94, 517 + k);
        let offset = 0.063 * k as f32;
        swell.air(0.001, 1.74, 45., 386., 0.41, 0.53, 1.06);
        swell.air(0.23 + offset, 1.02, 167., 1293., 0.201, 0.31, 0.69);
        swell.air(0.45 + offset, 1.32, 644., 3663., 0.15, 0.33, 0.38);
        swell.air(0.093, 0.53, 184., 1626., 0.022, 0.16, 0.45);
        swell.air(0.607 + offset, 0.77, 182., 3540., 0.045, 0.216, 0.39);
        let mut rng = Dice(2813 + k);
        for i in 0..22 {
            let f = rng.range(310., 1610.);
            let t = 0.36 + i as f32 * 0.038 + offset;
            let a = rng.range(0.024, 0.13) * (1. - i as f32 / 24.);
            swell.tone(t, 0.076, f * 0.54, f, 0.004, 0.017, a);
        }
        save(&format!("lapping_{k}"), &mut swell, 0.63)
    }
}
pub fn render(dir: &Path) {
    for urgent in [false, true] {
        let mut bus = Loop::new(108., 32);
        for bar in 0..32 {
            if !urgent {
                melody(&mut bus, bar);
                rhythm(&mut bus, bar);
            }
            rigging(&mut bus, bar, urgent)
        }
        bus.room(0.54);
        bus.master(if urgent { 0.049 } else { 0.094 });
        let layer = if urgent { "tense" } else { "battle" };
        wave(&dir.join(format!("dockyard_{layer}.wav")), 2, &bus.data)
    }
    render_effects(dir)
}
