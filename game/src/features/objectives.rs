//! The score and movement clocks come from the world, including in replays.
//! Only the short takeoff animation needs the previous position of a beetle.
use crate::{
    effects::Cloud,
    scene::{Look, Props, Roster},
    session::{Phase, Session},
    shade::Glow,
    view::{Happening, Snapshot, middle},
};
use bevy::prelude::*;
use bomber_core::{Bug, EventKind, Gem, Goal, Objective, Point};
use std::{collections::BTreeMap, f32::consts::TAU};

type Key = (u64, &'static str, usize);
type Pieces = Vec<(Key, Transform)>;

#[derive(Default)]
pub(super) struct Race {
    round: Option<u64>,
    objects: Roster<Key, Entity>,
    hops: BTreeMap<u32, (Point, Point, f32)>,
    transfers: BTreeMap<Point, Point>,
}

fn arc(from: Vec3, to: Vec3, t: f32, peak: f32) -> Vec3 {
    let t = t.clamp(0., 1.);
    from.lerp(to, t) + Vec3::Y * (4. * t * (1. - t) * peak)
}

fn scatter(origin: Vec3, landing: Vec3, left: u32) -> Vec3 {
    // Start above the flash. The final frame still touches the pickup cell.
    arc(
        origin + Vec3::Y * 0.94,
        landing,
        1. - left as f32 / 18.,
        1.18,
    )
}

fn yaw(from: Point, to: Point) -> Quat {
    let [x, z] = [to[0] - from[0], to[1] - from[1]];
    Quat::from_rotation_y((x as f32).atan2(z as f32))
}

fn pulse(t: f32) -> f32 {
    0.5 + 0.5 * (t * TAU).sin()
}

fn ring(v: &Snapshot, pieces: &mut Pieces, index: usize, at: Vec3, radius: f32) {
    let pose = Transform::from_translation(at)
        .with_rotation(Quat::from_rotation_y(v.clock * 2.2))
        .with_scale(Vec3::new(radius, 0.65, radius));
    pieces.push(((v.round, "objective_ring", index), pose));
}

fn gems(v: &Snapshot, list: &[Gem], pieces: &mut Pieces, glow: &mut Glow) {
    for (i, g) in list.iter().enumerate() {
        let (name, tint) = match g.value {
            1 => ("objective_gem1", Vec3::new(0.01, 0.36, 0.62)),
            2 => ("objective_gem2", Vec3::new(0.64, 0.075, 0.32)),
            _ => ("objective_gem3", Vec3::new(0.73, 0.38, 0.03)),
        };
        let beat = pulse(v.clock * 0.96 + (g.at[0] + g.at[1] * 5) as f32 * 0.06);
        let landing = v.tile(g.at, 0.048 + 0.065 * beat);
        let at = scatter(v.tile(g.from, 0.), landing, g.left);
        let blocked = v
            .bombs
            .iter()
            .any(|b| b.at.distance_squared(middle(g.at)) < 0.24);
        // Keep the cut and its inlaid dots facing the camera. Move just
        // far enough to expose the fuse when a charge shares this cell.
        let (shift, scale) = if blocked && g.left == 0 {
            (Vec3::new(0.28, 0., 0.26), 0.57)
        } else {
            (Vec3::ZERO, 0.91)
        };
        let pose = Transform::from_translation(at + shift).with_scale(Vec3::splat(scale));
        pieces.push(((v.round, name, i), pose));
        glow.blob(at.xz(), 0.28, 0.54);
        glow.lamp(
            at.xz(),
            Vec2::splat(0.14),
            tint * (0.53 + 0.31 * beat),
            0.72,
        );
    }
}

impl Race {
    fn hop(&mut self, v: &Snapshot, b: &Bug) -> (Vec3, f32) {
        let h = self.hops.entry(b.id).or_insert((b.at, b.at, v.now - 1.));
        if b.at != h.1 {
            *h = (h.1, b.at, v.now);
        }
        let t = ((v.now - h.2) / 0.16).clamp(0., 1.);
        (arc(v.tile(h.0, 0.015), v.tile(h.1, 0.015), t, 0.27), t)
    }

    fn beetles(
        &mut self,
        v: &Snapshot,
        o: &Objective,
        delay: u32,
        pieces: &mut Pieces,
        glow: &mut Glow,
    ) {
        self.transfers
            .retain(|p, _| o.bugs.iter().any(|b| b.at == *p && b.wake > 0));
        for b in &o.bugs {
            let id = b.id as usize;
            let end = v.tile(b.at, 0.01);
            let beat = pulse(1.8 * v.clock + b.id as f32 * 0.35);
            let (at, turn, scale) = if b.wake > 0 {
                self.hops.remove(&b.id);
                let from = self.transfers.get(&b.at).copied().unwrap_or(b.at);
                let t = 1. - b.wake as f32 / delay.max(1) as f32;
                let p = arc(v.tile(from, 0.04), end, t, 1.28);
                // Arrows are for walkable steps. Mark only the landing
                // when a beetle flies over the impassable river.
                ring(v, pieces, id, end, 1.02 - 0.35 * t);
                glow.lamp(
                    end.xz(),
                    Vec2::splat(0.25),
                    Vec3::new(0.05, 0.48, 0.62),
                    0.82,
                );
                (p, yaw(from, b.at), Vec3::splat(0.66 + 0.24 * t))
            } else {
                let (mut p, t) = self.hop(v, b);
                let facing = yaw(b.at, b.to);
                let near = (1. - b.left as f32 / 24.).clamp(0., 1.);
                let blocked = v
                    .bombs
                    .iter()
                    .any(|q| q.at.distance_squared(middle(b.at)) < 0.24)
                    || v.actors
                        .iter()
                        .any(|a| a.at.distance_squared(middle(b.at)) < 0.22);
                let size = if blocked {
                    p += Vec3::new(0.3, 0., 0.28);
                    0.57
                } else {
                    0.9
                };
                if b.to != b.at {
                    let dir = facing * Vec3::Z;
                    let step = Transform::from_translation(end + dir * (0.47 + 0.075 * near))
                        .with_rotation(facing)
                        .with_scale(Vec3::splat(0.42 + near * 0.24));
                    pieces.push(((v.round, "objective_step", id), step));
                }
                let squash = 0.05 * (beat - 0.5) - 0.14 * near + 0.13 * (1. - t);
                let body = Vec3::new(1. - 0.5 * squash, 1. + squash, 1. - 0.5 * squash) * size;
                (p, facing, body)
            };
            glow.blob(at.xz(), 0.30, 0.60);
            pieces.push((
                (v.round, "objective_bug", id),
                Transform::from_translation(at)
                    .with_rotation(turn)
                    .with_scale(scale),
            ));
        }
    }
}

pub(super) fn draw(
    v: Res<Snapshot>,
    s: Res<Session>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut cloud: ResMut<Cloud>,
    mut events: MessageReader<Happening>,
    mut stage: Local<Race>,
) {
    let active = s
        .world
        .objective
        .as_ref()
        .filter(|_| v.phase != Phase::Menu);
    let round = active.map(|_| v.round);
    if stage.round != round {
        stage.hops.clear();
        stage.transfers.clear();
        stage.round = round;
    }
    let Some(o) = active else {
        events.clear();
        stage.objects.sync(&mut props, &[], |_, _| unreachable!());
        return;
    };
    for h in events.read() {
        let e = &h.event;
        if h.round != v.round || e.kind != EventKind::Feature {
            continue;
        }
        let at = v.tile([e.x, e.y], 0.36);
        match e.feature.as_deref() {
            Some("bug_hit") => {
                cloud.sparks("cue_hall_glint", at, 6, 1.7, 2.6);
                if let Some(end) = e.land {
                    stage.transfers.insert(end, [e.x, e.y]);
                }
            }
            Some("gem1" | "gem2" | "gem3") => cloud.sparks("cue_hall_glint", at, 5, 0.95, 2.45),
            Some("respawn") => cloud.sparks("cue_hall_glint", at, 7, 1.62, 2.2),
            Some("bug_in") => cloud.dust(at, 3, 0.55),
            _ => {}
        }
    }
    let mut pieces = Vec::new();
    gems(&v, &o.gems, &mut pieces, &mut glow);
    if let Some(Goal::Sweep { delay, .. }) = s.world.rules.map.goal {
        stage.beetles(&v, o, delay, &mut pieces, &mut glow);
    }
    for a in &v.actors {
        if o.shield[a.seat] > 0 {
            let radius = 1.11 + pulse(v.now * 2.4) * 0.09;
            let p = v.ground(a.at, 0.035);
            ring(&v, &mut pieces, 32 + a.seat, p, radius);
            glow.lamp(p.xz(), Vec2::splat(0.24), Vec3::new(0.01, 0.28, 0.42), 0.8);
        }
    }
    let keys: Vec<_> = pieces.iter().map(|p| p.0).collect();
    stage
        .objects
        .sync(&mut props, &keys, |props, (_, name, _)| {
            let look = if matches!(name, "objective_step" | "objective_ring") {
                Look::LIGHT
            } else {
                Look::LIVE
            };
            props.thing(name, 0, look, Transform::default())
        });
    for (key, pose) in pieces {
        props.put(*stage.objects.get(key), pose);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scattered_stones_clear_the_flash_and_land_on_the_pickup_tick() {
        let start = Vec3::new(2., 0., 3.);
        let end = Vec3::new(4., 0.06, 4.);
        assert_eq!(scatter(start, end, 18).xz(), start.xz());
        for left in 7..=15 {
            assert!(scatter(start, end, left).y > 1.3);
        }
        assert!(scatter(start, end, 0).distance(end) < 1e-5);
    }

    #[test]
    fn catches_and_landings_use_the_exact_cells_and_direction() {
        for dir in bomber_core::DIRS {
            let from = [8, 4];
            let to = dir.offset(from, 1);
            let a = middle(from);
            let b = middle(to);
            let v = yaw(from, to) * Vec3::Z;
            assert!((v.xz() - (b - a)).length() < 1e-5);
            assert_eq!(arc(Vec3::ZERO, v, 0., 1.), Vec3::ZERO);
            assert_eq!(arc(Vec3::ZERO, v, 1., 1.), v);
            assert!((arc(Vec3::ZERO, v, 0.5, 1.).y - 1.).abs() < 1e-5);
        }
    }
}
