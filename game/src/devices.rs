//! Visible devices follow the simulation's clock. Never infer safety from particles.
use crate::{
    scene::{Props, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::{Happening, Snapshot, heading},
    voxel::ornament::devices as geometry,
};
use bevy::prelude::*;
use bomber_core::{EventKind, Point, Spray};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Part {
    Prism,
    Cloud,
    Lift,
    Foot,
    Head,
    Target,
    Pool,
    Drain,
    Level,
    Ripple,
    Drop,
}
type Key = (u64, Part, usize, usize);
type Pieces = Vec<(Key, Transform)>;
#[derive(Default)]
pub(crate) struct Field {
    mounts: Roster<Key, Entity>,
    splashes: Vec<(u64, Point, f32)>,
    crossings: Vec<(u64, Point, Point, f32)>,
}

pub(crate) fn rail(props: &mut Props, theme: &str, line: bool, place: Transform) -> Entity {
    props.shape(
        crate::voxel::ornament::rails::rail(theme == "pinwheel", line),
        place,
        false,
    )
}

// The nozzle stays off the board. It sends out a cloud during the warning,
// then recalls it after the water has stopped. Rain never marks a path
// across other squares.
fn puff(nozzle: Vec3, previous: Vec3, target: Vec3, turn: f32, retreat: f32) -> Vec3 {
    let perch = nozzle + Vec3::Y * 0.35;
    let high = Vec3::Y * 1.045 + Vec3::Z * 0.14;
    let (from, to, t) = if retreat > 0. {
        (perch, previous + high, retreat)
    } else {
        (perch, target + high, turn)
    };
    from.lerp(to, t) + Vec3::Y * (1.15 * t * (1. - t))
}

fn rain(seed: usize, now: f32, source: Vec3, goal: Vec3, power: f32) -> Transform {
    let t = (now * 2.42 + seed as f32 * 0.382).fract();
    let dx = (seed % 5) as f32 * 0.143 - 0.286;
    let dz = ((seed * 7) % 6) as f32 * 0.072 - 0.183;
    let at = source.lerp(goal, t * (0.33 + 0.67 * t)) + Vec3::new(dx - 0.04 * t, 0., dz);
    Transform::from_translation(at).with_scale(Vec3::new(0.057, 0.103 + t * 0.05, 0.057) * power)
}

fn lift(start: Vec3, end: Vec3, t: f32) -> Transform {
    let delta = end - start;
    let arc = (std::f32::consts::PI * t).sin();
    Transform::from_translation(start.lerp(end, t) + Vec3::Y * (0.3 + 0.53 * arc))
        .with_rotation(Quat::from_rotation_y(delta.x.atan2(delta.z)))
        .with_scale(Vec3::splat(1.27 * arc.max(0.01)))
}

fn stream(origin: Vec3, end: Vec3, t: f32) -> Vec3 {
    // Ballistic flight. The spray only touches the tile at the end of its arc.
    origin.lerp(end, t) + Vec3::Y * (5.2 * t * (1. - t))
}

fn strength(s: &Spray, tick: u32) -> (f32, f32) {
    let state = s.state(tick);
    if state.wet {
        let tail = (state.left as f32 / s.fade.max(1) as f32).min(1.);
        (1., 0.28 + 0.72 * tail)
    } else {
        let turn = (1. - state.left as f32 / s.warning.max(1) as f32).max(0.);
        (turn * turn * (3. - 2. * turn), 0.)
    }
}

// Keep a shrinking strip visible on *both* sides of the charge or player.
// Only the last second drains. The pool itself disappears on the dry tick.
fn remaining_water(centre: Vec3, left: u32, fade: u32) -> Transform {
    let fraction = (left as f32 / fade.max(1) as f32).min(1.);
    Transform::from_translation(centre + Vec3::Z * (0.35 * (1. - fraction)))
        .with_scale(Vec3::new(1., 1., fraction))
}

fn fountain(v: &Snapshot, s: &Spray, clouds: bool, glow: &mut Glow, out: &mut Pieces) {
    let Some(state) = v.features.spray_state() else {
        return;
    };
    let (rotation, power) = strength(s, v.features.spray_tick);
    let group = &s.groups[state.group];
    let prev = &s.groups[(state.group + s.groups.len() - 1) % s.groups.len()];
    let warn = !state.wet && state.left <= s.warning;
    for (i, &p) in group.iter().enumerate() {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let nozzle = Vec3::new(
            side * (v.size[0] as f32 * 0.5 + 0.58),
            1.01,
            side * v.size[1] as f32 * if i >= 2 { -0.3 } else { 0.3 },
        );
        let goal = v.tile(p, 0.068);
        let old = v.tile(prev[i % prev.len()], 0.068);
        let aim = old.lerp(goal, rotation);
        let dir = aim - nozzle + Vec3::Y * 5.2;
        let mut add = |part, j, place| out.push(((v.round, part, i, j), place));
        add(Part::Foot, 0, Transform::from_translation(nozzle));
        let angle = Quat::from_rotation_arc(Vec3::Y, dir.normalize());
        add(
            Part::Head,
            0,
            Transform::from_translation(nozzle).with_rotation(angle),
        );
        let cloud = if clouds {
            let retreat = if state.wet || v.features.spray_tick < s.dry + s.wet {
                0.
            } else {
                (1. - s.dry.saturating_sub(state.left) as f32 / (s.fade.max(1) as f32 * 0.62))
                    .max(0.)
            };
            let at = puff(nozzle, old, goal, rotation, retreat);
            let near = v
                .actors
                .iter()
                .map(|a| v.ground(a.at, 0.).xz().distance(at.xz()))
                .fold(1., f32::min);
            let scale = (0.6 + 0.4 * near) * (0.72 + 0.20 * rotation + 0.18 * power);
            add(
                Part::Cloud,
                0,
                Transform::from_translation(at).with_scale(Vec3::splat(scale)),
            );
            Some(at)
        } else {
            None
        };
        if warn {
            let pulse = (v.clock * 16.).sin() * 0.5 + 0.5;
            let scale = 0.86 + 0.12 * pulse;
            add(
                Part::Target,
                0,
                Transform::from_translation(v.tile(p, 0.03)).with_scale(Vec3::splat(scale)),
            );
            glow.lamp(
                goal.xz(),
                Vec2::splat(0.36),
                Vec3::new(1.60, 0.79, 0.17) * (0.48 + 0.52 * pulse),
                0.76,
            );
        }
        if !state.wet {
            continue;
        }
        add(Part::Pool, 0, Transform::from_translation(v.tile(p, 0.025)));
        if state.left <= s.fade {
            let centre = v.tile(p, 0.127);
            add(Part::Drain, 0, Transform::from_translation(centre));
            add(Part::Level, 0, remaining_water(centre, state.left, s.fade));
        }
        glow.lamp(
            goal.xz(),
            Vec2::splat(0.40),
            Vec3::new(0.12, 1.4, 2.05) * (0.62 + 0.38 * power),
            0.71,
        );
        // Free-standing drops leave the lanes below readable. A full splash
        // still marks the destination on the very first wet tick.
        let start = nozzle + dir.normalize() * 0.48;
        for j in 0..11 {
            if let Some(at) = cloud {
                add(Part::Drop, j, rain(j, v.now, at, goal, power));
                continue;
            }
            let t = ((v.now * 1.68 + j as f32 / 11.).fract()).clamp(0.001, 0.999);
            let at = stream(start, goal, t);
            let path = goal - start + Vec3::Y * (5.2 - 10.4 * t);
            let size = (0.095 + 0.038 * (j % 3) as f32) * power;
            let tr = Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, path.normalize()))
                .with_scale(Vec3::new(0.59, 1., 0.59) * size);
            add(Part::Drop, j, tr);
        }
        let k = (v.clock * 2.3).fract();
        add(
            Part::Ripple,
            0,
            Transform::from_translation(goal + Vec3::Y * 0.018)
                .with_scale(Vec3::splat(0.39 + 0.57 * k)),
        );
        for j in 0..5 {
            let t = (v.clock * 2.63 + j as f32 * 0.734).fract();
            let a = j as f32 * 2.51;
            let at = goal
                + Vec3::new(
                    a.cos() * (t - 0.17) * 0.52,
                    1.41 * t * (1. - t) * power,
                    a.sin() * (t - 0.17) * 0.52,
                );
            add(
                Part::Drop,
                11 + j,
                Transform::from_translation(at).with_scale(Vec3::splat(0.095 * power)),
            );
        }
    }
}

pub(crate) fn draw(
    v: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut events: MessageReader<Happening>,
    mut field: Local<Field>,
) {
    let mut pieces = Vec::new();
    let visible = v.phase != Phase::Menu;
    for e in events
        .read()
        .filter(|h| visible && h.round == v.round && h.event.kind == EventKind::Feature)
    {
        let event = &e.event;
        let p = [event.x, event.y];
        match event.feature.as_deref() {
            Some("prism") => {
                let spot = v.tile(p, 0.) - heading(event.dir.unwrap_or_default()) * 0.49;
                glow.lamp(
                    spot.xz(),
                    Vec2::splat(0.30),
                    Vec3::new(2., 1.49, 0.75),
                    0.57,
                );
            }
            Some("fizzle") => field.splashes.push((v.round, p, v.now)),
            Some("wind_over_line") => {
                if let Some(to) = event.land {
                    field.crossings.push((v.round, p, to, v.now))
                }
            }
            _ => {}
        }
    }
    field.crossings.retain(|&(round, _, _, when)| {
        visible && round == v.round && (0.0..0.29).contains(&(v.now - when))
    });
    field.splashes.retain(|&(round, _, when)| {
        visible && round == v.round && (0.0..0.42).contains(&(v.now - when))
    });
    if visible {
        for (i, &p) in v.features.prisms.iter().enumerate() {
            let base = v.tile(p, 0.);
            glow.solid(base.xz(), 0.69);
            glow.blob(base.xz(), 0.4, 0.73);
            pieces.push((
                (v.round, Part::Prism, i, 0),
                Transform::from_translation(base),
            ));
        }
        if let Some(s) = &v.features.spray {
            fountain(&v, s, theme.id == "cloudstep", &mut glow, &mut pieces);
        }
        for &(round, from, to, when) in &field.crossings {
            let t = (v.now - when) / 0.29;
            let place = lift(v.tile(from, 0.), v.tile(to, 0.), t);
            let key = (from[0] + v.size[0] * from[1]) as usize;
            pieces.push(((round, Part::Lift, key, 0), place));
            glow.lamp(
                place.translation.xz(),
                Vec2::splat(0.14),
                Vec3::new(0.64, 1.8, 1.32) * (1. - t),
                0.51,
            );
        }
        for &(round, p, when) in &field.splashes {
            let t = (v.now - when) / 0.42;
            for j in 0..9 {
                let a = j as f32 * std::f32::consts::TAU / 9.;
                let h = if j % 2 == 0 { 3.4 } else { 2.1 };
                let at =
                    v.tile(p, 0.15 + h * t * (1. - t)) + Vec3::new(a.cos(), 0., a.sin()) * t * 0.6;
                pieces.push((
                    (round, Part::Drop, 4 + (p[0] + v.size[0] * p[1]) as usize, j),
                    Transform::from_translation(at).with_scale(Vec3::splat(0.14 * (1. - t))),
                ));
            }
        }
    }
    let keys: Vec<_> = pieces.iter().map(|p| p.0).collect();
    field
        .mounts
        .sync(&mut props, &keys, |props, (_, piece, _, _)| {
            let mesh = match piece {
                Part::Prism => geometry::prism(&theme.id),
                Part::Cloud => geometry::cloud(),
                Part::Lift => geometry::lift(),
                Part::Foot => geometry::base(),
                Part::Head => geometry::head(),
                Part::Target => geometry::tile(false),
                Part::Pool => geometry::tile(true),
                Part::Drain => geometry::water_level(false),
                Part::Level => geometry::water_level(true),
                Part::Ripple => geometry::ripple(),
                Part::Drop => geometry::drop(),
            };
            props.shape(
                mesh,
                Transform::default(),
                matches!(piece, Part::Prism | Part::Foot | Part::Head),
            )
        });
    for (key, at) in pieces {
        props.put(*field.mounts.get(key), at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clouds_arrive_on_target_and_rain_stays_inside_one_tile() {
        let (start, a, b) = (Vec3::X * 6., Vec3::Z * 2., Vec3::NEG_X * 2.);
        let above = puff(start, a, b, 1., 0.);
        assert_eq!(above, puff(start, b, a, 0., 1.));
        for i in 0..60 {
            for drop in 0..11 {
                let at = rain(drop, i as f32 / 60., above, b, 1.).translation;
                assert!(at.xz().distance(b.xz()) < 0.5);
            }
        }
    }

    #[test]
    fn over_line_marker_points_in_the_actual_push_direction() {
        for dir in bomber_core::DIRS {
            let d = heading(dir);
            let marker = lift(Vec3::ZERO, d, 0.5);
            assert!((marker.rotation * Vec3::Z - d).length() < 0.001);
            assert_eq!(marker.translation.xz(), d.xz() * 0.5);
        }
    }

    #[test]
    fn water_level_drains_to_the_near_edge_and_not_past_it() {
        let centre = Vec3::new(3., 0.127, 5.);
        let mut before = 1.1;
        for left in (1..=60).rev() {
            let level = remaining_water(centre, left, 60);
            assert!(level.scale.z > 0. && level.scale.z < before);
            assert_eq!(level.scale.x, 1.);
            assert!((level.translation.z + 0.35 * level.scale.z - centre.z - 0.35).abs() < 1e-5);
            before = level.scale.z;
        }
        assert_eq!(remaining_water(centre, 30, 60).scale.z, 0.5);
    }

    #[test]
    fn nozzles_turn_before_the_water_and_fade_before_the_dry_interval() {
        let s = Spray::new(vec![vec![[3, 2], [9, 8]], vec![[3, 4], [9, 6]]]);
        assert_eq!(strength(&s, 149), (0., 0.));
        assert_eq!(strength(&s, 195), (0.5, 0.));
        assert_eq!(strength(&s, 240), (1., 1.));
        assert_eq!(strength(&s, 540), (1., 1.));
        assert!(strength(&s, 599).1 < 0.30);
        assert_eq!(strength(&s, 600), (0., 0.));
        assert_eq!(s.state(840).group, 1);
        assert_eq!(stream(Vec3::ONE, Vec3::ZERO, 1.), Vec3::ZERO);
    }
}
