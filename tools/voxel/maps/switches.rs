//! Wind markers point along local +Z. A cell is 24 units across.
use super::Form;

fn rose() -> Form {
    let mut f = Form::default();
    f.disk([0, 0, 0], 11, 2, 'g');
    f.disk([0, 1, 0], 10, 1, 'h');
    f.disk([0, 1, 0], 8, 1, 'n');
    for (x, z) in [(0, 9), (0, -9), (-9, 0), (9, 0)] {
        f.disk([x, 1, z], 1, 1, 'g');
    }
    f
}

fn vane(edge: char, face: char) -> Form {
    let mut f = Form::default();
    for head in [0, 7] {
        f.fill([-7, 0, head - 8], [7, 2, head + 1], edge, |[x, _, z]| {
            let d = head as f32 - z - x.abs() * 0.65;
            (-0.5..3.2).contains(&d)
        });
        f.fill([-7, 1, head - 8], [7, 3, head + 1], face, |[x, _, z]| {
            let d = head as f32 - z - x.abs() * 0.65;
            (-0.5..1.8).contains(&d)
        });
    }
    f
}

fn wisp() -> Form {
    let mut f = Form::default();
    f.line([0, 1, -11], [0, 1, 6], 0.9, 'I');
    f.line([0, 1, -3], [0, 1, 7], 1.2, 'K');
    f.line([0, 1, 7], [2, 1, 9], 1.15, 'S');
    f.line([2, 1, 9], [4, 1, 7], 1.1, 'S');
    f.line([-4, 1, -6], [-4, 1, 2], 0.96, 'w');
    f
}

pub(super) fn build() {
    rose().save("switch_rose");
    vane('K', 'S').save("switch_vane");
    vane('Y', 'X').save("switch_alert");
    wisp().save("switch_wisp");
}
