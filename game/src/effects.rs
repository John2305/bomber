//! Loose cubes: dust, embers, smoke, splinters, leaves. Everything here is
//! only for the eye. What hurts is drawn by `flames`.
use crate::{
    scene::{Kit, Lens, Look, Props},
    session::{Phase, Session},
    shade::Glow,
    theme::Theme,
    view::{Happening, Snapshot, heading},
};
use bevy::prelude::*;
use bomber_core::{DIRS, EventKind, Kind};
use std::{cell::Cell, f32::consts::TAU};

thread_local!(static DICE: Cell<u64> = const { Cell::new(0x9e37_79b9_7f4a_7c15) });
/// From 0 to 1. Pictures only, the rules have their own dice.
pub fn chance() -> f32 {
    DICE.with(|d| {
        let mut x = d.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        d.set(x);
        (x >> 40) as f32 / (1u64 << 24) as f32
    })
}
fn between(a: f32, b: f32) -> f32 {
    a + (b - a) * chance()
}
fn around() -> Vec3 {
    let a = chance() * TAU;
    Vec3::new(a.cos(), 0., a.sin())
}

/// How the size changes over a life.
#[derive(Clone, Copy, PartialEq)]
enum Form {
    /// Shrinks from the start.
    Ember,
    /// Stays, then shrinks away.
    Chunk,
    /// Swells and dissolves.
    Smoke,
    /// Grows to its size and is gone.
    Wave,
}
#[derive(Clone)]
struct Grain {
    model: String,
    part: usize,
    shadow: bool,
    at: Vec3,
    speed: Vec3,
    turn: Quat,
    /// Axis times radians per second.
    spin: Vec3,
    size: f32,
    /// Seconds before it appears, and how long it lasts.
    delay: f32,
    life: f32,
    age: f32,
    gravity: f32,
    drag: f32,
    form: Form,
}
impl Grain {
    fn new(model: &str, at: Vec3, form: Form) -> Self {
        Self {
            model: model.into(),
            part: 0,
            shadow: false,
            at,
            speed: Vec3::ZERO,
            turn: Quat::from_rotation_y(chance() * TAU),
            spin: Vec3::ZERO,
            size: 1.,
            delay: 0.,
            life: 0.4,
            age: 0.,
            gravity: 0.,
            drag: 0.,
            form,
        }
    }
    fn scale(&self) -> f32 {
        let t = (self.age / self.life).clamp(0., 1.);
        let v = match self.form {
            Form::Ember => 1. - t * t,
            Form::Chunk => ((1. - t) / 0.35).min(1.),
            Form::Smoke => (0.35 + 2.6 * t).min(1.) * (1. - t * t),
            Form::Wave => 0.25 + 0.75 * (1. - (1. - t) * (1. - t)),
        };
        (self.size * v).max(1e-3)
    }
    fn place(&self) -> Transform {
        let mut place = Transform::from_translation(self.at).with_rotation(self.turn);
        let v = self.scale();
        place.scale = if self.form == Form::Wave {
            Vec3::new(v, 0.6, v)
        } else {
            Vec3::splat(v)
        };
        place
    }
}

/// All loose cubes on display.
#[derive(Resource, Default)]
pub struct Cloud {
    fresh: Vec<Grain>,
    live: Vec<(Option<Entity>, Grain)>,
    round: u64,
    clock: f32,
    /// Share of the grains that are drawn.
    density: f32,
    owed: f32,
}
impl Cloud {
    fn update_grains(
        &mut self,
        paused: bool,
        update: impl FnMut(&mut (Option<Entity>, Grain)) -> bool,
    ) {
        // Fuses and drifting leaves can emit on every render frame. Freeze
        // existing grains and discard those emissions while round time stops.
        if paused {
            self.fresh.clear();
            return;
        }
        let fresh = std::mem::take(&mut self.fresh);
        self.live.extend(fresh.into_iter().map(|g| (None, g)));
        self.live.retain_mut(update);
    }
    fn count(&self, n: usize) -> usize {
        ((n as f32 * self.density).round() as usize).max(1)
    }
    /// Dust that rolls away over the ground.
    pub fn dust(&mut self, at: Vec3, n: usize, force: f32) {
        for _ in 0..self.count(n) {
            let way = around();
            let kind = ["dust_s", "dust_s", "dust_m"][(chance() * 3.) as usize];
            let mut g = Grain::new(kind, at + way * between(0.1, 0.3), Form::Smoke);
            g.speed = way * between(0.6, 1.5) * force + Vec3::Y * between(0.2, 0.7);
            g.drag = 4.;
            g.size = between(0.5, 0.9);
            g.life = between(0.22, 0.42);
            self.fresh.push(g);
        }
    }
    /// A single tuft left behind by something that slides.
    pub fn trail(&mut self, at: Vec3, way: Vec3) {
        let side = way.cross(Vec3::Y) * between(-0.22, 0.22);
        let mut g = Grain::new("dust_s", at + side - way * 0.3, Form::Smoke);
        g.speed = -way * between(0.2, 0.9) + Vec3::Y * between(0.3, 0.8);
        g.drag = 3.;
        g.size = between(0.6, 1.1);
        g.life = between(0.25, 0.45);
        self.fresh.push(g);
    }
    /// Small bright cubes that jump up and fall.
    pub fn sparks(&mut self, kind: &str, at: Vec3, n: usize, out: f32, up: f32) {
        for _ in 0..self.count(n) {
            let mut g = Grain::new(kind, at, Form::Ember);
            g.speed = around() * between(0.3, 1.) * out + Vec3::Y * between(0.5, 1.) * up;
            g.gravity = 9.;
            g.spin = Vec3::new(chance(), chance(), chance()) * 14.;
            g.size = if kind.starts_with("mote") {
                between(1.6, 2.8)
            } else {
                between(0.5, 1.)
            };
            g.life = between(0.35, 0.65);
            self.fresh.push(g);
        }
    }
    fn wave(&mut self, model: &str, at: Vec3, size: f32, life: f32) {
        let mut g = Grain::new(model, at, Form::Wave);
        g.turn = Quat::IDENTITY;
        g.size = size;
        g.life = life;
        self.fresh.push(g);
    }
    /// A box falls into the chunks it was cut into.
    pub fn shatter(&mut self, kit: &Kit, name: &str, turn: i32, at: Vec3) {
        let model = format!("break_{name}");
        let round = Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_2);
        for (i, p) in kit.library.model(&model).parts.iter().enumerate() {
            let joint = p.joint / crate::voxel::TILE;
            let way = Vec3::new(joint.x, 0., joint.z).normalize_or_zero();
            let mut g = Grain::new(&model, at + round * joint, Form::Chunk);
            g.part = i;
            g.shadow = true;
            g.turn = round;
            g.speed = round * way * between(1.2, 2.7)
                + Vec3::new(between(-0.5, 0.5), between(2.5, 4.7), between(-0.5, 0.5));
            g.gravity = 14.;
            g.spin = Vec3::new(between(-9., 9.), between(-9., 9.), between(-9., 9.));
            g.life = between(0.46, 0.66);
            self.fresh.push(g);
        }
        self.dust(at + Vec3::Y * 0.1, 6, 1.);
    }
    fn shells(&mut self, kit: &Kit, name: &str, at: Vec3) {
        let model = format!("break_{name}");
        for (i, p) in kit.library.model(&model).parts.iter().enumerate() {
            let joint = p.joint / crate::voxel::TILE;
            let way = Vec3::new(joint.x, 0., joint.z).normalize_or(Vec3::X);
            let mut g = Grain::new(&model, at + joint * 0.68, Form::Chunk);
            g.part = i;
            g.size = 0.65;
            g.shadow = true;
            g.speed = way * between(1.3, 2.56) + Vec3::Y * between(1.5, 3.26);
            g.gravity = 15.;
            g.spin = Vec3::new(between(-12., 12.), between(-9., 9.), between(-12., 12.));
            g.life = between(0.39, 0.54);
            self.fresh.push(g);
        }
    }
    /// Something light rains on the winner.
    pub fn cheer(&mut self, kinds: &[String], at: Vec3, n: usize, spread: f32) {
        for i in 0..self.count(n) {
            let mut g = Grain::new(&kinds[i % kinds.len()], at, Form::Chunk);
            g.speed = around() * between(0.3, 1.) * spread + Vec3::Y * between(3., 6.5);
            g.gravity = 5.5;
            g.drag = 1.4;
            g.spin = Vec3::new(between(-6., 6.), between(-6., 6.), between(-6., 6.));
            g.size = if g.model.starts_with("mote") {
                2.4
            } else {
                1.3
            };
            g.life = between(1.1, 2.2);
            self.fresh.push(g);
        }
    }
    /// Something light sails over the field every other second.
    pub fn drift(&mut self, kinds: &[String], size: [i32; 2], dice: f32) {
        self.owed += dice * 0.012;
        if self.owed < 1. {
            return;
        }
        self.owed = 0.;
        let [w, h] = size.map(|v| v as f32 / 2.);
        let at = Vec3::new(between(-w - 3., w), 3.4, between(-h, h));
        let kind = &kinds[(chance() * kinds.len() as f32) as usize % kinds.len()];
        let mut g = Grain::new(kind, at, Form::Chunk);
        g.speed = Vec3::new(between(0.5, 1.1), -0.7, between(-0.1, 0.4));
        g.spin = Vec3::new(1.4, 2.1, 0.8);
        g.life = 4.6;
        self.fresh.push(g);
    }
    fn blast(&mut self, at: Vec3, quick: bool, arms: [i32; 4]) {
        let grain = if quick { "spore" } else { "ember" };
        for (dir, far) in DIRS.into_iter().zip(arms) {
            let way = heading(dir);
            // Grains run ahead of the arm and out over its end.
            for _ in 0..self.count(2 + 2 * far as usize) {
                let along = between(0.2, far as f32 + 0.3);
                let side = way.cross(Vec3::Y) * between(-0.35, 0.35);
                let mut g = Grain::new(grain, at + way * along + side, Form::Ember);
                g.at.y = between(0.3, 0.7);
                g.delay = along * 0.012;
                g.speed = way * between(0.5, 3.) + side * 3. + Vec3::Y * between(1.5, 4.2);
                g.gravity = if quick { 3. } else { 9. };
                g.drag = if quick { 2.5 } else { 0.5 };
                g.spin = Vec3::splat(between(-8., 8.));
                g.size = between(0.6, 1.4);
                g.life = between(0.35, 0.75);
                self.fresh.push(g);
            }
            // Smoke only once the fire is out.
            for i in i32::from(dir != DIRS[0])..=far {
                for _ in 0..self.count(if quick { 1 } else { 2 }) {
                    let spot = way * i as f32 + around() * between(0., 0.3);
                    let kind = if quick {
                        ["puff_s", "puff_m", "spore"][(chance() * 3.) as usize]
                    } else {
                        ["smoke_s", "smoke_m", "smoke_l"][(chance() * 3.) as usize]
                    };
                    let mut g = Grain::new(kind, at + spot, Form::Smoke);
                    g.at.y = between(0.1, 0.4);
                    g.delay = 0.27 + between(0., 0.09);
                    g.speed = Vec3::new(0.35, between(0.7, 1.5), between(-0.2, 0.2));
                    g.drag = 0.8;
                    g.size = between(0.5, 0.95);
                    g.life = between(0.35, 0.7);
                    self.fresh.push(g);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    view: Res<Snapshot>,
    s: Res<Session>,
    theme: Res<Theme>,
    time: Res<Time<Real>>,
    mut happenings: MessageReader<Happening>,
    mut props: Props,
    mut cloud: ResMut<Cloud>,
    mut lens: ResMut<Lens>,
    mut glow: ResMut<Glow>,
    // Flashes of light: place, color, strength, age.
    mut flashes: Local<Vec<(Vec3, Vec3, f32)>>,
) {
    let cloud = &mut *cloud;
    cloud.density = s.settings.quality.density();
    if cloud.round != view.round {
        for (e, _) in cloud.live.drain(..) {
            if let Some(e) = e {
                props.despawn(e)
            }
        }
        cloud.fresh.clear();
        flashes.clear();
        cloud.round = view.round;
        cloud.clock = view.clock;
    }
    let role = |seat: Option<usize>| seat.map_or(0, |i| s.roles[i]);
    for Happening { round, event: e } in happenings.read() {
        if *round != view.round {
            continue;
        }
        let at = view.ground(view.cells(e.px, e.py), 0.);
        let quick = e.quick == Some(true);
        let way = e.dir.map_or(Vec3::ZERO, heading);
        match e.kind {
            EventKind::Start | EventKind::Warning | EventKind::Thorn => (),
            EventKind::EggLand => {
                let p = [e.x, e.y];
                let high = crate::eggs::catch_height(&view, p);
                let at = at.with_y(high);
                let name = crate::arena::egg(&theme, view.scenery_seed, p);
                cloud.shells(&props.kit, name, at);
                cloud.sparks("mote_cream", at + Vec3::Y * 0.3, 7, 1.15, 2.6);
            }
            EventKind::EggFry => {
                cloud.sparks("mote_gold", at + Vec3::Y * 0.17, 5, 0.91, 1.47);
                cloud.dust(at + Vec3::Y * 0.25, 3, 0.64);
            }
            // New mechanisms draw on their own map layer.
            EventKind::Feature | EventKind::EggWarning => (),
            EventKind::Place => cloud.dust(at.with_y(0.05), 4, 0.6),
            EventKind::Throw => cloud.dust(at + way * 0.3 + Vec3::Y * 0.5, 5, 0.8),
            EventKind::Bounce => {
                cloud.dust(at.with_y(0.1), 5, 0.8);
                cloud.sparks("mote_gold", at.with_y(0.4), 5, 1.6, 2.5);
            }
            EventKind::Land => {
                cloud.dust(at.with_y(0.05), 9, 1.3);
                lens.shake = lens.shake.max(0.12);
            }
            EventKind::Kick => {
                cloud.dust(at - way * 0.4, 7, 0.9);
                let hit = at - way * 0.35 + Vec3::Y * 0.3;
                // Keep the contact visible above the foot, even when the
                // character is facing away. Three short chips follow the kick.
                let side = way.cross(Vec3::Y);
                for drift in [-1., 0., 1.] {
                    let mut chip = Grain::new("mote_cream", hit + Vec3::Y * 0.07, Form::Ember);
                    chip.speed = 3.1 * way + side * (drift * 3.6) + Vec3::Y * 1.8;
                    chip.size = 4.;
                    chip.life = 0.14;
                    chip.drag = 3.;
                    cloud.fresh.push(chip);
                }
                cloud.sparks("mote_cream", hit, 5, 2.2, 2.4);
                lens.shake = lens.shake.max(0.1);
            }
            EventKind::Stop => cloud.dust(at + way * 0.35, 6, 0.8),
            EventKind::Explode => {
                let arms = e.arms.unwrap_or_default();
                cloud.blast(at, quick, arms);
                let reach = arms.iter().sum::<i32>() as f32;
                // Several at once add up, but not without end.
                let push = if quick { 0.18 } else { 0.42 + 0.025 * reach };
                lens.shake = (lens.shake * lens.shake + push * push).sqrt().min(1.3);
                let color = if quick {
                    Vec3::new(0.5, 0.95, 0.4)
                } else {
                    lens.flash = (lens.flash + 0.012).min(0.03);
                    Vec3::new(1., 0.62, 0.25)
                };
                // The spray supplies its own blue reflection. Let the player
                // sheltering on the far side keep the color of their costume.
                let strength = match (view.features.spray.is_some(), quick) {
                    (true, true) => 0.25,
                    (true, false) => 0.82,
                    (false, true) => 0.5,
                    (false, false) => 1.9,
                };
                flashes.push((at, color * strength, 0.));
            }
            EventKind::Break => {
                cloud.sparks("ember", at.with_y(0.5), 5, 1.2, 3.);
            }
            EventKind::Reveal => {
                cloud.sparks("mote_gold", at.with_y(0.3), 9, 1.3, 4.);
            }
            EventKind::Pickup => {
                let kind = match e.item {
                    Some(Kind::Fire) => "mote_orange",
                    Some(Kind::Speed) => "mote_ice",
                    _ => "mote_cream",
                };
                cloud.sparks(kind, at.with_y(0.5), 14, 1.8, 4.2);
                cloud.sparks("mote_gold", at.with_y(0.9), 6, 1., 3.);
                cloud.wave("wave", at.with_y(0.1), 0.8, 0.22);
            }
            EventKind::Burn | EventKind::Dud => {
                for _ in 0..5 {
                    cloud.dust(at.with_y(0.2), 1, 0.5);
                }
            }
            EventKind::Death => {
                let kinds = [
                    ["mote_orange", "mote_teal", "mote_wine"],
                    ["mote_silver", "mote_ice", "mote_night"],
                ][role(e.seat) % 2];
                for kind in kinds {
                    cloud.sparks(kind, at.with_y(0.8), 9, 2.6, 5.);
                }
                cloud.dust(at.with_y(0.1), 12, 1.6);
                lens.shake = lens.shake.max(0.9);
                lens.flash = 0.06;
            }
            EventKind::End => {
                if e.seat.is_some() {
                    cloud.cheer(&theme.air.cheer, at.with_y(1.), 46, 2.6)
                }
            }
        }
    }
    let dt = if view.phase == Phase::Menu || s.page() == Some(crate::menu::Page::Result) {
        time.delta_secs().min(0.05)
    } else {
        (view.clock - cloud.clock).clamp(0., 0.1)
    };
    cloud.clock = view.clock;
    flashes.retain_mut(|(at, color, age)| {
        let left = 1. - *age / 0.16;
        glow.lamp(at.xz(), Vec2::splat(0.4), *color * left * left, 3.2);
        *age += dt;
        *age < 0.16
    });
    cloud.update_grains(s.paused, |(e, g)| {
        if g.delay > 0. {
            g.delay -= dt;
            return true;
        }
        g.age += dt;
        if g.age >= g.life {
            if let Some(e) = e {
                props.despawn(*e)
            }
            return false;
        }
        g.speed *= (-g.drag * dt).exp();
        g.speed.y -= g.gravity * dt;
        g.at += g.speed * dt;
        let floor = if g.form == Form::Wave { 0. } else { 0.05 };
        if g.at.y < floor && g.speed.y < 0. {
            g.at.y = floor;
            g.speed = Vec3::new(g.speed.x * 0.6, -g.speed.y * 0.35, g.speed.z * 0.6);
            g.spin *= 0.6;
        }
        let spin = g.spin * dt;
        if spin.length_squared() > 0. {
            g.turn = Quat::from_scaled_axis(spin) * g.turn;
        }
        let place = g.place();
        if let Some(e) = e {
            props.put(*e, place)
        } else {
            let look = if g.shadow { Look::LIVE } else { Look::LIGHT };
            *e = Some(props.piece(&g.model, g.part, 0, look, place));
        }
        true
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paused_frames_neither_spawn_nor_queue_grains() {
        let mut cloud = Cloud::default();
        cloud.wave("wave", Vec3::ZERO, 1., 0.2);
        cloud.update_grains(false, |_| true);
        for _ in 0..1800 {
            cloud.sparks("ember", Vec3::ZERO, 1, 0.7, 2.);
            cloud.update_grains(true, |_| panic!("paused grain advanced"));
        }
        assert!(cloud.fresh.is_empty());
        assert_eq!(cloud.live.len(), 1);
        cloud.sparks("ember", Vec3::ZERO, 1, 0.7, 2.);
        cloud.update_grains(false, |_| true);
        assert_eq!(cloud.live.len(), 2);
        assert_eq!(cloud.live[0].1.model, "wave");
        assert_eq!(cloud.live[1].1.model, "ember");
    }
}
