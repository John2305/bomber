//! A falling token uses the theme's actual egg and break pieces. Mark the
//! destination separately from a thrown charge and a thorn warning.
use crate::{
    scene::{Look, Props, Rig, Roster},
    session::Phase,
    shade::{Cubes, Glow},
    theme::Theme,
    view::{Happening, Snapshot, middle},
    voxel::ornament,
};
use bevy::prelude::*;
use bomber_core::{EventKind, Point};

type Mark = (u64, Point);

pub fn catch_height(v: &Snapshot, cell: Point) -> f32 {
    let gap = v
        .actors
        .iter()
        .filter(|a| a.stance != bomber_core::Stance::Dead)
        .map(|a| (a.at - middle(cell)).abs().max_element())
        .fold(f32::INFINITY, f32::min);
    1.47 * ((0.76 - gap) / 0.26).clamp(0., 1.)
}
pub fn fall(left: f32) -> f32 {
    let progress = (1. - left / 0.72).clamp(0., 1.);
    14.2 * (1. - progress * progress)
}
fn clarity(left: f32) -> f32 {
    let x = (1. - left / 3.).clamp(0., 1.);
    let end = (1. - left / 0.5).clamp(0., 1.);
    0.27 + 0.52 * x + 0.21 * end
}

#[derive(Default)]
pub struct Veil {
    drop: Option<Handle<Cubes>>,
    plate: Option<Handle<Cubes>>,
}
fn density(
    handle: &mut Option<Handle<Cubes>>,
    mats: &mut Assets<Cubes>,
    glow: &Glow,
    alpha: f32,
) -> Handle<Cubes> {
    let fresh = mats.get(&glow.material).unwrap().fading(alpha);
    if let Some(id) = handle {
        *mats.get_mut(&*id).unwrap() = fresh;
        id.clone()
    } else {
        handle.insert(mats.add(fresh)).clone()
    }
}
#[allow(clippy::too_many_arguments)]
pub fn draw(
    view: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut events: MessageReader<Happening>,
    mut mats: ResMut<Assets<Cubes>>,
    mut veil: Local<Veil>,
    mut targets: Local<Roster<Mark, Entity>>,
    mut marks: Local<Roster<Mark, Entity>>,
    mut falling: Local<Roster<Mark, Rig>>,
    mut fried: Local<Roster<Mark, Entity>>,
    mut pans: Local<Vec<(Mark, f32)>>,
) {
    let shown = view.phase != Phase::Menu;
    let eggs = if shown { &view.eggs[..] } else { &[] };
    let keys: Vec<_> = eggs.iter().map(|(p, _)| (view.round, *p)).collect();
    let opacity = eggs.first().map(|(p, left)| {
        let alpha = if view.flames.iter().any(|f| f.at == *p) {
            1.
        } else {
            (clarity(*left) * 1.17).min(1.)
        };
        density(&mut veil.drop, &mut mats, &glow, alpha)
    });
    let surface = |p: &mut Props, mesh: Mesh| {
        let id = p.shape(mesh, Transform::default(), false);
        p.commands
            .entity(id)
            .insert(MeshMaterial3d(opacity.as_ref().unwrap().clone()));
        id
    };
    targets.sync(&mut props, &keys, |p, _| surface(p, ornament::target()));
    marks.sync(&mut props, &keys, |p, _| surface(p, ornament::beacon()));
    let air: Vec<_> = eggs
        .iter()
        .filter(|(_, left)| *left < 0.72)
        .map(|(p, _)| (view.round, *p))
        .collect();
    falling.sync(&mut props, &air, |props, (_, cell)| {
        let name = crate::arena::egg(&theme, view.scenery_seed, cell);
        props.rig(name, Look::LIGHT, Transform::default())
    });
    for &(p, left) in eggs {
        let k = (view.round, p);
        let t = clarity(left);
        let at = view.tile(p, 0.054);
        let danger = view.flames.iter().any(|f| f.at == p);
        let cover = catch_height(&view, p);
        let pulse = (view.clock * (if left < 0.5 { 18. } else { 8. })).sin();
        glow.blob(at.xz(), 0.24 + 0.38 * t, 0.48 + 0.47 * t);
        glow.lamp(
            at.xz(),
            Vec2::splat(0.25),
            Vec3::new(0.07, 0.79, 0.94) * t,
            0.78,
        );
        props.put(
            *targets.get(k),
            Transform::from_translation(at)
                .with_scale(Vec3::splat(0.47 + 0.61 * t))
                .with_rotation(Quat::from_rotation_y(0.065 * pulse)),
        );
        let y = if danger { 1.52 } else { 0.35 + cover };
        let raised = cover > 0.2 || danger;
        let offset = if raised { Vec3::X * 0.39 } else { Vec3::ZERO };
        props.put(
            *marks.get(k),
            Transform::from_translation(at + offset + Vec3::Y * (y + 0.08 * pulse))
                .with_scale(Vec3::splat(0.46 + t * 0.9))
                .with_rotation(Quat::from_rotation_x(-0.61)),
        );
        if falling.has(k) {
            let rig = falling.get(k);
            let size = 0.68 + 0.08 * (1. - left / 0.72);
            let angle = left * 4.;
            let height = fall(left) + cover;
            props.put(
                rig.root,
                Transform::from_translation(view.tile(p, height))
                    .with_scale(Vec3::new(size, size * (1. + 0.075 * t), size))
                    .with_rotation(Quat::from_euler(
                        EulerRot::YXZ,
                        angle,
                        0.15 * angle.sin(),
                        angle.sin() * 0.18,
                    )),
            );
        }
    }
    for e in events.read() {
        if e.round == view.round && e.event.kind == EventKind::EggFry {
            pans.push(((view.round, [e.event.x, e.event.y]), view.clock));
        }
    }
    pans.retain(|(k, when)| shown && k.0 == view.round && view.clock - *when < 1.85);
    let plates: Vec<_> = pans.iter().map(|p| p.0).collect();
    let white = pans.first().map(|(_, when)| {
        let alpha = ((1.85 - view.clock + *when) / 0.66).clamp(0., 1.);
        density(&mut veil.plate, &mut mats, &glow, alpha)
    });
    fried.sync(&mut props, &plates, |p, _| {
        let id = p.shape(ornament::fried(), Transform::default(), false);
        p.commands
            .entity(id)
            .insert(MeshMaterial3d(white.as_ref().unwrap().clone()));
        id
    });
    for &(k, when) in pans.iter() {
        let age = view.clock - when;
        let pop = (age * 18.).sin() * (-7. * age).exp();
        let fade = ((1.85 - age) / 0.6).clamp(0.01, 1.);
        let size = (1. + 0.24 * pop) * (0.72 + 0.28 * fade);
        let at = view.tile(k.1, 0.055 + 0.18 * (-5. * age).exp());
        props.put(
            *fried.get(k),
            Transform::from_translation(at).with_scale(Vec3::new(size, fade, size)),
        );
        glow.lamp(
            at.xz(),
            Vec2::splat(0.16),
            Vec3::new(0.35, 0.16, 0.03) * fade,
            0.53,
        );
    }
}

#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn warning_grows_and_drop_accelerates() {
        assert!(
            clarity(3.) < clarity(1.) && clarity(1.) < clarity(0.5) && clarity(0.5) < clarity(0.)
        );
        assert!(fall(0.2) - fall(0.) > fall(0.6) - fall(0.4));
        assert_eq!(fall(0.), 0.);
    }
}
