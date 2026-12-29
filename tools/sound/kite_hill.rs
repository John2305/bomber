//! Kite Hill. Wide zither strokes lead and a bamboo pipe follows their tails.
use crate::{
    music::{CHANGES, TUNE},
    synth::*,
};
use std::{f32::consts::TAU, path::Path};

// The bridge feeds the soundboard while the left hand presses the free
// side of a long string. A shallow lift at the end of a phrase is released
// before the next stroke.
fn silk(s: &mut Sound, at: f32, f: f32, len: f32, gain: f32, lift: bool) {
    let mut phase = 0.;
    let mut bridge = 0.;
    s.add(at, len, |t, _| {
        let palm = unit((len - t) / 0.084);
        let breath = if lift {
            unit((t - 0.142) / 0.083) * unit((0.429 - t) / 0.136)
        } else {
            0.
        };
        let a = f * TAU / SR as f32 * (1. + 0.013 * (-t * 56.).exp() + 0.050 * breath);
        phase += a;
        bridge += a * 2.0025;
        let nail = unit(t / 0.003) * palm;
        let body = phase.sin() + 0.22 * (-t * 3.).exp() * (3.006 * phase).sin();
        let sheen =
            0.66 * bridge.sin() + 0.15 * (bridge * 2.008).sin() + 0.08 * (bridge * 2.511).sin();
        gain * nail * ((-t * 3.6).exp() * body + (-t * 9.).exp() * sheen)
    });
    s.air(at, 0.027, 1630., 6300., 0.002, 0.008, 0.42 * gain);
    s.wood(at + 0.003, 193., 0.097, 0.11 * gain);
}
fn pipe(s: &mut Sound, f: f32, len: f32) {
    let mut p = 0.;
    s.add(0.003, len, |t, _| {
        let env = unit(t / 0.041) * unit((len - t) / 0.095);
        let vibrato = 0.0042 * unit((t - 0.123) / 0.16) * (TAU * 5.34 * t).sin();
        p += TAU * f / SR as f32 * (1. - 0.033 * (-t * 57.).exp() + vibrato);
        env * (p.sin() + env * (0.23 * (2. * p).sin() + 0.086 * (3. * p + 0.42).sin()))
    });
    s.air(0., len, 1090., 4850., 0.044, 0.31, 0.28);
}
fn song(bus: &mut Loop, bar: usize) {
    let pass = bar / 8;
    let notes = TUNE[bar % 8 / 2];
    let head = (4 * bar) as f32;
    for tick in 0..8 {
        let j = (bar % 2) * 8 + tick;
        let note = notes[j];
        if note == 0 {
            continue;
        }
        let gap = (1..=3).find(|&i| notes[(j + i) % 16] != 0).unwrap_or(3);
        let length = gap as f32 * bus.beat * 0.5;
        let mut s = Sound::new(1.54, (bar * 8 + tick + 5943) as u32);
        let f = hz(note);
        let flute = match pass {
            0 => bar % 4 == 3,
            1 => bar % 2 == 0,
            2 => true,
            _ => bar % 2 == 1,
        };
        if flute {
            pipe(&mut s, f, length * 0.99);
            if pass == 3 {
                silk(&mut s, 0.012, f * 0.5, 0.88, 0.69, false)
            }
            bus.place(head + tick as f32 * 0.5, 0.23, 0.274, &s);
        } else {
            let pitch = if pass == 1 { f * 0.5 } else { f };
            if pass == 3 && gap > 1 {
                // A quick grace note just ahead of the downstroke.
                let mut grace = Sound::new(0.24, 78);
                silk(&mut grace, 0.001, hz(note - 2), 0.206, 0.26, false);
                bus.place(head + tick as f32 * 0.5 + 128. - 0.119, -0.4, 0.59, &grace);
            }
            silk(&mut s, 0.002, pitch, length + 0.41, 1., gap > 1 && tick > 1);
            if pass == 3 {
                silk(&mut s, 0.011, pitch * 0.5, 0.74, 0.29, false)
            }
            bus.place(head + tick as f32 * 0.5, -0.23, 0.458, &s);
        }
    }
}
fn crossing(bus: &mut Loop, bar: usize) {
    let chord = CHANGES[bar % 8];
    let head = (4 * bar) as f32;
    // A low string spans the 3+3+2 pattern of the picked notes.
    for step in [0, 3, 6] {
        let mut b = Sound::new(0.88, (5997 + bar * 8 + step) as u32);
        let pitch = hz(chord[0]
            + if step == 0 {
                0
            } else if step == 3 {
                12
            } else {
                7
            });
        b.string(0.002, pitch, 0.68, 0.52);
        b.tone(0.004, 0.74, pitch * 1.027, pitch, 0.018, 0.26, 0.78);
        b.drum(0.002, 92., if step == 0 { 0.45 } else { 0.24 });
        bus.place(
            head + step as f32 * 0.5,
            -0.032,
            if step == 0 { 0.34 } else { 0.27 },
            &b,
        );
    }
    let pattern = match bar / 8 {
        0 => [1, 0, 3, 0],
        1 => [3, 2, 1, 2],
        2 => [1, 2, 4, 3],
        _ => [3, 2, 1, 4],
    };
    for (i, slot) in pattern.into_iter().enumerate() {
        if slot == 0 {
            continue;
        }
        let mut p = Sound::new(0.88, (8012 + bar * 4 + i) as u32);
        silk(&mut p, 0.002, hz(chord[slot]), 0.71, 0.81, false);
        p.air(0.002, 0.14, 663., 5660., 0.012, 0.037, 0.38);
        bus.place(
            head + i as f32 + 0.508,
            if bar % 2 == 0 { 0.53 } else { -0.46 },
            0.154,
            &p,
        )
    }
    if bar % 4 == 3 {
        // The rake crosses from the right bridge to the left.
        for (t, k) in [1, 2, 3, 4, 3, 2].into_iter().enumerate() {
            let mut p = Sound::new(0.714, 1391 + t as u32);
            silk(&mut p, 0.004, hz(chord[k] + 12), 0.68, 0.44, false);
            bus.place(
                head + 3.40 + 0.097 * t as f32,
                0.55 - 0.173 * t as f32,
                0.22,
                &p,
            )
        }
    }
}
fn pulse(bus: &mut Loop, bar: usize) {
    let head = (4 * bar) as f32;
    for i in 0..8 {
        let mut s = Sound::new(0.58, (357 + i + bar * 9) as u32);
        if matches!(i, 0 | 3 | 6) {
            s.drum(0.005, if i == 0 { 117. } else { 152. }, 0.89);
            s.shell(0.016, 242., 0.153, 0.29);
        } else {
            s.air(0.005, 0.12, 1580., 6330., 0.009, 0.046, 0.78);
            if i % 2 == 0 || bar % 4 == 3 {
                s.wood(0.005, 327., 0.117, 0.53)
            }
        }
        bus.place(
            head + i as f32 * 0.5,
            if i % 2 == 0 { -0.18 } else { 0.26 },
            0.47,
            &s,
        )
    }
    for step in [1.25, 2.25, 3.5] {
        let mut s = Sound::new(0.42, 1440 + bar as u32);
        let f = hz(CHANGES[bar % 8][1]);
        s.string(0.006, f, 0.36, 0.39);
        s.air(0.008, 0.13, 487., 3404., 0.01, 0.05, 0.59);
        bus.place(head + step, 0.4, 0.65, &s)
    }
}
fn effects(dir: &Path) {
    let save = |id: &str, s: &mut Sound, level: f32| {
        s.finish(level);
        wave(&dir.join(format!("{id}.wav")), 1, &s.data)
    };
    for i in 0..3 {
        let mut s = Sound::new(0.29, 2431 + i);
        let f = 158. + i as f32 * 13.;
        s.tone(0.002, 0.132, 1.17 * f, 0.62 * f, 0.005, 0.043, 0.51);
        s.air(0.001, 0.133, 76., 1227., 0.006, 0.047, 0.91);
        s.air(0.023, 0.141, 1480., 6254., 0.016, 0.048, 0.69);
        s.air(0.085, 0.13, 1880., 6568., 0.009, 0.047, 0.36);
        save(&format!("turf_{i}"), &mut s, 0.36);
    }
    let mut fold = Sound::new(0.508, 7043);
    for (t, amp) in [
        (0.005, 1.),
        (0.074, 0.76),
        (0.113, 0.41),
        (0.179, 0.57),
        (0.262, 0.33),
    ] {
        fold.air(t, 0.132, 1170., 8261., 0.003, 0.025, amp);
        fold.air(t + 0.003, 0.145, 321., 2136., 0.002, 0.043, amp * 0.61);
        fold.tone(t, 0.08, 354., 202., 0.003, 0.017, amp * 0.47)
    }
    save("paper_fold", &mut fold, 0.84);
    let mut reel = Sound::new(0.791, 4218);
    reel.wood(0.003, 306., 0.223, 0.73);
    reel.shell(0.039, 222., 0.153, 0.48);
    for (i, t) in [0.098, 0.144, 0.206, 0.288, 0.399].into_iter().enumerate() {
        reel.wood(t, 717. - i as f32 * 46., 0.131, 0.54 - i as f32 * 0.057)
    }
    reel.bell(0.105, 1318.5, 0.56, 0.46);
    reel.bell(0.148, 1975.5, 0.44, 0.18);
    save("spool", &mut reel, 0.9);
    // Impact stretches the string. Its pitch falls, rebounds and settles,
    // well below the bright strokes of the music. Only one hit per catch.
    for (name, f, span) in [("twang", 185., 0.62), ("twang_light", 311., 0.405)] {
        let mut s = Sound::new(span + 0.11, 109);
        s.wood(0.001, f * 0.78, 0.11, 0.36);
        // The nail-like attack cuts through the lower rolling sound.
        s.string(0.003, f * 3., 0.129, 0.54);
        s.string(0.064, f * 2., 0.185, 0.36);
        s.air(0.002, 0.059, 618., 5520., 0.002, 0.019, 0.52);
        let mut phase = 0.;
        s.add(0.008, span, |t, _| {
            let bend = 0.69 * (-t * 32.).exp() + 0.14 * (-t * 7.).exp() * (TAU * 9.1 * t).sin();
            phase += TAU * f / SR as f32 * (1. + bend);
            let body = phase.sin() + 0.49 * (2. * phase).sin();
            let wire = 0.38 * (3.007 * phase).sin() + 0.23 * (5.02 * phase).sin();
            let env = unit(t / 0.004) * unit((span - t) / 0.07) * (-t * 3.38 / span).exp();
            env * (body + (-t * 10.).exp() * wire)
        });
        save(name, &mut s, 0.91)
    }
}
pub fn render(dir: &Path) {
    for urgent in [false, true] {
        let mut bus = Loop::new(112., 32);
        for bar in 0..32 {
            if urgent {
                pulse(&mut bus, bar)
            } else {
                song(&mut bus, bar);
                crossing(&mut bus, bar)
            }
        }
        bus.room(0.62);
        bus.master(if urgent { 0.052 } else { 0.093 });
        let layer = if urgent { "tense" } else { "battle" };
        wave(&dir.join(format!("kite_hill_{layer}.wav")), 2, &bus.data)
    }
    effects(dir)
}
