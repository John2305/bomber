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
    voxel::{Faces, TILE},
    words::{self, Letters, Style},
};
use bevy::prelude::*;

const FRAME: Frame = Frame {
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
    sign: Option<(Entity, Vec3)>,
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
    letters: Res<Letters>,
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
        if let Some((e, _)) = now.sign.take() {
            props.despawn(e)
        }
        now.set = wanted;
        now.clock = 0.;
        now.cheer = 0.;
        if let Some(set) = set {
            furnish(now, set, &s, &theme, &letters, &mut props)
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
    if let Some((e, at)) = now.sign {
        // Drops into the picture and settles.
        let t = clock - 0.15;
        let fall = (1. - t / 0.35).clamp(0., 1.);
        let swing = ((t - 0.35).max(0.) * 15.).sin() * (-(t - 0.35).max(0.) * 5.).exp();
        let breath = 0.012 * (clock * 1.3).sin();
        let place =
            Transform::from_translation(at + Vec3::Y * (fall * fall * 3.5 + 0.07 * swing + breath))
                .with_rotation(Quat::from_rotation_x(-0.2 + 0.05 * swing));
        props.put(e, place);
        // Other pages have their own heading in its place.
        props.show(e, set != Set::Menu || s.page() == Some(Page::Title));
    }
    // Who stands where, as chosen on the page.
    let wanted: Vec<(usize, Vec3, f32)> = match set {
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
                if Some(seat) == first {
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
        if matches!(set, Set::Podium(Some(w)) if w != i)
            && let Some(eyes) = rig.model.parts.iter().position(|p| p.name == "dizzy")
        {
            pose.stretch(eyes + 1, Vec3::new(1., 1., 0.2));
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
fn furnish(
    now: &mut Scenery,
    set: Set,
    s: &Session,
    theme: &Theme,
    letters: &Letters,
    props: &mut Props,
) {
    let list = match set {
        Set::Menu => &theme.stage.menu,
        Set::Podium(_) => &theme.stage.podium,
    };
    let foot = props.kit.library.model(&list[0].model);
    now.rise = foot.parts[0].size[1] as f32 / TILE - foot.parts[0].pivot.y / TILE;
    for p in list {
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
    let (text, size, style, at) = match set {
        Set::Menu => (
            s.language["title"].clone(),
            44.,
            Style::Title,
            Vec3::new(0., 2.98, -4.3),
        ),
        Set::Podium(winner) => {
            let (text, style) = match winner {
                Some(i) => {
                    let who = &s.characters[s.roles[i]];
                    let text = format!("{who}{}", s.language["victory"]);
                    (text, Style::Role(s.roles[i]))
                }
                None => (s.language["draw"].clone(), Style::Bright),
            };
            (text, 27., style, Vec3::new(0., 3.55, -4.))
        }
    };
    let model = words::build(letters, &text, size, style);
    let mesh = words::mesh(&props.kit, &model, Faces::Upright);
    let e = props.shape(mesh, Transform::from_xyz(0., 50., 0.), true);
    now.sign = Some((e, at));
}
