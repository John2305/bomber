//! Material cues for the map workshop. Spatial placement belongs to the game.
use crate::synth::{Sound, hz, unit, wave};
use std::{f32::consts::TAU, path::Path};

// A short low ring for the collar, a harder and longer one for the steel tip.
fn strike(s: &mut Sound, at: f32, f: f32, len: f32, gain: f32) {
    for (ratio, amount, tail) in [
        (1., 0.62, 0.25),
        (1.012, 0.31, 0.16),
        (2.73, 0.24, 0.13),
        (5.21, 0.11, 0.08),
    ] {
        let pitch = ratio * f;
        s.tone(at, len, pitch * 1.02, pitch, 0.001, len * tail, gain * amount);
    }
    s.air(at, 0.064, 1250., 5600., 0.001, 0.008, 0.62 * gain);
}

// Air catches in a whistle. The pitch sags briefly as the breath runs out.
fn whistle(s: &mut Sound, at: f32, key: i32, len: f32, gain: f32) {
    let step = TAU * hz(key) / crate::synth::SR as f32;
    let mut phase: f32 = 0.;
    s.add(at, len, |t, _| {
        let u = t / len;
        let amp = unit(t * 53.) * unit((len - t) * 17.);
        let wave = phase.sin() + 0.13 * (2. * phase).sin() + 0.06 * (3. * phase).sin();
        phase += step * (1. - 0.105 * (-65. * t).exp() - 0.042 * u.powi(6));
        gain * amp * wave
    });
    s.air(at, len, 810., 3890., 0.021, len * 0.40, 0.48 * gain);
}

pub fn render(dir: &Path) {
    let save = |name: &str, mut sound: Sound, peak: f32| {
        sound.finish(peak);
        wave(&dir.join(format!("{name}.wav")), 1, &sound.data);
    };

    // Three cavities vent in succession as fire passes through the block.
    let mut s = Sound::new(0.365, 7310);
    s.air(0., 0.19, 365., 2860., 0.008, 0.058, 0.87);
    for (t, f, v) in [(0., 253., 0.78), (0.056, 408., 0.97), (0.128, 608., 0.67)] {
        s.tone(t, 0.107, f * 0.61, f * 1.47, 0.004, 0.029, v);
        s.tone(t, 0.094, f, f * 2.16, 0.003, 0.015, 0.46 * v);
        s.grains(t + 0.009, 0.043, 1670., 5, v * 0.42);
    }
    save("cheese", s, 0.73);

    // A catch releases, followed by wooden slats falling against each other.
    let mut s = Sound::new(0.421, 7311);
    strike(&mut s, 0., 933., 0.212, 0.73);
    for (t, f, v) in [(0.022, 399., 0.86), (0.083, 284., 1.), (0.13, 220., 0.58)] {
        s.wood(t, f, 0.20, v);
        s.grains(t, 0.061, 846., 7, v * 0.45);
    }
    save("shutter", s, 0.76);

    // The other face stays latched. No falling wood on this side.
    let mut s = Sound::new(0.238, 7317);
    s.shell(0., 245., 0.124, 0.84);
    strike(&mut s, 0.008, 684., 0.158, 0.88);
    s.tone(0.013, 0.093, 193., 102., 0.002, 0.028, 0.65);
    save("shutter_stop", s, 0.67);

    // Two distinct notes one second before the shove. Leave the final part
    // of that second clear so players can hear a kick or a live fuse.
    let mut s = Sound::new(0.623, 7312);
    s.air(0., 0.457, 285., 1770., 0.093, 0.21, 0.79);
    whistle(&mut s, 0.015, 81, 0.132, 0.59);
    whistle(&mut s, 0.172, 86, 0.233, 0.66);
    save("breeze_warning", s, 0.51);

    // The front reaches the upwind speaker before the trailing spray fades
    // from the other one. Both recordings also work on a single speaker.
    let mut s = Sound::new(0.422, 7313);
    s.air(0., 0.35, 106., 987., 0.06, 0.117, 1.32);
    s.air(0.03, 0.306, 580., 2990., 0.094, 0.088, 1.05);
    s.tone(0.025, 0.238, 179., 78., 0.045, 0.078, 0.37);
    save("breeze", s, 0.68);
    let mut s = Sound::new(0.564, 7314);
    s.air(0.071, 0.415, 162., 1190., 0.092, 0.133, 1.08);
    s.air(0.115, 0.374, 652., 3540., 0.055, 0.126, 0.92);
    s.grains(0.155, 0.202, 1280., 13, 0.087);
    save("breeze_tail", s, 0.54);

    // A heavy base scrapes across the floor and drops into its next socket.
    let mut s = Sound::new(0.381, 7315);
    s.air(0., 0.173, 194., 1790., 0.014, 0.081, 1.14);
    s.grains(0.006, 0.111, 702., 18, 0.27);
    s.tone(0.003, 0.127, 333., 198., 0.006, 0.047, 0.41);
    s.shell(0.104, 139., 0.198, 0.87);
    strike(&mut s, 0.109, 491., 0.173, 0.59);
    save("spike", s, 0.70);
    let mut s = Sound::new(0.456, 7316);
    strike(&mut s, 0., 1230., 0.395, 0.91);
    strike(&mut s, 0.026, 816., 0.321, 0.64);
    s.air(0., 0.106, 680., 3210., 0.001, 0.024, 0.71);
    save("spike_hit", s, 0.80);
}
