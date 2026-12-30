//! A jigsaw maker's bench. Keep the cutting mat level, even under a channel,
//! and put the stronger colors on the loose pieces outside the wooden frame.
use super::Form;

fn mat(i: usize) -> Form {
    let mut f = Form::default();
    f.block([-12, -3, -12], [12, 0, 12], 'n');
    // The floor mesh averages a two-by-two weave into muted plum felt.
    let weft = if i & 1 == 0 { '7' } else { '4' };
    let colors = [['m', 'r'], ['7', weft]];
    for z in -11..11 {
        for x in -11..11 {
            f.dot([x, -1, z], colors[(z & 1) as usize][(x & 1) as usize]);
        }
    }
    if i >= 2 {
        for x in [-8, -4, 4, 8] {
            f.block([x - 1, -1, -11], [x + 1, 0, -9], '7');
        }
    }
    f
}

// Each die has a broad iron foot and one large slotted screw head.
fn die(i: usize) -> Form {
    let mut f = Form::default();
    f.round([-11, 0, -11], [11, 5, 11], 2.3, 'n');
    f.round([-10, 2, -10], [10, 6, 10], 1.9, '7');
    for x in [-7, 7] {
        for z in [-7, 7] {
            f.disk([x, 5, z], 1, 1, '9');
        }
    }
    f.disk([0, 5, 0], 8, 6, 'n');
    f.disk([0, 7, 0], 8, 2, '7');
    f.disk([0, 10, 0], 10, 3, 'n');
    f.disk([0, 12, 0], 10, 2, '8');
    f.disk([0, 13, 0], 8, 1, '7');
    f.disk([0, 13, 0], 7, 3, '9');
    f.disk([0, 15, 0], 6, 1, '8');
    let [a, b] = [[5, 0], [4, 4], [4, -4]][i];
    f.line([-a, 15, -b], [a, 15, b], 1.45, 'n');
    f
}

// A pair of round tabs and two sockets, cut from the same stencil on
// the chests, corner blocks and spare parts scattered on the bench.
fn piece(f: &mut Form, y: i32, height: i32, color: char) {
    f.fill([-8, y, -8], [8, y + height, 8], color, |[x, _, z]| {
        let (x, z) = (x + 1., z - 1.);
        let circle = |a: f32, b: f32| (x - a).powi(2) + (z - b).powi(2) <= 2.65f32.powi(2);
        (x.abs() <= 5. && z.abs() <= 5. || circle(6., 0.) || circle(0., -6.))
            && !circle(-5., 0.)
            && !circle(0., 5.)
    });
}

fn chest(i: usize) -> Form {
    let (wood, inlay) = [('E', 'g'), ('F', 'r'), ('E', 'E'), ('F', 'U')][i];
    let mut f = case(wood);
    piece(&mut f, 13, 2, inlay);
    f
}

pub(super) fn case(wood: char) -> Form {
    let mut f = Form::default();
    f.round([-9, 0, -9], [9, 12, 9], 2., wood);
    f.round([-10, 0, -10], [10, 3, 10], 1.35, 'D');
    f.round([-10, 8, -10], [10, 11, 10], 1.4, 'D');
    f.round([-10, 10, -10], [10, 14, 10], 1.8, 'F');
    f.round([-8, 12, -8], [8, 14, 8], 1., 'G');
    for side in [-1, 1] {
        let z = side * 9;
        f.round([-2, 6, z - 1], [2, 11, z + 1], 1., 'z');
        f.block([-1, 7, z - 1], [1, 9, z + 1], 'G');
        for x in [-7, 7] {
            f.disk([x, 13, side * 7], 1, 1, 'E');
        }
    }
    f
}

// The only luminous material on a container is the center of the flower.
fn flower_tin() -> Form {
    let mut f = Form::default();
    f.disk([0, 0, 0], 7, 4, 'z');
    f.orb([0, 8, 0], [10, 8, 10], 'y');
    f.disk([0, 6, 0], 10, 2, 'v');
    f.disk([0, 10, 0], 10, 3, 'z');
    f.disk([0, 12, 0], 10, 2, 'y');
    f.disk([0, 14, 0], 9, 1, 'r');
    for (x, z) in [(6, 0), (3, 5), (-3, 5), (-6, 0), (-3, -5), (3, -5)] {
        f.orb([x, 15, z], [3, 3, 3], 'y');
        f.orb([x, 17, z], [2, 1, 2], 'v');
    }
    f.disk([0, 15, 0], 4, 3, 'z');
    f.orb([0, 18, 0], [3, 3, 3], 'X');
    f.disk([-1, 20, -1], 1, 1, 'W');
    f
}

fn ruler(clamp: bool) -> Form {
    let mut f = Form::default();
    f.block([-12, -3, -12], [12, 3, 12], 'D');
    f.round([-12, 1, -11], [12, 8, 11], 1.8, 'E');
    for z in [-10, 6] {
        f.round([-12, 6, z], [12, 9, z + 4], 1.2, 'D');
        f.block([-12, 8, z + 1], [12, 9, z + 2], 'z');
    }
    f.round([-12, 7, -6], [12, 10, 6], 1.25, 'F');
    for x in (-12..12).step_by(3) {
        let length = if x % 12 == 0 { 6 } else { 3 };
        f.block([x, 9, -5], [x + 1, 10, length - 5], 'D');
    }
    f.block([-12, 9, 3], [12, 10, 4], 'G');
    if clamp {
        f.round([-4, 8, -11], [4, 12, 11], 1.8, 'g');
        for z in [-7, 7] {
            f.disk([0, 11, z], 2, 2, 'z');
            f.disk([0, 12, z], 1, 1, 'G');
        }
    }
    f
}

fn corner() -> Form {
    let mut f = Form::default();
    f.round([-12, -3, -12], [12, 9, 12], 2.8, 'D');
    f.round([-12, 5, -12], [12, 10, 12], 2., 'z');
    f.round([-11, 8, -11], [11, 14, 11], 2.6, 'g');
    for x in [-8, 8] {
        for z in [-8, 8] {
            f.disk([x, 13, z], 1, 1, 'G');
        }
    }
    piece(&mut f, 13, 3, 'G');
    f
}

fn pencils() -> Form {
    let mut f = Form::default();
    f.disk([0, 0, 0], 6, 3, 'D');
    f.disk([0, 2, 0], 7, 11, 'g');
    f.disk([0, 5, 0], 7, 2, 'h');
    f.disk([0, 12, 0], 8, 2, 'z');
    f.disk([0, 13, 0], 6, 1, 'n');
    for (x, y, z, color) in [
        (-4, 24, 1, 'p'),
        (3, 28, -3, 'h'),
        (2, 22, 3, 'G'),
        (-2, 26, -3, 'N'),
    ] {
        let end = [x * 2, y, z * 2];
        f.line([x, 13, z], end, 1.95, color);
        f.line(end, [end[0], y + 3, end[2]], 1.5, 'G');
        f.orb([end[0], y + 4, end[2]], [1; 3], color);
    }
    f
}

fn bench() {
    let mut f = Form::default();
    f.block([-12, -3, -12], [12, 0, 12], 'D');
    for z in [-9, -2, 6] {
        f.block([-7, -1, z], [4, 0, z + 1], '4');
    }
    f.save("mosaic_bench");
    pencils().save("mosaic_pencils");
    for (color, name) in [('h', "jade"), ('p', "clay"), ('N', "plum")] {
        let mut f = Form::default();
        piece(&mut f, 0, 2, 'E');
        piece(&mut f, 2, 2, color);
        f.save(&format!("mosaic_{name}"));
    }
    let mut f = Form::default();
    f.disk([-2, 0, -2], 7, 3, 'z');
    f.disk([-2, 0, -2], 5, 3, '.');
    f.line([3, 2, 3], [9, 2, 9], 2.15, 'g');
    f.line([3, 2, 3], [5, 2, 5], 1.85, 'z');
    f.block([-6, 2, -7], [-2, 3, -6], 'G');
    f.save("mosaic_lens");
    let mut f = Form::default();
    f.block([-2, 0, -1], [1, 1, 1], 'G');
    f.block([1, 0, -1], [2, 2, 1], 'F');
    f.save("mosaic_curl");
    let mut f = Form::default();
    f.orb([0; 3], [1; 3], 'v');
    f.save("mosaic_dust");
}

pub(super) fn build() {
    for i in 0..4 {
        mat(i).save(&format!("mosaic_mat{i}"));
        chest(i).crate_model(&format!("mosaic_chest{i}"));
    }
    for i in 0..3 {
        die(i).save(&format!("mosaic_die{i}"));
    }
    flower_tin().crate_model("mosaic_flower");
    ruler(false).save("mosaic_ruler");
    ruler(true).save("mosaic_clamp");
    corner().save("mosaic_corner");
    bench();
}
