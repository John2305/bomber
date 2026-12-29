//! Floor guides under the incoming charge. Neither the inlay nor its light
//! intercepts a throw, a walking player, a kick or a blast.
use crate::{
    scene::{Look, Props, Roster},
    session::Phase,
    shade::Glow,
    view::{Flight, Snapshot},
};
use bevy::prelude::*;
use bomber_core::Point;

pub(super) fn draw(
    view: Res<Snapshot>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut guides: Local<Roster<(u64, Point, i32, i32), Entity>>,
) {
    let mut keys = Vec::new();
    if !view.features.sorting.is_empty() {
        for x in [-1, view.size[0]] {
            for y in [-1, view.size[1]] {
                glow.lamp(
                    view.tile([x, y], 0.).xz(),
                    Vec2::splat(0.27),
                    Vec3::new(1.6, 0.87, 0.28),
                    1.85,
                );
            }
        }
    }
    if view.phase != Phase::Menu {
        for &[x, y] in &view.features.sorting {
            let dir = if x < view.size[0] / 2 { 1 } else { -1 };
            for i in -1..=1 {
                let p = [x + i * dir * 2, y];
                keys.push((view.round, p, i, dir));
                let arrival = view.bombs.iter().find_map(|b| match b.flight {
                    Flight::Air { to, progress, .. } if to == p => Some(progress),
                    _ => None,
                });
                let light = Vec3::new(0.92, 0.49, 0.12) * arrival.map_or(0.13, |t| 0.3 + 1.3 * t);
                glow.lamp(view.tile(p, 0.).xz(), Vec2::splat(0.27), light, 0.56);
            }
        }
    }
    guides.sync(&mut props, &keys, |props, (_, p, i, dir)| {
        let name = if i == 0 {
            "post_office_mark"
        } else {
            "post_office_sort"
        };
        let rotation = if dir < 0 { std::f32::consts::PI } else { 0. };
        let place = Transform::from_translation(view.tile(p, 0.016))
            .with_rotation(Quat::from_rotation_y(rotation))
            .with_scale(Vec3::new(1., 0.34, 1.));
        props.thing(name, 0, Look::LIGHT, place)
    });
}
