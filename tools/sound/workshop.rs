//! Felt-backed tiles, paper, and small wooden fittings on the drawing board.
use crate::synth::{Sound, hz, wave};

// A thin piece rocks on its edge before the felt damps the upper modes.
fn tile(s: &mut Sound, at: f32, f: f32, len: f32, level: f32) {
    for (ratio, amp, decay) in [(1., 1., 0.19), (2.42, 0.31, 0.092), (4.38, 0.13, 0.053)] {
        let pitch = f * ratio;
        s.tone(
            at,
            len,
            pitch * 1.035,
            pitch,
            0.002,
            len * decay,
            amp * level,
        );
    }
    s.air(at, 0.04, 680., 3200., 0.002, 0.008, level * 0.43);
}

// The bristles drag across the grain in little bunches. Drop the pressure
// and spread the contacts apart as the brush is lifted from the paper.
fn brush(s: &mut Sound, at: f32, len: f32, level: f32) {
    s.air(at, len, 294., 1860., len * 0.18, len * 0.32, level);
    for i in 0..9 {
        let u = i as f32 / 9.;
        let t = at + len * u * (0.47 + 0.31 * u);
        let top = s.rng.range(2410., 3980.) * (1. - u * 0.36);
        s.air(
            t,
            len * 0.3,
            920.,
            top,
            0.003,
            len * 0.081,
            level * (1. - u),
        );
    }
}

pub fn render(dir: &std::path::Path) {
    let save = |name: &str, sound: &mut Sound, peak: f32| {
        sound.finish(peak);
        wave(&dir.join(format!("{name}.wav")), 1, &sound.data);
    };

    let mut cursor = Sound::new(0.086, 6201);
    tile(&mut cursor, 0., hz(74), 0.052, 0.88);
    cursor.tone(0.003, 0.051, 312., 287., 0.003, 0.012, 0.44);
    save("editor_cursor", &mut cursor, 0.32);

    // One corner lands first, then a small cushion of air escapes.
    let mut paint = Sound::new(0.154, 6202);
    tile(&mut paint, 0., hz(69), 0.067, 0.53);
    paint.tone(0.009, 0.096, 405., 221., 0.003, 0.024, 0.87);
    paint.air(0.012, 0.083, 426., 2780., 0.007, 0.017, 0.75);
    tile(&mut paint, 0.018, hz(62), 0.082, 0.32);
    save("editor_paint", &mut paint, 0.49);

    let mut erase = Sound::new(0.177, 6203);
    brush(&mut erase, 0., 0.084, 1.);
    brush(&mut erase, 0.051, 0.065, 0.66);
    erase.tone(0.008, 0.082, 356., 232., 0.007, 0.022, 0.17);
    save("editor_erase", &mut erase, 0.41);

    let mut turn = Sound::new(0.217, 6204);
    brush(&mut turn, 0., 0.086, 0.95);
    for (t, f, v) in [(0., 332., 0.54), (0.028, 411., 0.34), (0.072, 587., 0.76)] {
        tile(&mut turn, t, f, 0.089, v);
    }
    save("editor_turn", &mut turn, 0.48);

    // A clasp closes on the rising fifth. Opening it reverses the figure
    // and lets the page turn before it settles back on the board.
    let mut clasp = Sound::new(0.353, 6205);
    clasp.shell(0., 192., 0.094, 0.53);
    clasp.wood(0.012, hz(74), 0.136, 0.77);
    clasp.wood(0.081, hz(81), 0.174, 0.66);
    clasp.bell(0.084, hz(81), 0.231, 0.27);
    save("editor_save", &mut clasp, 0.60);

    let mut page = Sound::new(0.341, 6206);
    page.wood(0., hz(81), 0.114, 0.56);
    brush(&mut page, 0.011, 0.139, 1.12);
    page.wood(0.089, hz(74), 0.174, 0.74);
    tile(&mut page, 0.098, hz(62), 0.15, 0.35);
    save("editor_load", &mut page, 0.57);

    let mut step = Sound::new(0.185, 6211);
    tile(&mut step, 0., 208., 0.109, 0.89);
    step.tone(0.004, 0.112, 157., 101., 0.004, 0.028, 0.58);
    brush(&mut step, 0.012, 0.093, 0.87);
    tile(&mut step, 0.032, 378., 0.062, 0.22);
    save("mosaic_step", &mut step, 0.43);

    // A padded post yields, then the peg springs back in its socket.
    let mut post = Sound::new(0.267, 6212);
    post.shell(0., 163., 0.151, 0.85);
    post.tone(0.003, 0.135, 201., 103., 0.004, 0.034, 0.72);
    post.tone(0.033, 0.102, 236., 423., 0.009, 0.029, 0.42);
    tile(&mut post, 0.074, 278., 0.109, 0.39);
    save("mosaic_bump", &mut post, 0.68);

    // Drawer runners scrape, hit their stop and scatter loose pieces.
    let mut drawer = Sound::new(0.416, 6213);
    drawer.shell(0., 249., 0.131, 0.74);
    brush(&mut drawer, 0.006, 0.143, 1.28);
    drawer.wood(0.083, 156., 0.171, 0.92);
    drawer.grains(0.086, 0.158, 1120., 19, 0.33);
    for (t, f, v) in [(0.105, 536., 0.57), (0.17, 389., 0.38), (0.213, 458., 0.23)] {
        tile(&mut drawer, t, f, 0.116, v);
    }
    save("mosaic_break", &mut drawer, 0.77);

    let mut flower = Sound::new(0.507, 6214);
    tile(&mut flower, 0., hz(62), 0.136, 0.75);
    brush(&mut flower, 0.012, 0.178, 0.99);
    for (t, key, level) in [(0.032, 69, 0.65), (0.098, 74, 0.52), (0.148, 78, 0.37)] {
        flower.string(t, hz(key), 0.206, level);
        flower.bell(t + 0.008, hz(key + 12), 0.287, level * 0.36);
    }
    save("mosaic_open", &mut flower, 0.70);
}
