//! Warm windows and lamps below the two roof ridges.
use crate::{
    scene::{Look, Props, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::Snapshot,
};
use bevy::prelude::*;

type Key = (u64, u64, i32, &'static str);

#[derive(Default)]
pub(super) struct Roof {
    objects: Roster<Key, Entity>,
}

pub(super) fn draw(
    v: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut roof: Local<Roof>,
) {
    if v.phase == Phase::Menu || theme.id != "rooftops" {
        roof.objects.sync(&mut props, &[], |_, _| unreachable!());
        return;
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
    let keys: Vec<_> = objects.iter().map(|o| o.0).collect();
    roof.objects
        .sync(&mut props, &keys, |props, (_, _, _, name)| {
            props.thing(name, 0, Look::LIGHT, Transform::default())
        });
    for (key, transform) in objects {
        props.put(*roof.objects.get(key), transform);
    }
}
