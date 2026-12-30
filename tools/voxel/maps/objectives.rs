//! Jewels on a lapidary's bench and small jumping beetles on the riverbank.
//! A cell is 24 units wide. Both the beetle and its wake point toward +Z.
use super::Form;

// Set the table of the stone perpendicular to the 55 degree camera. The
// outline, hue and number of enamel dots all encode the same value.
fn gem(value: u8) -> Form {
    let (rim, shade, face, light, flash, dots): (_, _, _, _, _, &[(f32, f32)]) = match value {
        1 => ('m', 'J', 'I', 'K', 'S', &[(0., 0.)]),
        2 => ('r', 'N', 'O', 't', 'w', &[(-2.9, 0.), (2.9, 0.)]),
        3 => ('a', 'c', 'y', 'X', 'w', &[(-4., 1.5), (4., 1.5), (0., -2.)]),
        _ => unreachable!(),
    };
    let mut f = Form::default();
    let (sin, cos) = 55_f32.to_radians().sin_cos();
    for x in -10..10 {
        for y in 0..16 {
            for z in -11..11 {
                let u = x as f32 + 0.5;
                let h = y as f32 + 0.5 - 8.;
                let t = z as f32 + 0.5;
                let v = h * cos - t * sin;
                let depth = h * sin + t * cos;
                let a = u.abs();
                let b = v.abs();
                let radius = match value {
                    1 => a / 8. + b / 9.,
                    2 => (a / 9.).max(b / 7.).max((a + b) / 12.5),
                    _ => (a / 10.)
                        .max(v / 7.)
                        .max((a + 1.2 * v) / 14.)
                        .max((a - v) / 10.),
                };
                // A flat table, bevelled crown, narrow girdle and pointed pavilion.
                if radius > 1.
                    || depth < -1.5 - 5. * (1. - radius)
                    || depth > 4.5_f32.min(1. + 9. * (1. - radius))
                {
                    continue;
                }
                let mut color = if depth < 0. || radius > 0.90 {
                    rim
                } else if radius < 0.59 {
                    face
                } else if u < 0. && v > 1. && radius > 0.76 {
                    flash
                } else if u < -b || v > a || (u > 0. && v < -a) {
                    light
                } else {
                    shade
                };
                if depth > 1. {
                    for &(dx, dy) in dots {
                        let distance = (u - dx).hypot(v - dy);
                        if distance < 1.75 {
                            color = 'W';
                        } else if distance < 2.7 {
                            color = rim;
                        }
                    }
                }
                f.dot([x, y, z], color);
            }
        }
    }
    f
}

fn beetle() -> Form {
    let mut f = Form::default();
    for s in [-1, 1] {
        for z in [-5, 1, 6] {
            f.line([4 * s, 5, z], [8 * s, 2, z - 1], 1.6, 'k');
            f.orb([8 * s, 2, z], [2, 2, 3], 'a');
            f.orb([8 * s, 2, z + 1], [2, 1, 2], 'd');
        }
    }
    f.orb([0, 7, -2], [8, 7, 8], 'r');
    for s in [-1, 1] {
        f.orb([4 * s, 9, -3], [5, 6, 7], 'V');
        f.orb([4 * s, 12, -4], [4, 3, 5], 'c');
        f.orb([5 * s, 14, -5], [2, 1, 2], 'y');
        f.orb([7 * s, 12, -1], [1, 2, 1], 'r');
    }
    f.line([0, 12, -8], [0, 14, 1], 1.05, 'r');
    f.orb([0, 8, 5], [7, 6, 6], 'n');
    for s in [-1, 1] {
        f.line([4 * s, 12, 4], [7 * s, 17, 2], 1., 'k');
        f.orb([7 * s, 17, 2], [2; 3], 'y');
        f.orb([3 * s, 12, 8], [3; 3], 'w');
        f.orb([3 * s, 13, 9], [2; 3], 'k');
        f.dot([3 * s - 1, 14, 9], 'S');
        f.orb([5 * s, 9, 9], [2, 1, 1], 't');
    }
    f
}

fn step() -> Form {
    let mut f = Form::default();
    // A broad arrowhead, with a dark float visible against white ripples.
    for (y, padding, color) in [(0, 1.4, 'n'), (1, 0., 'y')] {
        f.fill([-8, y, -8], [8, y + 2, 8], color, |[x, _, z]| {
            (x.abs() < 2. + padding && z >= -6. - padding && z <= 1.)
                || (z >= -1. - padding && x.abs() + z < 6. + padding)
        });
    }
    f.fill([-6, 2, -1], [6, 3, 7], 'W', |[x, _, z]| {
        (3.8..6.).contains(&(x.abs() + z))
    });
    f
}

fn ring() -> Form {
    let mut f = Form::default();
    f.fill([-12, 0, -12], [12, 1, 12], 'm', |[x, _, z]| {
        (8.6..12.).contains(&x.hypot(z))
    });
    f.fill([-12, 1, -12], [12, 2, 12], 'K', |[x, _, z]| {
        (9.2..11.6).contains(&x.hypot(z)) && (x.abs() - z.abs()).abs() > 1.3
    });
    for s in [-1, 1] {
        f.disk([10 * s, 1, 0], 2, 1, 'S');
        f.disk([0, 1, 10 * s], 2, 1, 'S');
    }
    f
}

// Rough crystal samples on a slate plinth, outside the playable area only.
fn geode() -> Form {
    let mut f = Form::default();
    f.orb([0, 3, 0], [11, 3, 9], '7');
    f.disk([0, 4, 0], 8, 2, 'n');
    for (x, z, height, lean) in [(-3, 0, 15, -3), (1, -3, 22, 1), (4, 3, 12, 2)] {
        for y in 5..height {
            let center = x as f32 + lean as f32 * (y - 5) as f32 / (height - 5) as f32;
            let width = (height - y).min(4) as f32;
            for (left, right, color) in [(-4., -2., 'I'), (-2., 1., 'J'), (1., 4., 'm')] {
                f.fill([-11, y, z - 4], [11, y + 1, z + 4], color, |[a, _, b]| {
                    let u = a - center;
                    let v = b - z as f32;
                    (left..right).contains(&u) && v.abs().max(u.abs() + 0.55 * v.abs()) < width
                });
            }
        }
    }
    f
}

fn reeds() -> Form {
    let mut f = Form::default();
    f.orb([-3, 1, 1], [8, 1, 7], 'A');
    f.orb([5, 1, -2], [6, 1, 6], 'B');
    for (x, z, height) in [(-4, 2, 13), (2, -2, 17)] {
        f.line([0, 1, 0], [x, height, z], 1., 'C');
        f.line([x, height, z], [x, height + 4, z], 1.8, 'E');
        f.line([x, height + 3, z], [x, height + 5, z], 1.2, 'G');
    }
    for (x, z) in [(-8, -3), (7, 4), (2, 6)] {
        f.line([0, 1, 0], [x, 8, z], 1.6, 'B');
    }
    f
}

pub(super) fn build() {
    for value in 1..=3 {
        gem(value).save(&format!("objective_gem{value}"));
    }
    beetle().save("objective_bug");
    step().save("objective_step");
    ring().save("objective_ring");
    geode().save("objective_geode");
    reeds().save("objective_reeds");
}
