//! Material cues for the map workshop. Spatial placement belongs to the game.
use crate::synth::{Sound, hz, unit, wave};
use std::{f32::consts::TAU, path::Path};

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
}
