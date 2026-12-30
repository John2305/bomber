//! Three stained workbenches with matching felt and marquetry.
use super::Form;

struct Finish {
    name: &'static str,
    stain: char,
    dye: char,
    tint: char,
    warp: char,
    weft: [char; 2],
    stamp: fn(&mut Form, i32, char, char),
}

// Five scalloped leaves meet at a brass fan pin.
fn fan(f: &mut Form, top: i32, ink: char, blush: char) {
    for (leaf, color) in [(0, ink), (1, blush), (2, ink)] {
        f.fill([-8, 13, -7], [8, top, 5], color, |[x, _, z]| {
            let (x, z) = (x.abs(), 4. - z);
            let angle = x.atan2(z).to_degrees();
            let fold = (angle - leaf as f32 * 21.).abs();
            fold <= 10.5 && x * x + z * z <= 104. - 0.18 * fold * fold
        });
    }
    f.disk([0, 13, 4], 2, top - 13, ink);
    f.disk([0, top - 1, 4], 1, 1, 'y');
}

// Four hexagonal cells share their walls in a diamond.
fn comb(f: &mut Form, top: i32, ink: char, glaze: char) {
    for (radius, color) in [(3.5, ink), (1.9, glaze)] {
        f.fill([-6, 13, -8], [6, top, 8], color, |[x, _, z]| {
            let (x, z) = (x.abs(), z.abs());
            let hex = |a: f32, b: f32| a <= radius * 0.866 && b + a * 0.577 <= radius;
            hex(x, (z - 5.).abs()) || hex((x - 3.).abs(), z)
        });
    }
}

fn star(f: &mut Form, top: i32, ink: char, pearl: char) {
    f.fill([-8, 13, -8], [8, top, 8], ink, |[x, _, z]| {
        let (x, z) = (x.abs(), z.abs());
        x.max(z) + 1.8 * x.min(z) <= 8.5
    });
    f.fill([-3, 13, -3], [3, top, 3], pearl, |[x, _, z]| {
        x.abs() + z.abs() <= 3.
    });
}

impl Finish {
    fn mat(&self, i: usize) -> Form {
        let mut f = Form::default();
        f.block([-12, -3, -12], [12, 0, 12], self.stain);
        // A single thread changes shade. Keep the entire walking surface at y = 0.
        let weave = [[self.dye, '7'], [self.warp, self.weft[i]]];
        for z in -11..11 {
            for x in -11..11 {
                f.dot([x, -1, z], weave[(z & 1) as usize][(x & 1) as usize]);
            }
        }
        f
    }

    fn bench(&self) -> Form {
        let mut f = Form::default();
        f.block([-12, -3, -12], [12, 0, 12], self.stain);
        for (x, z, length) in [(-9, -8, 9), (2, -7, 5), (-4, 3, 14), (-8, 8, 6)] {
            f.block([x, -1, z], [x + length, 0, z + 1], self.dye);
        }
        f
    }

    fn corner(&self) -> Form {
        let mut f = Form::default();
        f.round([-12, -3, -12], [12, 9, 12], 2.8, 'D');
        f.round([-12, 5, -12], [12, 10, 12], 2., 'z');
        f.round([-11, 8, -11], [11, 14, 11], 2.6, self.dye);
        for x in [-8, 8] {
            for z in [-8, 8] {
                f.disk([x, 13, z], 1, 1, 'G');
            }
        }
        (self.stamp)(&mut f, 16, 'v', self.tint);
        f
    }

    fn chest(&self, i: usize) -> Form {
        let mut f = super::mosaic::case(['E', 'F'][i]);
        (self.stamp)(&mut f, 15, self.dye, self.tint);
        f
    }
}

pub(super) fn build() {
    for finish in [
        Finish {
            name: "rose",
            stain: 'D',
            dye: 'r',
            tint: 't',
            warp: 'N',
            weft: ['4', '6'],
            stamp: fan,
        },
        Finish {
            name: "jade",
            stain: 'U',
            dye: 'g',
            tint: 'h',
            warp: 'U',
            weft: ['2', '3'],
            stamp: comb,
        },
        Finish {
            name: "ink",
            stain: 'n',
            dye: 'm',
            tint: 'I',
            warp: 'n',
            weft: ['m', '7'],
            stamp: star,
        },
    ] {
        let prefix = format!("atelier_{}", finish.name);
        finish.bench().save(&format!("{prefix}_bench"));
        finish.corner().save(&format!("{prefix}_corner"));
        for i in 0..2 {
            finish.mat(i).save(&format!("{prefix}_mat{i}"));
            finish.chest(i).crate_model(&format!("{prefix}_chest{i}"));
        }
    }
}
