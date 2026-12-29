//! Snooker cloth, leather pockets and a bent maple channel inlaid with ivory.
use super::Form;

fn moon(f: &mut Form, y: i32, radius: i32, color: char) {
    f.fill(
        [-radius, y, -radius],
        [radius, y + 1, radius],
        color,
        |[x, _, z]| {
            x * x + z * z < (radius * radius) as f32
                && (x - 2.7).powi(2) + (z + 1.1).powi(2) > (radius as f32 - 0.8).powi(2)
        },
    );
}

fn ball(f: &mut Form, at: [i32; 3], radius: i32, c: char) {
    f.orb(at, [radius; 3], c);
    let [x, y, z] = at;
    f.orb(
        [x - radius / 3, y + radius - 1, z - radius / 3],
        [1, 1, 1],
        'w',
    );
}

fn cushion(i: usize) -> Form {
    let mut f = Form::default();
    f.round([-11, 0, -11], [11, 4, 11], 1.7, 'D');
    f.disk([0, 2, 0], 11, 3, 'z');
    f.disk([0, 4, 0], 10, 11, 'v');
    f.disk([0, 6, 0], 10, 2, 'G');
    f.disk([0, 13, 0], 11, 2, 'y');
    f.disk([0, 15, 0], 11, 3, 'w');
    f.disk([0, 17, 0], 8, 1, 'v');
    f.disk([0, 17, 0], 7, 1, ['g', 'U', 'n'][i]);
    moon(&mut f, 18, 5, 'v');
    f
}

fn case(i: usize) -> Form {
    let mut f = Form::default();
    let body = ['E', 'E', 'D', 'E'][i];
    let top = ['F', 'E', 'F', 'E'][i];
    f.round([-10, 0, -10], [10, 10, 10], 2., body);
    f.round([-10, 8, -10], [10, 10, 10], 1., 'D');
    f.round([-10, 10, -10], [10, 13, 10], 1.4, top);
    for z in [-5, 4] {
        f.block([-8, 12, z], [8, 13, z + 1], body);
    }
    for a in [-1, 1] {
        for b in [-1, 1] {
            let [x, z] = [8 * a, 8 * b];
            f.round([x - 2, 9, z - 2], [x + 2, 13, z + 2], 1.1, 'z');
            f.disk([x, 12, z], 1, 1, 'G');
        }
    }
    f.round([-2, 6, 9], [2, 11, 11], 0.9, 'z');
    f.block([-1, 7, 10], [1, 9, 11], 'G');
    match i {
        0 | 1 => {
            for x in [-5, 4] {
                f.round(
                    [x - 1, 1, -10],
                    [x + 1, 14, 10],
                    0.8,
                    if i == 0 { 'G' } else { 'F' },
                );
            }
            f.disk([0, 13, 0], 3, 1, 'z');
            f.disk([0, 14, 0], 2, 1, 'G');
        }
        2 => {
            for (a, b) in [
                ([-6, 13, 4], [6, 13, 4]),
                ([6, 13, 4], [0, 13, -6]),
                ([0, 13, -6], [-6, 13, 4]),
            ] {
                f.line(a, b, 1., 'G');
            }
        }
        _ => {
            f.disk([0, 12, 0], 8, 1, 'D');
            for (x, z, c) in [(-3, 2, 'r'), (3, 2, 'v'), (0, -3, 'J')] {
                ball(&mut f, [x, 13, z], 3, c);
            }
        }
    }
    f
}

fn rail() -> Form {
    let mut f = Form::default();
    f.round([-12, 0, -12], [12, 9, 12], 1.6, 'D');
    f.round([-12, 7, -12], [12, 10, 12], 1.4, 'G');
    f.round([-12, 9, -12], [12, 13, 12], 1.7, 'E');
    for z in [-12, 8] {
        f.round([-12, 10, z], [12, 13, z + 4], 1., 'v');
        f.round([-12, 7, z], [12, 10, z + 4], 1., 'g');
    }
    for i in -2i32..=2 {
        let d = 3 - i.abs();
        f.block([-d, 12, i], [d, 13, i + 1], 'G');
    }
    f
}
fn rack() -> Form {
    let mut f = Form::default();
    for (a, b) in [
        ([-11, 1, 8], [11, 1, 8]),
        ([11, 1, 8], [0, 1, -11]),
        ([0, 1, -11], [-11, 1, 8]),
    ] {
        f.line(a, b, 1.5, 'F');
    }
    for (i, (x, z)) in [(0, -5), (-3, 0), (3, 0), (-6, 5), (0, 5), (6, 5)]
        .into_iter()
        .enumerate()
    {
        ball(&mut f, [x, 3, z], 3, ['v', 'r', 'J', 'y', 'g', 'V'][i]);
    }
    f
}
fn standing() -> Form {
    let mut f = Form::default();
    f.round([-10, 0, -6], [10, 4, 6], 1.5, 'D');
    f.round([-9, 3, -5], [9, 6, 5], 1.3, 'z');
    f.round([-8, 4, -4], [8, 11, 4], 1., 'E');
    for i in -2i32..=2 {
        let x = i * 3;
        f.line(
            [x, 9, 0],
            [x, 17, 0],
            1.3,
            if i % 2 == 0 { 'r' } else { 'n' },
        );
        f.line([x, 17, 0], [x * 2, 33 - i.abs() * 2, 0], 1., 'G');
        f.orb([x * 2, 33 - i.abs() * 2, 0], [1; 3], 'J');
    }
    f
}

pub(super) fn build() {
    for (i, c) in ['g', 'g', 'U'].into_iter().enumerate() {
        let mut f = Form::default();
        f.block([-12, -2, -12], [12, 0, 12], c);
        for j in 0..5i32 {
            let x = (j * 11 + i as i32 * 3) % 21 - 11;
            let z = (j * 5 + i as i32 * 9) % 21 - 11;
            f.block(
                [x, -1, z],
                [x + 2, 0, z + 1],
                if i == 2 { 'g' } else { 'U' },
            );
        }
        f.save(&format!("cue_hall_felt{i}"));
        cushion(i).save(&format!("cue_hall_bumper{i}"));
    }
    for i in 0..4 {
        case(i).crate_model(&format!("cue_hall_case{i}"));
    }
    let mut prize = Form::default();
    prize.round([-10, 0, -10], [10, 11, 10], 2., 'z');
    prize.round([-10, 1, -10], [10, 7, 10], 1.5, 'y');
    prize.round([-10, 7, -10], [10, 9, 10], 1., 'E');
    prize.round([-10, 9, -10], [10, 13, 10], 1.7, 'y');
    for x in [-8, 6] {
        prize.round([x, 1, -10], [x + 2, 14, 10], 0.8, 'v');
    }
    prize.round([-3, 5, 9], [3, 11, 11], 1., 'D');
    prize.block([-1, 6, 10], [1, 9, 11], 'W');
    prize.disk([0, 12, 0], 6, 2, 'z');
    ball(&mut prize, [0, 15, 0], 5, 'y');
    prize.disk([-1, 19, -1], 2, 1, 'W');
    prize.crate_model("cue_hall_gold");
    rail().save("cue_hall_rail");
    let mut pocket = Form::default();
    pocket.round([-12, 0, -12], [12, 12, 12], 4., 'E');
    pocket.round([-12, 10, -12], [12, 14, 12], 2., 'z');
    pocket.disk([0, 13, 0], 11, 2, 'y');
    pocket.disk([0, 13, 0], 9, 2, 'D');
    pocket.disk([0, 13, 0], 8, 2, 'k');
    for x in [-9, 9] {
        for z in [-9, 9] {
            pocket.disk([x, 14, z], 1, 1, 'v');
        }
    }
    pocket.save("cue_hall_pocket");
    let mut slate = Form::default();
    slate.block([-12, -2, -12], [12, 0, 12], 'k');
    slate.block([-11, -1, -11], [11, 0, 11], 'n');
    for i in [-9, 8] {
        slate.block([i, -1, -10], [i + 1, 0, 10], 'k');
    }
    slate.save("cue_hall_slate");
    rack().save("cue_hall_rack");
    standing().save("cue_hall_cues");
    let mut lamp = Form::default();
    lamp.disk([0, 0, 0], 7, 2, 'z');
    lamp.disk([0, 2, 0], 5, 1, 'y');
    lamp.line([0, 2, 0], [0, 18, 0], 1.5, 'z');
    lamp.disk([0, 12, 0], 8, 3, 'W');
    lamp.disk([0, 14, 0], 10, 2, 'y');
    for y in 16..22 {
        lamp.disk([0, y, 0], 25 - y, 1, 'g');
    }
    lamp.disk([0, 21, 0], 4, 2, 'z');
    lamp.disk([0, 22, 0], 2, 2, 'y');
    lamp.save("cue_hall_lamp");
    let mut balls = Form::default();
    ball(&mut balls, [-4, 5, 3], 5, 'v');
    ball(&mut balls, [4, 5, -3], 5, 'V');
    balls.save("cue_hall_pair");
    let mut chalk = Form::default();
    chalk.round([-6, 0, -4], [6, 3, 4], 1., 'D');
    chalk.round([-4, 1, -3], [2, 5, 3], 1.2, 'm');
    chalk.round([-3, 4, -2], [1, 5, 2], 0.5, 'J');
    chalk.save("cue_hall_chalk");
    let mut mark = Form::default();
    mark.orb([0, 0, 0], [1, 1, 1], 'G');
    mark.save("cue_hall_dust");
    let mut strip = Form::default();
    let path = [
        [-16, 0, 0],
        [-6, 0, 0],
        [-3, 0, 1],
        [-1, 0, 3],
        [0, 0, 6],
        [0, 0, 16],
    ];
    for (radius, depth, c) in [(7., 0, 'y'), (5.8, 1, 'F'), (4.2, 2, 'D'), (1.7, 3, 'w')] {
        for pair in path.windows(2) {
            strip.line(pair[0], pair[1], radius, c);
        }
        strip
            .0
            .retain(|p, _| p[1] <= 0 && p[1] >= -3 && p[0] >= -16 && p[2] < 16);
        if depth == 3 {
            for [x, z] in [[-14, 0], [0, 14]] {
                strip.disk([x, 0, z], 2, 1, 'v');
            }
        }
    }
    strip.save("cue_hall_bank");
    let mut chalk_line = Form::default();
    chalk_line.block([-1, -1, -12], [1, 1, 12], 'v');
    chalk_line.save("cue_hall_trace");
    let mut gleam = Form::default();
    gleam.orb([0, 0, 0], [2, 1, 2], 'W');
    gleam.save("cue_hall_glint");
}
