//! The active seam snaps to the game state. The openwork panel follows
//! the preview arc only after the last flame has expired.
use crate::{
    scene::{Look, PITCH, Props, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::{Flight, Pose, Snapshot, heading},
};
use bevy::prelude::*;
use bomber_core::Dir;
use std::f32::consts::FRAC_PI_2;

#[derive(Default)]
pub(super) struct Stage {
    objects: Roster<(u64, usize, &'static str), Entity>,
    stops: Vec<(Dir, f32, u32)>,
    round: u64,
}

fn along(v: Vec3) -> Quat {
    Quat::from_rotation_y((-v.z).atan2(v.x))
}

fn tangent(from: Vec3, to: Vec3, u: f32) -> Vec3 {
    let (s, c) = (u * FRAC_PI_2).sin_cos();
    from * c + to * s
}

// Cut away the lattice while crossing it. Distance to the finite panel
// keeps the neighboring lane and both adjacent cell centers unaffected.
fn clearance(offset: Vec2, arm: Vec2) -> f32 {
    let distance = (offset - arm * offset.dot(arm).clamp(0., 1.)).length();
    let t = ((distance - 0.05) / 0.4).clamp(0., 1.);
    0.22 + 0.78 * t * t * (3. - 2. * t)
}

pub(super) fn draw(
    v: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut stage: Local<Stage>,
) {
    let mut pieces = Vec::new();
    let screens = &v.features.screens;
    if stage.round != v.round || stage.stops.len() != screens.len() {
        stage.round = v.round;
        stage.stops = screens.iter().map(|s| (s.dir, -2., 0)).collect();
    }
    if v.phase != Phase::Menu && !screens.is_empty() {
        for (i, s) in screens.iter().enumerate() {
            let seam = -heading(s.other());
            let next = -heading(s.dir);
            let pin = v.tile(s.at, 0.016) - (seam + next) * 0.5;
            let stop = &mut stage.stops[i];
            if s.dir != stop.0 {
                *stop = (s.dir, v.now, 0);
            }
            // If another charge has found the new edge, show it at rest.
            if s.left > 0 {
                stop.1 = -2.;
                stop.2 = stop.2.max(s.left);
            }
            let u = ((v.now - stop.1) / 0.20).clamp(0., 1.);
            let wing = tangent(next, seam, u * u * (3. - 2. * u));
            let height = v
                .actors
                .iter()
                .filter(|a| a.pose != Pose::Dead)
                .map(|a| a.at)
                .chain(
                    v.bombs
                        .iter()
                        .filter(|b| matches!(b.flight, Flight::Slide { .. }))
                        .map(|b| b.at),
                )
                .map(|at| clearance((v.ground(at, 0.) - pin).xz(), wing.xz()))
                .fold(1., f32::min);
            let mut put = |name, at, dir, size| {
                pieces.push((
                    (v.round, i, name),
                    Transform::from_translation(at)
                        .with_rotation(along(dir))
                        .with_scale(size),
                ));
            };
            put("shadow_theatre_rail", pin, seam, Vec3::ONE);
            put("shadow_theatre_pin", pin, Vec3::X, Vec3::ONE);
            put(
                "shadow_theatre_shutter",
                pin,
                wing,
                Vec3::new(1., height, 1.),
            );
            if s.left > 0 || u < 1. {
                let (from, to) = if s.left > 0 {
                    (seam, next)
                } else {
                    (next, seam)
                };
                let path = if (along(from) * Vec3::Z).dot(to) > 0. {
                    "shadow_theatre_arc0"
                } else {
                    "shadow_theatre_arc1"
                };
                // The triggering flame may occupy the entire inside corner.
                // Draw along the line of sight to preserve the ground footprint.
                let lift = if v.flames.iter().any(|f| f.at == s.at) {
                    1.02
                } else {
                    0.
                };
                let plane = Vec3::new(0., lift, lift / PITCH.to_radians().tan());
                put(path, pin + plane, from, Vec3::ONE);
                let step = 1. - s.left as f32 / (stop.2 + 1) as f32;
                let point = pin + tangent(from, to, step) * 0.81 + Vec3::Y * 0.12;
                put(
                    "shadow_theatre_glint",
                    point + plane,
                    from,
                    Vec3::splat(0.9 + 0.15 * (v.now * 23.).sin()),
                );
                glow.lamp(
                    point.xz(),
                    Vec2::splat(0.14),
                    Vec3::new(0.04, 0.49, 0.87),
                    0.53,
                );
            }
        }
    }
    if v.phase != Phase::Menu && theme.id == "shadow_theatre" && !screens.is_empty() {
        // Four backlit scenes in the wings, beyond the playing surface.
        let [w, h] = v.size;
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
            let at = v.tile(p, 0.05) + Vec3::Z * z;
            pieces.push(((v.round, i, name), Transform::from_translation(at)));
        }
    }
    let keys: Vec<_> = pieces.iter().map(|p| p.0).collect();
    stage
        .objects
        .sync(&mut props, &keys, |props, (_, _, name)| {
            props.thing(name, 0, Look::LIGHT, Transform::default())
        });
    for (key, place) in pieces {
        props.put(*stage.objects.get(key), place);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_crossings_lower_the_lattice() {
        for arm in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let middle = arm * 0.5;
            assert_eq!(clearance(middle, arm), 0.22);
            assert_eq!(clearance(-middle, arm), 1.);
            assert_eq!(clearance(arm + middle, arm), 1.);
            for side in [-1., 1.] {
                assert_eq!(clearance(middle + arm.perp() * 0.5 * side, arm), 1.);
                assert!((0.22..1.).contains(&clearance(middle + arm.perp() * 0.2 * side, arm)));
            }
        }
    }
    #[test]
    fn the_tip_stays_on_a_quarter_circle_in_every_quadrant() {
        for d in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            for hand in [-1., 1.] {
                let to = along(d) * Vec3::Z * hand;
                for i in 0..=12 {
                    let arm = tangent(d, to, i as f32 / 12.);
                    assert!((arm.length() - 1.).abs() < 1e-5);
                    assert!((along(arm) * Vec3::X - arm).length() < 1e-5);
                    assert!(arm.dot(d) > -1e-5 && arm.dot(to) > -1e-5);
                }
                assert!((tangent(d, to, 1.) - to).length() < 1e-5);
            }
        }
    }
}
