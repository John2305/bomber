//! Each piece keeps an upright reading face. Only the fuse rotates in the
//! plane of a rolling O. Stamps are collected before updating the scene so
//! a replay jump or a change of theme leaves no old letters behind.
use crate::{
    bombs::stage,
    scene::{Look, PITCH, Props, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::{BombView, FlameView, Flight, Snapshot, heading},
};
use bevy::prelude::*;
use bomber_core::{Kind, Point, Tile};
use std::collections::HashMap;

type Key = (u64, Point, u64, &'static str);

#[derive(Default)]
pub(super) struct Press {
    stamps: Roster<Key, Entity>,
    flight: HashMap<(u64, u64), Track>,
}

#[derive(Default)]
struct Track {
    launch: Option<Point>,
    previous: Option<Vec2>,
    angle: f32,
    last_time: f32,
    air: bool,
    landed: Option<f32>,
}

#[derive(Default)]
struct Sheet {
    keys: Vec<Key>,
    poses: Vec<Transform>,
}

impl Sheet {
    fn add(&mut self, v: &Snapshot, p: Point, id: u64, name: &'static str, pose: Transform) {
        self.keys.push((v.round, p, id, name));
        self.poses.push(pose);
    }
}

fn floor(v: &Snapshot, sheet: &mut Sheet) {
    let Some(tracks) = v.features.letterpress else {
        return;
    };
    for &(p, t) in &v.tiles {
        if t != Tile::Floor || !tracks.contains(p) {
            continue;
        }
        let horizontal = tracks.rows.contains(&p[1]);
        let crossing = horizontal && tracks.columns.contains(&p[0]);
        let name = if crossing {
            "letterpress_crossing"
        } else {
            "letterpress_rule"
        };
        let angle = if horizontal {
            0.
        } else {
            std::f32::consts::FRAC_PI_2
        };
        let pose = Transform::from_translation(v.tile(p, 0.012))
            .with_rotation(Quat::from_rotation_y(angle))
            .with_scale(Vec3::new(1., 0.27, 1.));
        sheet.add(v, p, 0, name, pose);
    }
}

fn items(v: &Snapshot, sheet: &mut Sheet, glow: &mut Glow) {
    for &(p, kind) in &v.items {
        let name = match kind {
            Kind::Bomb => "letterpress_capacity",
            Kind::Fire => "letterpress_range",
            Kind::Speed => "letterpress_speed",
        };
        let beat = (v.clock * 4.7 + (p[0] + p[1] * 7) as f32).sin();
        let pose = Transform::from_translation(v.tile(p, 0.14 + beat * 0.055))
            .with_rotation(Quat::from_rotation_x(0.17))
            .with_scale(Vec3::splat(0.89));
        sheet.add(v, p, 0, name, pose);
        let halo = Transform::from_translation(v.tile(p, 0.049))
            .with_scale(Vec3::splat(0.99 - 0.065 * beat));
        sheet.add(v, p, 0, "letterpress_halo", halo);
        glow.lamp(
            halo.translation.xz(),
            Vec2::splat(0.12),
            Vec3::new(0.44, 0.28, 0.06),
            0.79,
        );
    }
}

fn charge(v: &Snapshot, b: &BombView, track: &mut Track, sheet: &mut Sheet, glow: &mut Glow) {
    let (phase, beats) = stage(b);
    let name = if b.quick {
        "letterpress_rapid"
    } else if phase == 2 || b.triggered {
        "letterpress_live"
    } else if phase == 1 {
        "letterpress_lit"
    } else {
        "letterpress_ready"
    };
    let mut at = v.ground(b.at, 0.);
    let mut up = 0.;
    let mut pitch = 0.;
    let mut stamp = |name, pose| sheet.add(v, [0; 2], b.id, name, pose);
    let dt = (v.clock - track.last_time).clamp(0., 0.25);
    track.last_time = v.clock;
    match b.flight {
        Flight::Air {
            dir,
            from,
            to,
            progress: t,
            ..
        } => {
            let bounced = *track.launch.get_or_insert(from) != from;
            let arc = 4. * t * (1. - t);
            up = if bounced {
                arc * 1.09
            } else {
                (1. - t) * 1.24 + arc * 1.58
            };
            if !bounced {
                let hand = if v.actors[b.owner].role % 2 == 0 {
                    -0.64
                } else {
                    0.64
                };
                let way = heading(dir);
                at += (Vec3::Y.cross(way) * hand + way * 0.12) * (1. - t * (0.45 + 0.55 * t));
            }
            pitch = arc * 0.29;
            track.angle = std::f32::consts::TAU * t;
            track.air = true;
            let target = Transform::from_translation(v.tile(to, 0.071))
                .with_scale(Vec3::splat(1.15 - 0.23 * t));
            stamp("letterpress_target", target);
        }
        Flight::Slide { dir } => {
            let delta = b.at - track.previous.unwrap_or(b.at);
            track.angle += delta.length() * dir.sign() as f32 / 0.42;
        }
        Flight::Rest => {
            if track.air {
                track.air = false;
                track.angle = 0.;
                track.landed = Some(v.clock);
            } else {
                track.angle = track.angle.sin().atan2(track.angle.cos()) * (-24. * dt).exp();
            }
        }
    }
    track.previous = Some(b.at);
    let impact = track.landed.map_or(0., |t| {
        ((1. - (v.clock - t) / 0.17).clamp(0., 1.) * std::f32::consts::PI).sin()
    });
    let last = (1. - b.left / 0.35).clamp(0., 1.);
    let size = 0.91 + 0.062 * (beats * 0.27).sin() + last * 0.11;
    let place = Transform::from_translation(at + Vec3::Y * (up + 0.045))
        .with_rotation(Quat::from_rotation_x(pitch) * Quat::from_rotation_y(track.angle))
        .with_scale(Vec3::new(
            size + impact * 0.09,
            size - impact * 0.25,
            size + impact * 0.09,
        ));
    stamp(name, place);
    let left = (b.left / b.total.max(0.01)).clamp(0., 1.);
    let wick = Transform::from_translation(place.transform_point(Vec3::new(9., 10., -8.) / 24.))
        .with_rotation(place.rotation * Quat::from_rotation_x(-0.23))
        .with_scale(Vec3::new(size, size * (0.12 + 0.88 * left), size));
    stamp("letterpress_wick", wick);
    let tip = wick.transform_point(Vec3::Y * (10. / 24.));
    stamp(
        "letterpress_spark",
        Transform::from_translation(tip).with_scale(Vec3::splat(
            0.86 + 0.24 * (v.clock * 36.).sin() + last * 0.32,
        )),
    );
    let light = if b.quick {
        Vec3::new(0.17, 0.43, 0.16)
    } else {
        Vec3::new(1., 0.31, 0.06)
    };
    glow.lamp(
        at.xz(),
        Vec2::splat(0.18),
        light * (0.32 + last * 0.74),
        0.82,
    );
    glow.blob(at.xz(), 0.39, 0.78 / (1. + up));
    if up <= 0.05 {
        glow.solid(at.xz(), 0.48);
    }
}

/// An ordinary flame always takes priority where blasts overlap.
fn strongest(flames: &[FlameView], at: Point) -> Option<&FlameView> {
    flames.iter().filter(|f| f.at == at).max_by(|a, b| {
        (!a.quick)
            .cmp(&(!b.quick))
            .then_with(|| a.left.total_cmp(&b.left))
    })
}

// Move the sign toward the camera along the sight line. Its footprint
// must line up with the rest of the blast even on top of a burning box.
fn lift_sign(height: f32) -> Vec3 {
    Vec3::new(0., height, height / PITCH.to_radians().tan())
}

fn fire(v: &Snapshot, sheet: &mut Sheet, glow: &mut Glow) {
    if v.flames.is_empty() {
        return;
    }
    for &(p, tile) in &v.tiles {
        let Some(f) = strongest(&v.flames, p) else {
            continue;
        };
        let (face, mark, light) = if f.quick {
            (
                "letterpress_wash",
                "letterpress_plus",
                Vec3::new(0.15, 0.42, 0.2),
            )
        } else {
            (
                "letterpress_heat",
                "letterpress_warning",
                Vec3::new(1., 0.28, 0.07),
            )
        };
        let beat = (f.age * 33. + f.reach as f32 * 0.8).sin();
        let ground = v.tile(p, 0.);
        let at = ground + lift_sign(if tile == Tile::Burning { 0.74 } else { 0.051 });
        // The entire contact area stays visible for every hazardous tick.
        let pose =
            Transform::from_translation(at).with_scale(Vec3::new(1., 0.46 + 0.13 * beat, 1.));
        sheet.add(v, p, 0, face, pose);
        let stamp = Transform::from_translation(at + Vec3::Y * (0.15 + 0.048 * beat))
            .with_scale(Vec3::splat(0.9 + beat * 0.085));
        sheet.add(v, p, 0, mark, stamp);
        glow.lamp(
            ground.xz(),
            Vec2::splat(0.36),
            light * (0.75 + beat * 0.11),
            1.13,
        );
    }
}

pub(super) fn draw(
    view: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut press: Local<Press>,
) {
    let mut sheet = Sheet::default();
    let visible = view.phase != Phase::Menu && theme.style.custom_pieces();
    press
        .flight
        .retain(|&(r, id), _| visible && r == view.round && view.bombs.iter().any(|b| b.id == id));
    if view.phase != Phase::Menu {
        floor(&view, &mut sheet);
    }
    if visible {
        items(&view, &mut sheet, &mut glow);
        for b in &view.bombs {
            let track = press.flight.entry((view.round, b.id)).or_default();
            charge(&view, b, track, &mut sheet, &mut glow);
        }
        fire(&view, &mut sheet, &mut glow);
    }
    press
        .stamps
        .sync(&mut props, &sheet.keys, |props, (_, _, _, name)| {
            props.thing(name, 0, Look::LIGHT, Transform::default())
        });
    for (key, pose) in sheet.keys.into_iter().zip(sheet.poses) {
        props.put(*press.stamps.get(key), pose);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::Dir;
    #[test]
    fn a_burning_box_cannot_move_the_sign_into_the_next_row() {
        let (s, c) = PITCH.to_radians().sin_cos();
        let screen_up = Vec3::new(0., c, -s);
        let offset = lift_sign(0.74) - lift_sign(0.051);
        assert!(offset.dot(screen_up).abs() < 0.0001);
    }
    #[test]
    fn lethal_stamps_stay_visible_under_later_quick_fire() {
        let flame = |quick, left| FlameView {
            bomb: 1,
            owner: 0,
            quick,
            at: [3, 4],
            dir: Dir::Down,
            reach: 2,
            tip: true,
            age: 0.01,
            left,
        };
        let hazards = [flame(false, 0.03), flame(true, 0.30)];
        assert!(!strongest(&hazards, [3, 4]).unwrap().quick);
        assert!(strongest(&hazards, [2, 4]).is_none());
        assert!(strongest(&hazards[1..], [3, 4]).unwrap().quick);
    }
}
