//! Layered paper hills, folded kites, two taut silk cords and four swallows.
use super::Form;
use std::f32::consts::TAU;

fn polar(i: i32, count: i32, r: f32, y: i32) -> [i32; 3] {
    let (s, c) = (TAU * i as f32 / count as f32).sin_cos();
    [(c * r).round() as i32, y, (s * r).round() as i32]
}

fn hill(i: i32) -> Form {
    let mut f = Form::default();
    f.block([-12, -4, -12], [12, 0, 12], 'U');
    f.round([-12, -3, -12], [12, 0, 12], 1.35, 'A');
    let (a, b) = [('2', 'B'), ('A', 'B'), ('2', '3'), ('A', '2')][i as usize];
    f.fill([-12, -1, -12], [12, 0, 12], a, |[x, _, z]| {
        x + z * 0.38 > -12.
    });
    f.fill([-12, -1, -12], [12, 0, 12], b, |[x, _, z]| {
        x + z * 0.38 > 5. + x * x * 0.025
    });
    if i == 2 {
        f.line([-7, -1, -4], [-3, -1, -7], 0.9, 'B');
        f.line([-7, -1, -4], [-8, -1, -7], 0.9, 'B');
    }
    f
}

// The pleats of a short indigo post taper toward a broad, fluted cap.
fn post(i: i32) -> Form {
    let mut f = Form::default();
    f.disk([0, 0, 0], 10, 3, 'n');
    f.disk([0, 2, 0], 9, 2, 'm');
    f.disk([0, 3, 0], 7, 9, 'g');
    for j in 0..8 {
        f.line(
            polar(j, 8, 8., 4),
            polar(j, 8, 6., 11),
            1.7,
            if j % 2 == 0 { 'n' } else { 'm' },
        );
    }
    for (y, r, c) in [(9, 8, 'G'), (11, 10, 'n'), (13, 9, 'm')] {
        f.disk([0, y, 0], r, 2, c);
    }
    for j in 0..(6 + i) {
        let n = 6 + i;
        f.line(polar(j, n, 7., 14), polar(j, n, 3., 16), 2., 'n');
    }
    f.disk([0, 14, 0], 5, 3, 'n');
    f.disk([0, 16, 0], 3, 1, 'm');
    f
}

// Box lid made from four folded triangles meeting at a small paper fastener.
fn packet(i: usize) -> Form {
    let mut f = Form::default();
    let (rim, top, fold) = [
        ('r', 'N', 't'),
        ('n', 'm', 'h'),
        ('r', 'N', 'r'),
        ('g', 'h', 'g'),
    ][i];
    f.round([-10, 0, -10], [10, 14, 10], 2.4, rim);
    f.round([-10, 4, -10], [10, 10, 10], 1.35, top);
    f.round([-10, 8, -10], [10, 10, 10], 0.9, 'G');
    f.round([-10, 11, -10], [10, 16, 10], 1.6, rim);
    f.round([-9, 13, -9], [9, 17, 9], 1.2, top);
    if i < 2 {
        // A folded envelope with a diamond seal.
        f.fill([-9, 16, -9], [9, 18, 9], fold, |[x, _, z]| {
            x.abs() < z.abs() && z < 0.
        });
        for x in [-8, 8] {
            f.line([x, 17, -8], [0, 17, 0], 1., 'v');
        }
        f.fill([-5, 16, -5], [5, 19, 5], 'G', |[x, _, z]| {
            x.abs() + z.abs() <= 4.
        });
        f.disk([0, 18, 0], 2, 1, 'y');
    } else {
        // The two contrasting sides of a flat paper windmill.
        for k in 0..4 {
            let c = if k % 2 == 0 { 't' } else { 'v' };
            let a = polar(k, 4, 7., 17);
            let b = polar(2 * k + 1, 8, 8., 17);
            f.line([0, 17, 0], a, 1.65, c);
            f.line(a, b, 1.65, fold);
            f.line([0, 17, 0], b, 1.65, c);
            f.line(
                [0, 17, 0],
                [(a[0] + b[0]) / 2, 18, (a[2] + b[2]) / 2],
                1.65,
                c,
            );
        }
        f.disk([0, 17, 0], 3, 2, rim);
        f.disk([0, 19, 0], 2, 1, 'y');
    }
    f
}

fn spool() -> Form {
    let mut f = Form::default();
    f.disk([0, 0, 0], 10, 3, 'z');
    f.disk([0, 2, 0], 10, 2, 'y');
    f.disk([0, 4, 0], 8, 10, 'v');
    for y in [5, 8, 11] {
        f.disk([0, y, 0], 9, 2, 't');
    }
    f.disk([0, 14, 0], 10, 2, 'z');
    f.disk([0, 16, 0], 10, 2, 'y');
    f.disk([0, 17, 0], 7, 1, 'G');
    f.disk([0, 17, 0], 5, 2, 'r');
    f.orb([0, 19, 0], [3; 3], 'X');
    f
}

fn flower(f: &mut Form, at: [i32; 3], r: f32) {
    for j in 0..5 {
        let offset = polar(j, 5, r, 0);
        let center = std::array::from_fn(|i| at[i] + offset[i]);
        f.orb(center, [4, 2, 4], if j % 2 == 0 { 'v' } else { 't' });
    }
    f.orb([at[0], at[1] + 1, at[2]], [3; 3], 'y');
}

fn hills() {
    for i in 0..3 {
        let mut f = Form::default();
        for (n, c) in ['n', 'N', 'r', 'v', 'g', 'A', 'B'].into_iter().enumerate() {
            let y = n as i32 * 2;
            let h = 12 - n as i32 / 3;
            f.round([-12, y, -h], [12, y + 3, h], 1., c);
        }
        // Two sweeping paper contours and a rolled grass lip.
        f.fill([-12, 13, -10], [12, 16, 10], 'C', |[x, _, z]| {
            z < 1.2 + (x * 0.22 + i as f32).sin() * 2.5
        });
        f.fill([-12, 14, -10], [12, 17, 10], 'B', |[x, _, z]| {
            z < -4. + (x * 0.22 + i as f32).sin() * 2.5
        });
        if i == 2 {
            flower(&mut f, [1, 16, 1], 4.2);
        }
        f.save(&format!("kite_hill_bank{i}"));
    }
    let mut f = Form::default();
    for (i, c) in ['n', 'N', 'r', 'v', 'g', 'A', 'B', 'C']
        .into_iter()
        .enumerate()
    {
        let y = i as i32 * 2;
        let d = 12 - i as i32 / 3;
        f.round([-d, y, -d], [d, y + 3, d], 1., c);
    }
    flower(&mut f, [0, 18, 0], 6.);
    f.save("kite_hill_blossom");
    let mut f = Form::default();
    f.block([-12, -4, -12], [12, 0, 12], 'J');
    f.save("kite_hill_sky");
    let mut f = Form::default();
    f.orb([-8, 3, 0], [9, 3, 5], 'I');
    f.orb([2, 3, -2], [11, 4, 7], 'I');
    f.orb([12, 3, 0], [7, 3, 4], 'I');
    f.orb([1, 5, -2], [8, 2, 6], 'T');
    f.save("kite_hill_cloud");
    let mut f = Form::default();
    f.orb([0; 3], [2, 1, 1], 't');
    f.save("kite_hill_petal");
    let mut f = Form::default();
    f.orb([0; 3], [1, 1, 2], 'Q');
    f.save("kite_hill_seed");
}

fn distant_kite(i: i32) {
    let mut f = Form::default();
    for x in -12..12 {
        let reach = (12. - (x as f32 + 0.5).abs()) / 12.;
        let height = 6 + ((1. - reach) * -2.).round() as i32;
        let a = (-reach * 10.).round() as i32;
        let b = (reach * 15.).round() as i32;
        let c = if i == 0 { ['t', 'N'] } else { ['v', 'C'] };
        f.block(
            [x, height, a],
            [x + 1, height + 2, 0],
            c[usize::from(x >= 0)],
        );
        f.block(
            [x, height, 0],
            [x + 1, height + 2, b],
            c[usize::from(x < 0)],
        );
    }
    f.line([0, 7, -10], [0, 7, 15], 1., 'y');
    f.line([0, 6, 15], [4, 5, 21], 1., 'v');
    f.line([4, 5, 21], [0, 3, 28], 1., 'v');
    for (x, y, z) in [(3, 5, 20), (0, 3, 27)] {
        for side in [-1, 1] {
            f.line([x, y, z], [x + side * 3, y, z + 2], 1.6, 't');
        }
    }
    f.save(&format!("kite_hill_diamond{i}"));
}

// The roots are at the body's sides. The live wing rotation happens here,
// leaving a crease from the shoulder out to the swept tip.
fn rig() {
    let mut f = Form::default();
    f.block([-2, -2, -12], [2, 0, 12], 'n');
    f.block([-1, -1, -12], [1, 2, 12], 'S');
    // A narrow reflective core remains legible in shadows between boxes.
    f.block([-1, 1, -12], [1, 2, 12], 'W');
    f.save("kite_hill_cord");
    let mut f = Form::default();
    f.orb([0; 3], [4, 3, 3], 'g');
    f.orb([0, 2, 0], [3, 3, 2], 'K');
    f.save("kite_hill_knot");
    let mut f = Form::default();
    f.orb([0, 0, 1], [4, 3, 8], 'n');
    f.orb([0, 0, 7], [4, 4, 4], 'n');
    f.line([0, 0, 9], [0, 0, 12], 1.7, 'y');
    for s in [-1, 1] {
        f.line([s, 0, -3], [s * 7, 1, -12], 1.4, 'n');
        f.line([0, 1, -3], [s * 4, 2, -8], 1.6, 'm');
        f.orb([s * 2, 2, 8], [1; 3], 'w');
    }
    f.line([0, 3, 0], [0, 3, 5], 1.5, 'V');
    f.line([0, 3, -4], [0, 3, 0], 1.2, 'v');
    f.save("kite_hill_swallow");
    for (side, name) in [(-1, "port"), (1, "starboard")] {
        let mut f = Form::default();
        for x in 0..18 {
            let t = x as f32 / 18.;
            let tip = (6. - 12. * t * t).round() as i32;
            let back = (-3. - 4. * t).round() as i32;
            let q = if side < 0 { -1 - x } else { x };
            let y = (2. * t).round() as i32;
            f.block([q, y, back], [q + 1, y + 2, tip], 'n');
            if x < 14 {
                f.block(
                    [q, y + 1, tip - 3],
                    [q + 1, y + 3, tip - 1],
                    if x < 8 { 'v' } else { 'm' },
                );
                f.dot([q, y + 2, back], 'm');
            }
        }
        f.save(&format!("kite_hill_{name}"));
    }
}

pub(super) fn build() {
    for i in 0..4 {
        hill(i).save(&format!("kite_hill_grass{i}"));
        packet(i as usize).crate_model(&format!("kite_hill_fold{i}"));
    }
    for i in 0..3 {
        post(i).save(&format!("kite_hill_post{i}"));
    }
    spool().crate_model("kite_hill_spool");
    hills();
    distant_kite(0);
    distant_kite(1);
    rig();
}
