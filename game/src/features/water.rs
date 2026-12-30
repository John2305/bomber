//! Solid inlets with a low curb along each shore. Waves and moored
//! boats stay entirely in the unplayable cells.
use crate::{
    scene::{Look, Props, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::{Snapshot, heading},
};
use bevy::prelude::*;
use bomber_core::{DIRS, Point, Tile};
use std::collections::BTreeSet;
use std::f32::consts::PI;

#[derive(Default)]
pub(super) struct Water {
    round: Option<u64>,
    wet: BTreeSet<Point>,
    objects: Roster<(u64, Point, u8, &'static str), Entity>,
}

fn inside([x, y]: Point, [w, h]: Point) -> bool {
    (0..w).contains(&x) && (0..h).contains(&y)
}

fn berth(wet: &BTreeSet<Point>, [x, y]: Point, width: i32) -> bool {
    x == width / 2 && (-1..=1).all(|i| (-1..=1).all(|j| wet.contains(&[x + i, y + j])))
}

// The narrow inlets have one recessed cell on the seaward side. The
// opposite pair leaves the center bridge and the other two pools open.
fn short_berth(wet: &BTreeSet<Point>, [x, y]: Point, [w, h]: Point) -> bool {
    let side = (y - h / 2).signum();
    side != 0
        && (x - w / 2).signum() == side
        && (-1..=1).all(|i| wet.contains(&[x + i, y]))
        && [-2, 2].iter().all(|i| !wet.contains(&[x + i, y]))
        && wet.contains(&[x, y + side])
        && !wet.contains(&[x, y - side])
}

// Join equal rows into a sheet so a boat never straddles a seam.
fn sheet(wet: &BTreeSet<Point>, [x, y]: Point) -> Option<Point> {
    if wet.contains(&[x - 1, y]) {
        return None;
    }
    let mut width = 1;
    while wet.contains(&[x + width, y]) {
        width += 1;
    }
    let same = |z| {
        !wet.contains(&[x - 1, z])
            && !wet.contains(&[x + width, z])
            && (x..x + width).all(|i| wet.contains(&[i, z]))
    };
    if same(y - 1) {
        return None;
    }
    let mut depth = 1;
    while same(y + depth) {
        depth += 1;
    }
    Some([width, depth])
}

pub(super) fn draw(
    v: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut water: Local<Water>,
) {
    let round = (v.phase != Phase::Menu).then_some(v.round);
    if water.round != round {
        water.round = round;
        water.wet.clear();
        if round.is_some() {
            water.wet.extend(
                v.tiles
                    .iter()
                    .filter_map(|&(p, t)| (t == Tile::Wall && inside(p, v.size)).then_some(p)),
            );
        }
    }
    if water.wet.is_empty() {
        water.objects.sync(&mut props, &[], |_, _| unreachable!());
        return;
    }
    let mut objects = Vec::new();
    let wet = &water.wet;
    let t = v.clock;
    for &p in wet {
        let [x, y] = p;
        let mut put = |name, index, at, rot, scale| {
            objects.push((
                (v.round, p, index, name),
                Transform::from_translation(at)
                    .with_rotation(rot)
                    .with_scale(scale),
            ));
        };
        if let Some([width, depth]) = sheet(wet, p) {
            let base = v.tile(p, 0.002 * (width % 3) as f32)
                + Vec3::new((width - 1) as f32, 0., (depth - 1) as f32) * 0.5;
            put(
                "dockyard_sea",
                0,
                base,
                Quat::IDENTITY,
                Vec3::new(width as f32, 1., depth as f32 + 0.05),
            );
        }
        for (i, d) in DIRS.into_iter().enumerate() {
            let q = d.offset(p, 1);
            if wet.contains(&q) {
                continue;
            }
            let normal = heading(d);
            let turn = Quat::from_rotation_y(normal.x.atan2(normal.z));
            put(
                "dockyard_curb",
                i as u8,
                v.tile(p, 0.) + normal * 0.5,
                turn,
                Vec3::ONE,
            );
        }
        let phase = t * 1.6 + x as f32 * 1.13 + y as f32 * 2.45;
        let side = if y < v.size[1] / 2 { 1. } else { -1. };
        let swell = phase.sin();
        let glint = v.tile(p, 0.052 + 0.007 * swell)
            + Vec3::new(0.12 * (phase * 0.42).sin(), 0., 0.19 * (phase * 0.68).cos());
        put(
            if (x + y) % 2 == 0 {
                "dockyard_surf"
            } else {
                "dockyard_wake"
            },
            0,
            glint,
            Quat::from_rotation_y(side * 0.09),
            Vec3::new(0.83 + 0.21 * swell, 1., 1.),
        );
        let small = theme.id == "dockyard" && short_berth(wet, p, v.size);
        if small || berth(wet, p, v.size[0]) {
            let scale = if small { 0.56 } else { 1. };
            let roll = (t * 1.36 + side).sin();
            let bob = (t * 2.2 + side * 2.3).sin();
            let (drift, yaw) = if small {
                (
                    Vec3::new(0.05 * roll, 0., 0.025 * (phase * 0.61).cos()),
                    if side > 0. { 0.03 } else { PI + 0.03 },
                )
            } else {
                (
                    Vec3::new(
                        0.36 * side + 0.09 * roll,
                        0.,
                        0.13 + 0.037 * (phase * 0.61).cos(),
                    ),
                    if side > 0. { 0.1 } else { PI + 0.09 },
                )
            };
            let at = v.tile(p, 0.089 + 0.018 * bob) + drift;
            let turn =
                Quat::from_euler(EulerRot::YXZ, yaw + 0.022 * roll, 0.038 * roll, 0.016 * bob);
            let tug = if side > 0. {
                "dockyard_tug0"
            } else {
                "dockyard_tug1"
            };
            put(tug, 0, at, turn, Vec3::splat(scale));
            for k in [-1., 0., 1.] {
                glow.blob(at.xz() + Vec2::X * k * 0.69 * scale, 0.43 * scale, 0.44);
            }
        }
    }
    let keys: Vec<_> = objects.iter().map(|p| p.0).collect();
    water
        .objects
        .sync(&mut props, &keys, |props, (_, _, _, name)| {
            props.thing(
                name,
                0,
                if name.contains("_tug") {
                    Look::LIVE
                } else {
                    Look::LIGHT
                },
                Transform::default(),
            )
        });
    for (key, transform) in objects {
        props.put(*water.objects.get(key), transform);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_berths_stay_on_opposite_banks() {
        let top = [
            [4, 2],
            [9, 2],
            [3, 3],
            [4, 3],
            [5, 3],
            [7, 3],
            [8, 3],
            [9, 3],
        ];
        let water: BTreeSet<_> = top
            .into_iter()
            .flat_map(|[x, y]| [[x, y], [12 - x, 10 - y]])
            .collect();
        let docks: Vec<_> = water
            .iter()
            .copied()
            .filter(|&p| short_berth(&water, p, [13, 11]))
            .collect();
        assert_eq!(docks, [[4, 3], [8, 7]]);
    }
    #[test]
    fn the_boundary_and_the_refuges_never_carry_a_boat() {
        assert!(!inside([-1, 4], [13, 11]));
        assert!(!inside([4, 11], [13, 11]));
        let mut wet: BTreeSet<_> = (1..=3).flat_map(|y| (3..=9).map(move |x| [x, y])).collect();
        assert!(berth(&wet, [6, 2], 13));
        assert!(!berth(&wet, [5, 2], 13));
        assert_eq!(sheet(&wet, [3, 1]), Some([7, 3]));
        assert_eq!(sheet(&wet, [3, 2]), None);
        wet.remove(&[5, 1]);
        assert!(!berth(&wet, [6, 2], 13));
        assert_eq!(sheet(&wet, [3, 1]), Some([2, 1]));
        assert_eq!(sheet(&wet, [3, 2]), Some([7, 2]));
        assert_eq!(sheet(&wet, [6, 1]), Some([4, 1]));
    }
}
