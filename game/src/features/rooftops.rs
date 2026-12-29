//! A wet ridge on either side of the courtyard. The reflections sit just
//! above the tiles. Only a charge rolling along a ridge raises a wake.
use crate::{
    scene::{Look, Props, Roster},
    session::{Phase, Session},
    shade::Glow,
    theme::Theme,
    view::{Flight, Happening, Snapshot},
};
use bevy::prelude::*;
use bomber_core::{Dir, EventKind, Point};
use std::{collections::BTreeMap, f32::consts::PI};

type Key = (u64, u64, i32, &'static str);

#[derive(Default)]
pub(super) struct Roof {
    objects: Roster<Key, Entity>,
    stops: BTreeMap<Point, (u64, f32)>,
}

fn spray(dir: Dir, phase: f32, side: f32) -> Vec3 {
    Vec3::new(
        -dir.sign() as f32 * (0.18 + 0.62 * phase),
        0.05 + 0.62 * phase * (1. - phase),
        side * (0.17 + 0.24 * phase),
    )
}

pub(super) fn draw(
    v: Res<Snapshot>,
    s: Res<Session>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut events: MessageReader<Happening>,
    mut roof: Local<Roof>,
) {
    if v.phase == Phase::Menu || theme.id != "rooftops" {
        roof.objects.sync(&mut props, &[], |_, _| unreachable!());
        roof.stops.clear();
        events.clear();
        return;
    }
    roof.stops
        .retain(|_, (round, born)| *round == v.round && v.now - *born < 0.36);
    for h in events.read() {
        let e = &h.event;
        if h.round == v.round
            && e.kind == EventKind::Stop
            && e.dir.is_some_and(|d| d.axis() == 0)
            && s.world.rules.map.open_rows().any(|r| r == e.y)
        {
            roof.stops.insert([e.x, e.y], (v.round, v.now));
        }
    }
    let [width, height] = v.size;
    let mut objects = Vec::new();
    let mut put = |name, i, j, at, angle, scale| {
        objects.push((
            (v.round, i, j, name),
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(angle))
                .with_scale(scale),
        ));
    };
    // Below the eaves, two staggered rows of lit windows. Keep the nearest
    // roof low enough to clear the lower rim even at the sides of the HUD.
    let w = width as f32 * 0.5;
    let h = height as f32 * 0.5;
    let mut block = 0;
    let mut house = |x: f32, z: f32, row: i32| {
        let name = match (block + row * 2) % 3 {
            0 => "rooftops_house0",
            1 => "rooftops_house1",
            _ => "rooftops_house2",
        };
        let r = (block as f32 * 26.3 + row as f32 * 0.7).sin();
        let rise = 1.06 + r * 0.32;
        let factor = if row == 2 { 1.18 } else { 1.05 };
        put(
            name,
            block as u64,
            row,
            Vec3::new(x, 0., z + r * 0.17),
            0.,
            Vec3::new(factor + r * 0.09, rise, 1.16 - r * 0.06),
        );
        block += 1;
    };
    for side in [-1., 1.] {
        for row in 0..2 {
            let f = row as f32;
            for n in -4..=4 {
                let x = w + 2.43 + f * 2.13 + if n % 2 == 0 { 0.12 } else { 0. };
                house(side * x, n as f32 * 1.71 + f * 0.77, row);
            }
        }
        for n in -(width / 4)..=width / 4 {
            let z = h + if side < 0. { 2.25 } else { 2.96 };
            house(n as f32 * 2.13, side * z, 2);
        }
    }
    for x in [-1, width] {
        for y in [-1, height] {
            glow.lamp(
                v.tile([x, y], 0.).xz(),
                Vec2::splat(0.32),
                Vec3::new(1.6, 0.63, 0.21),
                1.55,
            );
        }
    }
    // Mark the actual end of a slide with a ring, even when a second
    // charge stops against the first on a neighboring cell.
    for (&p, &(_, born)) in &roof.stops {
        let age = ((v.now - born) / 0.36).clamp(0., 1.);
        let radius = 1.03 + 0.35 * age;
        put(
            "rooftops_ripple",
            (p[0] + width * p[1]) as u64,
            1,
            v.tile(p, 0.047 - 0.075 * age.powi(3)),
            0.,
            Vec3::new(radius, 0.33, radius * 0.91),
        );
    }
    for y in s.world.rules.map.open_rows() {
        // One wet seam from end to end, with deeper reflections in places.
        put(
            "rooftops_seam",
            y as u64,
            0,
            v.tile([width / 2, y], 0.002) - Vec3::Z * 0.095,
            0.,
            Vec3::new(width as f32, 0.12, 1.),
        );
        for x in (1..width).step_by(3) {
            let n = x * 5 + y * 13;
            let i = (x + width * y) as u64;
            let phase = n as f32 * 0.573;
            let last = x == width - 1;
            let offset = if last { -0.51 } else { 0.21 * phase.cos() };
            let center = v.tile([x, y], 0.007) + Vec3::new(offset, 0., -0.11 + 0.083 * phase.sin());
            let glaze = if n % 2 == 0 {
                "rooftops_puddle1"
            } else {
                "rooftops_puddle0"
            };
            let turn = if n % 7 < 3 { 0. } else { PI };
            let size = if last {
                0.72
            } else {
                0.86 + 0.20 * phase.sin()
            };
            put(glaze, i, 0, center, turn, Vec3::new(size, 0.24, 0.85));
            let shimmer = (v.clock * 1.71 + phase).sin();
            put(
                "rooftops_shine",
                i,
                0,
                center + Vec3::new(0.18 * shimmer, 0.025, 0.057 * phase.cos()),
                turn,
                Vec3::new(0.64 + 0.28 * shimmer, 0.28, 0.57),
            );
            let t = (v.clock + phase).rem_euclid(3.9);
            if t < 0.26 {
                let fall = t / 0.26;
                put(
                    "rooftops_drip",
                    i,
                    -1,
                    center + Vec3::Y * (0.045 + 0.94 * (1. - fall * fall)),
                    0.,
                    Vec3::new(0.38, 0.45 + fall * 0.61, 0.38),
                );
            } else if t < 0.82 {
                let age = (t - 0.26) / 0.56;
                let d = 0.16 + 0.73 * age;
                put(
                    "rooftops_ripple",
                    i,
                    0,
                    center + Vec3::Y * (0.044 - 0.061 * age.powi(3)),
                    0.,
                    Vec3::new(d, 0.26, d),
                );
            }
        }
        for b in &v.bombs {
            let Flight::Slide { dir } = b.flight else {
                continue;
            };
            if dir.axis() != 0 || b.at.y.floor() as i32 != y {
                continue;
            }
            let at = v.ground(b.at, 0.05);
            let turn = if dir == Dir::Left { PI } else { 0. };
            put(
                "rooftops_wake",
                b.id,
                0,
                at,
                turn,
                Vec3::new(1., 0.48, 0.92),
            );
            for j in 0..6 {
                let age = (v.now * 6.3 + j as f32 * 0.38).fract();
                let side = if j % 2 == 0 { -1. } else { 1. };
                let size = 0.39 + 0.51 * (1. - age);
                put(
                    "rooftops_drip",
                    b.id,
                    j,
                    at + spray(dir, age, side),
                    0.,
                    Vec3::splat(size),
                );
            }
        }
    }
    let keys: Vec<_> = objects.iter().map(|o| o.0).collect();
    roof.objects
        .sync(&mut props, &keys, |props, (_, _, _, name)| {
            props.thing(name, 0, Look::LIGHT, Transform::default())
        });
    for (key, transform) in objects {
        props.put(*roof.objects.get(key), transform);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_kick_only_splashes_behind_it_on_its_own_row() {
        for i in 0..60 {
            let t = i as f32 / 60.;
            let a = spray(Dir::Right, t, 1.);
            let b = spray(Dir::Left, t, -1.);
            assert_eq!(a, Vec3::new(-b.x, b.y, -b.z));
            assert!(a.x < 0. && a.z < 0.45 && a.y < 0.24);
        }
    }
}
