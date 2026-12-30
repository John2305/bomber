//! A bright bead runs ahead of a sliding charge through the marked exit.
use crate::{
    scene::{Look, Props, Roster},
    session::Phase,
    shade::Glow,
    view::{Flight, Snapshot, heading, middle},
};
use bevy::prelude::*;
use bomber_core::{Dir, Point, Tile};

pub(super) fn draw(
    view: Res<Snapshot>,
    theme: Res<crate::theme::Theme>,
    art: Option<Res<super::RailArt>>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut rails: Local<Roster<(u64, Point, i32), Entity>>,
    mut signals: Local<Roster<(u64, Point), Entity>>,
) {
    let mut pieces = Vec::new();
    let mut active = Vec::new();
    if view.phase != Phase::Menu {
        for g in &view.features.grooves {
            let [a, b] = g.ends;
            let vec = heading(a) + heading(b);
            let turn = match (vec.x > 0., vec.z > 0.) {
                (false, true) => 0,
                (true, true) => 1,
                (true, false) => 2,
                (false, false) => 3,
            };
            pieces.push((view.round, g.at, turn));
            // Join facing mouths with a thin cue line on the cloth.
            for d in [Dir::Right, Dir::Down] {
                if !g.ends.contains(&d) {
                    continue;
                }
                let pair = view
                    .features
                    .grooves
                    .iter()
                    .filter(|h| h.ends.contains(&d.opposite()))
                    .filter(|h| h.at[1 - d.axis()] == g.at[1 - d.axis()])
                    .map(|h| h.at[d.axis()] - g.at[d.axis()])
                    .filter(|&n| n > 0)
                    .min();
                if let Some(len) = pair
                    && (1..len).all(|i| {
                        let at = d.offset(g.at, i);
                        !view.tiles.iter().any(|&(p, t)| p == at && t != Tile::Floor)
                            && !view.features.line(at, d)
                            && !view.features.line(at, d.opposite())
                            && !view.features.grooves.iter().any(|g| g.at == at)
                    })
                {
                    for i in 1..len {
                        pieces.push((
                            view.round,
                            d.offset(g.at, i),
                            if d == Dir::Down { 4 } else { 5 },
                        ));
                    }
                }
            }
            let center = middle(g.at);
            for bomb in &view.bombs {
                let Flight::Slide { dir } = bomb.flight else {
                    continue;
                };
                let offset = bomb.at - center;
                let side = heading(dir).xz();
                let entering = offset.dot(side);
                let exit = view.features.exit(g.at, dir);
                let lead = if dir != exit && (-2.2..=0.).contains(&entering) {
                    exit
                } else if g.ends.contains(&dir) && (0.0..0.9).contains(&entering) {
                    dir
                } else {
                    continue;
                };
                if offset.perp_dot(side).abs() > 0.06 {
                    continue;
                }
                let into = if a == lead { b } else { a };
                let along = (entering * 0.58 + 0.59).clamp(-0.63, 0.68);
                let pos = view.tile(g.at, 0.075)
                    + heading(into) * (-along).max(0.)
                    + heading(lead) * along.max(0.);
                let strength = (1. - (entering - 0.15).max(0.) / 0.75)
                    .min((entering + 2.2) * 2.)
                    .clamp(0.02, 1.);
                glow.lamp(
                    pos.xz(),
                    Vec2::splat(0.12),
                    Vec3::new(1.6, 1.1, 0.34) * strength,
                    0.72,
                );
                let place =
                    Transform::from_translation(pos).with_scale(Vec3::splat(strength * 1.4));
                active.push(((view.round, g.at), place));
                break;
            }
        }
    }
    rails.sync(&mut props, &pieces, |props, (_, p, turn)| {
        let line = turn >= 4;
        let place = Transform::from_translation(view.tile(p, if line { 0.006 } else { 0.016 }))
            .with_rotation(Quat::from_rotation_y(
                turn as f32 * std::f32::consts::FRAC_PI_2,
            ))
            .with_scale(Vec3::new(1., 0.28, 1.));
        if matches!(theme.id.as_str(), "bathhouse" | "pinwheel")
            && let Some(art) = &art
        {
            return (art.0)(props, &theme.id, line, place);
        }
        props.thing(
            if line {
                "cue_hall_trace"
            } else {
                "cue_hall_bank"
            },
            0,
            Look::LIGHT,
            place,
        )
    });
    let keys: Vec<_> = active.iter().map(|v| v.0).collect();
    signals.sync(&mut props, &keys, |props, _| {
        props.thing("cue_hall_glint", 0, Look::LIGHT, Transform::default())
    });
    for (key, place) in active {
        props.put(*signals.get(key), place);
    }
}
