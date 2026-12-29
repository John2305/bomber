//! A pair of timed keyboard routes shared by the camera and input tests.
use bevy::prelude::KeyCode;
use bomber_core::Rules;

pub fn route(speed: i32, go: f64) -> (Rules, Vec<(f64, KeyCode, f64)>) {
    use KeyCode::*;
    let r = Rules {
        speed,
        boxes: 0,
        quick: 0,
        ..Rules::default()
    };
    let cell = r.unit as f64 / (speed as f64 * r.tick_rate as f64);
    let mut script = vec![];
    let mut hold = |t: f64, key: KeyCode, span: f64| {
        script.push((go + t, key, go + t + span));
    };
    // First player circles a pillar, plants on the run, doubles back to kick,
    // follows the rolling charge through its old tile and turns into cover.
    for (i, k) in [KeyD, KeyS, KeyA, KeyW, KeyD].into_iter().enumerate() {
        hold(i as f64 * 2. * cell, k, 2. * cell);
    }
    hold(10. * cell, Space, 0.37);
    hold(10. * cell, KeyA, 1.2 * cell);
    hold(11.2 * cell, KeyD, 3.3 * cell + 0.05);
    hold(14.5 * cell + 0.05, KeyS, 2. * cell);
    hold(16.5 * cell + 0.05, KeyD, 2. * cell);

    // Stop at the pillar before leaning. Immediately after throwing, turn
    // right and walk up alongside the landing tile, then step off the axis.
    hold(0., ArrowLeft, cell);
    let lean = cell + 0.13;
    let throw = lean + 0.19;
    let away = throw + 0.04;
    hold(lean, ArrowUp, away - lean);
    hold(throw, Enter, 0.35);
    hold(away, ArrowRight, 1.1 * cell);
    hold(away + 1.1 * cell, ArrowUp, 4. * cell);
    hold(away + 5.1 * cell, ArrowLeft, 2. * cell);
    hold(away + 7.1 * cell, ArrowDown, 2. * cell);
    hold(away + 9.1 * cell, ArrowUp, 2. * cell);
    (r, script)
}
