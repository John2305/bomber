//! Fire that hurts, and pollen that does not. Every cell on fire is lit from
//! the first moment. The tall flames run out from the middle within a few
//! hundredths of a second, stand until the fire is over, and collapse.
use crate::{
    scene::{Look, Props, Rig, Rooted, Roster},
    session::Phase,
    shade::Glow,
    theme::Theme,
    view::{FlameView, Snapshot},
};
use bevy::prelude::*;
use bomber_core::{Dir, Point, Tile};

/// Both faces of a flame, shown in turn.
pub struct Flicker {
    root: Entity,
    faces: [Rig; 2],
}
impl Rooted for Flicker {
    fn root(&self) -> Entity {
        self.root
    }
}
type Key = (u64, u64, Point, bool);

pub fn draw(
    view: Res<Snapshot>,
    theme: Res<Theme>,
    mut props: Props,
    mut glow: ResMut<Glow>,
    mut roster: Local<Roster<Key, Flicker>>,
    mut tongues: Local<Roster<(u64, Point, u8), Rig>>,
) {
    let ordinary = view.phase != Phase::Menu && !theme.style.custom_pieces();
    let shown: Vec<&FlameView> = view.flames.iter().filter(|_| ordinary).collect();
    let round = view.round;
    let tile = |p: Point| {
        view.tiles
            .iter()
            .find(|t| t.0 == p)
            .map_or(Tile::Wall, |t| t.1)
    };
    // Where fires overlap, only the strongest is drawn: real fire before
    // pollen, the middle before an arm, the youngest first.
    let rank = |f: &FlameView| (!f.quick, f.dir == Dir::Stay, -f.age, f.bomb);
    let top: Vec<&FlameView> = shown
        .iter()
        .copied()
        .filter(|f| {
            tile(f.at) != Tile::Burning
                && !shown
                    .iter()
                    .any(|g| g.at == f.at && g.bomb != f.bomb && rank(g) > rank(f))
        })
        .collect();
    let key = |f: &FlameView| (view.round, f.bomb, f.at, f.quick);
    let keys: Vec<Key> = top.iter().map(|f| key(f)).collect();
    roster.sync(&mut props, &keys, |props, k| {
        let f = top.iter().find(|f| key(f) == k).unwrap();
        let kind = if f.quick { "pollen" } else { "fire" };
        // An arm that was stopped keeps its full width to the end.
        let next = tile(f.dir.offset(f.at, 1));
        let open = matches!(next, Tile::Floor);
        let part = match f.dir {
            Dir::Stay => "core",
            _ if f.tip && open => "end",
            _ => "arm",
        };
        let faces = ["a", "b"].map(|ab| {
            let name = format!("{kind}_{part}_{ab}");
            props.rig(&name, Look::LIGHT, Transform::default())
        });
        let root = props.group(&[faces[0].root, faces[1].root]);
        Flicker { root, faces }
    });
    for f in &top {
        let flicker = roster.get(key(f));
        let age = f.age * 60.;
        // The front of the fire takes about half a tick for each cell.
        let front = (age - 0.55 * f.reach as f32).max(0.);
        let mut pose = props.kit.clip("blaze").sample(front);
        let turn: f32 = match f.dir {
            Dir::Stay | Dir::Right => 0.,
            Dir::Up => 90.,
            Dir::Left => 180.,
            Dir::Down => -90.,
        };
        // No gaps between the cells: danger is one unbroken shape. It thins
        // out only across the arm and in height.
        pose.fill(1, f.dir == Dir::Stay);
        let mut place = Transform::from_translation(view.tile(f.at, 0.02));
        place.rotation = Quat::from_rotation_y(turn.to_radians());
        // Neighbours lick at different heights.
        let lick = 1. + 0.09 * ((f.at[0] * 5 + f.at[1] * 3) as f32 + age * 0.9).sin();
        place.scale.y = lick;
        props.put(flicker.root, place);
        let face = ((age / 3.) as i32 + f.at[0] + f.at[1]).rem_euclid(2) as usize;
        for (i, rig) in flicker.faces.iter().enumerate() {
            props.pose(rig, &pose);
            props.show(rig.root, i == face);
        }
    }
    for f in &shown {
        let (age, left) = (f.age * 60., f.left * 60.);
        let force = (0.75 + 0.5 * (1. - age / 5.).max(0.)) * (0.35 + left / 7.).min(1.);
        let color = if f.quick {
            Vec3::new(0.2, 0.38, 0.14)
        } else {
            Vec3::new(1., 0.5, 0.16)
        };
        // Keep the reflected light close to the flame on glazed tiles.
        let glazed = !view.features.curtains.is_empty();
        glow.lamp(
            view.tile(f.at, 0.).xz(),
            Vec2::splat(0.4),
            color * force * if glazed { 0.67 } else { 1. },
            if glazed { 1.31 } else { 1.7 },
        );
    }
    // Single tongues on a burning box.
    let burning: Vec<_> = view
        .burning
        .iter()
        .filter(|_| ordinary)
        .flat_map(|b| (0..5).map(move |i| (round, b.0, i)))
        .collect();
    tongues.sync(&mut props, &burning, |props, (_, p, i)| {
        let kind = if shown.iter().any(|f| f.at == p && !f.quick) {
            ["flame_m", "flame_l"][i as usize % 2]
        } else {
            ["pollen_end_a", "spore"][i as usize % 2]
        };
        props.rig(kind, Look::LIGHT, Transform::default())
    });
    if !ordinary {
        return;
    }
    for &(p, left) in &view.burning {
        for i in 0..5u8 {
            let rig = tongues.get((view.round, p, i));
            let a = i as f32 * 1.2566 + 0.5;
            let beat = 0.8 + 0.35 * ((left * 60. + i as f32 * 5.) * 0.8).sin();
            let small = if rig.model.name.starts_with("pollen") {
                0.3
            } else {
                1.
            };
            let up = if i % 2 == 0 { 0.1 } else { 0.42 };
            let place = Transform::from_translation(
                view.tile(p, up) + Vec3::new(a.sin(), 0., a.cos()) * 0.37,
            )
            .with_scale(Vec3::new(1., beat, 1.) * small * (left * 14.).clamp(0.3, 1.));
            props.put(rig.root, place);
        }
    }
}
