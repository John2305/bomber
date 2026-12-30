//! A low cord per span, a folded paper bird at each end and a damped
//! transverse wave travelling away from each contact.
use crate::{
    scene::{Look, Props, Roster},
    session::Phase,
    shade::Glow,
    view::{Flight, Happening, Snapshot, heading, middle},
};
use bevy::prelude::*;
use bomber_core::{Dir, Edge, EventKind, Point, Tile};
use std::f32::consts::{FRAC_PI_2, PI};

struct Pluck {
    line: usize,
    along: f32,
    side: f32,
    born: f32,
}

impl Pluck {
    fn motion(&self, along: f32, now: f32) -> f32 {
        let distance = (along - self.along).abs();
        let age = now - self.born - distance / 22.;
        if !(0.0..0.4).contains(&age) {
            return 0.;
        }
        self.side * (age * 10. * PI).sin() * (1. - age / 0.4).powi(2) / (1. + 0.22 * distance)
    }
}

type Key = (u64, usize, i32, &'static str);

#[derive(Default)]
pub(super) struct Strings {
    round: u64,
    pieces: Roster<Key, Entity>,
    pulses: Vec<Pluck>,
}

fn crossing(edge: Edge, xy: Vec2, dir: Dir) -> Option<(i32, f32)> {
    if dir == Dir::Stay || dir.axis() != edge.dir.axis() {
        return None;
    }
    let axis = dir.axis();
    let along = xy[1 - axis].floor() as i32 - edge.at[1 - axis];
    let dist = (edge.at[axis] as f32 + 1. - xy[axis]) * dir.sign() as f32 - 0.5;
    ((0..edge.len).contains(&along) && (-0.01..2.3).contains(&dist))
        .then_some((along, (1. - dist / 2.3).clamp(0., 1.)))
}

fn clear(tiles: &[(Point, Tile)], edge: Edge, n: i32, xy: Vec2, dir: Dir) -> bool {
    let p = [xy.x.floor() as i32, xy.y.floor() as i32];
    let mut end = edge.near(n);
    if dir != edge.dir {
        end = edge.dir.offset(end, 1);
    }
    let axis = dir.axis();
    let steps = (end[axis] - p[axis]) * dir.sign();
    (1..=steps).all(|i| {
        !tiles
            .iter()
            .any(|&(q, t)| q == dir.offset(p, i) && t != Tile::Floor)
    })
}

pub(super) fn draw(
    v: Res<Snapshot>,
    mut props: Props,
    mut events: MessageReader<Happening>,
    mut glow: ResMut<Glow>,
    mut strings: Local<Strings>,
) {
    if strings.round != v.round {
        strings.pulses.clear();
        strings.round = v.round;
    }
    strings.pulses.retain(|p| v.now - p.born < 2.);
    let mut objects = Vec::new();
    for message in events.read() {
        let event = &message.event;
        if message.round != v.round
            || event.kind != EventKind::Feature
            || event.feature.as_deref() != Some("snag")
        {
            continue;
        }
        let Some(dir) = event.dir else { continue };
        for (i, &edge) in v.features.lines.iter().enumerate() {
            if edge.crosses([event.x, event.y], dir)
                && let Some((n, _)) = crossing(edge, middle([event.x, event.y]), dir)
            {
                strings.pulses.push(Pluck {
                    line: i,
                    along: n as f32,
                    side: dir.sign() as f32,
                    born: v.now,
                });
            }
        }
    }
    if v.phase != Phase::Menu {
        for (i, &edge) in v.features.lines.iter().enumerate() {
            let normal = heading(edge.dir);
            let frame = Quat::from_rotation_y(if edge.dir == Dir::Down { FRAC_PI_2 } else { 0. });
            let tangent = frame * Vec3::Z;
            let base = v.tile(edge.at, 0.21) + normal * 0.5;
            let mut put = |name, index, at, rotation, scale| {
                objects.push((
                    (v.round, i, index, name),
                    Transform::from_translation(at)
                        .with_rotation(rotation)
                        .with_scale(scale),
                ));
            };
            let row_end = (edge.len - 1) as f32;
            // Keep the far wings below the replay badge in the tilted view.
            let axis = 1 - edge.dir.axis();
            let inner = [edge.at[axis] > 0, edge.at[axis] + edge.len < v.size[axis]];
            let start = if inner[0] {
                0.39
            } else if edge.dir == Dir::Right {
                0.58
            } else {
                1.
            };
            let end = if inner[1] { 0.39 } else { 1. };
            let motion = |z: f32| {
                strings
                    .pulses
                    .iter()
                    .filter(|p| p.line == i)
                    .map(|p| p.motion(z, v.now))
                    .sum::<f32>()
                    .clamp(-1., 1.)
            };
            let cord = |z: f32| {
                let wave = motion(z);
                let rise = ((z - row_end) / end).max(-z / start).max(0.);
                let height = if inner[usize::from(z > 0.)] {
                    0.30
                } else {
                    0.61
                };
                base + tangent * z
                    + normal * (0.15 * wave)
                    + Vec3::Y * (rise * rise * height + wave.abs() * 0.059)
            };
            let mut one = cord(-start);
            for j in -1..=edge.len * 2 {
                let t = j as f32 * 0.5;
                let next = cord(if j < 0 {
                    -start * 0.5
                } else if t > row_end {
                    row_end + (t - row_end) * end
                } else {
                    t
                });
                let leg = next - one;
                let rot = Quat::from_rotation_arc(tangent, leg.normalize()) * frame;
                put(
                    "kite_hill_cord",
                    j,
                    (one + next) * 0.5,
                    rot,
                    Vec3::new(1., 1., leg.length() + 0.06),
                );
                one = next;
            }
            // The two halves close on the next stop before the charge arrives.
            let mut alerts = vec![0f32; edge.len as usize];
            for bomb in &v.bombs {
                if let Flight::Slide { dir } = bomb.flight
                    && let Some((n, u)) = crossing(edge, bomb.at, dir)
                    && clear(&v.tiles, edge, n, bomb.at, dir)
                {
                    let slot = &mut alerts[n as usize];
                    *slot = slot.max(u);
                }
            }
            for p in strings.pulses.iter().filter(|p| p.line == i) {
                let slot = &mut alerts[p.along as usize];
                *slot = slot.max(1. - (v.now - p.born) / 0.34);
            }
            for (n, u) in alerts.into_iter().enumerate().filter(|(_, u)| *u > 0.) {
                let at = cord(n as f32) + Vec3::Y * 0.095;
                for j in 0..2 {
                    let delta = (0.42 - 0.29 * u) * if j == 0 { -1. } else { 1. };
                    put(
                        "kite_hill_knot",
                        2 * n as i32 + j,
                        at + tangent * delta,
                        frame,
                        Vec3::splat(0.48 + 0.76 * u),
                    );
                }
                glow.lamp(
                    at.xz(),
                    Vec2::splat(0.16),
                    Vec3::new(0.26, 1.54, 1.8) * u,
                    0.63,
                );
            }
            for j in 0..2 {
                let z = if j == 0 { -start } else { row_end + end };
                let scale = if inner[j as usize] { 0.53 } else { 1. };
                let phase = v.clock * 5.7 + i as f32 * 2.1 + j as f32;
                let bird = cord(z);
                // A short, distinct fold when the pulse reaches this end.
                let tug = motion(z);
                let flap = phase.sin() * 0.22 + tug.abs() * 1.1;
                let rot = frame
                    * Quat::from_rotation_y(j as f32 * PI + 0.065 * phase.cos() + tug * 0.28)
                    * Quat::from_rotation_x(0.28 * j as f32 - 0.09 + 0.08 * phase.cos());
                put("kite_hill_swallow", j, bird, rot, Vec3::splat(scale));
                for k in 0..2 {
                    let wing = if k == 0 {
                        "kite_hill_port"
                    } else {
                        "kite_hill_starboard"
                    };
                    let side = if k == 0 { -1. } else { 1. };
                    let hinge = bird + rot * Vec3::X * side * 0.063 * scale;
                    let tilt = rot * Quat::from_rotation_z(side * (0.31 + flap).min(1.16));
                    put(wing, j, hinge, tilt, Vec3::splat(scale));
                }
            }
        }
    }
    let keys: Vec<_> = objects.iter().map(|p| p.0).collect();
    strings
        .pieces
        .sync(&mut props, &keys, |props, (_, _, _, name)| {
            props.thing(name, 0, Look::LIGHT, Transform::default())
        });
    for (key, transform) in objects {
        props.put(*strings.pieces.get(key), transform);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_row_in_front_of_the_charge_lights_up() {
        let line = Edge {
            at: [3, 1],
            dir: Dir::Right,
            len: 7,
        };
        assert_eq!(crossing(line, middle([3, 4]), Dir::Right), Some((3, 1.)));
        assert_eq!(crossing(line, middle([4, 4]), Dir::Left), Some((3, 1.)));
        assert_eq!(crossing(line, middle([4, 4]), Dir::Right), None);
        assert_eq!(crossing(line, middle([3, 4]), Dir::Up), None);
        assert_eq!(crossing(line, middle([3, 8]), Dir::Right), None);
        let tiles = [([2, 4], Tile::Box), ([4, 4], Tile::Pillar)];
        assert!(!clear(&tiles, line, 3, middle([1, 4]), Dir::Right));
        assert!(!clear(&tiles, line, 3, middle([6, 4]), Dir::Left));
        assert!(clear(&tiles, line, 3, middle([3, 4]), Dir::Right));
        let p = Pluck {
            line: 0,
            along: 2.,
            side: 1.,
            born: 0.,
        };
        assert!(p.motion(2., 0.04) > 0.);
        assert_eq!(p.motion(8., 0.04), 0.);
        assert!(p.motion(8., 0.31) > 0.);
        assert_eq!(p.motion(8., 1.), 0.);
    }
}
