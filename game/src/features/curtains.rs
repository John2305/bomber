//! A narrow jet rises at the impact point. The rest stays below the actors.
//! Vapor rises only from baths outside the field.
use crate::{
    scene::{Look, Props, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::{Happening, Snapshot, heading},
};
use bevy::prelude::*;
use bomber_core::{EventKind, Point};

type Key = (u64, usize, i32, &'static str);
#[derive(Default)]
pub(super) struct Jets {
    objects: Roster<Key, Entity>,
    struck: Vec<(u64, Point, Point, f32)>,
}

pub(super) fn draw(
    view: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut events: MessageReader<Happening>,
    mut glow: ResMut<Glow>,
    mut jets: Local<Jets>,
) {
    let mut pieces = Vec::new();
    let now = view.now;
    let t = view.clock;
    jets.struck
        .retain(|&(r, _, _, start)| r == view.round && now - start < 0.44);
    for hit in events.read() {
        let e = &hit.event;
        if hit.round != view.round
            || e.kind != EventKind::Feature
            || e.feature.as_deref() != Some("steam")
        {
            continue;
        }
        let at = [e.x, e.y];
        if let Some(d) = e.dir {
            jets.struck.push((view.round, at, d.offset(at, 1), now));
        }
    }
    if view.phase != Phase::Menu && !view.features.curtains.is_empty() {
        for (i, edge) in view.features.curtains.iter().enumerate() {
            let normal = heading(edge.dir);
            let turn = Quat::from_rotation_y(-normal.z * std::f32::consts::FRAC_PI_2);
            for n in 0..edge.len {
                let at = edge.near(n);
                let base = view.tile(at, 0.014) + normal * 0.5;
                let age = jets
                    .struck
                    .iter()
                    .rev()
                    .find(|&&(_, a, b, _)| a == at || b == at)
                    .map(|v| now - v.3);
                let lift = age.map_or(0., |a| (a * std::f32::consts::PI / 0.44).sin().max(0.));
                let phase = t * 6.3 + n as f32 * 1.32 + i as f32;
                let mut add = |name, at, scale| {
                    pieces.push((
                        (view.round, i, n, name),
                        Transform::from_translation(at)
                            .with_rotation(turn)
                            .with_scale(scale),
                    ));
                };
                add("bathhouse_rill", base, Vec3::new(1., 0.38, 1.));
                add(
                    "bathhouse_spray",
                    base,
                    Vec3::new(1., 0.86 + 0.13 * phase.sin() + lift * 1.4, 1.),
                );
                let drops = base + Vec3::Y * (0.13 + 0.09 * (phase * 1.4).cos() + lift * 0.64);
                add("bathhouse_drops", drops, Vec3::splat(0.76 + lift * 0.34));
                if n == 0 || n == edge.len - 1 {
                    let offset = if n == 0 { -0.43 } else { 0.43 };
                    add("bathhouse_jet", base + turn * Vec3::Z * offset, Vec3::ONE);
                }
                if edge.len == 1 {
                    pieces.push((
                        (view.round, i, -1, "bathhouse_jet"),
                        Transform::from_translation(base + turn * Vec3::Z * 0.43)
                            .with_rotation(turn),
                    ));
                }
                if lift > 0. {
                    glow.lamp(
                        base.xz(),
                        Vec2::splat(0.2),
                        Vec3::new(0.03, 0.42, 0.72) * lift,
                        0.62,
                    );
                }
            }
        }
    }
    if view.phase != Phase::Menu && theme.id == "bathhouse" && !view.features.curtains.is_empty() {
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
    let keys: Vec<_> = pieces.iter().map(|v| v.0).collect();
    jets.objects
        .sync(&mut props, &keys, |props, (_, _, _, name)| {
            props.thing(name, 0, Look::LIGHT, Transform::default())
        });
    for (key, place) in pieces {
        props.put(*jets.objects.get(key), place);
    }
}
