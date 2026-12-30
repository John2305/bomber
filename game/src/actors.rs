//! The two characters. Clips are chosen from what the rules report and laid
//! over each other as described in `assets/voxel/README.md`.
use crate::{
    clip::{Clip, Clips, Pose},
    effects::Cloud,
    scene::{Kit, Look, Props, Rig, Roster},
    session::{LEAD, Phase, Session},
    shade::Glow,
    view::{ActorView, Happening, Snapshot},
    voxel::{Model, TILE, assets},
};
use bevy::prelude::*;
use bomber_core::{Deed, Dir, EventKind, Stance};
use std::collections::HashMap;

mod details;

/// Models by role. Further roles start over.
pub const CAST: [&str; 2] = ["tide", "star"];
/// Degrees that both lean away from the camera, so that faces can be seen.
pub const LEAN: f32 = 14.;
/// Follow the body a moment later when it turns.
const SOFT: [&str; 6] = ["hair", "skirt", "bow", "cape", "tail_l", "tail_r"];

#[derive(Resource)]
pub struct Moves(pub Vec<Clips>);
impl Moves {
    pub fn load(kit: &Kit) -> Result<Self, String> {
        let root = assets();
        CAST.iter()
            .map(|who| {
                let model = kit.library.model(who);
                let names: Vec<_> = model.parts.iter().map(|p| p.name.as_str()).collect();
                Clips::load(&root, &format!("{who}.txt"), &names)
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

pub fn degrees(d: Dir) -> f32 {
    match d {
        Dir::Down | Dir::Stay => 0.,
        Dir::Right => 90.,
        Dir::Up => 180.,
        Dir::Left => -90.,
    }
}
/// The shorter way around.
fn wrap(a: f32) -> f32 {
    (a + 180.).rem_euclid(360.) - 180.
}

/// Turns poses from different clips into one steady movement.
#[derive(Default)]
pub struct Mime {
    playing: (&'static str, &'static str),
    /// Pose when the clip changed, and ticks since.
    old: Option<Pose>,
    shown: Option<Pose>,
    since: f32,
    /// Direction of the body: goal, start of the turn, ticks since, now.
    goal: f32,
    from: f32,
    turned: f32,
    pub turn: f32,
    follow: f32,
    fresh: bool,
}
impl Mime {
    pub fn facing(turn: f32) -> Self {
        Self {
            goal: turn,
            from: turn,
            turned: 99.,
            turn,
            follow: turn,
            fresh: true,
            since: 99.,
            ..default()
        }
    }
    /// `clip` and what lies over it, with the ticks to show of each.
    pub fn play(
        &mut self,
        model: &Model,
        clips: &Clips,
        base: (&'static str, f32),
        over: Option<(&'static str, f32)>,
        goal: f32,
        ticks: f32,
    ) -> Pose {
        let playing = (base.0, over.map_or("", |o| o.0));
        if self.playing != playing {
            // Falling and appearing begin at once.
            let hard = self.fresh || matches!(playing.0, "die" | "spawn");
            self.old = if hard { None } else { self.shown.take() };
            self.since = 0.;
            self.playing = playing;
            self.fresh = false;
        }
        let mut pose = clips.get(base.0).sample(base.1);
        if let Some((name, tick)) = over {
            pose.cover(&clips.get(name).sample(tick));
        }
        let blend = match playing {
            (_, "kick") => 2.,
            ("throw", _) => 2.6,
            _ => 5.,
        };
        if let Some(old) = &self.old
            && self.since < blend
        {
            let t = ((self.since + 1.) / blend).min(1.);
            pose = old.blend(&pose, t * t * (3. - 2. * t), model);
        }
        self.since += ticks;
        self.shown = Some(pose.clone());

        if wrap(goal - self.goal).abs() > 0.1 {
            (self.goal, self.from, self.turned) = (goal, self.turn, 0.);
        }
        self.turned += ticks;
        let u = (self.turned / 6.).min(1.);
        let mut way = wrap(self.goal - self.from);
        if way.abs() > 179. && wrap(self.from + way / 2.).abs() > 90. {
            // Turning round shows the face, not the back.
            way = -way;
        }
        self.turn = self.from + way * u * u * (3. - 2. * u);
        self.follow += wrap(self.turn - self.follow) * (1. - 0.75f32.powf(ticks));
        let limit = if base.0 == "push" { 6. } else { 19. };
        let drag = wrap(self.follow - self.turn).clamp(-limit, limit);
        for (i, p) in model.parts.iter().enumerate() {
            if SOFT.contains(&p.name.as_str()) {
                let follow = if p.name == "bow" { 0.25 } else { 1. };
                pose.turn(i + 1, Vec3::Y * drag * follow)
            }
        }
        pose
    }
}
/// Whoever goes sideways looks a little toward the viewer, or the hair would
/// hide the face. The legs stay in line with the way.
fn glance(model: &Model, pose: &mut Pose, turn: f32) {
    let side = turn.to_radians().sin();
    for (part, by) in [("body", 14.), ("head", 26.)] {
        if let Some(i) = model.parts.iter().position(|p| p.name == part) {
            pose.turn(i + 1, Vec3::Y * -by * side)
        }
    }
}
/// Upright on the ground, facing some way, leaning back from the camera.
pub fn stand(at: Vec3, turn: f32, lean: f32) -> Transform {
    Transform::from_translation(at).with_rotation(
        Quat::from_rotation_x(-lean.to_radians()) * Quat::from_rotation_y(turn.to_radians()),
    )
}

/// A push from outside that fades: up, squash, and away from something.
#[derive(Default)]
pub struct Jolt {
    force: f32,
    way: Vec3,
    age: f32,
    hop: bool,
}
#[derive(Default)]
pub struct Body {
    mime: Mime,
    jolt: Jolt,
    /// Seconds after death, for what follows it.
    fallen: bool,
    caught: Option<f32>,
    details: details::Details,
    anticipate: Vec3,
    press: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    s: Res<Session>,
    view: Res<Snapshot>,
    moves: Res<Moves>,
    mut happenings: MessageReader<Happening>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut cloud: ResMut<Cloud>,
    mut roster: Local<Roster<(u64, usize, usize), Rig>>,
    mut marks: Local<Roster<(u64, usize), Entity>>,
    mut bodies: Local<HashMap<(u64, usize), Body>>,
    mut clock: Local<f32>,
) {
    let shown = if view.phase == Phase::Menu {
        &[]
    } else {
        &view.actors[..]
    };
    let ticks = ((view.clock - *clock) * 60.).clamp(0., 30.);
    *clock = view.clock;
    let key = |a: &ActorView| (view.round, a.seat, a.role);
    let keys: Vec<_> = shown.iter().map(key).collect();
    bodies.retain(|k, _| k.0 == view.round && !shown.is_empty());
    roster.sync(&mut props, &keys, |props, (_, _, role)| {
        props.rig(CAST[role % CAST.len()], Look::LIVE, Transform::default())
    });
    // The exact middle, only for tuning.
    let dots: Vec<_> = shown
        .iter()
        .filter(|_| view.debug)
        .map(|a| (view.round, a.seat))
        .collect();
    marks.sync(&mut props, &dots, |props, _| {
        props.thing("mote_ice", 0, Look::LIGHT, Transform::default())
    });
    for a in shown {
        bodies.entry((view.round, a.seat)).or_insert_with(|| Body {
            mime: Mime::facing(degrees(a.facing)),
            ..default()
        });
    }
    let events: Vec<_> = happenings
        .read()
        .filter(|h| h.round == view.round)
        .map(|h| &h.event)
        .collect();
    for &e in &events {
        if e.kind == EventKind::Feature
            && e.feature.as_deref() == Some("respawn")
            && let Some(seat) = e.seat
            && let Some(body) = bodies.get_mut(&(view.round, seat))
        {
            *body = Body {
                mime: Mime::facing(degrees(view.actors[seat].facing)),
                ..default()
            };
        }
        if e.kind == EventKind::Pickup
            && let Some(seat) = e.seat
            && events.iter().any(|land| {
                land.kind == EventKind::EggLand
                    && land.item == e.item
                    && (land.tick, land.x, land.y) == (e.tick, e.x, e.y)
            })
            && let Some(body) = bodies.get_mut(&(view.round, seat))
        {
            body.caught = Some(view.clock);
        }
    }
    for e in events {
        // What shakes someone, how far it reaches and how strongly.
        let (reach, force, hop) = match e.kind {
            EventKind::Explode if e.quick == Some(true) => (2.2, 0.35, false),
            EventKind::Explode => (3.4, 1., false),
            EventKind::Land => (1.6, 0.6, true),
            EventKind::Stop => (1.1, 0.35, true),
            EventKind::Thorn => (1.3, 0.4, true),
            EventKind::Pickup => (0.6, 0.8, true),
            _ => continue,
        };
        let at = view.ground(view.cells(e.px, e.py), 0.);
        for a in shown {
            let gap = view.ground(a.at, 0.) - at;
            let near = 1. - gap.length() / reach;
            let b = bodies.get_mut(&(view.round, a.seat)).unwrap();
            if e.kind == EventKind::Pickup && b.caught == Some(view.clock) {
                continue;
            }
            if near > 0. && force * near > b.jolt.force * (1. - b.jolt.age / 16.).max(0.) {
                b.jolt = Jolt {
                    force: force * near.sqrt(),
                    way: gap.normalize_or(Vec3::Z),
                    age: 0.,
                    hop,
                };
            }
        }
    }
    for a in shown {
        let clips = &moves.0[a.role % CAST.len()];
        let model = roster.get(key(a)).model.clone();
        let b = bodies.get_mut(&(view.round, a.seat)).unwrap();
        let (base, over) = choose(a, &view, clips);
        // Nobody turns the back on the camera at the end.
        let goal = match a.stance {
            Stance::Win => 0.,
            _ => degrees(a.facing),
        };
        let dazed = matches!(view.phase, Phase::Over | Phase::Break)
            && s.world.result.as_ref().is_some_and(|r| r.winner.is_none())
            && a.stance != Stance::Dead;
        let goal = if view.waiting.is_some() || dazed {
            0.
        } else {
            goal
        };
        let mut pose = b.mime.play(&model, clips, base, over, goal, ticks);
        // A small lean/squeeze responds on the input frame. It cannot move the
        // feet across a wall or create a speculative bomb. Carry it into the
        // confirmed walk or placement, even on a frame with a whole tick.
        let (dir, charge) = a.intent;
        let onset = a.stance_age < 1. / 60. && matches!(a.stance, Stance::Walk | Stance::Push);
        let face = if dir != Dir::Stay {
            dir
        } else if onset {
            a.facing
        } else {
            Dir::Stay
        };
        let ease = 0.52f32.powf(ticks);
        if face != Dir::Stay {
            b.anticipate = crate::view::heading(face)
        } else {
            b.anticipate *= ease;
        }
        if charge || a.deed.is_some_and(|(_, t)| t < 1. / 60.) {
            b.press = 1.
        } else {
            b.press *= ease;
        }
        if b.anticipate.length_squared() > 0.0001 || b.press > 0.001 {
            let force = Quat::from_rotation_y(-b.mime.turn.to_radians()) * b.anticipate;
            if let Some(part) = model.parts.iter().position(|p| p.name == "body") {
                pose.turn(
                    part + 1,
                    Vec3::new(force.z, 0., -force.x) * 4.5 + Vec3::X * (b.press * 4.),
                );
                pose.shift(part + 1, -Vec3::Y * b.press * 0.85);
            }
        }
        b.jolt.age += ticks;
        let t = b.jolt.age / 16.;
        if b.jolt.force > 0. && t < 1. && !matches!(a.stance, Stance::Dead | Stance::Win) {
            let bend = (1. - t) * (1. - t) * b.jolt.force;
            // Into the frame of the body.
            let way = Quat::from_rotation_y(-b.mime.turn.to_radians()) * b.jolt.way;
            pose.turn(0, Vec3::new(way.z, 0., -way.x) * 13. * bend);
            let up = if b.jolt.hop { 4. } else { 2.4 };
            let height = up * b.jolt.force * (t * std::f32::consts::PI).sin();
            pose.shift(0, Vec3::Y * height);
            let squash = 0.1 * bend * (t * 9.).cos();
            pose.stretch(0, Vec3::new(1. + squash, 1. - squash, 1. + squash));
        }
        if dazed {
            let wobble = (view.clock * 8.).sin() * if a.seat == 0 { 1. } else { -1. };
            for (j, p) in model.parts.iter().enumerate() {
                match p.name.as_str() {
                    "head" => pose.turn(j + 1, Vec3::new(-8., 5. * wobble, 16. * wobble)),
                    "dizzy" => pose.stretch(j + 1, Vec3::new(1., 1., 0.2)),
                    _ => (),
                }
            }
        }
        b.details
            .animate(&model, &mut pose, a, &view, b.mime.turn, ticks);
        if let Some(start) = b.caught
            && !matches!(a.stance, Stance::Dead | Stance::Win)
        {
            let t = (view.clock - start) / 0.42;
            if t < 1. {
                let duck = (t * std::f32::consts::PI * 2.).sin() * (1. - t);
                let reach = (t * std::f32::consts::PI).sin();
                pose.stretch(
                    0,
                    Vec3::new(1. + duck * 0.048, 1. - duck * 0.11, 1. + duck * 0.048),
                );
                for (j, p) in model.parts.iter().enumerate() {
                    match p.name.as_str() {
                        "head" => {
                            pose.shift(j + 1, -Vec3::Y * duck * 1.8);
                            pose.turn(j + 1, Vec3::X * (duck * 9. - reach * 6.));
                        }
                        "arm_l" | "arm_r" => pose.turn(j + 1, Vec3::X * (-29. * reach)),
                        _ => (),
                    }
                }
            } else {
                b.caught = None
            }
        }
        glance(&model, &mut pose, b.mime.turn);
        let rig = roster.get(key(a)).clone();
        let at = view.ground(a.at, 0.) + fall_offset(&view, a);
        let mut transform = stand(at, b.mime.turn, LEAN);
        if let Some(o) = &s.world.objective {
            // Leave the impact visible, then make room for the spilled gems.
            if o.respawn[a.seat] > 0 {
                if matches!(
                    s.world.rules.map.goal,
                    Some(bomber_core::Goal::Treasure { .. })
                ) {
                    glow.spill(at.xz(), a.stance_age);
                }
                let t = ((a.stance_age - 0.48) / 0.28).clamp(0., 1.);
                transform.scale *= (1. - t * t).max(0.001);
            } else if o.shield[a.seat] > 0 {
                let age = 1.5 - o.shield[a.seat] as f32 / s.world.rules.tick_rate as f32;
                let ease = (1. - age * 6.).clamp(0., 1.);
                transform.scale *= 1. - 0.7 * ease * ease;
            }
        }
        props.put(rig.root, transform);
        props.pose(&rig, &pose);
        if view.debug {
            let e = *marks.get((view.round, a.seat));
            let place = Transform::from_translation(view.ground(a.at, 1.6));
            props.put(e, place.with_scale(Vec3::splat(3.)));
        }
        // The black hole shines a little.
        if a.role % 2 == 1 && a.stance != Stance::Dead {
            let light = Vec3::new(0.10, 0.22, 0.30);
            glow.lamp(at.xz(), Vec2::splat(0.1), light, 1.);
        }
        if a.stance == Stance::Dead && !b.fallen && a.age * 60. > 24. {
            b.fallen = true;
            cloud.dust(at.with_y(0.05), 10, 1.2);
        }
    }
}

/// A fall occupies more space than standing. Slide the landing inward
/// as the body turns, keeping the head on the floor inside the hedge.
fn fall_offset(view: &Snapshot, a: &ActorView) -> Vec3 {
    if a.stance != Stance::Dead
        || (a.role % 2 == 1 && view.actors.iter().any(|v| v.stance != Stance::Dead))
    {
        return Vec3::ZERO;
    }
    let turn = stand(Vec3::ZERO, degrees(a.facing), LEAN);
    let head = a.at + (turn.rotation * Vec3::new(0., 0.29, -0.85)).xz();
    let edge = Vec2::new(view.size[0] as f32, view.size[1] as f32);
    let padding = Vec2::splat(0.47);
    let shift = head.clamp(padding, edge - padding) - head;
    let t = ((a.stance_age * 60. - 9.) / 15.).clamp(0., 1.);
    Vec3::new(shift.x, 0., shift.y) * (t * t * (3. - 2. * t))
}

/// Three small stars spin one way over the first player and the other
/// way over the second. This also covers a time draw with two survivors.
pub fn dazed(
    s: Res<Session>,
    view: Res<Snapshot>,
    mut props: Props,
    mut stars: Local<Roster<(usize, u8), Entity>>,
) {
    let tie = matches!(view.phase, Phase::Over | Phase::Break)
        && s.world.result.as_ref().is_some_and(|r| r.winner.is_none());
    if !tie || s.world.objective.is_some() {
        stars.sync(&mut props, &[], |_, _| unreachable!());
        return;
    }
    let pairs: Vec<_> = view
        .actors
        .iter()
        .flat_map(|a| (0..3).map(move |i| (a.seat, i)))
        .collect();
    stars.sync(&mut props, &pairs, |props, _| {
        props.thing("orbit", 0, Look::LIGHT, Transform::default())
    });
    let t = s.after as f32 / s.world.rules.tick_rate as f32;
    for a in &view.actors {
        let down = a.stance == Stance::Dead;
        let mut center = view.ground(a.at, if down { 0.85 } else { 1.56 });
        if down {
            // The fallen clip puts the head behind the feet.
            let turn = stand(Vec3::ZERO, degrees(a.facing), LEAN);
            center +=
                turn.rotation * Vec3::new(0., 0., -0.76) - Vec3::Z * 0.30 + fall_offset(&view, a);
        }
        for i in 0..3 {
            let side = if a.seat == 0 { 1. } else { -1. };
            let angle = side * (7. * t + std::f32::consts::TAU * i as f32 / 3.);
            let spot = center
                + Vec3::new(
                    0.55 * angle.cos(),
                    0.14 * (2. * angle).sin(),
                    0.37 * angle.sin(),
                );
            let turn = Quat::from_rotation_x(-1.1) * Quat::from_rotation_z(angle);
            let grow = (t * 8.).clamp(0.001, 1.) * (1. + angle.sin() * 0.24);
            let place = Transform::from_translation(spot)
                .with_rotation(turn)
                .with_scale(Vec3::splat(grow));
            props.put(*stars.get((a.seat, i)), place);
        }
    }
}

/// Clip and tick for the whole body, and what lies over it.
fn choose(
    a: &ActorView,
    view: &Snapshot,
    clips: &Clips,
) -> ((&'static str, f32), Option<(&'static str, f32)>) {
    if view.waiting.is_some() {
        // Appear one after the other, then wait for the start.
        let tick = view.clock * 60. - 6. * a.seat as f32;
        let spawn = clips.get("spawn");
        return if tick < spawn.length {
            (("spawn", tick), None)
        } else {
            (("idle", tick - spawn.length), None)
        };
    }
    let tick = a.stance_age * 60.;
    let walk = |c: &Clip| a.travel * TILE / c.stride * c.length;
    let base = match a.stance {
        Stance::Dead if a.role % 2 == 1 && view.actors.iter().all(|v| v.stance == Stance::Dead) => {
            return (("tumble", tick), None);
        }
        Stance::Dead => return (("die", tick), None),
        Stance::Win => return (("win", tick), None),
        Stance::Push => ("push", tick),
        Stance::Walk => ("walk", walk(clips.get("walk"))),
        // Goes on from where the countdown left it.
        Stance::Stand if a.stance_age >= view.now => {
            let spawn = clips.get("spawn").length;
            (
                "idle",
                (LEAD as f32 + view.now) * 60. - 6. * a.seat as f32 - spawn,
            )
        }
        Stance::Stand => ("idle", tick),
    };
    let Some((deed, age)) = a.deed else {
        return (base, None);
    };
    let age = age * 60.;
    let walking = a.stance == Stance::Walk;
    match deed {
        Deed::Place if age < 14. => (base, Some(("place", age))),
        Deed::Kick if age < 18. => (base, Some(("kick", age))),
        // The whole body throws, but nobody slides over the ground.
        Deed::Throw if age < if walking { 9. } else { 24. } => (("throw", age), None),
        _ => (base, None),
    }
}
