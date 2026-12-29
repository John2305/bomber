//! Enamel, dark parquet, brass fittings and packets waiting for the last train.
use super::Form;

fn lamp(f: &mut Form, y: i32) {
    f.disk([0, y, 0], 6, 2, 'z');
    f.disk([0, y + 2, 0], 4, 1, 'y');
    f.line([0, y + 2, 0], [0, y + 13, -3], 1.5, 'z');
    f.line([0, y + 13, -3], [0, y + 14, 0], 1.5, 'y');
    f.orb([0, y + 11, 1], [5, 3, 4], 'W');
    f.round([-9, y + 11, -4], [9, y + 14, 6], 1.5, 'y');
    f.round([-8, y + 11, 5], [8, y + 14, 8], 1.4, 'W');
    f.round([-9, y + 12, -4], [9, y + 18, 6], 3., 'g');
    f.round([-7, y + 16, -3], [7, y + 19, 5], 1.5, 'h');
    f.disk([0, y + 18, 1], 2, 2, 'z');
}
fn envelope(f: &mut Form, y: i32) {
    f.round([-9, y, -6], [9, y + 2, 6], 1., 'v');
    for side in [-1, 1] {
        f.line([8 * side, y + 2, -5], [0, y + 2, 2], 0.95, 'F');
    }
    f.disk([0, y + 2, 2], 2, 2, 'r');
    f.block([4, y + 2, -5], [7, y + 3, -3], 'h');
}
fn counter(kind: i32) -> Form {
    let mut f = Form::default();
    f.round([-11, 0, -11], [11, 4, 11], 1.5, 'D');
    f.round([-10, 2, -10], [10, 13, 10], 2., 'g');
    f.round([-11, 11, -11], [11, 15, 11], 1.8, 'z');
    f.round([-11, 13, -11], [11, 16, 11], 1.4, 'h');
    f.round([-9, 15, -9], [9, 16, 9], 0.5, 'g');
    for y in [4, 8] {
        f.round([-8, y, 9], [8, y + 3, 11], 1., 'U');
        f.block([-3, y + 1, 10], [3, y + 2, 12], 'y');
    }
    f.round([-7, 15, -5], [7, 17, 5], 1., 'z');
    f.round([-6, 16, -4], [6, 18, 4], 1., 'g');
    f.block([-5, 17, -1], [5, 18, 1], 'k');
    for x in [-7, 7] {
        for z in [-7, 7] {
            if kind == 1 {
                f.disk([x, 16, z], 1, 1, 'G');
            }
            if kind == 2 {
                f.block([x - 1, 15, z - 1], [x + 1, 17, z + 1], 'z');
            }
        }
    }
    f
}
pub(super) fn build() {
    let mut slate = Form::default();
    slate.block([-12, -2, -12], [12, 0, 12], 'k');
    slate.block([-11, -1, -11], [11, 0, 11], 'n');
    for x in [-10, 8] {
        for z in [-10, 8] {
            slate.block([x, -1, z], [x + 2, 0, z + 2], '7');
        }
    }
    slate.save("post_office_slate");
    for (i, c) in ['4', '5', 'E'].into_iter().enumerate() {
        let mut f = Form::default();
        f.block([-12, -2, -12], [12, 0, 12], 'D');
        for (j, z) in [-12, -4, 4].into_iter().enumerate() {
            f.block([-12, -1, z], [12, 0, z + 7], c);
            let x = ((j * 5 + i * 7) % 17) as i32 - 9;
            f.block([x, -1, z], [x + 1, 0, z + 7], 'D');
            f.block(
                [x + 1, -1, z + 2],
                [x + 4, 0, z + 3],
                if i == 2 { 'F' } else { '6' },
            );
        }
        f.save(&format!("post_office_floor{i}"));
    }
    for i in 0..3 {
        counter(i).save(&format!("post_office_counter{i}"));
    }
    for (i, (base, ribbon)) in [('G', 'v'), ('9', 'v')].into_iter().enumerate() {
        let mut f = Form::default();
        f.round([-10, 0, -8], [10, 14, 8], 2.2, base);
        f.round([-2, 0, -9], [1, 15, 9], 1., ribbon);
        f.round([-11, 0, -1], [11, 15, 1], 1., ribbon);
        f.line([0, 15, 0], [-3, 16, -3], 1.2, ribbon);
        f.line([0, 15, 0], [3, 16, 3], 1.2, ribbon);
        f.disk([0, 15, 0], 2, 2, 'r');
        f.block([2, 14, -6], [8, 15, -2], 'v');
        f.block([5, 14, -5], [7, 15, -3], 'g');
        f.crate_model(&format!("post_office_parcel{i}"));
    }
    let mut f = Form::default();
    f.orb([0, 8, 0], [10, 9, 9], 'G');
    f.orb([0, 12, 0], [8, 6, 8], 'G');
    f.disk([0, 15, 0], 5, 3, 'r');
    for x in [-4, 4] {
        f.orb([x, 18, 0], [4, 3, 3], 'F');
        f.line([x, 19, 0], [x * 2, 11, 4], 1.1, 'r');
    }
    f.line([0, 15, 4], [0, 11, 8], 1.4, 'v');
    f.block([-4, 6, 7], [4, 11, 9], 'v');
    f.block([-2, 7, 8], [2, 10, 10], 'r');
    f.crate_model("post_office_sack");
    let mut f = Form::default();
    for i in 0..4 {
        let dx = if i % 2 == 0 { 0 } else { 1 };
        f.round(
            [-10 + dx, i * 3, -7],
            [9 + dx, i * 3 + 3, 7],
            1.2,
            if i % 2 == 0 { 'G' } else { 'v' },
        );
    }
    envelope(&mut f, 12);
    f.round([-6, 0, -8], [-4, 15, 8], 1., 'E');
    f.crate_model("post_office_bundle");
    let mut f = Form::default();
    f.disk([0, 0, 0], 9, 14, 'r');
    f.disk([0, 1, 0], 10, 2, 'z');
    f.disk([0, 13, 0], 10, 4, 'y');
    f.disk([0, 16, 0], 9, 2, 'r');
    f.round([-2, 0, -10], [2, 19, 10], 1.5, 'y');
    f.round([-10, 0, -2], [10, 19, 2], 1.5, 'y');
    for x in [-3, 3] {
        f.orb([x, 20, 0], [4, 3, 3], 'y');
        f.orb([x, 22, 0], [2, 2, 1], 'z');
    }
    f.disk([0, 20, 0], 2, 3, 'W');
    f.crate_model("post_office_registered");
    let mut f = Form::default();
    f.block([-12, 0, -9], [12, 8, 9], 'g');
    f.round([-12, 7, -10], [12, 10, 10], 1.5, 'z');
    f.round([-12, 9, -10], [12, 12, 10], 1.5, 'U');
    for side in [-1, 1] {
        f.block([-4, 5, side * 9 - 1], [4, 7, side * 9 + 1], 'z');
    }
    f.save("post_office_rail");
    lamp(&mut f, 12);
    f.save("post_office_lamp");
    let mut f = counter(2);
    for y in [15, 22, 29, 36] {
        f.round([-10, y, -9], [10, y + 8, 9], 1., 'E');
        for x in [-5, 5] {
            f.block([x - 4, y + 1, 9], [x + 4, y + 6, 10], 'D');
            f.block([x - 2, y + 3, 10], [x + 2, y + 4, 11], 'z');
            if (x + y) % 3 == 0 {
                f.block([x - 3, y + 2, 9], [x + 3, y + 4, 11], 'G');
            }
        }
    }
    f.round([-11, 43, -10], [11, 46, 10], 1.4, 'g');
    f.save("post_office_cabinet");
    let mut f = counter(0);
    envelope(&mut f, 18);
    f.save("post_office_tray");
    let mut low = Form::default();
    for y in [0, 4, 8] {
        low.round(
            [-8, y, -6],
            [8, y + 4, 6],
            1.3,
            if y == 4 { 'U' } else { 'D' },
        );
        low.block([-5, y + 1, 5], [5, y + 3, 6], 'F');
    }
    low.round([-2, 0, -7], [1, 13, 7], 1., 'z');
    low.save("post_office_ledger");
    let mut f = Form::default();
    envelope(&mut f, 0);
    f.save("post_office_letter");
    let mut f = Form::default();
    f.block([-3, 0, -2], [3, 1, 2], 'v');
    f.block([1, 0, -2], [3, 1, 0], 'r');
    f.save("post_office_stamp");
    // Insets are separate from the floor so they stay aligned with a lane.
    let mut f = Form::default();
    for r in [9, 6] {
        f.disk([0, 0, 0], r, 1, 'z');
        f.disk([0, 0, 0], r - 1, 1, '.');
    }
    for z in [-3, 0, 3] {
        f.line([0, 0, z], [10, 0, z + 1], 0.95, 'G');
    }
    f.save("post_office_sort");
    let mut f = Form::default();
    f.disk([0, 0, 0], 10, 1, 'z');
    f.disk([0, 0, 0], 8, 1, 'g');
    envelope(&mut f, 1);
    f.save("post_office_mark");
}
