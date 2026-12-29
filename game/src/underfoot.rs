//! Short-lived scorch marks, tracks, grass and the small life of the jungle.
use crate::{
    clip::Pose,
    effects::Cloud,
    scene::{Look, Props, Rig, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::{Snapshot, heading, middle},
};
use bevy::prelude::*;
use bomber_core::{Point, Stance, Tile};
use std::collections::HashMap;

#[derive(Default)]
pub struct Ground {
    round: u64,
    burned: HashMap<Point, f32>,
    pressed: HashMap<Point, (f32, Vec3)>,
    steps: [u32; 2],
    tracks: Vec<(f32, Vec2)>,
}

fn darkness(age: f32) -> f32 {
    let t = (1. - age / 4.5).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub fn leaves(
    v: Res<Snapshot>,
    theme: Res<Theme>,
    mut p: Props,
    mut cloud: ResMut<Cloud>,
    mut glow: ResMut<Glow>,
    mut g: Local<Ground>,
    mut stalks: Local<Roster<(u64, Point), Entity>>,
) {
    let on = v.phase != Phase::Menu;
    let jungle = matches!(theme.id.as_str(), "jungle" | "jungle_pixel");
    let g = &mut *g;
    if g.round != v.round
        || !on && (!g.burned.is_empty() || !g.tracks.is_empty() || !g.pressed.is_empty())
    {
        *g = Ground {
            round: v.round,
            ..default()
        };
    }
    if !on {
        stalks.sync(&mut p, &[], |_, _| unreachable!());
        return;
    }
    // Every new flame at an existing mark renews the same stain.
    for f in &v.flames {
        if !f.quick {
            g.burned.insert(f.at, v.clock);
        }
    }
    g.burned.retain(|_, when| v.clock - *when < 4.5);
    for (&cell, &when) in &g.burned {
        let at = v.tile(cell, 0.).xz();
        let strength = darkness(v.clock - when);
        glow.blob(at, 0.405, 0.98 * strength);
        let a = (cell[0] * 241 + cell[1] * 187) as f32;
        for k in 0..3 {
            let unit = Vec2::from_angle(a + 2.1 * k as f32);
            glow.blob(at + unit * 0.27, 0.21, 0.83 * strength);
        }
    }
    for a in &v.actors {
        if !jungle || a.stance != Stance::Walk || a.seat >= 2 {
            continue;
        }
        let at = a.at.floor().as_ivec2().to_array();
        let way = heading(a.facing);
        let step = (a.travel * 1.17 + 0.65) as u32;
        let grass = (at[0] + at[1]) % 2 == 0;
        if grass {
            g.pressed.insert(at, (v.clock, way));
        }
        if step != g.steps[a.seat] {
            let pos = v.ground(a.at, 0.03) - way * 0.15;
            if grass && !g.burned.contains_key(&at) {
                cloud.sparks("leaf_a", pos - way * 0.22, 2, 1.25, 2.34);
            } else if !grass {
                let side = if step % 2 == 0 { 0.105 } else { -0.105 };
                g.tracks
                    .push((v.clock, (pos + way.cross(Vec3::Y) * side).xz()));
            }
            if a.speed > 4.1 {
                cloud.trail(pos, way);
            }
            g.steps[a.seat] = step;
        }
    }
    g.pressed.retain(|_, (when, _)| v.clock - *when < 0.64);
    g.tracks.retain(|(when, _)| v.clock - *when < 1.2);
    for &(when, at) in &g.tracks {
        glow.blob(at, 0.137, 0.54 * (1. - (v.clock - when) / 1.2));
    }
    let grass: Vec<_> = v
        .tiles
        .iter()
        .filter_map(|&(cell, t)| {
            (jungle && t == Tile::Floor && (cell[0] + cell[1]) % 2 == 0).then_some((v.round, cell))
        })
        .collect();
    stalks.sync(&mut p, &grass, |p, _| {
        p.thing("tuft", 0, Look::LIGHT, Transform::default())
    });
    for key in grass {
        let cell = key.1;
        let n = (cell[0] * 41 + cell[1] * 29) as f32;
        let offset = Vec3::new(0.22 * n.sin(), 0., 0.27 * n.cos());
        let mut rot = Quat::from_rotation_y(n);
        let mut scale = 1.08 + 0.2 * (n * 0.5).sin();
        if let Some(&(when, way)) = g.pressed.get(&cell) {
            let t = v.clock - when;
            let tilt = 1.14 * (-t * 4.1).exp() * (t * 16.).cos();
            rot = Quat::from_scaled_axis(Vec3::Y.cross(way) * tilt) * rot;
        }
        if let Some(when) = g.burned.get(&cell) {
            scale *= (1. - darkness(v.clock - *when)).max(0.01);
        }
        let place = Transform::from_translation(v.tile(cell, 0.01) + offset)
            .with_rotation(rot)
            .with_scale(Vec3::splat(scale));
        p.put(*stalks.get(key), place);
    }
}

pub fn visitors(
    v: Res<Snapshot>,
    theme: Res<Theme>,
    mut p: Props,
    mut bees: Local<Roster<(u64, u8), Rig>>,
    mut pollen: Local<Roster<(u64, u8), Entity>>,
) {
    let on = v.phase != Phase::Menu && matches!(theme.id.as_str(), "jungle" | "jungle_pixel");
    let seeds: Vec<_> = (0..if on { 2 } else { 0 }).map(|i| (v.round, i)).collect();
    bees.sync(&mut p, &seeds, |p, _| {
        p.rig("bumble", Look::LIGHT, Transform::default())
    });
    let edge = Vec2::new(v.size[0] as f32, v.size[1] as f32);
    for key in seeds {
        let t = v.clock + key.1 as f32 * 17.2;
        let side = if key.1 == 0 { 1. } else { -1. };
        let x = edge.x * 0.5
            + side * (edge.x * 0.5 + 0.36 + 0.68 * (t * 1.16).sin() + 0.24 * (t * 1.92).sin());
        let y = edge.y * (0.5 + 0.42 * (t * 0.54).sin());
        let mut at = Vec2::new(x, y);
        let mut lift = 0.;
        for flame in &v.flames {
            let d = at.distance(middle(flame.at));
            if d < 1.8 {
                let amount = (1.8 - d) * (flame.age * 11.).min(1.) * (flame.left * 11.).min(1.);
                lift = f32::max(lift, amount);
            }
        }
        at.x += lift * 0.62 * side;
        let height = 1.48 + 0.15 * (t * 4.6).sin() + 0.32 * lift;
        let a = (side * 0.8 * (t * 1.16).cos()).atan2(2.5 * (t * 0.54).cos());
        let transform = Transform::from_translation(v.ground(at, height))
            .with_rotation(Quat::from_euler(
                EulerRot::YXZ,
                a,
                0.22,
                0.21 * (t * 4.).sin(),
            ))
            .with_scale(Vec3::splat(1.55));
        let rig = bees.get(key);
        p.put(rig.root, transform);
        let mut pose = Pose::default();
        let flap = 24. + 39. * (t * 63.).sin();
        pose.turn(2, Vec3::Z * flap);
        pose.turn(3, -Vec3::Z * flap);
        p.pose(rig, &pose);
    }
    let grains: Vec<_> = (0..if on { 16 } else { 0 }).map(|i| (v.round, i)).collect();
    pollen.sync(&mut p, &grains, |p, _| {
        p.thing("mote_gold", 0, Look::LIGHT, Transform::default())
    });
    for key in grains {
        let n = key.1 as f32;
        let t = (v.clock * 0.22 + n * 0.618).fract();
        let phase = t * std::f32::consts::TAU;
        let scale = (phase * 0.5).sin().powi(2) * 1.19 + 0.01;
        let at = Vec2::new(
            (edge.x + 2.) * (n * 0.38).fract() + 1.9 * t - 1.6 + phase.sin() * 0.27,
            (edge.y + 2.) * (n * 0.73).fract() - 1. + (phase * 1.4).sin() * 0.33,
        );
        let place = Transform::from_translation(v.ground(at, 0.42 + 1.48 * t))
            .with_scale(Vec3::splat(scale));
        p.put(*pollen.get(key), place);
    }
}
#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn marks_grow_lighter_and_leave_no_trace() {
        assert_eq!(darkness(0.), 1.);
        assert_eq!(darkness(2.25), 0.5);
        assert_eq!(darkness(4.5), 0.);
        for n in 0..360 {
            let t = n as f32 / 60.;
            assert!(darkness(t + 1. / 60.) <= darkness(t));
        }
    }
}
