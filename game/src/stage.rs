//! The clearing seen from low down: behind the menu, and for the winner of a
//! match. It stands on the empty field.
use crate::{
    actors::{CAST, Mime, Moves, stand},
    effects::{Cloud, chance},
    menu::Page,
    scene::{Frame, Lens, Look, Props, Rig},
    session::{Phase, Session},
    shade::Glow,
    theme::Theme,
    view::Snapshot,
    voxel::TILE,
};
use bevy::prelude::*;

pub(crate) const FRAME: Frame = Frame {
    pitch: 22.,
    target: Vec3::new(0., 1.75, -3.4),
    height: 5.8,
    width: 9.8,
};
#[derive(Clone, Copy, PartialEq, Debug)]
enum Set {
    Menu,
    Podium(Option<usize>),
}
#[derive(Default)]
pub struct Scenery {
    /// What is built, and on which map.
    set: Option<(Set, String)>,
    still: Vec<Entity>,
    moving: Vec<(Rig, String, Vec3)>,
    /// Role, body and movement of the two at the front.
    cast: Vec<(usize, Rig, Mime, f32)>,
    /// Height of the pedestal.
    rise: f32,
    clock: f32,
    cheer: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    s: Res<Session>,
    view: Res<Snapshot>,
    time: Res<Time<Real>>,
    moves: Res<Moves>,
    theme: Res<Theme>,
    mut props: Props,
    mut lens: ResMut<Lens>,
    mut glow: ResMut<Glow>,
    mut cloud: ResMut<Cloud>,
    mut now: Local<Scenery>,
) {
    let now = &mut *now;
    let set = match view.phase {
        Phase::Menu if s.page() == Some(Page::Result) => Some(Set::Podium(s.winner)),
        Phase::Menu => Some(Set::Menu),
        _ => None,
    };
    let dt = time.delta_secs().min(0.1);
    let wanted = set.map(|v| (v, theme.id.clone()));
    if now.set != wanted {
        for e in now.still.drain(..) {
            props.despawn(e)
        }
        for (rig, ..) in now.moving.drain(..) {
            props.despawn(rig.root)
        }
        for (_, rig, ..) in now.cast.drain(..) {
            props.despawn(rig.root)
        }
        now.set = wanted;
        now.clock = 0.;
        now.cheer = 0.;
        if let Some(set) = set {
            furnish(now, set, &theme, &mut props)
        }
    }
    let Some(set) = set else {
        lens.stage = None;
        return;
    };
    lens.stage = Some(FRAME);
    now.clock += dt;
    let clock = now.clock;
    for (rig, clip, at) in &now.moving {
        let shift = at.x * 23.;
        let pose = props.kit.clip(clip).sample(clock * 60. + shift.abs());
        props.pose(rig, &pose);
        let color = match rig.model.name.as_str() {
            n if n.starts_with("item") => Vec3::new(0.42, 0.3, 0.1),
            "bomb_1" => Vec3::new(0.5, 0.2, 0.06),
            _ => continue,
        };
        glow.lamp(at.xz(), Vec2::splat(0.1), color, 0.9);
    }
    let (list, winner) = match set {
        Set::Menu => (&theme.stage.menu, Vec2::ZERO),
        Set::Podium(_) => {
            let list = &theme.stage.podium;
            (list, Vec2::new(list[0].x, list[0].z))
        }
    };
    for p in list.iter().filter(|p| p.clip.is_empty()) {
        glow.solid(Vec2::new(p.x, p.z), 0.6)
    }
    // Who stands where, as chosen on the page.
    let wanted: Vec<(usize, Vec3, f32)> = match set {
        Set::Menu if s.page() == Some(Page::Maps) => Vec::new(),
        Set::Menu => [(-3.25, 24.), (3.25, -24.)]
            .iter()
            .zip(&s.roles)
            .map(|(&(x, turn), &role)| (role, Vec3::new(x, 0., -1.75), turn))
            .collect(),
        Set::Podium(first) => s
            .roles
            .iter()
            .enumerate()
            .map(|(seat, &role)| {
                if first.is_none() {
                    let side = if seat == 0 { -1. } else { 1. };
                    (
                        role,
                        Vec3::new(winner.x - 0.6 + side * 1.13, 0., winner.y + 0.1),
                        -side * 17.,
                    )
                } else if Some(seat) == first {
                    (role, Vec3::new(winner.x, now.rise, winner.y), 8.)
                } else {
                    (role, Vec3::new(winner.x - 2.05, 0., winner.y + 0.1), 18.)
                }
            })
            .collect(),
    };
    let same =
        now.cast.len() == wanted.len() && now.cast.iter().zip(&wanted).all(|(a, b)| a.0 == b.0);
    if !same {
        for (_, rig, ..) in now.cast.drain(..) {
            props.despawn(rig.root)
        }
        for &(role, at, turn) in &wanted {
            let rig = props.rig(CAST[role % 2], Look::LIVE, stand(at, turn, 0.));
            now.cast.push((role, rig, Mime::facing(turn), 0.));
        }
    }
    for (i, ((role, rig, mime, age), &(_, at, turn))) in
        now.cast.iter_mut().zip(&wanted).enumerate()
    {
        *age += dt;
        let clips = &moves.0[*role % 2];
        let tick = *age * 60.;
        let wins = matches!(set, Set::Podium(Some(w)) if w == i);
        let spawn = clips.get("spawn").length;
        let base = if wins {
            ("win", tick)
        } else if set == Set::Menu && tick < spawn {
            ("spawn", tick)
        } else {
            // Now and then somebody cannot stand still.
            let t = (tick - spawn + i as f32 * 330.).max(0.) % 660.;
            let win = clips.get("win").length;
            if set == Set::Menu && t > 660. - win {
                ("win", t - 660. + win)
            } else {
                ("idle", tick)
            }
        };
        let mut pose = mime.play(&rig.model, clips, base, None, turn, dt * 60.);
        if matches!(set, Set::Podium(_)) && !wins {
            sit(&rig.model, &mut pose, if i == 0 { 1. } else { -1. }, clock);
        }
        props.put(rig.root, stand(at, mime.turn, 0.));
        props.pose(rig, &pose);
        if *role % 2 == 1 {
            glow.lamp(at.xz(), Vec2::splat(0.1), Vec3::new(0.1, 0.22, 0.3), 1.);
        }
    }
    if let Set::Podium(Some(_)) = set {
        let light = Vec3::new(0.5, 0.36, 0.12);
        glow.lamp(winner, Vec2::splat(0.5), light, 1.6);
        now.cheer -= dt;
        if now.cheer < 0. {
            let first = clock < 0.2;
            now.cheer = if first { 0.5 } else { 0.55 + 0.4 * chance() };
            let x = if first { winner.x } else { chance() * 9. - 5.5 };
            let n = if first { 50 } else { 9 };
            cloud.cheer(&theme.air.cheer, Vec3::new(x, 1.2, -2.8), n, 2.4);
        }
    }
}

/// A low seat and a rocking head. The heels, rather than the soles, meet
/// the ground. In a tie both look up and sway in opposite directions.
fn sit(model: &crate::voxel::Model, pose: &mut crate::clip::Pose, direction: f32, time: f32) {
    let roll = direction * (time * 4.5).sin();
    pose.shift(0, -Vec3::Y * 5.8);
    for (j, p) in model.parts.iter().enumerate() {
        let i = j + 1;
        let side = if p.name.ends_with("_l") { 1. } else { -1. };
        match p.name.as_str() {
            "leg_l" | "leg_r" => {
                pose.turn(i, Vec3::new(-83., side * 10., 0.));
                pose.shift(i, Vec3::new(side * 0.5, 0., 4.));
            }
            "arm_l" | "arm_r" => pose.turn(i, Vec3::new(-25., 0., 18. * side)),
            "body" => pose.turn(i, Vec3::new(-8., 0., 3.5 * roll)),
            "head" => pose.turn(
                i,
                Vec3::new(1. + (time * 9.).cos() * 4., -5. * roll, 8. * roll),
            ),
            "dizzy" => pose.stretch(i, Vec3::new(1., 1., 0.2)),
            "skirt" => pose.stretch(i, Vec3::new(1.08, 0.81, 1.06)),
            _ => (),
        }
    }
}

fn furnish(now: &mut Scenery, set: Set, theme: &Theme, props: &mut Props) {
    let list = match set {
        Set::Menu => &theme.stage.menu,
        Set::Podium(_) => &theme.stage.podium,
    };
    let foot = props.kit.library.model(&list[0].model);
    now.rise = foot.parts[0].size[1] as f32 / TILE - foot.parts[0].pivot.y / TILE;
    // The first prop is the pedestal. Nobody gets it in a draw.
    for p in list.iter().skip(usize::from(set == Set::Podium(None))) {
        let at = Vec3::new(p.x, 0., p.z);
        let place = Transform::from_translation(at);
        if p.clip.is_empty() {
            now.still
                .push(props.thing(&p.model, p.turn, Look::STILL, place));
        } else {
            let rig = props.rig(&p.model, Look::LIVE, place);
            now.moving.push((rig, p.clip.clone(), at));
            if p.model.starts_with("item") {
                now.still.push(props.thing("halo", 0, Look::LIGHT, place));
            }
        }
    }
}
