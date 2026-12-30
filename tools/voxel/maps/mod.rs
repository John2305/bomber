//! Small constructive solids, sampled at voxel centers. Coordinates are in
//! model units. Bounds include the low corner and exclude the high corner.
use std::{collections::BTreeMap, fmt::Write, fs, path::Path};

mod atelier;
mod bathhouse;
mod cue_hall;
mod dockyard;
mod kite_hill;
mod letterpress;
mod mosaic;
mod objectives;
mod post_office;
mod rooftops;
mod shadow_theatre;
mod switches;

pub fn build(id: &str) {
    assert!(
        Path::new("assets/voxel/palette.txt").is_file(),
        "Run from the game directory"
    );
    match id {
        "atelier" => atelier::build(),
        "switches" => switches::build(),
        "post_office" => post_office::build(),
        "mosaic" => mosaic::build(),
        "objectives" => objectives::build(),
        "rooftops" => rooftops::build(),
        "kite_hill" => kite_hill::build(),
        "dockyard" => dockyard::build(),
        "shadow_theatre" => shadow_theatre::build(),
        "letterpress" => letterpress::build(),
        "bathhouse" => bathhouse::build(),
        "cue_hall" => cue_hall::build(),
        _ => panic!("Unknown board"),
    }
}

type P = [i32; 3];
#[derive(Default, Clone)]
struct Form(BTreeMap<P, u8>);
impl Form {
    fn dot(&mut self, p: P, c: char) {
        if c == '.' {
            self.0.remove(&p);
        } else {
            self.0.insert(p, c as u8);
        }
    }
    fn fill(&mut self, lo: P, hi: P, c: char, test: impl Fn([f32; 3]) -> bool) {
        for y in lo[1]..hi[1] {
            for z in lo[2]..hi[2] {
                for x in lo[0]..hi[0] {
                    let p = [x, y, z];
                    if test(p.map(|v| v as f32 + 0.5)) {
                        self.dot(p, c);
                    }
                }
            }
        }
    }
    fn block(&mut self, lo: P, hi: P, c: char) {
        self.fill(lo, hi, c, |_| true);
    }
    fn round(&mut self, lo: P, hi: P, r: f32, c: char) {
        let radius = (0..3).fold(r, |a, i| a.min((hi[i] - lo[i]) as f32 * 0.5));
        self.fill(lo, hi, c, |p| {
            (0..3)
                .map(|i| {
                    let d = (lo[i] as f32 + radius - p[i]).max(p[i] - hi[i] as f32 + radius);
                    d.max(0.).powi(2)
                })
                .sum::<f32>()
                <= radius * radius
        });
    }
    fn orb(&mut self, at: P, r: P, c: char) {
        self.fill(
            std::array::from_fn(|i| at[i] - r[i]),
            std::array::from_fn(|i| at[i] + r[i]),
            c,
            |p| {
                (0..3)
                    .map(|i| ((p[i] - at[i] as f32) / r[i] as f32).powi(2))
                    .sum::<f32>()
                    <= 1.
            },
        );
    }
    fn disk(&mut self, at: P, r: i32, h: i32, c: char) {
        let [x, y, z] = at;
        self.fill([x - r, y, z - r], [x + r, y + h, z + r], c, |[a, _, b]| {
            (a - x as f32).powi(2) + (b - z as f32).powi(2) <= (r * r) as f32
        });
    }
    fn line(&mut self, a: P, b: P, r: f32, c: char) {
        let pad = r.ceil() as i32;
        let low = std::array::from_fn(|i| a[i].min(b[i]) - pad);
        let high = std::array::from_fn(|i| a[i].max(b[i]) + pad);
        let d: [f32; 3] = std::array::from_fn(|i| (b[i] - a[i]) as f32);
        let length = d.iter().map(|x| x * x).sum::<f32>().max(1.);
        self.fill(low, high, c, |p| {
            let t =
                ((0..3).map(|i| (p[i] - a[i] as f32) * d[i]).sum::<f32>() / length).clamp(0., 1.);
            (0..3)
                .map(|i| (p[i] - a[i] as f32 - d[i] * t).powi(2))
                .sum::<f32>()
                <= r * r
        });
    }
    fn bounds(&self) -> (P, P) {
        let lo = std::array::from_fn(|i| self.0.keys().map(|p| p[i]).min().unwrap());
        let hi = std::array::from_fn(|i| self.0.keys().map(|p| p[i] + 1).max().unwrap());
        (lo, hi)
    }
    fn part(&self, name: &str, joint: P, out: &mut String) {
        let (lo, hi) = self.bounds();
        let [a, b, c] = joint;
        writeln!(
            out,
            "part {name}\njoint {a} {b} {c}\npivot {} {} {}\nsize {} {} {}",
            a - lo[0],
            b - lo[1],
            c - lo[2],
            hi[0] - lo[0],
            hi[1] - lo[1],
            hi[2] - lo[2]
        )
        .unwrap();
        let layers: Vec<String> = (lo[1]..hi[1])
            .map(|y| {
                let mut layer = String::new();
                for z in lo[2]..hi[2] {
                    for x in lo[0]..hi[0] {
                        layer.push(self.0.get(&[x, y, z]).copied().unwrap_or(b'.') as char);
                    }
                    layer.push('\n');
                }
                layer
            })
            .collect();
        let mut y = 0;
        while y < layers.len() {
            let mut last = y;
            while last + 1 < layers.len() && layers[last + 1] == layers[y] {
                last += 1;
            }
            if layers[y].bytes().any(|b| b != b'.' && b != b'\n') {
                write!(out, "layer {y}").unwrap();
                if last > y {
                    write!(out, "-{last}").unwrap();
                }
                writeln!(out).unwrap();
                out.push_str(&layers[y]);
            }
            y = last + 1;
        }
    }
    fn save(&self, name: &str) {
        let mut out = format!("model {name}\n");
        self.part("main", [0; 3], &mut out);
        fs::write(format!("assets/voxel/{name}.txt"), out).unwrap();
    }
    // Nearest-seed fracture. Every occupied voxel belongs to exactly one
    // chunk. Each local pivot is the center of that chunk at rest.
    fn crate_model(&self, name: &str) {
        self.save(name);
        let mut chunks: Vec<Self> = (0..12).map(|_| Self::default()).collect();
        let (lo, hi) = self.bounds();
        let sites: Vec<_> = (0..12)
            .map(|i| {
                let angle = (i % 6) as f32 * std::f32::consts::TAU / 6. + (i / 6) as f32 * 0.48;
                let scale = if i % 4 == 0 { 0.14 } else { 0.34 };
                let f = [
                    angle.cos() * scale + 0.5,
                    if i < 6 { 0.26 } else { 0.74 },
                    angle.sin() * scale + 0.5,
                ];
                std::array::from_fn::<_, 3, _>(|j| lo[j] as f32 + (hi[j] - lo[j]) as f32 * f[j])
            })
            .collect();
        for (&p, &color) in &self.0 {
            let k = (0..sites.len())
                .min_by_key(|&k| {
                    ((0..3)
                        .map(|j| (sites[k][j] - p[j] as f32 - 0.5).powi(2))
                        .sum::<f32>()
                        * 128.) as i32
                })
                .unwrap();
            chunks[k].dot(p, color as char);
        }
        let mut out = format!("model break_{name}\n");
        assert!(chunks.iter().filter(|p| !p.0.is_empty()).count() >= 9);
        for (i, chunk) in chunks.iter().enumerate().filter(|(_, p)| !p.0.is_empty()) {
            let (a, b) = chunk.bounds();
            let joint = std::array::from_fn(|j| (a[j] + b[j]) / 2);
            chunk.part(&format!("piece{i}"), joint, &mut out);
        }
        fs::write(format!("assets/voxel/break_{name}.txt"), out).unwrap();
    }
}
