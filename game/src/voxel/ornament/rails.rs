//! A fluted ceramic drain and a folded paper scoop. The two openings match
//! the billiards rail, west to south before the board's quarter turns.
use super::*;

const INK: Color3 = [28, 33, 66];
const CLAY: Color3 = [43, 78, 105];
const GLAZE: Color3 = [251, 244, 218];
const GOLD: Color3 = [255, 182, 63];
const FOLD: Color3 = [41, 69, 142];
const PAPER: Color3 = [255, 232, 172];

fn path(t: f32, width: f32, y: f32) -> Vec3 {
    const R: f32 = 0.254;
    if t <= 0. {
        Vec3::new(-R + (0.5 - R) * t, y, -width)
    } else if t >= 1. {
        Vec3::new(width, y, R + (0.5 - R) * (t - 1.))
    } else {
        let (s, c) = (t * TAU * 0.25).sin_cos();
        Vec3::new(-R + s * (R + width), y, R - c * (R + width))
    }
}

fn strip(b: &mut Builder, span: [f32; 2], a: [f32; 2], z: [f32; 2], ink: Color3, lit: u8) {
    let [start, end] = span;
    let p = |t, [w, y]: [f32; 2]| path(t, w, y);
    b.plane([p(start, a), p(end, a), p(end, z), p(start, z)], ink, lit);
}

fn channel(b: &mut Builder, paper: bool) {
    let steps = if paper { 3 } else { 12 };
    let width = if paper { 0.176 } else { 0.207 };
    for i in -1..=steps {
        let span = [i as f32 / steps as f32, (i + 1) as f32 / steps as f32];
        let span = if i < 0 {
            [-1., 0.]
        } else if i == steps {
            [1., 2.]
        } else {
            span
        };
        strip(b, span, [-width, 0.], [width, 0.], INK, 12);
        for side in [-1., 1.] {
            let w = width * side;
            let mut band = |a, y, z, h, ink, lit| {
                let [l, r] = if side < 0. {
                    [[w * z, h], [w * a, y]]
                } else {
                    [[w * a, y], [w * z, h]]
                };
                strip(b, span, l, r, ink, lit);
            };
            if paper {
                band(0., 0.09, 0.22, 0.093, GOLD, 90);
                band(
                    0.22,
                    0.093,
                    0.84,
                    0.034,
                    if side > 0. { FOLD } else { [63, 151, 201] },
                    50,
                );
                band(0.84, 0.034, 0.96, 0.026, PAPER, 46);
            } else {
                band(0., 0.026, 0.44, 0.026, CLAY, 28);
                band(0.44, 0.026, 0.60, 0.116, [91, 158, 164], 47);
                band(0.60, 0.116, 0.83, 0.116, GLAZE, 68);
                band(0.83, 0.116, 0.90, 0.042, CLAY, 19);
            }
        }
    }
    if paper {
        // Fold away from the path. Leave the opposite corners of the cell clear.
        for [a, tip, c, d] in [
            [
                path(-0.92, 0.10, 0.049),
                Vec3::new(-0.10, 0.12, -0.414),
                path(0.9, 0.12, 0.05),
                path(0.3, 0.225, 0.203),
            ],
            [
                path(0.1, -0.12, 0.05),
                Vec3::new(-0.417, 0.13, 0.408),
                path(1.88, -0.10, 0.049),
                path(0.68, -0.24, 0.191),
            ],
        ] {
            b.plane([a, tip, d, d], PAPER, 72);
            b.plane([tip, c, d, d], [244, 85, 54], 59);
            b.plane([c, a, d, d], FOLD, 41);
        }
        b.dome(
            path(0.5, 0., 0.12),
            Vec3::new(0.078, 0.136, 0.078),
            GOLD,
            123,
            0.,
        );
    } else {
        for t in [-0.82, -0.5, 1.38, 1.70] {
            strip(
                b,
                [t, t + 0.124],
                [-0.107, 0.06],
                [0.107, 0.06],
                [215, 189, 106],
                45,
            );
        }
        strip(
            b,
            [0.18, 0.82],
            [-0.031, 0.051],
            [0.031, 0.051],
            [131, 217, 205],
            58,
        );
    }
}

pub fn rail(paper: bool, straight: bool) -> Mesh {
    let mut b = Builder::default();
    if straight {
        for i in 0..3 {
            let z = i as f32 * 0.292 - 0.4;
            let p = |x, z| Vec3::new(x, 0.03, z);
            b.plane(
                [
                    p(-0.038, z),
                    p(-0.038, z + 0.21),
                    p(0.038, z + 0.21),
                    p(0.038, z),
                ],
                if paper { GOLD } else { GLAZE },
                51,
            );
        }
    } else {
        channel(&mut b, paper)
    }
    b.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn channel_ends_match_the_original_rail_for_each_quarter_turn() {
        for (i, [x, z]) in [[-1., 1.], [1., 1.], [1., -1.], [-1., -1.]]
            .into_iter()
            .enumerate()
        {
            let q = Quat::from_rotation_y(i as f32 * TAU / 4.);
            let openings = q * (path(-1., 0., 0.) + path(2., 0., 0.));
            assert!(openings.distance(Vec3::new(x, 0., z) * 0.5) < 0.00001);
        }
        for paper in [true, false] {
            let mut b = Builder::default();
            channel(&mut b, paper);
            assert!(
                b.places
                    .iter()
                    .all(|&[x, y, z]| x.abs() <= 0.5 && z.abs() <= 0.5 && (0.0..0.3).contains(&y))
            );
        }
    }
}
