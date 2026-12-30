//! Enamel, brass and faceted steel in the same lighting as the board.
use super::*;

const STEEL: Color3 = [39, 55, 75];
const EDGE: Color3 = [225, 249, 255];
const INK: Color3 = [18, 37, 54];
const BLUE: Color3 = [25, 127, 215];
const HEAT: Color3 = [245, 75, 33];

fn ring(b: &mut Builder, steps: usize, a: (f32, f32), z: (f32, f32), c: Color3, lit: u8) {
    let p = |i: usize, (radius, y): (f32, f32)| {
        let t = i as f32 * TAU / steps as f32;
        Vec3::new(t.cos() * radius, y, -t.sin() * radius)
    };
    for j in 0..steps {
        b.plane([p(j, a), p(j + 1, a), p(j + 1, z), p(j, z)], c, lit);
    }
}

// Keep the same silhouette on every board. Only the fittings change.
pub fn prism(theme: &str) -> Mesh {
    let trim = match theme {
        "windsock" => [245, 117, 37],
        "cue_hall" => [46, 194, 154],
        "shuttle" => [255, 179, 49],
        "cloudstep" => [182, 142, 251],
        _ => [226, 99, 73],
    };
    let mut b = Builder::default();
    // Squat foot, narrow stem and a dark collar behind the four teeth.
    ring(&mut b, 8, (0.377, 0.), (0.377, 0.11), INK, 9);
    ring(&mut b, 8, (0.377, 0.11), (0.244, 0.18), trim, 59);
    ring(&mut b, 8, (0.244, 0.18), (0.25, 0.42), STEEL, 18);
    ring(&mut b, 8, (0.25, 0.42), (0.34, 0.54), INK, 10);
    ring(&mut b, 8, (0.34, 0.54), (0.22, 0.62), trim, 43);
    for axis in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
        let across = Vec3::Y.cross(axis);
        let centre = axis * 0.149 + Vec3::Y * 0.558;
        let tip = axis * 0.568 + Vec3::Y * 0.607;
        let low = centre - Vec3::Y * 0.151;
        let high = centre + Vec3::Y * 0.182;
        let left = centre - across * 0.166;
        let right = centre + across * 0.166;
        b.plane([left, tip, high, high], EDGE, 119);
        b.plane([high, tip, right, right], [154, 188, 203], 47);
        b.plane([right, tip, low, low], STEEL, 24);
        b.plane([low, tip, left, left], INK, 12);
    }
    match theme {
        "cue_hall" => {
            // Glossy ball in a chalk-green ring.
            ring(&mut b, 20, (0.241, 0.60), (0.249, 0.73), INK, 9);
            ring(&mut b, 20, (0.249, 0.73), (0.185, 0.758), trim, 68);
            b.dome(Vec3::Y * 0.749, Vec3::splat(0.177), [226, 42, 55], 81, 0.);
            b.dome(
                Vec3::new(-0.051, 0.91, 0.034),
                Vec3::new(0.046, 0.017, 0.046),
                EDGE,
                188,
                0.,
            );
        }
        "shuttle" => {
            // A wound bobbin between the two wooden rims.
            ring(&mut b, 12, (0.206, 0.61), (0.208, 0.78), [127, 64, 32], 53);
            for i in 0..3 {
                let y = 0.645 + i as f32 * 0.039;
                ring(
                    &mut b,
                    12,
                    (0.222, y),
                    (0.214, y + 0.027),
                    [255, 106, 54],
                    89,
                );
            }
            ring(&mut b, 12, (0.226, 0.78), (0.241, 0.82), [178, 84, 41], 44);
            b.hoop(0.093, 0.241, 0.82, 12, trim, 82, false);
            b.hoop(0., 0.096, 0.817, 12, INK, 23, false);
        }
        "cloudstep" => {
            // A cool, faceted drop. The four cutting edges stay white.
            ring(&mut b, 6, (0.218, 0.60), (0.221, 0.745), INK, 6);
            ring(
                &mut b,
                6,
                (0.223, 0.745),
                (0.161, 0.778),
                [141, 93, 234],
                81,
            );
            ring(&mut b, 6, (0.161, 0.778), (0.051, 0.89), trim, 95);
            b.hoop(0., 0.058, 0.89, 6, EDGE, 180, false);
        }
        _ => {
            ring(&mut b, 4, (0.244, 0.60), (0.214, 0.755), INK, 5);
            ring(&mut b, 4, (0.214, 0.755), (0.165, 0.788), trim, 115);
            ring(&mut b, 4, (0.165, 0.788), (0.075, 0.852), HEAT, 113);
            b.hoop(0., 0.075, 0.852, 4, SUN, 177, false);
        }
    }
    b.build()
}

/// A low bank of bright cumulus puffs with a blue-grey underside.
pub fn cloud() -> Mesh {
    let mut b = Builder::default();
    for (x, y, z, r) in [
        (-0.251, 0., 0.02, 0.205),
        (0.247, 0., 0.02, 0.207),
        (-0.036, 0.06, -0.034, 0.291),
        (0.047, 0., 0.107, 0.201),
    ] {
        let at = Vec3::new(x, y, z);
        b.dome(
            at - Vec3::Y * 0.063,
            Vec3::new(r * 1.05, 0.111, r * 0.75),
            [93, 111, 193],
            49,
            0.,
        );
        b.dome(
            at,
            Vec3::new(r, r * 0.89, r * 0.69),
            if z > 0.1 { [182, 210, 252] } else { EDGE },
            89,
            0.,
        );
    }
    b.build()
}

/// The arc travelling over the cord follows a successful move.
pub fn lift() -> Mesh {
    let mut b = Builder::default();
    for sign in [-1., 1.] {
        let a = Vec3::new(sign * 0.211, 0., -0.167);
        let c = Vec3::new(sign * 0.233, 0., -0.079);
        b.plane(
            [a, c, Vec3::Z * 0.154, Vec3::Z * 0.046],
            if sign < 0. { MILK } else { SEA },
            158,
        );
    }
    b.build()
}

pub fn base() -> Mesh {
    let mut b = Builder::default();
    ring(&mut b, 16, (0.29, -0.55), (0.29, -0.11), INK, 14);
    ring(&mut b, 16, (0.29, -0.11), (0.31, -0.06), SUN, 66);
    ring(&mut b, 16, (0.31, -0.06), (0.23, 0.), EDGE, 60);
    b.dome(Vec3::ZERO, Vec3::splat(0.23), BLUE, 36, 0.);
    b.build()
}

pub fn head() -> Mesh {
    let mut b = Builder::default();
    for (a, z, tone) in [
        ((0.139, 0.), (0.139, 0.31), EDGE),
        ((0.14, 0.19), (0.14, 0.25), BLUE),
        ((0.139, 0.31), (0.21, 0.38), STEEL),
        ((0.21, 0.38), (0.21, 0.47), SUN),
        ((0.21, 0.47), (0.145, 0.486), EDGE),
        ((0.145, 0.486), (0., 0.486), INK),
    ] {
        ring(&mut b, 18, a, z, tone, 49)
    }
    b.hoop(0., 0.085, 0.489, 16, SEA, 156, false);
    b.build()
}

// A hollow amber target before opening, a filled blue tile during flow.
// Keep the centre low enough for the shell and its fuse to stay visible.
pub fn tile(wet: bool) -> Mesh {
    let mut b = Builder::default();
    let high = if wet { EDGE } else { SUN };
    if wet {
        ring(&mut b, 4, (0.61, 0.), (0., 0.016), BLUE, 64);
        b.hoop(0.205, 0.268, 0.025, 36, SEA, 139, false);
    }
    for i in 0..4 {
        let q = Quat::from_rotation_y(i as f32 * TAU * 0.25);
        let quad = |a: f32, z: f32, y: f32| {
            [
                Vec3::new(a, y, z),
                Vec3::new(z, y, z),
                Vec3::new(z, y, a),
                Vec3::new(a, y, a),
            ]
            .map(|v| q * v)
        };
        if wet {
            b.plane(quad(0., 0.46, 0.003), BLUE, 48);
        }
        for (u, v) in [(Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X)] {
            let p = |x: f32, z: f32| q * (u * x + v * z + Vec3::Y * 0.04);
            let lo = if wet { 0.02 } else { 0.16 };
            b.plane(
                [p(lo, 0.49), p(0.49, 0.49), p(0.49, 0.39), p(lo, 0.39)],
                high,
                132,
            );
        }
    }
    b.build()
}

/// Inset the two blue levels into dark channels near the wet tile's edges.
/// The two surfaces have separate transforms so the rails stay full length.
pub fn water_level(fill: bool) -> Mesh {
    let mut b = Builder::default();
    let (inner, outer, half, height, tone, lit) = if fill {
        (0.371, 0.464, 0.35, 0.009, SEA, 165)
    } else {
        (0.338, 0.493, 0.386, 0., INK, 0)
    };
    for (a, bx) in [(inner, outer), (-outer, -inner)] {
        b.plane(
            [
                Vec3::new(a, height, half),
                Vec3::new(bx, height, half),
                Vec3::new(bx, height, -half),
                Vec3::new(a, height, -half),
            ],
            tone,
            lit,
        );
    }
    b.build()
}

pub fn ripple() -> Mesh {
    let mut b = Builder::default();
    b.hoop(0.409, 0.463, 0., 32, EDGE, 148, true);
    b.build()
}

pub fn drop() -> Mesh {
    let mut b = Builder::default();
    ring(&mut b, 6, (0., -1.), (0.58, -0.20), BLUE, 98);
    ring(&mut b, 6, (0.58, -0.20), (0.48, 0.45), SEA, 143);
    ring(&mut b, 6, (0.48, 0.45), (0., 1.), EDGE, 176);
    b.build()
}
