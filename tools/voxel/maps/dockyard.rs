//! A varnished model harbor. Positive X is the bow of each little tug.
use super::Form;
use std::f32::consts::TAU;

fn point(i: i32, count: i32, r: f32, y: i32) -> [i32; 3] {
    let (s, c) = (TAU * i as f32 / count as f32).sin_cos();
    [(r * c).round() as i32, y, (r * s).round() as i32]
}

fn ring(f: &mut Form, y: i32, r: f32, thick: f32, colors: [char; 2]) {
    for i in 0..32 {
        f.line(
            point(i, 32, r, y),
            point(i + 1, 32, r, y),
            thick,
            colors[(i as usize / 4) % 2],
        );
    }
}

fn deck(i: usize) -> Form {
    let mut f = Form::default();
    f.block([-12, -4, -12], [12, 0, 12], 'D');
    for z in [-12, -4, 4] {
        let wood = if i == 1 && z == -4 { '5' } else { 'E' };
        f.round([-12, -3, z + 1], [11, 0, z + 8], 1.25, wood);
        if i == 2 || z == 4 {
            for x in [-10, 8] {
                f.dot([x, -1, z + 4], 'D');
            }
        }
    }
    let x = [-7, 0, -2][i];
    f.block([x, -1, -11], [x + 6, 0, -10], 'F');
    f
}
fn bitt(i: usize) -> Form {
    let mut f = Form::default();
    f.round([-10, 0, -10], [10, 4, 10], 1.9, 'n');
    for x in [-7, 7] {
        for z in [-7, 7] {
            f.disk([x, 4, z], 1, 1, '8');
        }
    }
    f.disk([0, 4, 0], 7, 8, 'k');
    for y in [5, 7] {
        ring(&mut f, y, 7., 1.3, ['6', 'z']);
    }
    f.disk([0, 10, 0], 10, 5, 'n');
    f.disk([0, 14, 0], 9, 1, '7');
    f.disk([0, 14, 0], 7, 1, 'n');
    f.disk([0, 14, 0], 3, 1, '7');
    // All posts bear the same cap. Vary only the loose end of the rope.
    for j in 0..4 {
        let angle = i as i32 * 5 + j + 2;
        f.line(
            point(angle, 32, 7.8, 7),
            point(angle + 1, 32, 9., 5),
            1.25,
            'G',
        );
    }
    f
}

fn fish_crate(i: usize) -> Form {
    let mut f = Form::default();
    f.round([-10, 0, -10], [10, 14, 10], 2.2, 'g');
    f.round([-10, 2, -10], [10, 5, 10], 1.4, 'E');
    f.round([-10, 7, -10], [10, 9, 10], 1., 'h');
    f.round([-11, 11, -11], [11, 17, 11], 2.3, 'D');
    f.round([-11, 13, -11], [11, 18, 11], 2.1, 'G');
    f.round([-9, 16, -9], [9, 18, 9], 1., if i == 1 { 'g' } else { 'h' });
    // Cargo from the fishing fleet, bound with canvas or marked with a fish.
    for x in [-8, 8] {
        for z in [-8, 8] {
            f.disk([x, 17, z], 1, 1, 'E');
        }
    }
    if i < 2 {
        let c = if i == 0 { 'v' } else { 'G' };
        for x in [-6, 4] {
            f.round([x, 17, -10], [x + 2, 19, 10], 0.9, c);
            f.round([x, 0, -11], [x + 2, 18, -9], 0.9, c);
            f.round([x, 0, 9], [x + 2, 18, 11], 0.9, c);
        }
        if i == 0 {
            f.round([-9, 17, -1], [9, 19, 1], 0.8, 'G');
        }
        f.disk([0, 17, 0], 3, 2, 'z');
        f.disk([0, 18, 0], 2, 1, 'y');
    } else {
        let c = if i == 2 { 'v' } else { 'T' };
        f.orb([1, 18, 0], [5, 1, 3], c);
        for s in [-1, 1] {
            f.line([-3, 18, 0], [-6, 18, 3 * s], 1.4, c);
        }
        f.disk([3, 18, 0], 1, 1, 'n');
        if i == 3 {
            for z in [-6, 5] {
                f.block([-8, 17, z], [8, 18, z + 1], 'g');
            }
        }
    }
    f
}
fn buoy() -> Form {
    let mut f = Form::default();
    f.disk([0, 0, 0], 8, 4, 'g');
    f.orb([0, 9, 0], [11, 8, 11], 'y');
    f.disk([0, 6, 0], 11, 2, 'z');
    f.disk([0, 10, 0], 11, 2, 'w');
    f.disk([0, 15, 0], 7, 2, 'z');
    f.disk([0, 17, 0], 6, 2, 'g');
    f.orb([0, 19, 0], [4; 3], 'X');
    f.disk([0, 22, 0], 2, 1, 'W');
    f
}
fn surround() {
    for (mark, name) in [(false, "gunwale"), (true, "stripe")] {
        let mut f = Form::default();
        f.block([-12, 0, -11], [12, 5, 11], 'D');
        f.block([-12, 4, -11], [12, 7, 11], 'n');
        f.block([-12, 7, -11], [12, 9, 11], 'v');
        f.round([-12, 9, -11], [12, 12, 11], 1.45, 'E');
        f.round([-12, 11, -7], [12, 13, 7], 0.9, 'F');
        f.block([-12, 12, -1], [12, 13, 1], 'G');
        for x in [-10, 9] {
            f.block([x, 12, -7], [x + 1, 13, 7], 'D');
            for z in [-5, 5] {
                f.disk([x, 12, z], 1, 1, '9');
            }
        }
        if mark {
            f.round([-3, 12, -9], [3, 14, 9], 1., 'v');
            f.block([-1, 13, -8], [1, 14, 8], 'V');
        }
        f.save(&format!("dockyard_{name}"));
    }
    let mut f = Form::default();
    f.round([-11, 0, -11], [11, 12, 11], 2.5, 'D');
    f.round([-11, 7, -11], [11, 10, 11], 1.5, 'v');
    f.round([-11, 10, -11], [11, 14, 11], 2., 'E');
    f.disk([0, 14, 0], 9, 1, 'n');
    ring(&mut f, 16, 7., 2.7, ['V', 'v']);
    f.save("dockyard_post");
    let mut f = Form::default();
    f.block([-12, -4, -12], [12, 0, 12], 'g');
    f.save("dockyard_felt");
    for x in [-9, -6, -3, 0] {
        f.block([x, -1, -5], [x + 1, 0, -4], '7');
    }
    f.save("dockyard_wakecloth");
    let mut f = Form::default();
    for i in 0..3 {
        ring(&mut f, 2, 2. + 2.6 * i as f32, 1.38, ['G', 'F']);
    }
    f.line([6, 2, 3], [10, 2, -7], 1.3, 'G');
    f.save("dockyard_rope");
    let mut f = Form::default();
    f.disk([0, 0, 0], 5, 3, 'n');
    f.orb([0, 5, 0], [6; 3], 'v');
    f.disk([0, 4, 0], 6, 2, 'V');
    f.disk([0, 10, 0], 3, 3, 'D');
    f.save("dockyard_float");
    let mut f = Form::default();
    f.round([-5, 0, -5], [5, 12, 5], 2.8, 'h');
    f.round([-5, 3, -5], [5, 8, 5], 2., 'v');
    f.disk([0, 11, 0], 2, 6, 'I');
    f.disk([0, 17, 0], 3, 3, 'z');
    f.save("dockyard_flask");
}

fn harbor() {
    let mut f = Form::default();
    f.block([-12, -2, -12], [12, 1, 12], 'J');
    f.save("dockyard_sea");
    let mut f = Form::default();
    f.block([-12, 0, -2], [12, 3, 2], 'D');
    f.round([-12, 2, -2], [12, 4, 2], 0.8, 'G');
    f.block([-12, 2, -2], [12, 4, -1], 'E');
    f.block([-12, 1, -3], [12, 2, -2], 'I');
    for x in [-9, 9] {
        f.disk([x, 3, 0], 1, 1, 'E');
    }
    f.save("dockyard_curb");
    let mut f = Form::default();
    f.line([-6, 1, 0], [-2, 1, -1], 1.12, 'I');
    f.line([-2, 1, -1], [3, 1, 0], 1.12, 'I');
    f.orb([6, 1, -1], [1, 1, 1], 'T');
    f.save("dockyard_surf");
    let mut f = Form::default();
    f.line([0, 1, 1], [4, 1, 1], 0.95, 'I');
    f.orb([-5, 1, -2], [2, 1, 1], 'I');
    f.save("dockyard_wake");
    let mut f = Form::default();
    f.orb([0; 3], [1; 3], 'v');
    f.save("dockyard_glint");
}

fn tug(i: usize) -> Form {
    let mut f = Form::default();
    let paint = if i == 0 { 'V' } else { 'h' };
    // A steep transom and a long curved bow. Lay copper and paint over the keel.
    for (lo, hi, shrink, c) in [
        (-1, 2, 2., 'n'),
        (2, 6, 1., paint),
        (6, 8, 0., 'v'),
        (8, 9, 0., 'D'),
        (8, 9, 2., 'G'),
    ] {
        f.fill([-29, lo, -12], [30, hi, 12], c, |[x, _, z]| {
            let bow = (x - 8.).max(0.) / 22.;
            let stern = (-x - 22.).max(0.) / 7.;
            let hull = 11. - shrink;
            let half = hull * (1. - bow.powf(1.8) - stern.powi(2)).max(0.).sqrt();
            x < 30. - shrink && x > -29. + shrink && z.abs() < half
        });
    }
    for x in [-19, -9, 1, 11, 19] {
        f.block([x, 8, -7], [x + 1, 9, 7], 'F');
    }
    // Wheelhouse with a wraparound band of glass and brass mullions.
    f.round([-7, 9, -7], [10, 14, 7], 1.8, 'v');
    f.round([-6, 13, -7], [9, 19, 7], 1.75, 'n');
    for x in [-6, -1, 3, 8] {
        for z in [-7, 6] {
            f.block([x, 13, z], [x + 1, 19, z + 1], 'T');
        }
    }
    f.round([-8, 18, -8], [11, 21, 8], 1.45, 'w');
    f.round([-7, 20, -7], [10, 22, 7], 0.9, paint);
    f.round([-3, 21, -4], [6, 22, 4], 0.5, 'w');
    f.round([-2, 21, -3], [5, 22, 3], 0.5, 'I');
    f.disk([-14, 9, 0], 5, 11, 'n');
    f.disk([-14, 15, 0], 5, 3, paint);
    f.disk([-14, 20, 0], 5, 2, 'k');
    f.disk([-14, 21, 0], 3, 1, '7');
    f.disk([19, 9, 0], 4, 2, 'E');
    f.disk([19, 10, 0], 3, 4, 'n');
    f.orb([19, 14, 0], [3, 2, 3], 'y');
    for side in [-1, 1] {
        for x in [-20, -10, 1, 12] {
            f.orb([x, 6, side * 10], [3, 4, 2], 'k');
            f.orb([x, 8, side * 10], [2, 2, 2], '7');
        }
        f.line([-23, 9, side * 5], [-23, 13, side * 5], 0.96, 'v');
    }
    f.line([-23, 13, -5], [-23, 13, 5], 0.96, 'v');
    f
}

pub(super) fn build() {
    for i in 0..3 {
        deck(i).save(&format!("dockyard_deck{i}"));
        bitt(i).save(&format!("dockyard_bit{i}"));
    }
    for i in 0..4 {
        fish_crate(i).crate_model(&format!("dockyard_catch{i}"));
    }
    buoy().crate_model("dockyard_buoy");
    surround();
    harbor();
    for i in 0..2 {
        tug(i).save(&format!("dockyard_tug{i}"));
    }
}
