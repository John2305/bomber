//! Pickups travel from the board to the exact icon in the owning panel.
use super::*;
use crate::view::Happening;
use bomber_core::{EventKind, Kind};

#[derive(Component)]
pub struct Figure(pub usize, pub usize);

struct Parcel {
    at: Vec2,
    seat: usize,
    slot: usize,
    age: f32,
    arrived: bool,
    round: u64,
}

#[derive(Default)]
pub struct Queue {
    items: Vec<Parcel>,
    sheet: Option<Entity>,
}

fn to(seat: usize, i: usize, dots: f32, aspect: f32, columns: i32) -> Vec2 {
    let wide = dots * aspect * 0.5;
    let sign = if seat == 0 { -1. } else { 1. };
    if beside(aspect) {
        Vec2::new(sign * side_center(columns, wide) - 19., 9. + 20. * i as f32)
    } else {
        Vec2::new(
            sign * (wide - 84.) - 19. + 54. * (i % 2) as f32,
            -dots * 0.5 + 31. + 16. * (i / 2) as f32,
        )
    }
}
fn follow(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    let t = t.clamp(0., 1.);
    let bend = (b - a).length().min(110.) * 0.23;
    a.lerp(b, t * t * (3. - 2. * t)) - Vec2::Y * bend * 4. * t * (1. - t)
}
pub fn draw(
    mut draw: Draw,
    v: Res<Snapshot>,
    s: Res<Session>,
    time: Res<Time<Real>>,
    camera: Query<(&Camera, &GlobalTransform)>,
    figures: Query<(Entity, &Figure)>,
    mut events: MessageReader<Happening>,
    mut q: Local<Queue>,
) {
    let Ok((camera, eye)) = camera.get(draw.view.camera) else {
        return;
    };
    let Some(size) = camera.logical_target_size() else {
        return;
    };
    if size.min_element() <= 0. {
        return;
    }
    let aspect = size.x / size.y;
    let frame = Frame::field(v.size, aspect);
    let dots = 24. * frame.height.max(frame.width / aspect);
    let q = &mut *q;
    if let Some(old) = q.sheet.take() {
        draw.commands.entity(old).despawn();
    }
    q.items
        .retain(|e| e.round == v.round && e.age < 0.59 && v.phase != Phase::Menu);
    for h in events.read() {
        let e = &h.event;
        if h.round != v.round || e.kind != EventKind::Pickup {
            continue;
        }
        let (Some(seat), Some(kind)) = (e.seat, e.item) else {
            continue;
        };
        if seat >= s.roles.len() || seat >= 2 {
            continue;
        }
        let slot = match kind {
            Kind::Bomb => 0,
            Kind::Fire => 1,
            Kind::Speed => 2,
        };
        let start = v.ground(v.cells(e.px, e.py), 1.66);
        let Ok(pixel) = camera.world_to_viewport(eye, start) else {
            continue;
        };
        let at = (pixel - size * 0.5) / size.y;
        q.items.push(Parcel {
            at,
            seat,
            slot,
            age: 0.,
            round: v.round,
            arrived: false,
        });
    }
    if q.items.is_empty() {
        return;
    }
    let sheet = draw.sheet(100. / dots, 3);
    q.sheet = Some(sheet.root);
    for fly in &mut q.items {
        if !s.paused {
            fly.age += time.delta_secs().min(0.1);
        }
        let t = fly.age / 0.46;
        let role = s.roles[fly.seat];
        let a = fly.at * dots + Vec2::new(if fly.seat == 0 { -6. } else { 6. }, -4.);
        let b = to(fly.seat, fly.slot, dots, aspect, v.size[0]);
        if t >= 1. && !fly.arrived {
            fly.arrived = true;
            for (entity, stat) in &figures {
                if stat.0 == fly.seat && stat.1 == fly.slot {
                    draw.commands.entity(entity).insert(Pop(0., 0.48));
                }
            }
        }
        for j in (1..=4).rev() {
            let h = t - 0.07 * j as f32;
            if (0.0..1.).contains(&h) {
                let at = follow(a, b, h);
                let d = 4.3 - 0.68 * j as f32;
                let node = draw.node(sheet, at.x - d * 0.5, at.y - d * 0.5, d, d);
                let star = draw
                    .commands
                    .spawn((
                        node,
                        BackgroundColor(color(ROLES[role % 2])),
                        UiTransform {
                            rotation: Rot2::radians(0.785),
                            ..default()
                        },
                    ))
                    .id();
                draw.commands.entity(sheet.root).add_child(star);
            }
        }
        let at = follow(a, b, t);
        let size = if t < 1. {
            15. + 3. * t + 6. * (t * std::f32::consts::PI).sin()
        } else {
            18. + 4. * (1. - (fly.age - 0.46) / 0.13).max(0.)
        };
        let icon = ["item_bomb", "item_fire", "item_speed"][fly.slot];
        draw.icon(sheet, icon, at.x - size * 0.5, at.y - size * 0.5, size);
    }
}

#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn paths_end_on_the_correct_stat_across_aspect_ratios() {
        for aspect in [1.25, 1.33, 1.6, 16. / 9., 21. / 9.] {
            for size in [[11, 9], [13, 11], [17, 9]] {
                let frame = Frame::field(size, aspect);
                let dots = 24. * frame.height.max(frame.width / aspect);
                for seat in 0..2 {
                    for i in 0..3 {
                        let b = to(seat, i, dots, aspect, size[0]);
                        let a = Vec2::new(102., 65.);
                        assert_eq!(follow(a, b, 0.), a);
                        assert!(follow(a, b, 1.).distance(b) < 0.0001);
                        assert!(
                            b.x.abs() + 9. <= dots * aspect * 0.5 && b.y.abs() + 9. <= dots * 0.5
                        );
                        assert_eq!(b.x < 0., seat == 0);
                    }
                }
            }
        }
    }
}
