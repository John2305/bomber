//! Two arrangements of the island tune. The fast layer shares the downbeat
//! and the same circular room as the band for an uninterrupted transition.
use crate::{
    music::{CHANGES, TUNE},
    synth::{Loop, SR, Sound, hz, unit, wave},
};
use std::{f32::consts::TAU, path::Path};

// A struck pair of strings on a small sounding board. Lightly detune the
// second course and stop the high modes early, away from the gem cues.
fn courses(s: &mut Sound, f: f32, len: f32) {
    s.string(0., f, len, 0.66);
    s.string(0.009, f * 0.997, len, 0.46);
    s.wood(0., f * 0.5, 0.115, 0.37);
    s.tone(0.004, len, f * 1.005, f, 0.003, len * 0.31, 0.37);
    s.tone(0.002, len, f * 2.017, f * 2.008, 0.002, len * 0.105, 0.28);
}

// The air column fills after the tongue attack, bending into the note.
fn reed(s: &mut Sound, f: f32, len: f32) {
    let mut phase: f32 = 0.;
    let step = f * TAU / SR as f32;
    s.add(0., len, |t, _| {
        let breath = unit(t / 0.031) * unit((len - t) / 0.069);
        let pressure = breath * (0.84 + 0.16 * (-t * 13.).exp());
        let air = phase.sin() + 0.18 * (3. * phase).sin() + 0.09 * (2. * phase).sin();
        phase += step * (1. - 0.024 * (-t * 58.).exp() + 0.003 * (t * 31.).sin());
        pressure * air
    });
    s.air(0., len, 445., 3410., 0.016, len * 0.53, 0.34);
    s.shell(0., f * 0.5, 0.09, 0.29);
}

fn song(bus: &mut Loop, bar: usize, river: bool) {
    let line = TUNE[bar % 8 / 2];
    let pass = bar / 8;
    let side = if bar.is_multiple_of(2) { -0.27 } else { 0.27 };
    for j in 0..8 {
        let i = (bar % 2) * 8 + j;
        let key = line[i];
        if key == 0 || (pass == 2 && j > 4 && bar % 2 == 1) {
            continue;
        }
        let space = (1..=3).find(|d| line[(i + d) % 16] != 0).unwrap_or(3);
        let n = (bar * 4) as f32 + j as f32 * 0.5;
        let at = n + if river && j % 2 == 1 { 0.127 } else { 0. };
        let accent = if j == 0 || j == 3 { 1. } else { 0.83 };
        let f = hz(if pass == 2 { key - 12 } else { key });
        let len = (space as f32 * 0.5 * bus.beat).min(0.76);
        let mut voice = Sound::new(len + 0.44, (3251 + bar * 8 + j) as u32);
        if river {
            // Partners on opposite banks answer in alternating bars.
            let pipe = match pass {
                0 => bar % 2 == 0,
                1 => j >= 4,
                2 => bar % 2 == 1,
                _ => j < 5,
            };
            if pipe {
                reed(&mut voice, f, len * 0.82);
                bus.place(at, side, 0.51 * accent, &voice);
            } else {
                voice.wood(0., f, len + 0.28, 0.91);
                voice.shell(0.008, f * 0.5, 0.148, 0.41);
                bus.place(at, -side, 0.79 * accent, &voice);
            }
        } else {
            courses(&mut voice, f, len + 0.29);
            if pass == 1 && j < 4 || pass == 3 && bar % 2 == 0 {
                voice.bell(0.024, f * 0.5, len + 0.37, 0.47);
            }
            bus.place(at, side * 0.53, 0.63 * accent, &voice);
            if pass >= 2 && space > 1 {
                bus.place(at + 0.75, -side * 1.4, 0.17, &voice);
            }
        }
    }
}

fn strings(bus: &mut Loop, bar: usize, river: bool) {
    let chord = CHANGES[bar % 8];
    let head = (4 * bar) as f32;
    let sparse = (16..24).contains(&bar);
    for (j, off) in [0., if river { 2. } else { 1.5 }, 3.]
        .into_iter()
        .enumerate()
    {
        if j == 2 && (sparse || bar % 2 == 0) {
            continue;
        }
        let mut bass = Sound::new(0.92, (941 + bar * 3 + j) as u32);
        let f = hz(if j == 1 { chord[1] - 12 } else { chord[0] });
        bass.string(0., f, 0.84, 0.84);
        bass.tone(0., 0.68, f * 1.033, f, 0.012, 0.253, 0.88);
        bus.place(head + off, 0., if j == 2 { 0.34 } else { 0.53 }, &bass);
    }
    let offsets = if river {
        [0.63, 1.63, 2.63, 3.63]
    } else {
        [0.5, 1.75, 2.5, 3.5]
    };
    for (j, off) in offsets.into_iter().enumerate() {
        if sparse && j % 2 == 0 {
            continue;
        }
        let mut s = Sound::new(0.68, (520 + bar * 4 + j) as u32);
        let side = if j % 2 == 0 { -0.36 } else { 0.36 };
        if river {
            s.string(0., hz(chord[1 + j % 3]), 0.37, 0.94);
            s.string(0.017, hz(chord[2 + j % 3]), 0.31, 0.67);
            s.grains(0., 0.05, 780., 7, 0.25);
        } else {
            s.wood(0., hz(chord[1 + (j + bar) % 4]), 0.49, 0.82);
            if j == 1 || j == 3 {
                s.bell(0.013, hz(chord[2]), 0.6, 0.38);
            }
        }
        bus.place(head + off, side, 0.31, &s);
    }
}

fn rhythm(bus: &mut Loop, bar: usize, river: bool, fast: bool) {
    let head = (4 * bar) as f32;
    let sparse = (16..24).contains(&bar);
    for j in 0..4 {
        let t = head + j as f32;
        let side = if j % 2 == 0 { 0.4 } else { -0.4 };
        let mut s = Sound::new(0.55, (443 + bar * 4 + j) as u32);
        if fast {
            // Accents double on the second half of the phrase. A muted
            // pluck under each offbeat allows the clock to stay distinct.
            s.wood(0., if river { 317. } else { 234. }, 0.108, 0.69);
            s.grains(0., 0.081, 1620., 19, 0.27);
            let pitch = hz(CHANGES[bar % 8][1 + j]);
            s.string(0.011, pitch, 0.29, 0.77);
            if bar % 4 == 3 || j % 2 == 1 {
                s.shell(bus.beat * 0.24, 447., 0.116, 0.39);
            }
            bus.place(t + if river { 0.34 } else { 0.25 }, side, 0.54, &s);
            let mut feet = Sound::new(0.53, 248 + j as u32);
            feet.drum(0., if j % 2 == 0 { 79. } else { 114. }, 0.85);
            bus.place(t + 0.5, -side * 0.4, 0.55, &feet);
        } else {
            if j % 2 == 0 {
                s.drum(0., if river { 86. } else { 68. }, 0.97);
            } else {
                s.shell(0.004, if river { 219. } else { 166. }, 0.146, 0.61);
                s.air(0., 0.172, 527., 3640., 0.001, 0.056, 0.69);
            }
            bus.place(t, side * 0.21, 0.56, &s);
            if sparse && j < 2 {
                continue;
            }
            let mut brush = Sound::new(0.36, (311 + bar * 4 + j) as u32);
            brush.grains(0., 0.13, 1840., 13, 0.22);
            brush.air(0., 0.176, 932., 4900., 0.019, 0.049, 0.71);
            if river && bar % 4 == 3 {
                brush.shell(0.007, 591., 0.14, 0.36);
            }
            bus.place(t + if river { 0.63 } else { 0.5 }, side, 0.43, &brush);
        }
    }
}

pub fn render(dir: &Path) {
    for (name, bpm) in [("treasure", 120.), ("sweep", 112.)] {
        let river = name == "sweep";
        for fast in [false, true] {
            let mut bus = Loop::new(bpm, 32);
            for bar in 0..32 {
                if !fast {
                    song(&mut bus, bar, river);
                    strings(&mut bus, bar, river);
                }
                rhythm(&mut bus, bar, river, fast);
            }
            bus.room(if river { 0.45 } else { 0.67 });
            bus.master(if fast { 0.047 } else { 0.091 });
            let layer = if fast { "tense" } else { "battle" };
            wave(&dir.join(format!("{name}_{layer}.wav")), 2, &bus.data);
        }
    }
}
