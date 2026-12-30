//! Small, untextured surfaces in the same light as the rest of the field.
use super::*;
use std::f32::consts::TAU;
pub(crate) mod devices;
pub(crate) mod rails;

type Color3 = [u8; 3];
const SEA: Color3 = [37, 234, 244];
const RIM: Color3 = [13, 54, 73];
const MILK: Color3 = [255, 243, 200];
const SUN: Color3 = [255, 168, 24];

impl Builder {
    fn point(&mut self, p: Vec3, n: Vec3, color: Color3, lit: u8) {
        self.places.push(p.to_array());
        let [a, b, c] = n.normalize_or(Vec3::Y).to_array().map(|v| (127. * v) as i8);
        self.facing.push([a, b, c, 0]);
        self.tints.push([color[0], color[1], color[2], 255]);
        self.traits.push([255, lit, 0, 0]);
    }
    pub(super) fn plane(&mut self, q: [Vec3; 4], c: Color3, lit: u8) {
        let i = self.places.len() as u32;
        let normal = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y);
        for p in q {
            self.point(p, normal, c, lit)
        }
        self.order.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        if normal.y < 0.1 {
            self.order.extend([i, i + 2, i + 1, i, i + 3, i + 2])
        }
    }
    fn hoop(&mut self, lo: f32, hi: f32, y: f32, n: usize, c: Color3, lit: u8, gaps: bool) {
        let at = |i: usize, r: f32| {
            let t = i as f32 * TAU / n as f32;
            Vec3::new(t.cos() * r, y, -t.sin() * r)
        };
        for i in 0..n {
            if gaps && (i + n / 8) % (n / 4) < n / 32 {
                continue;
            }
            self.plane([at(i, lo), at(i, hi), at(i + 1, hi), at(i + 1, lo)], c, lit);
        }
    }
    fn dome(&mut self, at: Vec3, r: Vec3, c: Color3, lit: u8, rough: f32) {
        let n = 36;
        let steps = 7;
        let base = self.places.len() as u32;
        for j in 0..=steps {
            let phi = j as f32 / steps as f32 * TAU / 4.;
            for i in 0..n {
                let t = i as f32 * TAU / n as f32;
                let edge = 1.
                    + rough * ((3. * t).cos() + 0.66 * (5. * t + 1.).sin() + 0.27 * (8. * t).cos());
                let normal = Vec3::new(t.cos() * phi.cos(), phi.sin(), -t.sin() * phi.cos());
                let q = normal * Vec3::new(edge, 1., edge) * r;
                self.point(at + q, normal / r, c, lit);
                if j < steps {
                    let i0 = base + j * n + i;
                    let i1 = base + j * n + (i + 1) % n;
                    self.order.extend([i0, i1, i0 + n, i0 + n, i1, i1 + n]);
                }
            }
        }
    }
}

/// Mint enamel with four gaps, around an egg painted on the ground.
pub fn target() -> Mesh {
    let mut out = Builder::default();
    out.hoop(0.44, 0.56, 0., 64, RIM, 22, true);
    out.hoop(0.463, 0.534, 0.012, 64, SEA, 154, true);
    for i in 0..4 {
        let t = TAU * i as f32 / 4.;
        let v = Vec3::new(t.cos(), 0., t.sin());
        let u = v.cross(Vec3::Y);
        let p = v * 0.50 + Vec3::Y * 0.018;
        out.plane(
            [p - v * 0.076, p + u * 0.048, p + v * 0.076, p - u * 0.048],
            MILK,
            122,
        );
    }
    out.dome(Vec3::ZERO, Vec3::new(0.184, 0.008, 0.247), RIM, 23, 0.0);
    out.dome(Vec3::Y * 0.014, Vec3::new(0.15, 0.02, 0.212), MILK, 90, 0.);
    out.dome(
        Vec3::new(0.0, 0.052, 0.03),
        Vec3::new(0.087, 0.034, 0.097),
        SUN,
        99,
        0.,
    );
    out.build()
}

/// Twin chevrons seen vertically above the target through smoke and fire.
pub fn beacon() -> Mesh {
    let mut out = Builder::default();
    for i in 0..2 {
        let p = Vec3::Y * (i as f32 * 0.149);
        for (half, z, c, lit) in [
            (0.057, 0., RIM, 8),
            (0.036, 0.012, if i == 0 { SEA } else { MILK }, 148),
        ] {
            for sign in [-1., 1.] {
                let a = p + Vec3::Z * z;
                let b = a + Vec3::new(0.18 * sign, 0.112, 0.);
                let w = Vec3::Y * half;
                out.plane([a + w, b + w, b - w, a - w], c, lit);
            }
        }
    }
    out.build()
}

pub fn fried() -> Mesh {
    let mut out = Builder::default();
    let r = Vec3::new(0.416, 0.055, 0.35);
    out.dome(Vec3::ZERO, r * 1.065, [158, 77, 30], 20, 0.115);
    out.dome(Vec3::Y * 0.018, r, [255, 246, 214], 39, 0.115);
    let at = Vec3::new(0.034, 0.063, -0.017);
    out.dome(at, Vec3::new(0.181, 0.121, 0.17), [255, 132, 5], 54, 0.);
    out.dome(
        at + Vec3::Y * 0.03,
        Vec3::new(0.16, 0.11, 0.15),
        [255, 187, 9],
        65,
        0.,
    );
    out.dome(
        at + Vec3::new(-0.051, 0.13, 0.03),
        Vec3::new(0.048, 0.014, 0.027),
        [255, 246, 174],
        108,
        0.,
    );
    out.build()
}
