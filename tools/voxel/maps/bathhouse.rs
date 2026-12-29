//! Celadon floor tiles, soapstone stools and cedar bath pails.
use super::Form;

fn tile(i: usize) -> Form {
    let mut f = Form::default();
    f.block([-12, -3, -12], [12, 0, 12], 'm');
    f.round([-11, -3, -11], [11, 0, 11], 1.4, 'J');
    // Keep the pale glaze on the bevels to frame a light silhouette.
    f.block([-9, -1, -10], [5, 0, -9], 'I');
    f.block([-10, -1, -8], [-9, 0, -1], 'I');
    if i == 2 {
        f.block([2, -1, 9], [9, 0, 10], 'I');
        f.block([9, -1, 3], [10, 0, 8], 'I');
    }
    if i == 1 {
        for a in [-1, 1] {
            f.disk([a * 7, -1, a * 7], 2, 1, 'I');
            f.dot([a * 7, -1, a * 7], 'J');
        }
    }
    f
}

fn stool(i: usize) -> Form {
    let mut f = Form::default();
    for (y, r, h, c) in [
        (0, 10, 3, 'n'),
        (2, 9, 3, '7'),
        (5, 7, 5, '7'),
        (8, 9, 3, 'n'),
        (10, 11, 4, '7'),
        (14, 11, 2, '8'),
        (15, 9, 1, 'm'),
    ] {
        f.disk([0, y, 0], r, h, c);
    }
    f.disk([0, 15, 0], 7, 1, ['7', '7', '8'][i]);
    // The pierced grip remains dark even in strong overhead light.
    if i == 0 {
        f.round([-5, 15, -2], [5, 16, 2], 0.5, 'n');
    } else {
        f.disk([0, 15, 0], 3, 1, 'n');
        for a in [-1, 1] {
            f.disk([a * 5, 15, 0], 1, 1, '9');
            f.disk([0, 15, a * 5], 1, 1, '9');
        }
    }
    f
}

fn pail(i: usize) -> Form {
    let mut f = Form::default();
    let cedar = if i == 3 { 'p' } else { 'F' };
    f.disk([0, 0, 0], 9, 9, cedar);
    f.disk([0, 7, 0], 10, 6, cedar);
    for j in 0..12 {
        let a = j as f32 * std::f32::consts::TAU / 12.;
        let (s, c) = a.sin_cos();
        let at = |r: f32, y| [(c * r).round() as i32, y, (s * r).round() as i32];
        f.line(at(8.4, 1), at(9.2, 12), 0.86, 'E');
    }
    let trim = if i == 4 { 'y' } else { 'D' };
    f.disk([0, 2, 0], 10, 2, trim);
    f.disk([0, 9, 0], 11, 2, trim);
    f.disk([0, 12, 0], 10, 2, 'G');
    f.disk([0, 13, 0], 8, 1, 'F');
    if i <= 1 {
        for z in [-4, 0, 4] {
            f.block([-6, 13, z], [6, 14, z + 1], 'E');
        }
        let strap = if i == 0 { 'v' } else { 'd' };
        for x in [-5, 3] {
            f.round([x, 13, -8], [x + 2, 15, 8], 0.9, strap);
        }
    } else if i <= 3 {
        // Folded bath towels.
        let edge = if i == 2 { 't' } else { 'h' };
        f.round([-7, 13, -5], [7, 16, 6], 1.4, edge);
        f.round([-7, 15, -6], [7, 18, 4], 1.4, 'v');
        f.block([-5, 17, -5], [-3, 18, 3], edge);
        f.block([3, 17, -5], [5, 18, 3], edge);
    } else {
        f.disk([0, 13, 0], 8, 1, 'I');
        duck(&mut f, 14);
    }
    f
}

fn duck(f: &mut Form, y: i32) {
    f.orb([0, y + 2, 0], [7, 4, 6], 'y');
    f.orb([-5, y + 4, -3], [3, 3, 3], 'y');
    f.orb([2, y + 7, 2], [5, 5, 5], 'y');
    f.orb([4, y + 6, 6], [3, 2, 3], 'c');
    f.orb([0, y + 8, 6], [1, 1, 1], 'k');
    f.orb([6, y + 8, 3], [1, 1, 1], 'k');
    f.orb([0, y + 11, 1], [2, 1, 1], 'w');
    f.orb([-4, y + 3, 3], [3, 2, 2], 'd');
}

fn boundaries() {
    let mut f = Form::default();
    f.block([-12, -3, -12], [12, 5, 12], 'm');
    for z in [-10, 10] {
        f.round([-12, 3, z - 2], [12, 10, z + 2], 1.5, 'S');
    }
    for x in [-6, 6] {
        f.round([x - 6, 3, -8], [x + 6, 10, 8], 1.2, 'J');
        f.block([x - 5, 9, -7], [x + 5, 10, 7], 'I');
        f.fill([x - 4, 9, -5], [x + 4, 10, 5], 'm', |[u, _, v]| {
            (u - x as f32).abs() + v.abs() < 4.
        });
        f.disk([x, 9, 0], 2, 1, 'w');
    }
    f.save("bathhouse_border");
    let mut tap = Form::default();
    tap.round([-12, -2, -12], [12, 11, 12], 1.8, 'm');
    tap.round([-11, 8, -11], [11, 13, 11], 1.9, 'S');
    tap.disk([0, 13, 0], 9, 2, 'J');
    tap.disk([0, 14, 0], 6, 3, 'z');
    tap.disk([0, 16, 0], 3, 6, 'y');
    for a in [-1, 1] {
        tap.line([0, 21, 0], [a * 7, 21, 0], 1.8, 'z');
        tap.line([0, 21, 0], [0, 21, a * 7], 1.8, 'z');
        tap.orb([a * 7, 21, 0], [3; 3], 'y');
        tap.orb([0, 21, a * 7], [3; 3], 'y');
    }
    tap.disk([0, 22, 0], 3, 2, 'c');
    tap.save("bathhouse_valve");
}

fn pool() {
    for i in 0..2 {
        let mut f = Form::default();
        f.block([-12, -3, -12], [12, 0, 12], 'm');
        if i == 1 {
            for (x, z, r) in [(-3, -3, 7), (6, 5, 4)] {
                f.fill([-12, -1, -12], [12, 0, 12], 'J', |[u, _, v]| {
                    let q = (u - x as f32).hypot(v - z as f32);
                    (q - r as f32).abs() < 0.7 && u + v < 5.
                });
            }
        }
        f.save(&format!("bathhouse_pool{i}"));
    }
    let mut f = Form::default();
    f.disk([0, 0, 0], 10, 5, '7');
    f.disk([0, 4, 0], 11, 2, 'T');
    f.disk([0, 5, 0], 9, 1, 'J');
    f.disk([0, 5, 0], 7, 1, 'I');
    f.line([0, 5, -9], [0, 21, -9], 2.1, 'z');
    f.line([0, 21, -9], [0, 21, 0], 2.1, 'y');
    f.disk([0, 17, 0], 3, 4, 'z');
    f.line([0, 6, 0], [0, 17, 0], 1.3, 'K');
    f.orb([0, 6, 0], [4, 2, 4], 'S');
    f.save("bathhouse_faucet");
    let mut f = Form::default();
    f.round([-8, 0, -6], [8, 5, 6], 2., 'T');
    f.round([-8, 4, -6], [8, 9, 6], 2., 'h');
    f.round([-8, 8, -6], [8, 13, 6], 2., 'w');
    f.round([-5, 12, -4], [5, 17, 4], 2., 't');
    f.save("bathhouse_towels");
    let mut f = Form::default();
    duck(&mut f, 0);
    f.save("bathhouse_float");
    let mut f = Form::default();
    f.disk([0, 0, 0], 8, 1, 'J');
    f.disk([0, 0, 0], 6, 1, 'm');
    f.orb([-2, 1, 1], [3; 3], 'I');
    f.orb([2, 1, -2], [2; 3], 'T');
    f.save("bathhouse_foam");
}

fn water() {
    let mut f = Form::default();
    f.block([-3, 0, -12], [3, 2, 12], 'm');
    f.block([-2, 1, -12], [2, 3, 12], 'J');
    f.block([-1, 2, -12], [1, 4, 12], 'K');
    f.save("bathhouse_rill");
    let mut f = Form::default();
    for (z, h) in [(-10, 6), (-6, 9), (-2, 7), (2, 8), (6, 6), (10, 9)] {
        let side = if z % 8 == -2 || z % 8 == 6 { -2 } else { 2 };
        f.line([0, 1, z], [side, h, z + 1], 1.36, 'K');
        f.orb([side, h, z + 1], [1, 1, 1], 'S');
    }
    f.save("bathhouse_spray");
    let mut f = Form::default();
    for (x, z, h) in [(-3, -9, 7), (3, 1, 9), (-3, 9, 5)] {
        f.orb([x, h, z], [1, 2, 1], 'S');
    }
    f.save("bathhouse_drops");
    let mut f = Form::default();
    f.disk([0, 0, 0], 4, 3, 'm');
    f.disk([0, 2, 0], 3, 6, 'z');
    f.disk([0, 7, 0], 4, 2, 'y');
    f.orb([0, 9, 0], [3; 3], 'K');
    f.save("bathhouse_jet");
    let mut f = Form::default();
    for i in 0..10 {
        let p = |n: i32| [((n as f32 * 0.64).sin() * 2.).round() as i32, n, 0];
        f.line(p(i), p(i + 1), 1.04, 'T');
    }
    f.save("bathhouse_mist");
    let mut f = Form::default();
    f.orb([0; 3], [1; 3], 'I');
    f.save("bathhouse_bead");
}

pub(super) fn build() {
    for i in 0..3 {
        tile(i).save(&format!("bathhouse_tile{i}"));
        stool(i).save(&format!("bathhouse_stool{i}"));
    }
    for i in 0..4 {
        pail(i).crate_model(&format!("bathhouse_pail{i}"));
    }
    pail(4).crate_model("bathhouse_duck");
    boundaries();
    pool();
    water();
}
