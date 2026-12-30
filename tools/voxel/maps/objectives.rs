//! Ground ring for the respawn shield.
use super::Form;

pub(super) fn build() {
    let mut f = Form::default();
    f.fill([-12, 0, -12], [12, 1, 12], 'm', |[x, _, z]| {
        (8.6..12.).contains(&x.hypot(z))
    });
    f.fill([-12, 1, -12], [12, 2, 12], 'K', |[x, _, z]| {
        (9.2..11.6).contains(&x.hypot(z)) && (x.abs() - z.abs()).abs() > 1.3
    });
    for s in [-1, 1] {
        f.disk([10 * s, 1, 0], 2, 1, 'S');
        f.disk([0, 1, 10 * s], 2, 1, 'S');
    }
    f.save("objective_ring");
}
