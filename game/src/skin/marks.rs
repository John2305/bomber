//! Marks shared by the countdown and the five moving examples.
use super::*;

const AQUA: Ink = [75, 214, 246];
const DARK: Ink = [23, 39, 51];

fn segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let v = b - a;
    (p - a - v * ((p - a).dot(v) / v.length_squared()).clamp(0., 1.)).length()
}

fn sample(name: &str, p: Vec2) -> Option<Ink> {
    let (x, y) = (p.x, p.y);
    let a = p.abs();
    let (u, v) = (a.max_element(), a.min_element());
    let r = p.length();
    Some(match name {
        "prism" => {
            // Four long teeth around a dark diamond with a hot, faceted centre.
            if x.abs() + y.abs() < 0.32 {
                if x + y < -0.10 {
                    [255, 227, 147]
                } else {
                    [254, 101, 65]
                }
            } else if u + 2.05 * v < 1. {
                if (if a.x > a.y { y } else { x }) < 0. {
                    CREAM
                } else {
                    [154, 188, 207]
                }
            } else if u < 0.43 {
                if u > 0.34 { [224, 104, 58] } else { DARK }
            } else {
                return None;
            }
        }
        "groove" => {
            let centre = Vec2::splat(-0.42);
            let d = (p.max(centre) - centre).length();
            if y < -0.52 && (x.abs() + 0.96 + y < 0.42) {
                CREAM
            } else if (d - 0.42).abs() < 0.13 {
                [244, 167, 42]
            } else if ((d - 0.42).abs() - 0.26).abs() < 0.064 {
                [255, 235, 153]
            } else {
                return None;
            }
        }
        "spray" | "drop" => {
            let q = Vec2::new(x, y - 0.06);
            let border = if y < -0.04 {
                x.abs() - (y + 0.95) * 0.58
            } else {
                q.length() - 0.53
            };
            if (p - Vec2::new(-0.19, 0.06)).length() < 0.105 {
                CREAM
            } else if border < -0.08 {
                if x + y > 0.22 { [32, 153, 224] } else { AQUA }
            } else if border < 0. {
                [191, 250, 255]
            } else if name == "spray"
                && y > 0.29
                && (((Vec2::new(x, 3.4 * (y - 0.55))).length() - 0.81).abs() < 0.098)
            {
                AQUA
            } else {
                return None;
            }
        }
        "breeze" => {
            if a.y > 0.69 {
                return None;
            }
            let d = x + a.y;
            if (d - 0.78).abs() < 0.217 {
                [255, 239, 194]
            } else if d.abs() < 0.217 {
                GOLD
            } else if segment(p, Vec2::new(-0.88, 0.), Vec2::new(-0.43, 0.)) < 0.081 {
                GOLD
            } else {
                return None;
            }
        }
        "line" => {
            if (p - Vec2::new(0., -0.48)).abs().dot(Vec2::new(0.85, 1.)) < 0.50 {
                if (x < 0.) == (y < -0.48) {
                    [255, 109, 72]
                } else {
                    [255, 235, 177]
                }
            } else if y > 0.05 && (x - 0.14 * (y * 7.).sin()).abs() < 0.089 {
                [255, 207, 102]
            } else {
                return None;
            }
        }
        "burst" => {
            if u + 2.6 * v < 0.85 || r < 0.34 {
                [255, 246, 182]
            } else if u + 2.6 * v < 1.1 || r < 0.50 || (u - v < 0.113 && r < 0.79) {
                [255, 155, 46]
            } else {
                return None;
            }
        }
        "ripple" if (r - 0.80).abs() < 0.105 => [140, 241, 255],
        _ => return None,
    })
}

pub(super) fn render(name: &str) -> Image {
    const N: i32 = 96;
    let mut out = Paint::new(N, N);
    for j in 0..N {
        for i in 0..N {
            let p = (Vec2::new(i as f32, j as f32) + Vec2::splat(0.5)) * 2. / N as f32 - Vec2::ONE;
            if let Some(c) = sample(name, p) {
                out.dot(i, j, c, 255);
            }
        }
    }
    let mut image = out.image();
    image.sampler = ImageSampler::linear();
    image
}
