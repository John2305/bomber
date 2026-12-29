//! A small cut-metal alphabet. Glyphs lie on the x/z plane facing the reader.
use super::Form;
type Stroke = &'static [[i32; 2]];

const I: &[Stroke] = &[&[[-7, -8], [7, -8]], &[[0, -8], [0, 8]], &[[-7, 8], [7, 8]]];
const X: &[Stroke] = &[&[[-7, -7], [7, 7]], &[[7, -7], [-7, 7]]];
const B: &[Stroke] = &[
    &[
        [-5, 7],
        [-5, -7],
        [2, -7],
        [5, -5],
        [5, -2],
        [2, 0],
        [-5, 0],
    ],
    &[[2, 0], [5, 2], [5, 5], [2, 7], [-5, 7]],
];
const F: &[Stroke] = &[&[[-5, 7], [-5, -7], [5, -7]], &[[-5, 0], [3, 0]]];
const S: &[Stroke] = &[&[
    [5, -6],
    [2, -7],
    [-2, -7],
    [-5, -5],
    [-5, -2],
    [-3, 0],
    [3, 0],
    [5, 2],
    [5, 5],
    [2, 7],
    [-2, 7],
    [-5, 6],
]];
const A: &[Stroke] = &[&[[-6, 7], [0, -7], [6, 7]], &[[-4, 2], [4, 2]]];
const H: &[Stroke] = &[&[[-5, 7], [-5, -7]], &[[5, -7], [5, 7]], &[[-5, 0], [5, 0]]];
const Y: &[Stroke] = &[&[[-6, -7], [0, 0], [6, -7]], &[[0, 0], [0, 7]]];

fn typeface(f: &mut Form, paths: &[Stroke], base: i32, height: i32, width: f32, c: char) {
    let lo = [-11, base, -11];
    let hi = [11, base + height, 11];
    f.fill(lo, hi, c, |[x, _, z]| {
        paths.iter().any(|p| {
            p.windows(2).any(|s| {
                let [a, b] = s[0].map(|u| u as f32);
                let dx = (s[1][0] - s[0][0]) as f32;
                let dz = (s[1][1] - s[0][1]) as f32;
                let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                (x - a - dx * t).powi(2) + (z - b - dz * t).powi(2) <= width * width
            })
        })
    });
}

fn pillar(i: usize) -> Form {
    let mut f = Form::default();
    f.round([-11, 0, -11], [11, 3, 11], 1.4, 'n');
    typeface(&mut f, I, 2, 6, 3.4, '7');
    typeface(&mut f, I, 7, 3, 3.1, ['8', 'T', '9'][i]);
    typeface(&mut f, I, 10, 5, 2.65, 'v');
    typeface(&mut f, I, 15, 2, 2.15, 'w');
    for z in [-8, 8] {
        for x in [-7, 7] {
            f.disk([x, 16, z], 1, 1, ['z', 'T', '8'][i]);
        }
    }
    f
}

fn parcel(i: usize) -> Form {
    let mut f = Form::default();
    let gold = i == 4;
    // Keep the warm colors for lit charges and the first player's hair.
    let face = ['7', '6', '7', '6', 'y'][i];
    let edge = if gold { 'z' } else { '4' };
    f.round(
        [-10, 0, -10],
        [10, 5, 10],
        2.2,
        if gold { 'z' } else { 'D' },
    );
    typeface(&mut f, X, 3, 6, 3.45, edge);
    typeface(&mut f, X, 8, 3, 2.92, face);
    typeface(&mut f, X, 11, 1, 2.1, if gold { 'X' } else { '8' });
    // Cotton held by a square seal at the waist.
    let band = if gold { 'y' } else { 'v' };
    let axis = if i % 2 == 0 { 0 } else { 2 };
    for off in if i < 2 { [-1, 0] } else { [-2, 1] } {
        let (mut a, mut b) = ([-6, 11, -6], [6, 13, 6]);
        a[axis] = off;
        b[axis] = off + 1;
        f.block(a, b, band);
    }
    f.round([-2, 12, -2], [2, 14, 2], 0.8, if gold { 'w' } else { 'E' });
    if gold {
        for x in [-7, 7] {
            for z in [-7, 7] {
                f.disk([x, 12, z], 2, 1, 'w');
            }
        }
        f.orb([0, 14, 0], [3, 2, 3], 'X');
    }
    f
}

fn charges() {
    for (id, edge, mid, face) in [
        ("rapid", 'g', 'h', 'R'),
        ("ready", 'n', 'I', 'S'),
        ("lit", 'r', 'b', 'y'),
        ("live", 'a', 'V', 'X'),
    ] {
        let mut f = Form::default();
        f.disk([0, 0, 0], 9, 2, edge);
        f.disk([0, 2, 0], 10, 6, mid);
        f.disk([0, 8, 0], 9, 2, face);
        f.disk([0, 0, 0], 5, 10, '.');
        f.line([6, 6, -5], [10, 9, -9], 2.0, edge);
        f.disk([9, 9, -8], 2, 2, 'z');
        if id == "rapid" {
            f.block([-1, 9, -5], [1, 10, 5], 'Q');
            f.block([-5, 9, -1], [5, 10, 1], 'Q');
        }
        f.save(&format!("letterpress_{id}"));
    }
    let mut f = Form::default();
    for a in [-1, 1] {
        for b in [-1, 1] {
            f.line([a * 7, 0, b * 10], [a * 10, 0, b * 10], 1., 'w');
            f.line([a * 10, 0, b * 7], [a * 10, 0, b * 10], 1., 'w');
        }
    }
    f.save("letterpress_target");
    let mut f = Form::default();
    f.line([0, 0, 0], [0, 10, 0], 1.35, 'v');
    f.disk([0, 8, 0], 2, 2, 'Y');
    f.save("letterpress_wick");
    let mut f = Form::default();
    f.orb([0; 3], [2; 3], 'W');
    f.save("letterpress_spark");
}

fn signs() {
    for (mark, paths, edge, face) in [
        ("capacity", B, 'z', 'y'),
        ("range", F, 'r', 't'),
        ("speed", S, 'm', 'K'),
    ] {
        let mut f = Form::default();
        f.round([-9, 0, -10], [9, 4, 10], 1.9, edge);
        f.round([-8, 2, -9], [8, 5, 9], 1.4, 'n');
        typeface(&mut f, paths, 5, 2, 1.64, face);
        f.save(&format!("letterpress_{mark}"));
    }
    let mut f = Form::default();
    f.disk([0, 0, 0], 11, 2, 'y');
    f.disk([0, 0, 0], 9, 2, '.');
    f.save("letterpress_halo");
    for quick in [false, true] {
        let mut f = Form::default();
        let (base, edge, face) = if quick {
            ('g', 'h', 'Q')
        } else {
            ('V', 'Y', 'W')
        };
        f.round([-12, 0, -12], [12, 3, 12], 1.1, edge);
        f.round([-10, 2, -10], [10, 4, 10], 1., base);
        f.save(if quick {
            "letterpress_wash"
        } else {
            "letterpress_heat"
        });
        let mut symbol = Form::default();
        if quick {
            typeface(
                &mut symbol,
                &[&[[-6, 0], [6, 0]], &[[0, -6], [0, 6]]],
                0,
                2,
                1.63,
                face,
            );
        } else {
            symbol.round([-2, 0, -8], [2, 3, 2], 1.1, face);
            symbol.disk([0, 0, 6], 2, 3, face);
        }
        symbol.save(if quick {
            "letterpress_plus"
        } else {
            "letterpress_warning"
        });
    }
}

fn lines() {
    for cross in [false, true] {
        let mut f = Form::default();
        // One voxel of overlap keeps the rounded ends joined.
        f.block([-13, 0, -2], [13, 1, 2], 'z');
        f.block([-13, 0, -1], [13, 2, 1], 'y');
        if cross {
            f.block([-2, 0, -13], [2, 1, 13], 'z');
            f.block([-1, 0, -13], [1, 2, 13], 'y');
            f.disk([0, 1, 0], 4, 1, 'y');
            f.disk([0, 1, 0], 2, 1, 'n');
        }
        f.save(if cross {
            "letterpress_crossing"
        } else {
            "letterpress_rule"
        });
    }
}

fn frame() {
    for i in 0..3 {
        let mut f = Form::default();
        f.block([-12, -3, -12], [12, 0, 12], 'k');
        f.round(
            [-11, -3, -11],
            [11, 0, 11],
            1.4,
            if i == 0 { 'k' } else { 'n' },
        );
        if i == 1 {
            for a in [-1, 1] {
                for b in [-1, 1] {
                    f.dot([a * 9, -1, b * 9], '7');
                }
            }
        }
        f.save(&format!("letterpress_ink{i}"));
    }
    let mut f = Form::default();
    f.block([-12, -4, -12], [12, 5, 12], 'D');
    f.round([-12, 4, -12], [12, 9, 12], 1.2, 'E');
    for z in [-9, 9] {
        f.block([-12, 8, z - 1], [12, 10, z + 1], 'z');
        f.disk([0, 9, z], 1, 1, 'y');
    }
    f.block([-12, 8, -6], [12, 10, 6], 'D');
    for x in [-9, -5, 0, 5, 9] {
        let n = if x == 0 { 4 } else { 2 };
        f.block([x, 10, -n], [x + 1, 11, n], 'G');
    }
    f.save("letterpress_frame");
    let mut f = Form::default();
    f.round([-12, -4, -12], [12, 12, 12], 2.4, 'D');
    f.round([-11, 10, -11], [11, 14, 11], 1.7, 'z');
    f.disk([0, 14, 0], 8, 3, 'E');
    f.disk([0, 16, 0], 7, 3, 'G');
    f.block([-6, 18, -1], [6, 19, 1], '4');
    f.save("letterpress_screw");

    for (i, paths) in [A, H, Y].into_iter().enumerate() {
        let mut f = Form::default();
        f.round([-9, 0, -10], [9, 6, 10], 1.5, 'D');
        typeface(&mut f, paths, 6, 3, 2.2, 'F');
        typeface(&mut f, paths, 9, 2, 1.6, 'G');
        f.save(&format!("letterpress_sort{i}"));
    }
    let mut f = Form::default();
    for i in 0..3 {
        f.round(
            [-10 + i, 3 * i, -8 + i],
            [9 + i, 3 * i + 3, 9 + i],
            1.,
            if i == 1 { 'G' } else { 'v' },
        );
    }
    for z in [-3, 1, 5] {
        f.block([-5, 8, z], [7, 9, z + 1], 'z');
    }
    f.save("letterpress_proof");
    let mut f = Form::default();
    f.disk([0, 0, 0], 9, 4, '7');
    f.disk([0, 3, 0], 8, 6, 'm');
    f.disk([0, 9, 0], 6, 5, 'n');
    f.disk([0, 13, 0], 7, 3, '7');
    f.disk([0, 15, 0], 5, 1, 'k');
    f.line([0, 15, 0], [6, 27, -3], 1.2, 'z');
    f.line([6, 24, -3], [9, 33, -6], 2.6, 'G');
    f.save("letterpress_inkwell");
    let mut f = Form::default();
    f.block([-1, 0, -2], [1, 1, 2], 'G');
    f.save("letterpress_fleck");
}

pub(super) fn build() {
    for i in 0..3 {
        pillar(i).save(&format!("letterpress_serif{i}"));
    }
    for i in 0..4 {
        parcel(i).crate_model(&format!("letterpress_bundle{i}"));
    }
    parcel(4).crate_model("letterpress_gilt");
    lines();
    frame();
    charges();
    signs();
}
