//! Wind dials, warnings and moving gusts.
use crate::{
    scene::{Look, PITCH, Props, Roster},
    session::Phase,
    shade::Glow,
    view::{Happening, Snapshot, heading},
};
use bevy::prelude::*;
use bomber_core::{Dir, EventKind, Point, Tile};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

fn turns(dir: Dir) -> i32 {
    match dir {
        Dir::Right => 1,
        Dir::Up => 2,
        Dir::Left => 3,
        Dir::Down | Dir::Stay => 0,
    }
}

fn facing(dir: Dir) -> Quat {
    Quat::from_rotation_y(turns(dir) as f32 * FRAC_PI_2)
}

type Key = (u64, Point, &'static str, i32);
type Pieces = Vec<(Key, Transform)>;

#[derive(Default)]
pub(super) struct Stage {
    round: Option<u64>,
    objects: Roster<Key, Entity>,
    gust: Option<(Dir, f32)>,
}

const STREAK: f32 = 0.32;
const STAGGER: f32 = 0.025;

// The rules already advertise the next gust. Keep the vanes with the moving
// streaks until the last of the three staggered rows has cleared.
fn visible_gust(event: Option<(Dir, f32)>, now: f32) -> Option<(Dir, f32)> {
    let (dir, born) = event?;
    let age = now - born;
    (0.0..STREAK + 2. * STAGGER)
        .contains(&age)
        .then_some((dir, age))
}

fn dials(v: &Snapshot, gust: Option<Dir>, pieces: &mut Pieces, glow: &mut Glow) {
    let (Some(breeze), Some(mut wind)) = (v.features.breeze, v.features.wind()) else {
        return;
    };
    if let Some(dir) = gust {
        wind.dir = dir;
    }
    let warn = wind.left <= breeze.warning;
    let sweep = 1. - wind.left as f32 / breeze.warning.max(1) as f32;
    let pulse = if warn { (sweep * TAU).sin().abs() } else { 0. };
    let remaining = 8. * wind.left as f32 / breeze.period.max(1) as f32;
    let turn = facing(wind.dir);
    for p in breeze.anchors {
        if !v.tiles.contains(&(p, Tile::Floor)) {
            continue;
        }
        let at = v.tile(p, 0.012);
        pieces.push((
            (v.round, p, "switch_rose", 0),
            Transform::from_translation(at).with_scale(Vec3::new(1., 0.34, 1.)),
        ));
        let arrow = if warn { "switch_alert" } else { "switch_vane" };
        let scale = 0.95 + 0.23 * pulse;
        pieces.push((
            (v.round, p, arrow, 0),
            Transform::from_translation(at + Vec3::Y * 0.036)
                .with_rotation(turn)
                .with_scale(Vec3::new(scale, 0.3, scale)),
        ));
        // One lamp drains per second on the eight-second board.
        for i in 0..8 {
            let fraction = (remaining - i as f32).clamp(0., 1.);
            if fraction == 0. {
                break;
            }
            let (x, z) = (i as f32 * TAU / 8.).sin_cos();
            pieces.push((
                (v.round, p, "cue_hall_glint", i),
                Transform::from_translation(at + Vec3::new(x * 0.386, 0.05, -z * 0.386))
                    .with_scale(Vec3::splat(0.43 * fraction.sqrt())),
            ));
        }
        let light = if warn {
            Vec3::new(1.45, 0.54, 0.05) * (0.46 + pulse)
        } else {
            Vec3::new(0.03, 0.19, 0.25)
        };
        glow.lamp(at.xz(), Vec2::splat(0.31), light, 0.9);
    }
    // The upwind rail stays visible if a player or a bomb covers a dial.
    if warn {
        let a = wind.dir.axis();
        for i in 0..3 {
            let mut p = [0; 2];
            p[a] = if wind.dir.sign() > 0 { -1 } else { v.size[a] };
            p[1 - a] = (2 * i + 1) * v.size[1 - a] / 6;
            let at = v.tile(p, 0.85) + Vec3::Z * 0.29 + heading(wind.dir) * (pulse * 0.15);
            pieces.push((
                (v.round, p, "switch_alert", 2),
                Transform::from_translation(at)
                    .with_rotation(turn)
                    .with_scale(Vec3::splat(0.85 + 0.2 * pulse)),
            ));
        }
    }
}

fn gust(v: &Snapshot, dir: Dir, age: f32, pieces: &mut Pieces) {
    let a = dir.axis();
    for lane in 0..v.size[1 - a] {
        let t = (age - (lane % 3) as f32 * STAGGER) / STREAK;
        if !(0.0..1.).contains(&t) {
            continue;
        }
        let mut p = [0; 2];
        p[a] = 1 + (lane * 5 + 3) % (v.size[a] - 2).max(1);
        p[1 - a] = lane;
        let at =
            v.tile(p, 1.) + Vec3::Z / PITCH.to_radians().tan() + heading(dir) * (2.4 * t - 1.2);
        let size = (PI * t).sin().max(0.01);
        pieces.push((
            (v.round, p, "switch_wisp", 0),
            Transform::from_translation(at)
                .with_rotation(facing(dir))
                .with_scale(Vec3::new(0.72, 0.42, 1.35) * size),
        ));
    }
}

pub(super) fn draw(
    v: Res<Snapshot>,
    mut props: Props,
    mut events: MessageReader<Happening>,
    mut glow: ResMut<Glow>,
    mut stage: Local<Stage>,
) {
    let round = (v.phase != Phase::Menu).then_some(v.round);
    if round != stage.round {
        stage.round = round;
        stage.gust = None;
    }
    for message in events.read() {
        let event = &message.event;
        if Some(message.round) != round || event.kind != EventKind::Feature {
            continue;
        }
        if let (Some("breeze"), Some(dir)) = (event.feature.as_deref(), event.dir) {
            stage.gust = Some((dir, v.now));
        }
    }
    let mut pieces = Vec::new();
    if round.is_some() {
        let visible = visible_gust(stage.gust, v.now);
        dials(&v, visible.map(|g| g.0), &mut pieces, &mut glow);
        if let Some((dir, age)) = visible {
            gust(&v, dir, age, &mut pieces);
        }
    }
    let keys: Vec<_> = pieces.iter().map(|piece| piece.0).collect();
    stage
        .objects
        .sync(&mut props, &keys, |props, (_, _, name, _)| {
            props.thing(name, 0, Look::LIGHT, Transform::default())
        });
    for (key, place) in pieces {
        props.put(*stage.objects.get(key), place);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::DIRS;

    #[test]
    fn vanes_hold_the_event_direction_through_the_last_streak() {
        for dir in DIRS {
            let event = Some((dir, 8.));
            assert_eq!(visible_gust(event, 7.9), None);
            for frame in 0..=22 {
                let now = 8. + frame as f32 / 60.;
                assert_eq!(visible_gust(event, now).map(|g| g.0), Some(dir));
            }
            assert_eq!(visible_gust(event, 8. + 23. / 60.), None);
        }
    }

    #[test]
    fn arrows_point_downwind() {
        for dir in DIRS {
            assert!((facing(dir) * Vec3::Z - heading(dir)).length() < 1e-5);
        }
    }
}
