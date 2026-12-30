//! Material-specific contacts for boards with paired mechanisms.
use crate::synth::{SR, Sound, unit, wave};
use std::{f32::consts::TAU, path::Path};

fn rain() -> Sound {
    let mut s = Sound::new(0.95, 7944);
    // A soft, diffuse shower behind the individual drops. The nearest
    // drops have a brighter, pitched splash, without a low valve thump.
    s.air(0., 0.88, 1280., 5300., 0.109, 0.34, 0.69);
    s.air(0.12, 0.74, 2310., 8250., 0.16, 0.23, 0.48);
    for _ in 0..154 {
        let t = s.rng.range(0., 0.865);
        let near = s.rng.next().powi(3);
        let swell = unit(t / 0.085) * unit((0.88 - t) / 0.29);
        let gain = swell * (0.10 + 0.41 * near);
        let f = s.rng.range(1050., 3450.);
        s.air(t, 0.031, 1320., 3900. + 4400. * near, 0.0006, 0.006, gain);
        s.tone(t, 0.036, f, f * 1.47, 0.001, 0.005, gain * near * 0.55);
    }
    s
}

pub fn render(dir: &Path) {
    let save = |name: &str, mut s: Sound, peak| {
        s.finish(peak);
        wave(&dir.join(format!("{name}.wav")), 1, &s.data);
    };

    // Resin contacts close together, then a bright rim above the blast.
    let mut s = Sound::new(0.356, 7941);
    for (t, f, g) in [(0., 1080., 0.9), (0.023, 1490., 0.79)] {
        s.wood(t, f * 0.42, 0.064, g * 0.56);
        s.tone(t, 0.076, f * 1.04, f, 0.0005, 0.014, g);
        s.tone(t, 0.044, f * 2.1, f * 2.08, 0.0004, 0.009, g * 0.63);
        s.air(t, 0.038, 1630., 7100., 0.0005, 0.007, g);
    }
    s.bell(0.034, 1826., 0.263, 0.81);
    s.tone(0.036, 0.173, 3095., 3051., 0.001, 0.039, 0.43);
    save("cue_strike", s, 0.83);

    // A stone groove rolls against the shell. Only the lip is glazed.
    let mut s = Sound::new(0.239, 7942);
    s.air(0., 0.164, 410., 1980., 0.022, 0.055, 1.35);
    for (t, f) in [(0., 282.), (0.025, 318.), (0.045, 343.), (0.061, 354.)] {
        s.shell(t, f, 0.049, 0.21);
    }
    s.bell(0.074, 1552., 0.112, 0.52);
    s.tone(0.074, 0.062, 2817., 2817., 0.0006, 0.013, 0.26);
    save("channel_bend", s, 0.66);

    // Two folds flex around a thin wooden pivot.
    let mut s = Sound::new(0.249, 7943);
    for (t, gain) in [(0., 1.), (0.085, 0.7)] {
        s.air(t, 0.108, 1520., 8020., 0.022, 0.037, 1.53 * gain);
        s.grains(t + 0.016, 0.061, 4080., 14, 0.36 * gain);
    }
    s.wood(0.057, 678., 0.076, 0.59);
    s.wood(0.083, 439., 0.053, 0.27);
    save("paper_bend", s, 0.68);
    save("cloud_rain", rain(), 0.49);

    // A line passing freely under a charge rises continuously. No rebound.
    let mut s = Sound::new(0.323, 7945);
    s.air(0., 0.262, 760., 5420., 0.064, 0.082, 1.21);
    let mut phase: f32 = 0.;
    s.add(0.012, 0.211, |t, _| {
        let u = t / 0.211;
        phase += TAU * (389. + 778. * u * u) / SR as f32;
        let env = unit(t / 0.021) * unit((0.211 - t) / 0.093);
        env * (0.56 * phase.sin() + 0.17 * (phase * 2.01).sin())
    });
    save("cord_lift", s, 0.64);

    // The same shuttle stops against either a taut thread or a metal post.
    let mut s = Sound::new(0.445, 7946);
    s.wood(0., 363., 0.091, 0.77);
    s.wood(0.028, 507., 0.066, 0.41);
    s.tone(0.009, 0.32, 362., 215., 0.002, 0.102, 0.89);
    s.tone(0.009, 0.21, 731., 436., 0.001, 0.046, 0.48);
    s.string(0.053, 221., 0.32, 0.51);
    save("shuttle_catch", s, 0.83);

    let mut s = Sound::new(0.371, 7947);
    s.wood(0., 363., 0.091, 0.77);
    s.shell(0.012, 632., 0.137, 0.67);
    s.air(0.012, 0.062, 1090., 6560., 0.0007, 0.012, 0.84);
    s.bell(0.015, 1265., 0.287, 0.89);
    s.tone(0.017, 0.21, 2710., 2655., 0.001, 0.043, 0.45);
    save("shuttle_strike", s, 0.81);
}
