//! A thumb piano and wooden beads trading places across the workbench.
use crate::{
    music::{CHANGES, TUNE},
    synth::*,
};
use std::path::Path;

// A nail releases the tine. Its bright bending modes fade well before the
// fundamental, which couples to a second, gently beating mode in the box.
fn tine(s: &mut Sound, f: f32, len: f32) {
    for (ratio, level, decay) in [
        (1., 0.86, 0.32),
        (1.003, 0.23, 0.25),
        (2.004, 0.19, 0.135),
        (5.96, 0.107, 0.068),
        (9.17, 0.034, 0.037),
    ] {
        let pitch = f * ratio;
        s.tone(0.004, len, pitch * 1.002, pitch, 0.004, decay, level);
    }
    s.tone(0.002, 0.145, 231., 206., 0.004, 0.039, 0.23);
    s.air(0., 0.077, 713., 3950., 0.002, 0.013, 0.29);
}

// The bead plays a tuned slat. As it rolls on, its two smaller contacts
// pick up the dry sound of the rail. Only the first carries the full note.
fn bead(s: &mut Sound, f: f32, len: f32, roll: bool) {
    s.wood(0.002, f, len, 1.03);
    s.tone(0.006, len, f * 0.501, f * 0.5, 0.01, 0.12, 0.39);
    if roll {
        let gap = s.rng.range(0.071, 0.091);
        for (t, level) in [(gap, 0.31), (gap * 1.64, 0.15)] {
            s.wood(t, f, 0.152, level);
            s.shell(t + 0.003, 337., 0.086, level * 0.81);
        }
    }
}

fn melody(bus: &mut Loop, bar: usize) {
    let pass = bar / 8;
    let line = TUNE[bar % 8 / 2];
    let head = (bar * 4) as f32;
    for step in 0..8 {
        let i = bar % 2 * 8 + step;
        let key = line[i];
        if key == 0 {
            continue;
        }
        let gap = (1..=3).find(|&j| line[(i + j) % 16] != 0).unwrap_or(3);
        let held = gap as f32 * 0.5 * bus.beat;
        let at = head + step as f32 * 0.5;
        // Two-beat exchanges, then whole bars, a lower-register interlude,
        // and the opening figure reflected around the middle of each bar.
        let wooden = match pass {
            0 => step >= 4,
            1 => bar % 2 == 0,
            2 => step % 4 >= 2,
            _ => step < 4,
        };
        let f = hz(if pass == 2 { key - 12 } else { key });
        let mut part = Sound::new(held + 0.49, (4037 + 8 * bar + step) as u32);
        let accent = if step % 4 == 0 { 1. } else { 0.85 };
        if wooden {
            bead(&mut part, f, held + 0.16, gap > 1);
            bus.place(at + 0.016, 0.23, 0.58 * accent, &part);
        } else {
            tine(&mut part, f, held + 0.47);
            bus.place(at, -0.21, 0.46 * accent, &part);
        }
        if pass == 3 && gap > 1 {
            let mut echo = Sound::new(0.58, (201 + i) as u32);
            if wooden {
                tine(&mut echo, f * 0.5, 0.56);
            } else {
                bead(&mut echo, f * 0.5, 0.48, false);
            }
            bus.place(at + 0.5, if wooden { -0.37 } else { 0.38 }, 0.19, &echo);
        }
    }
}

// Four pieces fit one bar. Turn the pattern around for the reply, keeping
// the two long edges aligned with the half-bar changes in the melody.
fn joints(bar: usize) -> [usize; 4] {
    if bar % 2 == 0 {
        [0, 4, 8, 14] // 2 + 2 + 3 + 1 eighths
    } else {
        [0, 2, 8, 12] // 1 + 3 + 2 + 2 eighths
    }
}

fn bench(bus: &mut Loop, bar: usize) {
    let head = (bar * 4) as f32;
    let chord = CHANGES[bar % 8];
    let pass = bar / 8;
    for (i, tick) in joints(bar).into_iter().enumerate() {
        let at = head + tick as f32 * 0.25;
        let mut s = Sound::new(1.04, (119 + bar * 4 + i) as u32);
        if i % 2 == 0 {
            let interval = match (i, pass) {
                (0, _) | (_, 2) => 0,
                (_, 1) => 12,
                _ => 7,
            };
            let f = hz(chord[0] + interval);
            s.tone(0.003, 0.97, f * 1.018, f, 0.012, 0.27, 0.89);
            s.string(0.008, f, 0.66, 0.42);
            s.tone(0.002, 0.49, 2.03 * f, 2. * f, 0.005, 0.104, 0.38);
            s.drum(0.002, 86., 0.37);
            bus.place(at, 0., if i == 0 { 0.42 } else { 0.33 }, &s);
        } else {
            let keys = if i == 1 { [1, 3] } else { [4, 2] };
            for (j, slot) in keys.into_iter().enumerate() {
                let t = 0.009 + j as f32 * 0.024;
                let f = hz(chord[slot]);
                s.string(t, f, 0.43, 0.53);
                s.tone(t, 0.66, f, f, 0.034, 0.155, 0.42);
            }
            s.shell(0.003, 263., 0.129, 0.39);
            bus.place(at, if i == 1 { 0.39 } else { -0.41 }, 0.255, &s);
        }
    }
    if pass == 2 || bar % 4 == 3 {
        // A short run crosses the bench, reversing on the way back.
        for (i, slot) in [1, 2, 3, 4].into_iter().enumerate() {
            let mut s = Sound::new(0.39, (917 + bar * 4 + i) as u32);
            let side = 0.48 - i as f32 * 0.32;
            let (slot, pan) = if bar % 2 == 0 {
                (slot, side)
            } else {
                (5 - slot, -side)
            };
            bead(&mut s, hz(chord[slot] + 12), 0.34, false);
            bus.place(head + 3.13 + 0.21 * i as f32, pan, 0.135, &s);
        }
    }
}

// The extra hand divides each piece in two. Long pieces get a soft drag
// across the grain, and the last two bars of each phrase pick up speed.
fn extra_hand(bus: &mut Loop, bar: usize) {
    let edge = joints(bar);
    let head = (bar * 4) as f32;
    for (i, tick) in edge.into_iter().enumerate() {
        let width = edge.get(i + 1).copied().unwrap_or(16) - tick;
        let at = head + tick as f32 * 0.25;
        let mut tap = Sound::new(0.49, (6751 + bar * 4 + i) as u32);
        if i % 2 == 0 {
            tap.drum(0.003, 133., 0.74);
            tap.wood(0.008, 231., 0.165, 0.32);
        } else {
            tap.shell(0.004, 347., 0.151, 0.51);
            tap.air(0., 0.149, 463., 4290., 0.005, 0.039, 0.84);
        }
        bus.place(at, 0., 0.57, &tap);
        let mut rub = Sound::new(0.38, (453 + bar * 4 + i) as u32);
        let side = if i % 2 == 0 { -0.31 } else { 0.31 };
        rub.wood(0.002, 432., 0.124, 0.41);
        rub.grains(0.002, 0.082, 1580., 13, 0.17);
        if width == 6 {
            rub.air(0., 0.32, 843., 4405., 0.067, 0.143, 0.89);
        }
        bus.place(at + width as f32 * 0.125, side, 0.48, &rub);
        if bar % 8 >= 6 && width >= 4 {
            bus.place(at + (width - 1) as f32 * 0.25, -side, 0.28, &rub);
        }
    }
}

pub fn render(dir: &Path) {
    for urgent in [false, true] {
        let mut bus = Loop::new(120., 32);
        for bar in 0..32 {
            if urgent {
                extra_hand(&mut bus, bar);
            } else {
                melody(&mut bus, bar);
                bench(&mut bus, bar);
            }
        }
        bus.room(0.56);
        bus.master(if urgent { 0.051 } else { 0.094 });
        let layer = if urgent { "tense" } else { "battle" };
        wave(&dir.join(format!("mosaic_{layer}.wav")), 2, &bus.data);
    }
}
