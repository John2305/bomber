//! Twilight on a row of tiled houses. The wet patches, ripple and spray
//! have separate meshes so a moving reflection never distorts a tile.
use super::Form;
use std::f32::consts::TAU;

fn around(i: i32, count: i32, radius: f32, y: i32) -> [i32; 3] {
    let (s, c) = (i as f32 * TAU / count as f32).sin_cos();
    [(c * radius).round() as i32, y, (s * radius).round() as i32]
}

fn tile(i: usize) -> Form {
    let mut f = Form::default();
    f.block([-12, -4, -12], [12, 0, 12], 'n');
    for x in [-12, 0] {
        f.round([x, -4, -12], [x + 12, 0, 12], 1.2, 'g');
        // A darker lap and a short line of light on the curved edge.
        f.block([x, -1, -12], [x + 1, 0, 12], 'm');
        f.block(
            [x + 1, -1, -12],
            [x + 3, 0, 12],
            if i % 2 == 0 { '7' } else { 'g' },
        );
        let z = if i < 2 { -9 } else { 2 };
        f.block(
            [x + 3, -1, z],
            [x + 4, 0, z + 6],
            if i % 2 == 0 { 'h' } else { '8' },
        );
        f.block([x + 1, -1, -12], [x + 11, 0, -11], 'n');
    }
    f
}

fn stack(i: i32) -> Form {
    let mut f = Form::default();
    f.round([-10, 0, -10], [10, 4, 10], 1.75, 'n');
    f.round([-9, 3, -9], [9, 15, 9], 1.35, 'k');
    // Offset beds of clinker brick below the dark throat.
    for row in 0..3 {
        let y = 3 + row * 4;
        let join = (i + row) % 3 * 4 - 4;
        for (a, b) in [(-9, join), (join + 1, 9)] {
            let brick = if (row + i + b) % 4 == 0 { '8' } else { '7' };
            f.round([a, y, -9], [b, y + 4, 9], 1.25, brick);
        }
        for x in [-9, 7] {
            f.round([x, y, -9], [x + 2, y + 4, -join], 1., '7');
            f.round([x, y, 1 - join], [x + 2, y + 4, 9], 1., '7');
        }
    }
    f.round([-11, 13, -11], [11, 17, 11], 1.9, 'n');
    f.round([-10, 15, -10], [10, 19, 10], 1.55, '8');
    f.block([-6, 10, -6], [6, 19, 6], '.');
    f.block([-6, 10, -6], [6, 14, 6], 'k');
    for x in [-7, 6] {
        f.block([x, 14, -7], [x + 1, 18, 7], 'n');
        f.block([-7, 14, x], [7, 18, x + 1], 'n');
    }
    f.block([-8, 18, -9], [0, 19, -8], '9');
    f.block([-9, 18, -8], [-8, 19, 1], '9');
    f
}

// Sealed earthenware jars with a cloth cover, a binding and a folded seal.
fn jar(i: i32) -> Form {
    let mut f = Form::default();
    let (base, body, cap, lace) = [
        ('r', 'N', 'r', 'G'),
        ('D', 'E', 'r', 't'),
        ('r', 'N', 'N', 't'),
        ('D', 'r', 'r', 'G'),
    ][i as usize];
    f.disk([0, 0, 0], 7, 3, base);
    f.orb([0, 8, 0], [10, 8, 10], body);
    f.disk([0, 11, 0], 8, 4, base);
    f.disk([0, 13, 0], 8, 2, 'z');
    for n in 0..10 {
        f.line(around(n, 10, 8.5, 12), around(n, 10, 9., 8), 1.6, base);
    }
    f.disk([0, 14, 0], 9, 3, cap);
    f.disk([0, 16, 0], 8, 1, body);
    let count = if i < 2 { 4 } else { 6 };
    for n in 0..count {
        f.line([0, 17, 0], around(n, count, 8., 16), 1.15, lace);
        f.line(
            around(n, count, 8., 16),
            around(n, count, 8.8, 12),
            1.05,
            lace,
        );
    }
    f.disk([0, 17, 0], 3, 2, base);
    f.disk([0, 18, 0], 2, 1, lace);
    f
}

fn lamp() -> Form {
    let mut f = Form::default();
    f.disk([0, 0, 0], 7, 3, 'D');
    f.orb([0, 9, 0], [10, 9, 10], 'y');
    for n in 0..8 {
        f.line(around(n, 8, 6., 3), around(n, 8, 10., 9), 1.12, 'z');
        f.line(around(n, 8, 10., 9), around(n, 8, 6., 16), 1.12, 'z');
    }
    f.disk([0, 14, 0], 8, 2, 'X');
    f.disk([0, 16, 0], 7, 2, 'z');
    f.disk([0, 17, 0], 5, 2, 'r');
    f.disk([0, 18, 0], 3, 1, 'X');
    f.disk([0, 18, 0], 2, 1, 'W');
    f
}

fn ridge(i: i32) -> Form {
    let mut f = Form::default();
    f.block([-12, -6, -12], [12, 1, 12], 'n');
    f.round([-12, 0, -11], [12, 4, 11], 1.45, 'm');
    // Blue-green pantiles, running away from the raised ridge.
    for x in [-9, -3, 3, 9] {
        for side in [-1, 1] {
            f.line([x, 7, 0], [x, 2, 11 * side], 3.18, 'g');
            f.line(
                [x - 1, 9, 0],
                [x - 1, 4, 11 * side],
                1.14,
                if i == 2 { '7' } else { 'h' },
            );
            f.line([x, 1, 11 * side], [x, 3, 11 * side], 1.32, 'm');
        }
    }
    f.line([-12, 8, 0], [12, 8, 0], 3.3, 'n');
    f.line([-12, 10, 0], [12, 10, 0], 1.7, '7');
    if i != 1 {
        f.line([-9, 11, 0], [-2, 11, 0], 1.2, '9');
    }
    if i == 2 {
        f.line([5, 8, -2], [5, 8, 2], 2.45, 'z');
    }
    f
}

fn spire() -> Form {
    let mut f = Form::default();
    f.block([-12, -6, -12], [12, 1, 12], 'n');
    f.round([-10, 0, -10], [10, 6, 10], 1.8, 'm');
    f.round([-7, 5, -7], [7, 15, 7], 1.7, 'X');
    for x in [-7, 7] {
        for z in [-7, 7] {
            f.line([x, 5, z], [x, 15, z], 1.8, 'D');
            f.line([x, 6, 0], [x, 15, 0], 1., 'z');
            f.line([0, 6, z], [0, 15, z], 1., 'z');
        }
    }
    for n in 0..5 {
        let d = 11 - 2 * n;
        f.round(
            [-d, 14 + n, -d],
            [d, 16 + n, d],
            1.2,
            if n % 2 == 0 { 'n' } else { 'g' },
        );
    }
    f.disk([0, 20, 0], 3, 2, 'z');
    f.orb([0, 23, 0], [2, 3, 2], 'y');
    f
}

// Farther down the hillside. Lights vary by house and stay below the rim.
fn house(i: i32) -> Form {
    let mut f = Form::default();
    let width = [22, 23, 20][i as usize];
    let high = [18, 28, 14][i as usize];
    let stone = ['n', 'm', 'n'][i as usize];
    f.round([-width - 3, 0, -17], [width + 3, 4, 18], 1.5, 'n');
    f.round([1 - width, 0, -12], [width - 1, high, 15], 1.8, stone);
    for x in -3..=3 {
        let z = if (x + i).rem_euclid(3) == 1 {
            '7'
        } else if (x - i) % 2 == 0 {
            'X'
        } else {
            't'
        };
        f.block([5 * x - 1, 4, 15], [5 * x + 2, 11, 16], z);
        f.block([5 * x - 1, 8, 15], [5 * x + 2, 9, 16], 'n');
        if i == 1 {
            f.block([5 * x - 1, 18, 15], [5 * x + 2, 24, 16], z);
        }
    }
    if i == 1 {
        f.round([-width - 2, 11, -17], [width + 2, 16, 18], 1.55, 'n');
    }
    f.round([-width, high - 3, -16], [width, high, 17], 1.55, 'n');
    for n in 0..9 {
        let d = 17 - n * 2;
        f.block(
            [-width + n, high + n, -d],
            [width - n, high + n + 1, d],
            if n % 3 == 0 {
                'n'
            } else if i == 2 {
                'g'
            } else {
                stone
            },
        );
    }
    if i == 0 {
        f.round([4, high + 3, 4], [12, high + 11, 10], 1.5, '7');
        f.round([3, high + 10, 3], [13, high + 13, 11], 1.5, 'n');
    }
    f.line([2 - width, high + 8, 0], [width - 2, high + 8, 0], 1.6, 'm');
    for s in [-1, 1] {
        f.line(
            [s * (width - 6), high + 8, 0],
            [s * (width - 1), high + 11, 0],
            1.5,
            'm',
        );
        for t in [-1, 1] {
            f.line(
                [s * (width - 9), high, 16 * t],
                [s * width, high + 3, 16 * t],
                1.5,
                'n',
            );
            f.orb(
                [s * (width - 2), high - 2, t * 15],
                [2, 3, 2],
                if i == 0 { 'r' } else { 'z' },
            );
        }
    }
    f
}

fn outside() {
    let mut f = Form::default();
    f.block([-12, -2, -12], [12, 0, 12], 'm');
    f.save("rooftops_twilight");
    let mut f = Form::default();
    f.orb([0, 1, 0], [4, 1, 3], 'm');
    f.orb([-3, 1, 2], [2, 1, 2], 'm');
    f.save("rooftops_haze");
    let mut f = Form::default();
    f.orb([0; 3], [1; 3], 't');
    f.save("rooftops_mote");
    for i in 0..3 {
        house(i).save(&format!("rooftops_house{i}"));
    }
}

fn reflections() {
    let mut f = Form::default();
    f.block([-12, 0, -3], [12, 1, 3], 'm');
    f.block([-12, 0, -2], [12, 1, 2], '7');
    f.block([-12, 0, -2], [12, 1, -1], 'h');
    f.save("rooftops_seam");
    let mut f = Form::default();
    f.orb([0; 3], [1, 2, 1], 'I');
    f.save("rooftops_drip");
    for i in 0..2 {
        let mut f = Form::default();
        // Broken shorelines and streaks of sky reflected between overlaps.
        let d = if i == 0 { 1 } else { -1 };
        for (x, z, a, b) in [
            (-14, 3, 10, 4),
            (-7, -4, 9, 5),
            (1, 0, 15, 7),
            (9, 4, 7, 6),
            (15, -2, 10, 4),
        ] {
            f.orb([x, 0, z * d], [a, 1, b], 'm');
        }
        for (x, z, a, b) in [
            (-14, 3, 9, 3),
            (-7, -4, 7, 4),
            (1, 0, 14, 6),
            (9, 4, 6, 5),
            (15, -2, 9, 3),
        ] {
            f.orb([x, 0, z * d], [a, 1, b], 'J');
        }
        f.orb([2, 0, d], [11, 1, 5], '8');
        f.block([-17, 0, 3 * d], [-4, 1, 3 * d + 1], 'I');
        f.block([-7, 0, 2 * d], [5, 1, 2 * d + 1], '9');
        f.block(
            [6, 0, -3 * d],
            [18, 1, -3 * d + 2],
            if i == 0 { '9' } else { 't' },
        );
        f.block(
            [-11, 0, -5 * d],
            [-4, 1, -5 * d + 2],
            if i == 0 { 't' } else { 'I' },
        );
        f.block([10, 0, 4 * d], [13, 1, 4 * d + 1], 'I');
        f.orb([-23, 0, -2 * d], [3, 1, 2], 'J');
        f.orb([23, 0, 3 * d], [4, 1, 2], 'm');
        f.save(&format!("rooftops_puddle{i}"));
    }
    let mut f = Form::default();
    f.block([-6, 0, -1], [4, 1, 1], 'T');
    f.block([5, 0, -1], [7, 1, 1], 'I');
    f.block([2, 0, 2], [6, 1, 3], 't');
    f.save("rooftops_shine");
    let mut f = Form::default();
    for n in 0..40 {
        if !matches!(n,7..=9|22..=24) {
            f.line(
                around(n, 40, 9., 0),
                around(n + 1, 40, 9., 0),
                0.94,
                if n < 16 { 'I' } else { 'T' },
            );
        }
    }
    f.save("rooftops_ripple");
    let mut f = Form::default();
    for side in [-1, 1] {
        f.line([9, 0, 0], [7, 0, 5 * side], 1.2, 'I');
        f.line([7, 0, 5 * side], [2, 0, 7 * side], 1.2, 'T');
        f.line([2, 0, 3 * side], [-5, 0, 6 * side], 1.55, 'T');
        f.line([-5, 0, 6 * side], [-13, 0, 8 * side], 1.35, 'I');
        f.line([-13, 0, 8 * side], [-24, 0, 10 * side], 1., 'J');
        f.line([-12, 0, 4 * side], [-19, 0, 5 * side], 1., 'I');
    }
    f.save("rooftops_wake");
}

pub(super) fn build() {
    for i in 0..4 {
        tile(i as usize).save(&format!("rooftops_tile{i}"));
        jar(i).crate_model(&format!("rooftops_jar{i}"));
    }
    for i in 0..3 {
        stack(i).save(&format!("rooftops_stack{i}"));
        ridge(i).save(&format!("rooftops_ridge{i}"));
    }
    lamp().crate_model("rooftops_lamp");
    spire().save("rooftops_spire");
    outside();
    reflections();
}
