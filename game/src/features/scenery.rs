//! Lights, puppets and steam stay outside the playable area.
use crate::{
    scene::{Look, Props, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::Snapshot,
};
use bevy::prelude::*;

type Key = (u64, usize, i32, &'static str);
pub(super) fn draw(
    view: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut objects: Local<Roster<Key, Entity>>,
) {
    let mut pieces = Vec::new();
    if view.phase != Phase::Menu && theme.id == "post_office" {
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

    if view.phase != Phase::Menu && theme.id == "bathhouse" {
        let t = view.clock;
        let [w, h] = view.size;
        for (i, p) in [
            [1, -2],
            [w - 3, -2],
            [-2, 3],
            [-2, h - 3],
            [w + 1, 2],
            [w + 1, h - 4],
        ]
        .into_iter()
        .enumerate()
        {
            for j in 0..2 {
                let span = (t * 0.33 + j as f32 * 0.5 + i as f32 * 0.27).fract();
                let at = view.tile(p, 0.18 + span * 1.15)
                    + Vec3::X * ((t * 1.1 + i as f32).sin() * 0.12);
                let size = (span * std::f32::consts::PI).sin().max(0.01);
                let place =
                    Transform::from_translation(at).with_scale(Vec3::new(size, size * 1.4, size));
                pieces.push(((view.round, i, j, "bathhouse_mist"), place));
            }
        }
    }

    if view.phase != Phase::Menu && theme.id == "shadow_theatre" {
        // Four backlit scenes in the wings, beyond the playing surface.
        let [w, h] = view.size;
        for (i, (p, name)) in [
            ([-3, -1], "shadow_theatre_hare"),
            ([w + 2, -1], "shadow_theatre_crane"),
            ([-3, h], "shadow_theatre_crane"),
            ([w + 2, h], "shadow_theatre_hare"),
        ]
        .into_iter()
        .enumerate()
        {
            let z = if i < 2 { -0.34 } else { -0.18 };
            let at = view.tile(p, 0.05) + Vec3::Z * z;
            pieces.push(((view.round, i, 0, name), Transform::from_translation(at)));
        }
    }

    let keys: Vec<_> = pieces.iter().map(|v| v.0).collect();
    objects.sync(&mut props, &keys, |props, (_, _, _, name)| {
        props.thing(name, 0, Look::LIGHT, Transform::default())
    });
    for (key, place) in pieces {
        props.put(*objects.get(key), place);
    }
}
