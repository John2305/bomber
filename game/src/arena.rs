//! Ground, border, pillars, boxes, thorns and the jungle around.
use crate::{
    effects::{Cloud, chance},
    scene::{Look, Props, Rig, Rooted, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::Snapshot,
};
use bevy::prelude::*;
use bomber_core::{Point, Tile};
use std::collections::HashMap;

/// The same number for the same place in the same round.
fn pick(round: u64, [x, y]: Point, salt: u32) -> u32 {
    let mut h = (round as u32).wrapping_mul(2_246_822_519)
        ^ (x as u32).wrapping_mul(3_266_489_917)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ salt.wrapping_mul(374_761_393);
    h = (h ^ h >> 15).wrapping_mul(2_246_822_519);
    h = (h ^ h >> 13).wrapping_mul(3_266_489_917);
    h ^ h >> 16
}
fn one(of: &[String], h: u32) -> &str {
    &of[h as usize % of.len()]
}
/// Shuffle ten shells into five pairs by seed. Each step to a neighbour
/// changes x + 2y by 1, 2 or 3 in either direction, even on a diagonal.
/// Thus adjacent cells use disjoint pairs. Only the cell and seed pick a shell.
pub(crate) fn egg(theme: &Theme, seed: u64, p: Point) -> &str {
    let eggs = &theme.field.eggs;
    let high = (seed >> 32) as u32;
    if eggs.len() != 10 {
        return one(eggs, pick(seed, p, 1));
    }
    let mut order = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    for i in (1..order.len()).rev() {
        let draw = pick(seed, [i as i32, 0], high ^ 0x4547_4753);
        order.swap(i, draw as usize % (i + 1));
    }
    let pair = (p[0] + 2 * p[1]).rem_euclid(5) as usize;
    let side = (pick(seed, p, high ^ 0x5041_494e) & 1) as usize;
    &eggs[order[2 * pair + side]]
}

/// Name of the model a box is shown with, and its quarter turns.
pub(crate) fn dress(theme: &Theme, seed: u64, p: Point, tile: Tile) -> (&str, i32) {
    if tile == Tile::Egg {
        return (egg(theme, seed, p), 0);
    }
    let h = pick(seed, p, 1);
    let name = one(&theme.field.boxes, h);
    let turn = (h >> 8) as i32 % 4;
    // Some hide their best side when they point away from the camera.
    let straight = theme.field.straight.iter().any(|n| n == name);
    (name, if straight { turn / 2 * 2 } else { turn })
}

/// A box, standing still or on fire.
pub enum Crate {
    Still(Entity),
    Alive(Rig),
}
impl Rooted for Crate {
    fn root(&self) -> Entity {
        match self {
            Self::Still(e) => *e,
            Self::Alive(r) => r.root,
        }
    }
}

/// Everything that is the same in every round on a map.
pub fn build(
    mut props: Props,
    view: Res<Snapshot>,
    theme: Res<Theme>,
    mut built: Local<(String, Vec<Entity>, crate::theme::Style, Point)>,
) {
    if built.0 == theme.id && built.2 == props.kit.style && built.3 == view.size {
        return;
    }
    for e in std::mem::take(&mut built.1) {
        props.despawn(e)
    }
    built.0.clone_from(&theme.id);
    built.2 = props.kit.style;
    built.3 = view.size;
    let [w, h] = view.size;
    let mut at = |props: &mut Props, name: &str, turn: u32, look, p: Point, off: Vec3| {
        let place = Transform::from_translation(view.tile(p, 0.) + off);
        built
            .1
            .push(props.thing(name, turn as i32 % 4, look, place));
    };
    const FLAT: Vec3 = Vec3::ZERO;
    for y in 0..h {
        for x in 0..w {
            let n = pick(3, [x, y], 0);
            let kinds = if (x + y) % 2 == 0 {
                &theme.ground.even
            } else {
                &theme.ground.odd
            };
            at(&mut props, one(kinds, n), n >> 8, Look::FLOOR, [x, y], FLAT);
        }
    }
    for y in -1..=h {
        for x in -1..=w {
            let (side, end) = (x < 0 || x == w, y < 0 || y == h);
            let n = pick(5, [x, y], 0);
            match (side, end) {
                (true, true) => {
                    let name = one(&theme.edge.corners, n);
                    at(&mut props, name, n, Look::STILL, [x, y], FLAT)
                }
                (true, false) | (false, true) => {
                    let turn = n >> 8 & 2 | u32::from(side);
                    let name = one(&theme.edge.walls, n);
                    at(&mut props, name, turn, Look::STILL, [x, y], FLAT)
                }
                _ => continue,
            };
        }
    }
    // Wide enough for screens of 21 to 9, and deep enough at the back for the
    // low view of the menu.
    for y in -13..h + 5 {
        for x in -9..w + 9 {
            if y < -8 && !(-3..w + 3).contains(&x) {
                continue;
            }
            if (-1..=w).contains(&x) && (-1..=h).contains(&y) {
                continue;
            }
            let n = pick(7, [x, y], 0);
            let out = &theme.outside;
            at(
                &mut props,
                one(&out.ground, n),
                n >> 8,
                Look::FLOOR,
                [x, y],
                FLAT,
            );
            let near = (-2..=w + 1).contains(&x) && (-2..=h + 1).contains(&y);
            let mut kind = one(if near { &out.near } else { &out.far }, n >> 12);
            // Tall ones at the lower edge would reach into the field.
            if y > h - 3 && out.tall.iter().any(|t| t == kind) {
                kind = &out.low;
            }
            if kind.is_empty() {
                continue;
            }
            let off = |k: u32| ((n >> k & 15) as f32 / 15. - 0.5) * 0.42;
            let off = Vec3::new(off(16), 0., off(20));
            at(&mut props, kind, n >> 24, Look::WILD, [x, y], off);
        }
    }
}

type Tiles = Roster<(u64, Point, Tile), Crate>;
#[allow(clippy::too_many_arguments)]
pub fn draw(
    view: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut cloud: ResMut<Cloud>,
    mut tiles: Local<Tiles>,
    mut signs: Local<Roster<(u64, Point), Rig>>,
    mut thorns: Local<Roster<(u64, Point, bool), Rig>>,
    // When each thorn began to grow, and which boxes are on fire.
    mut grown: Local<HashMap<(u64, Point), f32>>,
    mut burning: Local<Vec<(u64, Point, bool)>>,
    mut wiggles: Local<HashMap<(u64, Point), (bool, f32)>>,
) {
    let shown = view.phase != Phase::Menu;
    let solid: Vec<_> = view
        .tiles
        .iter()
        .filter(|t| {
            shown
                && !matches!(t.1, Tile::Floor | Tile::Wall | Tile::Thorn)
                && !(t.1 == Tile::Pillar && view.features.prism(t.0))
        })
        .map(|&(p, t)| (view.round, p, t))
        .collect();
    // The kind before the fire decides what burns.
    for &(_, p, _) in solid.iter().filter(|t| t.2 == Tile::Burning) {
        if !burning.iter().any(|b| (b.0, b.1) == (view.round, p)) {
            let egg = tiles.has((view.round, p, Tile::Egg));
            burning.push((view.round, p, egg));
        }
    }
    let eggs: Vec<Point> = burning
        .iter()
        .filter(|b| b.0 == view.round && b.2)
        .map(|b| b.1)
        .collect();
    let kind = |p: Point| {
        if eggs.contains(&p) {
            Tile::Egg
        } else {
            Tile::Box
        }
    };
    tiles.sync(&mut props, &solid, |props, (_, p, tile)| {
        let place = Transform::from_translation(view.tile(p, 0.));
        match tile {
            Tile::Pillar => {
                let name = one(&theme.field.pillars, (p[0] / 2 * 2 + p[1] / 2) as u32);
                Crate::Still(props.thing(name, 0, Look::STILL, place))
            }
            Tile::Burning => {
                let (name, _) = dress(&theme, view.scenery_seed, p, kind(p));
                Crate::Alive(props.rig(name, Look::LIVE, place))
            }
            Tile::Egg => {
                let (name, _) = dress(&theme, view.scenery_seed, p, tile);
                Crate::Alive(props.rig(name, Look::LIVE, place))
            }
            _ => {
                let (name, turn) = dress(&theme, view.scenery_seed, p, tile);
                Crate::Still(props.thing(name, turn, Look::STILL, place))
            }
        }
    });
    wiggles
        .retain(|(round, cell), _| *round == view.round && tiles.has((*round, *cell, Tile::Egg)));
    for &(_, p, tile) in &solid {
        if theme.style == crate::theme::Style::Smooth {
            glow.blob(view.tile(p, 0.).xz(), 0.43, 0.72);
        }
        glow.solid(
            view.tile(p, 0.).xz(),
            if tile == Tile::Pillar { 0.62 } else { 0.8 },
        );
        let Crate::Alive(rig) = tiles.get((view.round, p, tile)) else {
            continue;
        };
        if tile == Tile::Egg {
            let shift = (pick(1, p, 3) % 180) as f32;
            let mut pose = props.kit.clip("egg").sample(view.clock * 60. + shift);
            let gap = view
                .actors
                .iter()
                .filter(|a| a.stance != bomber_core::Stance::Dead)
                .map(|a| a.at.distance(crate::view::middle(p)))
                .fold(f32::INFINITY, f32::min);
            let (near, start) = wiggles.entry((view.round, p)).or_insert((false, -2.));
            if !*near && gap < 1.52 {
                *near = true;
                *start = view.clock;
            }
            if gap > 1.9 {
                *near = false;
            }
            let t = view.clock - *start;
            if t < 0.7 {
                let bend = (t * 26.).sin() * (-4. * t).exp();
                pose.turn(0, Vec3::Z * 23. * bend);
                pose.shift(0, Vec3::Y * bend.abs() * 2.3);
            }
            props.pose(rig, &pose);
        } else if tile == Tile::Burning
            && let Some(&(_, left)) = view.burning.iter().find(|b| b.0 == p)
        {
            // Special bricks share the flame timer but animate separately.
            let turn = dress(&theme, view.scenery_seed, p, kind(p)).1 as f32 * 90.;
            let mut pose = props.kit.clip("burn").sample(18. - left * 60.);
            pose.turn(0, Vec3::Y * turn);
            props.pose(rig, &pose);
        }
    }
    for x in -1..=view.size[0] {
        for y in [-1, view.size[1]] {
            glow.solid(view.tile([x, y], 0.).xz(), 0.5);
        }
    }
    for y in 0..view.size[1] {
        for x in [-1, view.size[0]] {
            glow.solid(view.tile([x, y], 0.).xz(), 0.5);
        }
    }
    // Burnt down: it falls to pieces.
    burning.retain(|&(round, p, _)| {
        if round != view.round {
            return false;
        }
        if view.burning.iter().any(|b| b.0 == p) {
            return true;
        }
        if view.tiles.iter().any(|t| *t == (p, Tile::Floor)) {
            let (name, turn) = dress(&theme, view.scenery_seed, p, kind(p));
            cloud.shatter(&props.kit, name, turn, view.tile(p, 0.));
        }
        false
    });
    draw_thorns(
        &view,
        &theme,
        &mut props,
        &mut glow,
        &mut cloud,
        &mut signs,
        &mut thorns,
        &mut grown,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_thorns(
    view: &Snapshot,
    theme: &Theme,
    props: &mut Props,
    glow: &mut Glow,
    cloud: &mut Cloud,
    signs: &mut Roster<(u64, Point), Rig>,
    thorns: &mut Roster<(u64, Point, bool), Rig>,
    grown: &mut HashMap<(u64, Point), f32>,
) {
    let color = theme.field.thornlight;
    let due: Vec<_> = view.warnings.iter().map(|w| (view.round, w.0)).collect();
    signs.sync(props, &due, |props, (_, p)| {
        let place = Transform::from_translation(view.tile(p, 0.));
        props.rig(&theme.field.thorns[0], Look::LIGHT, place)
    });
    for &(p, left) in &view.warnings {
        // Throbs faster toward the end and cracks open.
        let gone = (1. - left).max(0.);
        let beat = 20. * (gone + gone * gone);
        let mut pose = props.kit.clip("thorn_warn").sample(beat * 3.);
        let open = (gone * 6.).min(1.);
        pose.stretch(0, Vec3::new(open, open, open));
        props.pose(signs.get((view.round, p)), &pose);
        let light = color * (0.25 + 0.3 * gone + 0.15 * (beat * 0.94).sin().abs()) * open;
        glow.lamp(view.tile(p, 0.).xz(), Vec2::splat(0.3), light, 0.9);
    }
    let alive: Vec<_> = view
        .tiles
        .iter()
        .filter(|t| t.1 == Tile::Thorn && view.phase != Phase::Menu)
        .map(|t| (view.round, t.0))
        .collect();
    grown.retain(|k, _| k.0 == view.round);
    for &k in &alive {
        if let std::collections::hash_map::Entry::Vacant(e) = grown.entry(k) {
            e.insert(view.now);
            cloud.dust(view.tile(k.1, 0.05), 7, 1.);
        }
    }
    // Small for the first ticks.
    let young = |k: &(u64, Point)| (view.now - grown[k]) * 60. < 4.;
    let stems: Vec<_> = alive.iter().map(|k| (k.0, k.1, young(k))).collect();
    thorns.sync(props, &stems, |props, (_, p, small)| {
        let place = Transform::from_translation(view.tile(p, 0.));
        let turn = Quat::from_rotation_y((pick(2, p, 9) % 4) as f32 * std::f32::consts::FRAC_PI_2);
        let name = &theme.field.thorns[if small { 1 } else { 2 }];
        props.rig(name, Look::LIVE, place.with_rotation(turn))
    });
    for (&k, &stem) in alive.iter().zip(&stems) {
        let age = (view.now - grown[&k]) * 60.;
        glow.solid(view.tile(k.1, 0.).xz(), 0.7);
        if age < 20. {
            let pose = props.kit.clip("thorn_grow").sample(age);
            props.pose(thorns.get(stem), &pose);
            let light = color * (0.6 - age / 34.).max(0.);
            glow.lamp(view.tile(k.1, 0.).xz(), Vec2::splat(0.4), light, 1.);
        }
    }
    if view.phase == Phase::Play {
        // Leaves fall now and then, only for the eye.
        cloud.drift(&theme.air.drift, view.size, chance());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Session;
    use std::collections::HashSet;

    #[test]
    fn jungle_eggs_vary_by_seed_and_never_repeat_on_touching_cells() {
        let t = Theme::load("jungle").unwrap();
        let pixel = Theme::load("jungle_pixel").unwrap();
        assert_eq!(t.field.eggs, pixel.field.eggs);
        assert_eq!(t.field.eggs.len(), 10);
        for stage in [&t.stage.menu, &t.stage.podium] {
            let props: Vec<_> = stage.iter().filter(|p| p.clip == "egg").collect();
            assert_eq!(props.len(), 2);
            assert!(props.iter().all(|p| t.field.eggs.contains(&p.model)));
        }
        let mut choices = HashSet::new();
        for seed in 0..256 {
            choices.insert(egg(&t, seed, [2, 1]));
            for x in 0..13 {
                for y in 0..11 {
                    let name = egg(&t, seed, [x, y]);
                    for q in [[x + 1, y], [x, y + 1], [x + 1, y + 1], [x - 1, y + 1]] {
                        assert_ne!(name, egg(&t, seed, q));
                    }
                }
            }
        }
        assert_eq!(choices.len(), 10);
    }

    #[test]
    fn replay_keeps_jungle_scenery_when_the_display_serial_changes() {
        let seed = 96201;
        let labels = toml::from_str(include_str!("../../config/zh.toml")).unwrap();
        let mut s = Session::with(bomber_core::Rules::default(), labels, vec![], seed);
        let live = s.snapshot();
        s.playback = true;
        s.again();
        let replay = s.snapshot();
        assert_ne!(live.round, replay.round);
        assert!(live.tiles.contains(&([2, 1], Tile::Egg)));
        assert!(live.tiles.contains(&([2, 0], Tile::Box)));
        assert_eq!(live.scenery_seed, seed);
        assert_eq!(replay.scenery_seed, seed);
        let t = Theme::load("jungle").unwrap();
        let pixel = Theme::load("jungle_pixel").unwrap();
        for &(p, tile) in &live.tiles {
            if matches!(tile, Tile::Egg | Tile::Box) {
                let shown = dress(&t, live.scenery_seed, p, tile);
                assert_eq!(shown, dress(&pixel, replay.scenery_seed, p, tile));
                if tile == Tile::Egg {
                    assert_eq!(shown.0, egg(&t, seed, p));
                }
            }
        }
    }
}
