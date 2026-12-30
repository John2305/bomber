//! The protection ring follows the authoritative timer, including on replays.
use crate::{
    effects::Cloud,
    scene::{Look, Props, Roster},
    session::{Phase, Session},
    shade::Glow,
    view::{Happening, Snapshot},
};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub(super) fn draw(
    v: Res<Snapshot>,
    session: Res<Session>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut cloud: ResMut<Cloud>,
    mut events: MessageReader<Happening>,
    mut rings: Local<Roster<(u64, usize), Entity>>,
) {
    let mut seats = Vec::with_capacity(2);
    if let Some(d) = &session.world.duel
        && v.phase != Phase::Menu
    {
        for h in events.read() {
            let e = &h.event;
            if h.round == v.round && e.feature.as_deref() == Some("respawn") {
                cloud.sparks("cue_hall_glint", v.tile([e.x, e.y], 0.36), 7, 1.62, 2.2);
            }
        }
        for a in &v.actors {
            if d.shield[a.seat] > 0 {
                seats.push((v.round, a.seat));
            }
        }
    } else {
        events.clear();
    }
    rings.sync(&mut props, &seats, |p, _| {
        p.thing("objective_ring", 0, Look::LIGHT, Transform::default())
    });
    for a in &v.actors {
        let key = (v.round, a.seat);
        if rings.has(key) {
            let radius = 1.155 + 0.045 * (v.now * 2.4 * TAU).sin();
            let p = v.ground(a.at, 0.035);
            let pose = Transform::from_translation(p)
                .with_rotation(Quat::from_rotation_y(v.clock * 2.2))
                .with_scale(Vec3::new(radius, 0.65, radius));
            props.put(*rings.get(key), pose);
            glow.lamp(p.xz(), Vec2::splat(0.24), Vec3::new(0.01, 0.28, 0.42), 0.8);
        }
    }
}
