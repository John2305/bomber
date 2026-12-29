//! Bombs. They swell faster and glow brighter toward the end, roll when
//! kicked and turn over in the air.
use crate::{
    effects::Cloud,
    scene::{Look, Props, Rig, Rooted, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::{BombView, Flight, Happening, Snapshot, heading},
    voxel::TILE,
};
use bevy::prelude::*;
use bomber_core::EventKind;
use std::{collections::HashMap, f32::consts::TAU};

/// How high a throw goes, well above the pillars.
const PEAK: f32 = 1.58;
/// A rebound begins at its contact point. The first throw starts at the hands.
fn altitude(progress: f32, rebound: bool) -> f32 {
    let (launch, apex) = if rebound { (0., 1.09) } else { (1.24, PEAK) };
    (1. - progress) * (launch + 4. * progress * apex)
}
fn rolling(spin: Quat, delta: Vec2, radius: f32) -> Quat {
    let tangent = Vec3::new(delta.x, 0., delta.y);
    (Quat::from_scaled_axis(Vec3::Y.cross(tangent) / radius) * spin).normalize()
}

pub struct Charge {
    rig: Rig,
    spark: Rig,
    /// Where the spark sits, from the foot of the bomb.
    tip: Vec3,
}
impl Rooted for Charge {
    fn root(&self) -> Entity {
        self.rig.root
    }
}
/// What has to be remembered from picture to picture.
#[derive(Default)]
pub struct Track {
    at: Vec2,
    spin: Quat,
    clock: f32,
    launch: Option<[i32; 2]>,
    sliding: bool,
    /// Clock of the last touchdown or stop.
    bumped: f32,
    trail: f32,
}

/// First, second and last part of the fuse, and the beats of its swelling.
pub(crate) fn stage(b: &BombView) -> (usize, f32) {
    let third = b.total * 20.;
    let gone = (b.total - b.left) * 60.;
    let beats =
        gone.min(third) + (gone - third).clamp(0., third) * 1.6 + (gone - 2. * third).max(0.) * 3.;
    ((gone / third.max(1.)).clamp(0., 2.) as usize, beats)
}
fn name(quick: bool, stage: usize) -> &'static str {
    match (quick, stage) {
        (true, 0) => "pod_1",
        (true, _) => "pod_2",
        (_, 0) => "bomb_1",
        (_, 1) => "bomb_2",
        _ => "bomb_3",
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    view: Res<Snapshot>,
    theme: Res<Theme>,
    mut happenings: MessageReader<Happening>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut cloud: ResMut<Cloud>,
    mut roster: Local<Roster<(u64, u64, &'static str, bool), Charge>>,
    mut marks: Local<Roster<(u64, u64), Entity>>,
    mut heights: Local<Roster<(u64, u64, u8), Entity>>,
    mut tracks: Local<HashMap<(u64, u64), Track>>,
) {
    let shown = if view.phase == Phase::Menu || theme.style.custom_pieces() {
        &[]
    } else {
        &view.bombs[..]
    };
    tracks.retain(|k, _| k.0 == view.round && shown.iter().any(|b| b.id == k.1));
    for Happening { round, event: e } in happenings.read() {
        if let Some(id) = e.id
            && matches!(
                e.kind,
                EventKind::Land | EventKind::Stop | EventKind::Bounce
            )
            && let Some(t) = tracks.get_mut(&(*round, id))
        {
            t.bumped = view.clock;
        }
    }
    let key = |b: &BombView| {
        let s = stage(b).0;
        let s = if b.triggered { 2 } else { s };
        // A quick one changes half-way.
        let s = if b.quick {
            usize::from(b.left < b.total / 2.)
        } else {
            s
        };
        (
            view.round,
            b.id,
            name(b.quick, s),
            matches!(b.flight, Flight::Air { .. }),
        )
    };
    let keys: Vec<_> = shown.iter().map(key).collect();
    roster.sync(&mut props, &keys, |props, (.., name, airborne)| {
        // A flying charge has one contact shadow under its path. A second
        // directional shadow could suggest another landing cell.
        let rig = props.rig(
            name,
            if airborne { Look::LIGHT } else { Look::LIVE },
            Transform::default(),
        );
        let spark = props.rig("spark", Look::LIGHT, Transform::default());
        props.commands.entity(rig.root).add_child(spark.root);
        let tip = (rig.model.rest(1) + rig.model.tip(1)) / TILE + Vec3::Y * 0.03;
        Charge { rig, spark, tip }
    });
    let flying: Vec<_> = shown
        .iter()
        .filter(|b| matches!(b.flight, Flight::Air { .. }))
        .map(|b| (view.round, b.id))
        .collect();
    marks.sync(&mut props, &flying, |props, _| {
        props.thing("landing", 0, Look::LIGHT, Transform::default())
    });
    let dots: Vec<_> = flying
        .iter()
        .flat_map(|&(r, id)| (0u8..3).map(move |i| (r, id, i)))
        .collect();
    heights.sync(&mut props, &dots, |props, _| {
        props.thing("mote_cream", 0, Look::LIGHT, Transform::default())
    });
    for b in shown {
        let track = tracks.entry((view.round, b.id)).or_insert_with(|| Track {
            at: b.at,
            clock: view.clock,
            spin: Quat::IDENTITY,
            // Counts as set down when it first shows up.
            bumped: view.clock,
            ..default()
        });
        let step = b.at - track.at;
        let moved = step.length();
        let dt = (view.clock - track.clock).clamp(0., 0.25);
        track.at = b.at;
        track.clock = view.clock;
        let (_, beats) = stage(b);
        let since = (view.clock - track.bumped) * 60.;
        let mut pose = if since < 12. && !matches!(b.flight, Flight::Air { .. }) {
            props.kit.clip("drop").sample(since)
        } else {
            props.kit.clip("swell").sample(beats)
        };
        // The very end trembles.
        let end = (1. - b.left / 0.35).clamp(0., 1.);
        if end > 0. {
            let size = 1. + 0.1 * end;
            pose.stretch(0, Vec3::new(size, size, size));
            let shiver = (view.clock * 95.).sin() * 0.7 * end;
            pose.shift(0, Vec3::X * shiver);
        }
        let mut lift = 0.;
        let mut ground = view.ground(b.at, 0.);
        let roll;
        let charge = roster.get(key(b));
        let radius = charge.rig.model.parts[0].size[1] as f32 / (2. * TILE);
        let middle = Vec3::Y * radius;
        match b.flight {
            Flight::Rest => {
                if track.sliding {
                    track.spin = rolling(track.spin, step, radius);
                }
                track.sliding = false;
                track.spin = track.spin.slerp(Quat::IDENTITY, 1. - (-25. * dt).exp());
                roll = track.spin;
            }
            Flight::Slide { dir } => {
                let way = heading(dir);
                track.sliding = true;
                // A displacement of one radius turns the shell by one radian.
                // Include the final reverse movement when a kick settles.
                track.spin = rolling(track.spin, step, radius);
                roll = track.spin;
                track.trail += moved;
                if track.trail > 0.16 {
                    track.trail = 0.;
                    cloud.trail(view.ground(b.at, 0.06), way);
                }
            }
            Flight::Air {
                dir,
                to,
                progress,
                from,
                ..
            } => {
                let way = heading(dir);
                let rebound = *track.launch.get_or_insert(from) != from;
                lift = altitude(progress, rebound);
                if !rebound {
                    // The charge leaves the raised hand by the cheek. The offset
                    // vanishes at contact, and the shadow follows the same path.
                    let hand = if view.actors[b.owner].role % 2 == 0 {
                        -0.64
                    } else {
                        0.64
                    };
                    ground += (Vec3::Y.cross(way) * hand + way * 0.12)
                        * (1. - progress * (0.45 + 0.55 * progress));
                }
                track.spin = Quat::from_axis_angle(Vec3::Y.cross(way), progress * TAU);
                roll = track.spin;
                let grown = 1. + 0.12 * (progress * std::f32::consts::PI).sin();
                pose.stretch(0, Vec3::splat(grown));
                let e = *marks.get((view.round, b.id));
                let size = 1.2 - 0.3 * progress;
                let beat = 1. + 0.05 * (view.clock * 30.).sin();
                props.put(
                    e,
                    Transform::from_translation(view.tile(to, 0.05)).with_scale(Vec3::new(
                        size * beat,
                        1.,
                        size * beat,
                    )),
                );
                // Three tiny specks between contact and charge give a height
                // reference even on a throw straight towards the camera.
                for i in 0..3u8 {
                    let h = lift * (0.18 + 0.23 * i as f32);
                    let size = (0.5 + 0.29 * i as f32) * ((lift - 0.45) * 1.3).clamp(0.001, 1.);
                    let e = *heights.get((view.round, b.id, i));
                    props.put(
                        e,
                        Transform::from_translation(ground.with_y(h)).with_scale(Vec3::splat(size)),
                    );
                }
                glow.blob(ground.xz(), 0.36 + 0.1 * lift, 0.9 - 0.16 * lift);
            }
        }
        let at = ground.with_y(lift);
        let mut place = Transform::from_translation(at + middle - roll * middle);
        place.rotation = roll;
        props.put(charge.rig.root, place);
        props.pose(&charge.rig, &pose);
        let spark = props.kit.clip("spark").sample(view.clock * 60.);
        props.pose(&charge.spark, &spark);
        let gone = 1. - b.left / b.total;
        // The pale pod has to read as a lit charge on dark floors, even mid-throw.
        let size = if b.quick {
            1.08 + 0.53 * gone
        } else {
            0.6 + 0.6 * gone
        };
        let mut tip = charge.tip;
        // It burns down.
        tip.y += if b.quick { 0.095 } else { 0. } - 0.1 * gone;
        tip = pose.root().transform_point(tip);
        props.put(
            charge.spark.root,
            Transform::from_translation(tip).with_scale(Vec3::splat(size)),
        );
        if chance_of_grain(moved, gone) {
            let kind = if b.quick { "spore" } else { "ember" };
            cloud.sparks(
                kind,
                place.transform_point(tip) + Vec3::Y * 0.05,
                1,
                0.7,
                2.,
            );
        }
        let beat = 0.6 + 0.4 * (beats / 30. * TAU).sin();
        let light = if b.quick {
            Vec3::new(0.25, 0.42, 0.16) * (0.3 + 0.7 * gone)
        } else {
            Vec3::new(0.9, 0.36, 0.12) * (0.18 + 0.9 * gone * gone * beat)
        };
        glow.lamp(ground.xz(), Vec2::splat(0.1), light, 1.3);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn travel_turns_the_shell_and_backtracking_undoes_the_turn() {
        for radius in [7.5 / TILE, 8. / TILE, 9. / TILE, 10. / TILE] {
            let q = rolling(Quat::IDENTITY, Vec2::X * radius * TAU / 4., radius);
            assert!((q * Vec3::Y - Vec3::X).length() < 1e-5);
            let home = rolling(q, -Vec2::X * radius * TAU / 4., radius);
            assert!(home.angle_between(Quat::IDENTITY) < 1e-4);
        }
    }
    #[test]
    fn only_the_first_arc_leaves_the_hands() {
        assert!(altitude(0., false) > 1.);
        assert_eq!(altitude(1., false), altitude(0., true));
        assert_eq!(altitude(1., true), 0.);
        assert!(altitude(0.5, false) > altitude(0.5, true));
    }
}

fn chance_of_grain(_moved: f32, gone: f32) -> bool {
    crate::effects::chance() < 0.02 + 0.08 * gone * gone
}
