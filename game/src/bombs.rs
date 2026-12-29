//! Bombs. They swell faster and glow brighter toward the end, roll when
//! kicked and turn over in the air.
use crate::{
    effects::Cloud,
    scene::{Look, Props, Rig, Rooted, Roster},
    session::Phase,
    shade::Glow,
    view::{BombView, Flight, Happening, Snapshot, heading},
    voxel::TILE,
};
use bevy::prelude::*;
use bomber_core::EventKind;
use std::{collections::HashMap, f32::consts::TAU};

/// How high a throw goes, well above the pillars.
const PEAK: f32 = 1.55;
/// Cells for one turn of a rolling bomb.
const ROUND: f32 = 2.05;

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
    /// Whole turns rolled so far, and around which axis.
    rolled: f32,
    axis: Vec3,
    /// Clock of the last touchdown or stop.
    bumped: f32,
    trail: f32,
}

/// First, second and last part of the fuse, and the beats of its swelling.
fn stage(b: &BombView) -> (usize, f32) {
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
    mut happenings: MessageReader<Happening>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut cloud: ResMut<Cloud>,
    mut roster: Local<Roster<(u64, u64, &'static str), Charge>>,
    mut marks: Local<Roster<(u64, u64), Entity>>,
    mut tracks: Local<HashMap<(u64, u64), Track>>,
) {
    let shown = if view.phase == Phase::Menu {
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
        (view.round, b.id, name(b.quick, s))
    };
    let keys: Vec<_> = shown.iter().map(key).collect();
    roster.sync(&mut props, &keys, |props, (.., name)| {
        let rig = props.rig(name, Look::LIVE, Transform::default());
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
    for b in shown {
        let track = tracks.entry((view.round, b.id)).or_insert_with(|| Track {
            at: b.at,
            // Counts as set down when it first shows up.
            bumped: view.clock,
            ..default()
        });
        let moved = b.at.distance(track.at);
        track.at = b.at;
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
        let roll;
        let middle = Vec3::Y * 7.5 / TILE;
        match b.flight {
            Flight::Rest => {
                // Come to rest the right way up.
                let rest = track.rolled.fract();
                let back = if rest > 0.5 { rest - 1. } else { rest };
                track.rolled = back * (1. - (since / 7.).clamp(0., 1.));
                roll = Quat::from_axis_angle(track.axis.normalize_or(Vec3::X), track.rolled * TAU);
            }
            Flight::Slide { dir } => {
                let way = heading(dir);
                track.axis = Vec3::Y.cross(way);
                track.rolled += moved / ROUND * 1.15;
                roll = Quat::from_axis_angle(track.axis, track.rolled * TAU);
                // A small hop with every turn keeps it from looking like a disc.
                lift = 0.035 * (track.rolled * 2. * TAU).sin().abs();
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
                seconds,
                ..
            } => {
                let way = heading(dir);
                let peak = if seconds > 0.35 { PEAK } else { PEAK * 0.7 };
                // It leaves the raised hands and comes down to the ground.
                let start = (1. - progress) * (1. - progress);
                lift = b.height(peak * 0.8) + 0.95 * start;
                track.axis = Vec3::Y.cross(way);
                track.rolled = progress;
                roll = Quat::from_axis_angle(track.axis, progress * TAU);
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
                glow.blob(
                    view.ground(b.at, 0.).xz(),
                    0.36 + 0.1 * lift,
                    0.85 - 0.2 * lift,
                );
            }
        }
        let charge = roster.get(key(b));
        let at = view.ground(b.at, lift);
        let mut place = Transform::from_translation(at + middle - roll * middle);
        place.rotation = roll;
        props.put(charge.rig.root, place);
        props.pose(&charge.rig, &pose);
        let spark = props.kit.clip("spark").sample(view.clock * 60.);
        props.pose(&charge.spark, &spark);
        let gone = 1. - b.left / b.total;
        let size = if b.quick { 0.6 } else { 0.6 + 0.6 * gone };
        let mut tip = charge.tip;
        // It burns down.
        tip.y -= 0.1 * gone;
        props.put(
            charge.spark.root,
            Transform::from_translation(tip).with_scale(Vec3::splat(size)),
        );
        if chance_of_grain(moved, gone) {
            let kind = if b.quick { "spore" } else { "ember" };
            cloud.sparks(kind, at + Vec3::Y * (charge.tip.y + 0.05), 1, 0.7, 2.);
        }
        let beat = 0.6 + 0.4 * (beats / 30. * TAU).sin();
        let light = if b.quick {
            Vec3::new(0.25, 0.42, 0.16) * (0.3 + 0.7 * gone)
        } else {
            Vec3::new(0.9, 0.36, 0.12) * (0.18 + 0.9 * gone * gone * beat)
        };
        glow.lamp(view.ground(b.at, 0.).xz(), Vec2::splat(0.1), light, 1.3);
    }
}
fn chance_of_grain(_moved: f32, gone: f32) -> bool {
    crate::effects::chance() < 0.02 + 0.08 * gone * gone
}
