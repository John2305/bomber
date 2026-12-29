//! Exposed pickups, floating above a ring of gold.
use crate::{
    scene::{Look, Props, Rig, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::Snapshot,
};
use bevy::prelude::*;
use bomber_core::{Kind, Point};
use std::collections::HashMap;

pub fn draw(
    view: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut roster: Local<Roster<(u64, Point), Rig>>,
    mut rings: Local<Roster<(u64, Point), Rig>>,
    mut since: Local<HashMap<(u64, Point), f32>>,
) {
    let shown = if view.phase == Phase::Menu || theme.style.custom_pieces() {
        &[]
    } else {
        &view.items[..]
    };
    let keys: Vec<_> = shown.iter().map(|i| (view.round, i.0)).collect();
    since.retain(|k, _| keys.contains(k));
    roster.sync(&mut props, &keys, |props, k| {
        let (p, kind) = shown.iter().find(|i| i.0 == k.1).unwrap();
        since.insert(k, view.clock);
        let name = match kind {
            Kind::Bomb => "item_bomb",
            Kind::Fire => "item_fire",
            Kind::Speed => "item_speed",
        };
        props.rig(
            name,
            Look::LIVE,
            Transform::from_translation(view.tile(*p, 0.)),
        )
    });
    rings.sync(&mut props, &keys, |props, k| {
        let place = Transform::from_translation(view.tile(k.1, 0.02));
        props.rig("halo", Look::LIGHT, place)
    });
    for &k in &keys {
        let age = (view.clock - since[&k]) * 60.;
        // Neighbours do not nod in step.
        let shift = ((k.1[0] * 31 + k.1[1] * 17) % 60) as f32;
        let mut pose = props.kit.clip("item_appear").sample(age);
        if age >= 20. {
            let calm = props.kit.clip("item").sample(age - 20.);
            let free = props.kit.clip("item").sample(age - 20. + shift);
            let share = ((age - 20.) / 40.).min(1.);
            let model = roster.get(k).model.clone();
            pose = calm.blend(&free, share, &model);
        }
        props.pose(roster.get(k), &pose);
        let mut ring = props.kit.clip("halo").sample(view.clock * 60. + shift);
        ring.stretch(0, Vec3::splat((age / 12.).min(1.)));
        props.pose(rings.get(k), &ring);
        let light = Vec3::new(0.42, 0.3, 0.1) * (age / 12.).min(1.);
        glow.lamp(view.tile(k.1, 0.).xz(), Vec2::splat(0.1), light, 0.75);
    }
}
