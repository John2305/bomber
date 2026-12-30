//! Loose pieces for the workbench. The marked face and the wind both point
//! along local +Z. A cell is 24 units across.
use super::Form;

fn cheese() -> Form {
    let mut f = Form::default();
    f.round([-10, 0, -10], [10, 15, 10], 3.1, 'y');
    // Carve the eyes into the top and the cut faces. The toasted inner rind
    // follows each cavity so the eyes read even under a very high sun.
    let eyes = [
        ([-3., 15., -3.], 3.6),
        ([4., 15., 3.], 3.1),
        ([-5., 15., 5.], 2.0),
        ([5., 15., -5.], 1.9),
        ([-4., 7., 10.], 3.0),
        ([4., 9., 10.], 1.8),
        ([10., 6., -2.], 2.8),
        ([-10., 8., 2.], 2.5),
        ([3., 6., -10.], 3.0),
    ];
    f.0.retain(|p, color| {
        let [x, y, z] = p.map(|v| v as f32 + 0.5);
        let gap = eyes
            .iter()
            .map(|&([a, b, c], r)| ((x - a).powi(2) + (y - b).powi(2) + (z - c).powi(2)).sqrt() - r)
            .fold(f32::INFINITY, f32::min);
        *color = if gap < 1.3 {
            if y > 14. { b'c' } else { b'a' }
        } else if y < 1. {
            b'b'
        } else if y < 3. {
            b'c'
        } else if y < 12. {
            b'd'
        } else {
            b'y'
        };
        gap >= 0.
    });
    f
}

fn shutter() -> Form {
    let mut f = Form::default();
    f.round([-10, 0, -10], [10, 14, 10], 2.6, 'n');
    for y in [2, 6, 10] {
        f.round([-10, y, -10], [10, y + 3, 10], 1.4, 'J');
    }
    // Only the accepting side has a brass strike plate.
    f.round([-7, 2, 8], [7, 12, 11], 1.4, 'z');
    f.round([-5, 4, 9], [5, 11, 11], 1., 'y');
    f.round([-10, 11, -10], [10, 15, 10], 1.9, 'm');
    f.round([-9, 13, -9], [9, 15, 9], 1., 'n');
    for x in [-7, 7] {
        for z in [-7, 7] {
            f.disk([x, 14, z], 1, 1, 'I');
        }
    }
    // Broad raised arrow, with a bright leading bevel.
    f.fill([-8, 14, -8], [8, 17, 10], 'w', |[x, _, z]| {
        x.abs() < 3. && z <= 2. || z >= 0. && x.abs() + 0.87 * z < 8.2
    });
    f.fill([-8, 16, 0], [8, 17, 10], 'W', |[x, _, z]| {
        (5.7..8.2).contains(&(x.abs() + 0.87 * z))
    });
    f
}

fn spike() -> Form {
    let mut f = Form::default();
    // Four little rollers show below the painted bumper.
    for x in [-6, 6] {
        for z in [-6, 6] {
            f.orb([x, 3, z], [3; 3], '7');
        }
    }
    f.round([-11, 2, -11], [11, 7, 11], 2.3, 'r');
    f.round([-11, 4, -11], [11, 8, 11], 1.9, 'V');
    f.round([-10, 6, -10], [10, 9, 10], 1.4, 'k');
    f.round([-9, 7, -9], [9, 9, 9], 1., 'r');
    for (x, z, radius, height) in [
        (-6, -6, 3, 7),
        (6, -6, 3, 7),
        (-6, 6, 3, 7),
        (6, 6, 3, 7),
        (0, 0, 4, 11),
    ] {
        f.disk([x, 8, z], radius + 1, 2, 'k');
        f.disk([x, 9, z], radius, 2, '7');
        for i in 0..height {
            let r = radius as f32 * (1. - i as f32 / height as f32) + 0.48;
            let color = if i * 3 < height {
                '8'
            } else if i * 3 < height * 2 {
                'T'
            } else {
                'S'
            };
            f.fill(
                [x - radius, 10 + i, z - radius],
                [x + radius, 11 + i, z + radius],
                color,
                |[a, _, b]| (a - x as f32).hypot(b - z as f32) <= r,
            );
        }
    }
    f
}

fn rose() -> Form {
    let mut f = Form::default();
    f.disk([0, 0, 0], 11, 2, 'g');
    f.disk([0, 1, 0], 10, 1, 'h');
    f.disk([0, 1, 0], 8, 1, 'n');
    for (x, z) in [(0, 9), (0, -9), (-9, 0), (9, 0)] {
        f.disk([x, 1, z], 1, 1, 'g');
    }
    f
}

fn vane(edge: char, face: char) -> Form {
    let mut f = Form::default();
    for head in [0, 7] {
        f.fill([-7, 0, head - 8], [7, 2, head + 1], edge, |[x, _, z]| {
            let d = head as f32 - z - x.abs() * 0.65;
            (-0.5..3.2).contains(&d)
        });
        f.fill([-7, 1, head - 8], [7, 3, head + 1], face, |[x, _, z]| {
            let d = head as f32 - z - x.abs() * 0.65;
            (-0.5..1.8).contains(&d)
        });
    }
    f
}

fn wisp() -> Form {
    let mut f = Form::default();
    f.line([0, 1, -11], [0, 1, 6], 0.9, 'I');
    f.line([0, 1, -3], [0, 1, 7], 1.2, 'K');
    f.line([0, 1, 7], [2, 1, 9], 1.15, 'S');
    f.line([2, 1, 9], [4, 1, 7], 1.1, 'S');
    f.line([-4, 1, -6], [-4, 1, 2], 0.96, 'w');
    f
}

pub(super) fn build() {
    cheese().crate_model("switch_cheese");
    shutter().crate_model("switch_shutter");
    spike().save("switch_spike");
    rose().save("switch_rose");
    vane('K', 'S').save("switch_vane");
    vane('Y', 'X').save("switch_alert");
    wisp().save("switch_wisp");
}
