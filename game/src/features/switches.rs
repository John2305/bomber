//! The marked bricks and movable pillars replace their ordinary terrain
//! models. Their collision and timing always come from the current snapshot.
use crate::{
    effects::Cloud,
    scene::{Look, PITCH, Props, Roster},
    session::Phase,
    shade::Glow,
    theme::Style,
    view::{Happening, Snapshot, heading},
};
use bevy::prelude::*;
use bomber_core::{Dir, EventKind, Features, Point, Tile};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(crate) fn replaces(f: &Features, p: Point, tile: Tile) -> bool {
    match tile {
        Tile::Box | Tile::Burning => f.cheese.contains(&p) || f.face(p).is_some(),
        Tile::Pillar => f.spikes.iter().any(|s| s.at == p),
        _ => false,
    }
}

// Local +Z points at the source that can open the shutter.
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
    burning: Vec<(Point, &'static str, i32)>,
    slides: Vec<(Point, Dir, f32)>,
    gust: Option<(Dir, f32)>,
}

fn bricks(v: &Snapshot, stage: &mut Stage, props: &Props, cloud: &mut Cloud, pieces: &mut Pieces) {
    stage.burning.retain(|&(p, name, turn)| {
        if v.burning.iter().any(|b| b.0 == p) {
            return true;
        }
        if v.tiles.contains(&(p, Tile::Floor)) {
            cloud.shatter(&props.kit, name, turn, v.tile(p, 0.));
        }
        false
    });
    let cheese = v.features.cheese.iter().map(|&p| (p, "switch_cheese", 0));
    let shutters = v
        .features
        .shutters
        .iter()
        .map(|s| (s.at, "switch_shutter", turns(s.dir)));
    for (p, name, turn) in cheese.chain(shutters) {
        let mut place = Transform::from_translation(v.tile(p, 0.))
            .with_rotation(Quat::from_rotation_y(turn as f32 * FRAC_PI_2));
        if let Some(&(_, left)) = v.burning.iter().find(|b| b.0 == p) {
            if !stage.burning.iter().any(|b| b.0 == p) {
                stage.burning.push((p, name, turn));
            }
            // Use the same clip as an ordinary crate, keeping the arrow
            // in its authored orientation throughout the last shake.
            let pose = props.kit.clip("burn").sample(18. - left * 60.);
            if let Some(part) = pose.part(props.kit.library.model(name), 0) {
                place = place.mul_transform(part);
            }
        } else if !v.tiles.contains(&(p, Tile::Box)) {
            continue;
        }
        pieces.push(((v.round, p, name, 0), place));
    }
}

fn spikes(v: &Snapshot, stage: &mut Stage, pieces: &mut Pieces, glow: &mut Glow) {
    const SLIDE: f32 = 0.13;
    stage.slides.retain(|&(_, _, born)| v.now - born < SLIDE);
    for s in &v.features.spikes {
        if !v.tiles.contains(&(s.at, Tile::Pillar)) {
            continue;
        }
        let mut at = v.tile(s.at, 0.);
        if let Some(&(_, dir, born)) = stage.slides.iter().rev().find(|t| t.0 == s.at) {
            let u = ((v.now - born) / SLIDE).clamp(0., 1.);
            at -= heading(dir) * (0.94 * (1. - u).powi(2));
            at.y += 0.045 * (u * PI).sin();
        } else if let Some(push) = s.push {
            let t = (push.ticks as f32 / s.hold.max(1) as f32).min(1.);
            let dir = heading(push.dir);
            at += dir * (0.06 * t);
            let front = at + dir * (0.22 + t * 0.21) + Vec3::new(0., 0.91, 0.3);
            let arrow = Transform::from_translation(front)
                .with_rotation(facing(push.dir))
                .with_scale(Vec3::splat(0.32 + 0.36 * t));
            pieces.push(((v.round, s.at, "switch_alert", 1), arrow));
            glow.lamp(
                front.xz(),
                Vec2::splat(0.14),
                Vec3::new(1.25, 0.52, 0.09) * t,
                0.58,
            );
        }
        pieces.push((
            (v.round, s.at, "switch_spike", 0),
            Transform::from_translation(at),
        ));
    }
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
    mut cloud: ResMut<Cloud>,
    mut stage: Local<Stage>,
) {
    let round = (v.phase != Phase::Menu).then_some(v.round);
    if round != stage.round {
        stage.round = round;
        stage.burning.clear();
        stage.slides.clear();
        stage.gust = None;
    }
    for message in events.read() {
        let event = &message.event;
        if Some(message.round) != round || event.kind != EventKind::Feature {
            continue;
        }
        match (event.feature.as_deref(), event.dir, event.land) {
            (Some("spike"), Some(dir), Some(to)) => {
                stage.slides.push((to, dir, v.now));
                cloud.dust(v.tile([event.x, event.y], 0.04), 3, 0.55);
            }
            (Some("spike_hit"), Some(dir), Some(to)) => {
                let at = v.tile(to, 0.34) - heading(dir) * 0.42;
                cloud.sparks("cue_hall_glint", at, 5, 1.9, 2.6);
            }
            (Some("breeze"), Some(dir), _) => stage.gust = Some((dir, v.now)),
            _ => {}
        }
    }
    let mut pieces = Vec::new();
    if round.is_some() {
        bricks(&v, &mut stage, &props, &mut cloud, &mut pieces);
        spikes(&v, &mut stage, &mut pieces, &mut glow);
        let visible = visible_gust(stage.gust, v.now);
        dials(&v, visible.map(|g| g.0), &mut pieces, &mut glow);
        if let Some((dir, age)) = visible {
            gust(&v, dir, age, &mut pieces);
        }
    }
    let keys: Vec<_> = pieces.iter().map(|piece| piece.0).collect();
    let solid = |name: &str| matches!(name, "switch_cheese" | "switch_shutter" | "switch_spike");
    stage
        .objects
        .sync(&mut props, &keys, |props, (_, _, name, _)| {
            let look = if solid(name) { Look::LIVE } else { Look::LIGHT };
            props.thing(name, 0, look, Transform::default())
        });
    for (key, place) in pieces {
        if solid(key.2) {
            if props.kit.style == Style::Smooth {
                glow.blob(place.translation.xz(), 0.43, 0.72);
            }
            glow.solid(
                v.tile(key.1, 0.).xz(),
                if key.2 == "switch_spike" { 0.62 } else { 0.8 },
            );
        }
        props.put(*stage.objects.get(key), place);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::{DIRS, Shutter};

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
    fn arrow_faces_the_incoming_fire() {
        let p = [2, 3];
        for dir in DIRS {
            let f = Features {
                shutters: vec![Shutter { at: p, dir }],
                ..Default::default()
            };
            assert!((facing(dir) * Vec3::Z - heading(dir)).length() < 1e-5);
            assert!(f.opens(p, dir.opposite()));
            assert!(replaces(&f, p, Tile::Box));
            assert!(replaces(&f, p, Tile::Burning));
            assert!(!replaces(&f, p, Tile::Pillar));
            assert!(!replaces(&f, p, Tile::Floor));
            assert!(!replaces(&f, [3, 2], Tile::Box));
        }
    }
}
