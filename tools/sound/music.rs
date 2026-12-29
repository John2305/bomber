//! A little island tune in D, with the answer entering half a beat early.
use crate::synth::*;
use std::path::Path;
pub(super) const CHANGES: [[i32; 5]; 8] = [
    [38, 57, 62, 66, 71],
    [45, 57, 61, 64, 71],
    [47, 54, 59, 62, 69],
    [42, 57, 61, 66, 69],
    [43, 55, 59, 62, 69],
    [42, 54, 57, 62, 66],
    [40, 55, 59, 62, 66],
    [45, 55, 59, 62, 64],
];
// Sixteen eighths, a pair of bars. Zero means space for the other players.
pub(super) const TUNE: [[i32; 16]; 4] = [
    [69, 0, 74, 78, 0, 76, 74, 0, 71, 0, 0, 69, 0, 64, 66, 0],
    [69, 0, 74, 78, 0, 81, 0, 78, 76, 0, 73, 0, 69, 0, 0, 0],
    [71, 0, 74, 79, 0, 78, 76, 0, 74, 0, 0, 69, 0, 66, 69, 0],
    [67, 0, 71, 74, 0, 76, 0, 71, 69, 0, 64, 0, 0, 0, 66, 69],
];
fn phrase(bus: &mut Loop, bars: usize, lazy: bool) {
    for bar in 0..bars {
        let section = bar / 8;
        // Leave space in the reply. The strings enter a beat late
        // instead of repeating the mallet figure over the minor chords.
        let notes = match (lazy, bar / 2 % 4) {
            (false, 1) => [0, 0, 71, 74, 78, 0, 0, 76, 0, 73, 69, 0, 66, 0, 0, 0],
            (false, 2) => [0, 71, 74, 79, 0, 78, 0, 76, 74, 0, 0, 0, 69, 0, 66, 0],
            _ => TUNE[bar / 2 % 4],
        };
        for j in 0..8 {
            let mut key = notes[8 * (bar % 2) + j];
            if key == 0 {
                continue;
            }
            let answer =
                section == 1 || section == 3 && bar % 8 >= 4 || !lazy && matches!(bar % 8, 2 | 3);
            if answer && j == 3 {
                key += if key == 74 || key == 81 {
                    2
                } else {
                    if key == 78 { 1 } else { -2 }
                }
            }
            if section == 2 {
                key -= 12;
            }
            if bar % 8 == 7 && j >= 6 && section % 2 == 1 {
                continue;
            }
            let slot = (bar * 4) as f32
                + j as f32 * 0.5
                + (j % 2) as f32 * if lazy { 0.09 } else { 0.045 };
            let len = bus.beat * if lazy { 1.6 } else { 1.22 };
            let mut note = Sound::new(len * 1.35, (bar * 10 + j) as u32);
            let f = hz(key);
            if !lazy && matches!(bar % 8, 2 | 3) {
                note.string(0., f, len * 1.26, 0.91);
                note.tone(0.012, len, 0.499 * f, 0.502 * f, 0.055, len * 0.35, 0.42);
            } else if answer {
                note.string(0., f * 0.5, len * 1.3, 0.78);
                note.wood(0.013, f, len, 0.67)
            } else {
                note.wood(0.0, f, len, 0.85);
                note.tone(0.01, len, f * 0.499, f * 0.501, 0.02, len * 0.28, 0.37);
            }
            if lazy || j == 0 {
                note.bell(0.014, f * 2., len * 1.2, 0.116)
            }
            bus.place(
                slot,
                if answer { 0.16 } else { -0.14 },
                if j == 0 { 0.81 } else { 0.63 },
                &note,
            );
            if lazy && j == 3 {
                bus.place(slot + 0.75, 0.56, 0.126, &note);
            }
        }
    }
}
fn harmony(bus: &mut Loop, bars: usize, lazy: bool) {
    for bar in 0..bars {
        let t = (bar * 4) as f32;
        let chord = CHANGES[bar % 8];
        let mut strings = Sound::new(bus.beat * 4.5, bar as u32 + 178);
        for (i, &note) in chord[1..].iter().enumerate() {
            let f = hz(note);
            let a = i as f32 * 0.022;
            strings.string(a, f, bus.beat * if lazy { 2.9 } else { 1.43 }, 0.4);
            strings.tone(
                a,
                bus.beat * 4.4,
                f * 0.998,
                f * 1.001,
                0.16,
                bus.beat * 2.26,
                0.099,
            );
        }
        bus.place(t, 0.39, 0.49, &strings);
        if !lazy {
            bus.place(t + 2.54, -0.42, 0.315, &strings)
        }
        let notes = if lazy {
            [0., 2.55, -1.]
        } else {
            [0., 1.56, 2.99]
        };
        for (i, offset) in notes.into_iter().enumerate() {
            if offset < 0. {
                continue;
            }
            let f = hz(chord[0] + if i == 1 { 7 } else { 0 });
            let mut b = Sound::new(1.48, 8);
            b.tone(
                0.0,
                1.33,
                f * 1.047,
                f,
                0.006,
                if lazy { 0.39 } else { 0.21 },
                0.73,
            );
            b.string(0.0, 0.999 * f, 0.77, 0.56);
            b.tone(0.0, 0.7, 2. * f, 2. * f, 0.002, 0.17, 0.31);
            bus.place(t + offset, 0., if i == 0 { 0.78 } else { 0.52 }, &b);
        }
        if bar % 2 == 1 {
            for i in 0..3 {
                let mut a = Sound::new(0.7, i as u32);
                a.wood(0.0, hz(chord[3 - i]), 0.67, 0.6);
                bus.place(t + 2. + i as f32 * 0.5, -0.42, 0.43, &a)
            }
        }
    }
}
fn drums(bus: &mut Loop, bars: usize, lazy: bool, urgent: bool) {
    for bar in 0..bars {
        for j in 0..16 {
            let mut s = Sound::new(0.51, (bar * 16 + j) as u32 * 719);
            let up = j % 4 == 2;
            let offset = (j % 2) as f32 * 0.016 + if up { 0.036 } else { 0. };
            let mut pan = 0.0;
            if urgent {
                if j % 2 == 0 {
                    s.drum(
                        0.0,
                        if up { 138. } else { 82. },
                        if j % 4 == 0 { 0.72 } else { 0.45 },
                    );
                }
                if j == 3 || j == 9 || j == 14 {
                    s.shell(0.0, if j == 9 { 394. } else { 276. }, 0.15, 0.67)
                }
                if j % 2 == 1 {
                    s.grains(0.0, 0.05, 3140., 8, 0.144);
                    pan = if j % 4 == 1 { -0.41 } else { 0.47 };
                }
            } else {
                if j == 0 || !lazy && j == 10 {
                    s.drum(0.0, 77., 0.82);
                }
                if j == 6 || j == 12 && !lazy {
                    s.shell(0.0, if j == 6 { 212. } else { 265. }, 0.17, 0.38);
                    pan = -0.31;
                }
                if j == 4 || j == 12 {
                    s.air(
                        0.0,
                        0.15,
                        500.,
                        2630.,
                        0.003,
                        0.029,
                        if lazy { 0.13 } else { 0.51 },
                    );
                    s.drum(0.006, 189., if lazy { 0.08 } else { 0.28 });
                }
                if j % 2 == 0 && (!lazy || up) {
                    s.grains(0.0, 0.073, 3280., 11, if up { 0.15 } else { 0.084 });
                    pan = 0.37;
                }
                if bar % 4 == 3 && j == 15 {
                    s.shell(0.0, 311., 0.22, 0.4)
                }
            }
            bus.place(
                bar as f32 * 4. + j as f32 * 0.25 + offset,
                pan,
                if lazy { 0.38 } else { 0.63 },
                &s,
            );
        }
    }
}
pub fn render(dir: &Path) {
    for (name, bpm, bars) in [
        ("jungle_menu", 80., 24),
        ("jungle_battle", 120., 32),
        ("jungle_tense", 120., 32),
    ] {
        let lazy = bpm < 100.;
        let urgent = name == "jungle_tense";
        let mut bus = Loop::new(bpm, bars);
        if !urgent {
            harmony(&mut bus, bars, lazy);
            phrase(&mut bus, bars, lazy);
        }
        drums(&mut bus, bars, lazy, urgent);
        if urgent {
            for beat in 0..bars * 4 {
                let f = hz(CHANGES[beat / 4 % 8][beat % 4 + 1]);
                let mut s = Sound::new(0.44, beat as u32);
                s.string(0.0, f * 2., 0.36, 0.58);
                bus.place(beat as f32 + 0.51, -0.27, 0.38, &s);
            }
        }
        bus.room(if lazy { 1.26 } else { 0.68 });
        bus.master(if urgent { 0.084 } else { 0.116 });
        println!(
            "{name}: {:0.1} seconds, peak {:0.3}",
            bus.data.len() as f32 / (2 * SR) as f32,
            peak(&bus.data)
        );
        wave(&dir.join(format!("{name}.wav")), 2, &bus.data);
    }
}
