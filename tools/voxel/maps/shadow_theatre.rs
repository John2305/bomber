//! Lacquered cases, brass-rimmed stage drums and a moonlit puppet show.
use super::Form;
use std::f32::consts::{FRAC_PI_2, TAU};

fn floor(i: usize) -> Form {
    let mut f = Form::default();
    f.block([-12, -3, -12], [12, 0, 12], 'n');
    f.round([-11, -3, -11], [11, 0, 11], 1.4, 'm');
    if i == 1 {
        for (x, z) in [(-9, -9), (8, 8)] {
            f.dot([x, -1, z], '7');
        }
    }
    if i == 2 {
        for x in [-10, 9] {
            f.block([x, -1, -5], [x + 1, 0, 5], '7');
        }
    }
    f
}

fn circle(i: i32, n: i32, r: f32, y: i32) -> [i32; 3] {
    let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
    [(r * c).round() as i32, y, (r * s).round() as i32]
}

fn drum(i: usize) -> Form {
    let mut f = Form::default();
    f.disk([0, 0, 0], 10, 4, 'k');
    f.disk([0, 2, 0], 11, 2, 'z');
    f.disk([0, 4, 0], 9, 7, 'D');
    for n in 0..12 {
        f.line(circle(n, 12, 8.5, 4), circle(n, 12, 8.5, 11), 0.96, 'r');
    }
    f.disk([0, 10, 0], 11, 4, 'k');
    f.disk([0, 13, 0], 11, 2, 'z');
    f.disk([0, 14, 0], 9, 1, 'n');
    for n in 0..8 {
        f.disk(circle(n, 8, 9.3, 14), 1, 1, 'G');
    }
    f.disk([0, 14, 0], 7, 1, '7');
    f.disk([0, 14, 0], 5, 1, 'n');
    if i == 0 {
        f.disk([0, 14, 0], 2, 1, '7');
    } else if i == 1 {
        f.block([-4, 14, -1], [4, 15, 1], '7');
    } else {
        f.block([-1, 14, -4], [1, 15, 4], '7');
    }
    f
}

fn case(i: usize) -> Form {
    let mut f = Form::default();
    let silk = ['r', 'E', 'r', 'E'][i];
    f.round([-10, 0, -10], [10, 15, 10], 2.5, 'r');
    f.round([-10, 3, -10], [10, 11, 10], 2., silk);
    f.round([-11, 11, -11], [11, 17, 11], 2.5, 'D');
    f.round([-11, 12, -11], [11, 18, 11], 2.5, silk);
    // Brass corner protectors and dark piping around the inset lid.
    f.round([-8, 17, -8], [8, 18, 8], 0.5, 'D');
    f.round([-7, 17, -7], [7, 18, 7], 0.5, silk);
    for a in [-1, 1] {
        for b in [-1, 1] {
            f.disk([a * 8, 16, b * 8], 2, 2, 'G');
            f.disk([a * 8, 17, b * 8], 1, 1, 'z');
        }
        f.round([-2, 8, a * 10 - 1], [2, 14, a * 10 + 1], 1., 'z');
        f.dot([0, 10, 10 * a], 'y');
    }
    match i {
        0 | 1 => {
            let cloth = if i == 0 { 'G' } else { 'v' };
            for n in 0..4 {
                f.line(circle(n, 4, 5., 17), circle(n + 1, 4, 5., 17), 1.18, cloth);
            }
            f.disk([0, 17, 0], 2, 1, 'r');
        }
        _ => {
            let cloth = if i == 2 { 'G' } else { 'v' };
            for x in [-5, 3] {
                f.round([x, 17, -10], [x + 2, 19, 10], 0.7, cloth);
                for z in [-11, 9] {
                    f.round([x, 11, z], [x + 2, 18, z + 2], 0.7, cloth);
                }
            }
            f.disk([0, 17, 0], 3, 1, 'r');
            f.disk([0, 17, 0], 1, 1, 'y');
        }
    }
    f
}

fn lantern() -> Form {
    let mut f = Form::default();
    f.disk([0, 0, 0], 7, 3, 'a');
    f.disk([0, 2, 0], 8, 2, 'z');
    f.orb([0, 11, 0], [11, 10, 11], 'y');
    for k in 0..8 {
        f.line(circle(k, 8, 5., 3), circle(k, 8, 10., 10), 0.96, 'z');
        f.line(circle(k, 8, 10., 10), circle(k, 8, 6., 19), 0.96, 'z');
    }
    f.disk([0, 18, 0], 8, 2, 'G');
    f.disk([0, 20, 0], 6, 2, 'a');
    f.disk([0, 21, 0], 5, 2, 'z');
    f.orb([0, 23, 0], [3; 3], 'X');
    f
}

fn border() {
    for i in 0..2 {
        let mut f = Form::default();
        f.block([-12, 0, -10], [12, 6, 10], 'D');
        f.round([-12, 4, -10], [12, 10, 10], 1.8, 'r');
        f.round([-11, 9, -8], [11, 11, 8], 0.9, 'z');
        f.block([-10, 10, -7], [10, 11, 7], 'd');
        for x in [-10, -5, 4, 9] {
            f.block([x, 10, -7], [x + 1, 11, 7], 'a');
        }
        for z in [-5, 4] {
            f.block([-10, 10, z], [10, 11, z + 1], 'a');
        }
        if i == 1 {
            f.disk([0, 10, 0], 4, 1, 'a');
            f.disk([0, 10, 0], 3, 1, 'y');
        }
        for z in [-11, 9] {
            f.round([-12, 9, z], [12, 12, z + 2], 0.95, 'E');
        }
        f.save(&format!("shadow_theatre_window{i}"));
    }
    let mut f = Form::default();
    f.round([-11, 0, -11], [11, 10, 11], 2., 'D');
    f.round([-11, 8, -11], [11, 11, 11], 1.5, 'z');
    f.disk([0, 10, 0], 10, 2, 'r');
    f.orb([0, 17, 0], [9, 7, 9], 'V');
    f.disk([0, 16, 0], 9, 2, 'c');
    f.disk([0, 22, 0], 6, 2, 'D');
    f.orb([0, 24, 0], [3; 3], 'y');
    f.save("shadow_theatre_beacon");
    let mut f = Form::default();
    f.block([-12, -3, -12], [12, 0, 12], 'n');
    f.save("shadow_theatre_night");
    f.block([-4, -1, -5], [-3, 0, 0], 'm');
    f.block([-6, -1, -3], [-1, 0, -2], 'm');
    f.dot([7, -1, 4], '7');
    f.save("shadow_theatre_stars");
}

// A pair of shadow puppets on stretched silk, flanked by stage curtains.
// The silhouettes share the face of the paper so their shadows never double.
fn play(hare: bool) -> Form {
    let mut f = Form::default();
    f.round([-30, 0, -23], [30, 4, 23], 1.95, 'D');
    f.round([-29, 3, -22], [29, 5, 22], 0.9, 'z');
    f.block([-28, 4, -21], [28, 5, 21], 'r');
    f.block([-26, 4, -19], [26, 5, 19], 'p');
    f.block([-25, 4, -18], [25, 5, 18], 'G');
    f.disk([if hare { 9 } else { -10 }, 4, -6], 10, 1, 'd');
    f.disk([if hare { 9 } else { -10 }, 4, -6], 8, 1, 's');
    for a in [-1, 1] {
        for x in 0..5 {
            f.block(
                [a * (25 - x), 4, -18],
                [a * (25 - x) + 1, 5, 18 - 3 * x],
                if x % 2 == 0 { 'r' } else { 'a' },
            );
        }
        for x in 1..10 {
            f.block([a * (24 - x), 4, -18], [a * (24 - x) + 1, 5, -9 - x], 'r');
        }
        f.line([a * 23, 5, 3], [a * 20, 5, 5], 1., 'z');
        f.line([a * 20, 5, 5], [a * 20, 5, 10], 1., 'y');
    }
    // Reeds at the lip of the stage.
    for x in [-17, -12, 9, 14] {
        let s = if x < 0 { -1 } else { 1 };
        f.line([x, 5, 17], [x + s * 3, 5, 10], 0.91, 'D');
        f.line([x, 5, 17], [x - s * 2, 5, 12], 0.91, 'D');
    }
    if hare {
        f.orb([-4, 5, 6], [8, 1, 8], 'k');
        f.orb([2, 5, 1], [6, 1, 7], 'k');
        f.orb([5, 5, 1], [5, 1, 4], 'k');
        f.orb([-12, 5, 4], [3, 1, 3], 'k');
        f.line([-7, 5, 13], [4, 5, 13], 1.8, 'k');
        f.line([5, 5, 3], [6, 5, 13], 1.7, 'k');
        f.line([2, 5, -4], [-2, 5, -14], 1.9, 'k');
        f.line([0, 5, -3], [-10, 5, -10], 1.7, 'k');
        f.disk([5, 5, 0], 1, 1, 'd');
        f.line([-4, 5, 11], [-9, 5, 18], 0.86, 'k');
        f.line([6, 5, 10], [9, 5, 18], 0.86, 'k');
    } else {
        f.orb([2, 5, 2], [9, 1, 4], 'k');
        f.line([-4, 5, 2], [-8, 5, -6], 1.55, 'k');
        f.orb([-10, 5, -6], [4, 1, 3], 'k');
        f.line([-19, 5, -4], [-12, 5, -6], 1.1, 'k');
        f.disk([-10, 5, -6], 1, 1, 'd');
        f.disk([-9, 5, -9], 2, 1, 'a');
        for n in 0..4 {
            f.line([-1 + n * 3, 5, 1], [1 + n * 4, 5, -13 + n * 2], 1.98, 'k');
        }
        f.line([9, 5, 2], [15, 5, 5], 1.75, 'k');
        f.line([0, 5, 3], [1, 5, 14], 1., 'k');
        f.line([5, 5, 3], [9, 5, 10], 1., 'k');
        f.line([9, 5, 10], [4, 5, 14], 1., 'k');
        f.line([0, 5, 14], [-3, 5, 14], 1., 'k');
        f.line([-5, 5, 1], [-8, 5, 18], 0.85, 'k');
        f.line([7, 5, 1], [11, 5, 18], 0.85, 'k');
    }
    f
}

fn screen() {
    let mut f = Form::default();
    f.round([0, 0, -2], [24, 2, 2], 0.8, 'z');
    f.block([0, 1, -1], [24, 2, 1], 'y');
    f.save("shadow_theatre_rail");
    let mut f = Form::default();
    f.disk([0, 0, 0], 4, 3, 'r');
    f.disk([0, 3, 0], 3, 12, 'z');
    f.orb([0, 16, 0], [4; 3], 'y');
    f.orb([0, 18, 0], [2; 3], 'W');
    f.save("shadow_theatre_pin");
    let mut f = Form::default();
    for y in [2, 12] {
        f.round([1, y, -2], [24, y + 3, 3], 1.4, 'a');
        f.block([2, y + 2, -1], [23, y + 3, 2], 'X');
    }
    for x in [3, 13, 23] {
        f.round([x - 1, 3, -1], [x + 1, 14, 2], 0.8, 'y');
    }
    for x in [8, 18] {
        for s in [-1, 1] {
            f.line([x, 4, 0], [x + s * 5, 8, 0], 1.23, 'd');
            f.line([x, 12, 0], [x + s * 5, 8, 0], 1.23, 'd');
        }
    }
    f.orb([23, 14, 0], [2, 3, 2], 'K');
    f.save("shadow_theatre_shutter");
    for (i, side) in [1, -1].into_iter().enumerate() {
        let mut f = Form::default();
        let p = |n: i32, y: i32| {
            let (s, c) = (n as f32 * FRAC_PI_2 / 16.).sin_cos();
            [
                (c * 19.5).round() as i32,
                y,
                (s * 19.5).round() as i32 * side,
            ]
        };
        for (y, width, color) in [(1, 2.25, 'n'), (3, 1.33, 'K')] {
            for n in [2, 5, 8, 11] {
                f.line(p(n, y), p(n + 1, y), width, color);
            }
            f.line([2, y, 19 * side], [8, y, 15 * side], width, color);
            f.line([2, y, 19 * side], [8, y, 23 * side], width, color);
        }
        f.save(&format!("shadow_theatre_arc{i}"));
    }
    let mut f = Form::default();
    f.orb([0; 3], [2; 3], 'W');
    f.save("shadow_theatre_glint");
    let mut f = Form::default();
    f.orb([0; 3], [1; 3], 'd');
    f.save("shadow_theatre_dust");
}

pub(super) fn build() {
    for i in 0..3 {
        floor(i).save(&format!("shadow_theatre_floor{i}"));
        drum(i).save(&format!("shadow_theatre_drum{i}"));
    }
    for i in 0..4 {
        case(i).crate_model(&format!("shadow_theatre_case{i}"));
    }
    lantern().crate_model("shadow_theatre_lantern");
    border();
    screen();
    play(true).save("shadow_theatre_hare");
    play(false).save("shadow_theatre_crane");
}
