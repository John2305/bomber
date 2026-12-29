//! Small reactions layered on the breathing cycle. The supporting foot stays planted.
use super::*;

#[derive(Default)]
pub(super) struct Details {
    quiet: f32,
    still: f32,
    danger: f32,
    target: f32,
}

fn pulse(t: f32, a: f32, b: f32) -> f32 {
    let p = ((t - a) / (b - a)).clamp(0., 1.);
    (std::f32::consts::PI * p).sin().powi(2)
}

impl Details {
    pub(super) fn animate(
        &mut self,
        model: &Model,
        pose: &mut Pose,
        a: &ActorView,
        v: &Snapshot,
        turn: f32,
        ticks: f32,
    ) {
        let dt = ticks / 60.;
        let live = v.phase == Phase::Play && a.stance != Stance::Dead && a.stance != Stance::Win;
        if !live {
            *self = Self::default();
            return;
        }
        let rest = matches!(a.pose, crate::view::Pose::Stand) && a.intent == (Dir::Stay, false);
        let mut level = 0.;
        let mut direction = 0.;
        for b in &v.bombs {
            if b.left > 0.85 || matches!(b.flight, crate::view::Flight::Air { .. }) {
                continue;
            }
            let off = b.at - a.at;
            let near = ((1.85 - off.length()) / 0.85).clamp(0., 1.);
            let imminent = ((0.85 - b.left) / 0.48).clamp(0., 1.);
            let power = near * imminent * if b.quick { 0.42 } else { 1. };
            if power > level {
                level = power;
                direction = if off.length() > 0.1 {
                    // The regular side pose already leans toward the camera.
                    // Choose the shorter turn from the face, even when the
                    // feet point directly away from the charge.
                    let face = turn - 40. * turn.to_radians().sin();
                    wrap(off.x.atan2(off.y).to_degrees() - face).clamp(-88., 88.)
                } else {
                    0.
                };
            }
        }
        let ease = 1. - (-dt * 16.).exp();
        self.danger += (level - self.danger) * ease;
        self.target += (direction - self.target) * ease;
        if rest {
            self.quiet = a.stance_age.min(v.now);
        } else {
            self.quiet += dt;
        }
        let goal = if rest && level < 0.01 { 1. } else { 0. };
        self.still += (goal - self.still) * ease;
        let tense = self.danger;
        let cycle = (self.quiet + if a.role == 0 { 0. } else { 0.56 }) % 13.2;
        let (kind, t) = ((cycle / 4.4).floor() as usize, cycle % 4.4 - 2.55);
        let full = pulse(t, 0., 1.75) * self.still;
        let lift = pulse(t, 0.12, 1.15) * self.still;
        let bounce = (pulse(t, 0.12, 0.80) + pulse(t, 0.87, 1.45)) * self.still;
        let wave = (t * 14.).sin() * full;
        if tense < 0.002 && full < 0.002 {
            return;
        }
        for (j, p) in model.parts.iter().enumerate() {
            let part = j + 1;
            let name = p.name.as_str();
            match name {
                "body" => {
                    pose.shift(part, -Vec3::Y * 1.55 * tense);
                    pose.turn(part, Vec3::Y * (0.36 * self.target * tense));
                }
                "head" => {
                    pose.shift(part, -Vec3::Y * 0.65 * tense);
                    pose.turn(
                        part,
                        Vec3::new(12. * tense, 0.64 * self.target * tense, 3. * tense),
                    );
                }
                "arm_l" => pose.turn(part, Vec3::new(-21., 0., 31.) * tense),
                "arm_r" => pose.turn(part, Vec3::new(-21., 0., -31.) * tense),
                _ => (),
            }
            if full < 0.002 {
                continue;
            }
            let sign = if name.ends_with("_l") { 1. } else { -1. };
            match (a.role, kind, name) {
                // A broad wave, a little stretch, then two impatient stamps.
                (0, 0, "head") => pose.turn(part, Vec3::new(-5., -14., -14.) * full),
                (0, 0, "arm_l") => {
                    pose.shift(part, Vec3::new(1.1, 0., 2.6) * full);
                    pose.turn(
                        part,
                        Vec3::new(-42. * full, -28. * full, 77. * full + 19. * wave),
                    )
                }
                (0, 0, "body") => pose.turn(part, Vec3::Z * (-6. * full)),
                (0, 1, "arm_l" | "arm_r") => {
                    pose.shift(part, Vec3::new(1.5 * sign, 0., 2.8) * full);
                    pose.turn(part, Vec3::new(-40., -15. * sign, 69. * sign) * full)
                }
                (0, 1, "head") => pose.turn(part, Vec3::new(-15., 16., 0.) * lift),
                (0, 1, "body") => pose.shift(part, Vec3::Y * 1.3 * full),
                (0, 1, "bow") => pose.turn(part, Vec3::Z * 13. * wave),
                (0, 2, "leg_r") => {
                    pose.shift(part, Vec3::new(-1.2, 3.6, 2.) * bounce);
                    pose.turn(part, -Vec3::X * 36. * bounce);
                }
                (0, 2, "body") => {
                    pose.turn(part, Vec3::Z * (-6. * full));
                    pose.shift(part, -Vec3::Y * 0.9 * bounce);
                }
                (0, 2, "head") => pose.turn(part, Vec3::new(15., -23., 3.) * full),
                // Raise the satellite, check both shoulders, then shake the cape out.
                (_, 0, "hole") => {
                    pose.shift(part, Vec3::new(2., 8., 1.) * full);
                    pose.turn(part, Vec3::Z * 52. * lift);
                }
                (_, 0, "head") => pose.turn(part, Vec3::new(-14., -26., -7.) * full),
                (_, 0, "arm_r") => pose.turn(part, Vec3::new(-55., 0., -46.) * full),
                (_, 1, "head") => pose.turn(
                    part,
                    Vec3::new(
                        4. * full,
                        44. * (lift - pulse(t, 0.72, 1.68) * self.still),
                        8. * bounce,
                    ),
                ),
                (_, 1, "body") => pose.turn(part, Vec3::Y * (34. * lift - 17. * full)),
                (_, 1, "tail_l" | "tail_r") => pose.turn(part, Vec3::Z * sign * 21. * bounce),
                (_, 2, "arm_l" | "arm_r") => pose.turn(
                    part,
                    Vec3::new(-32. * lift, -18. * sign * bounce, sign * 64. * bounce),
                ),
                (_, 2, "body") => {
                    pose.turn(part, Vec3::Y * (32. * full));
                    pose.shift(part, Vec3::Y * (1.6 * bounce));
                }
                (_, 2, "cape" | "coat_l" | "coat_r") => pose.turn(part, Vec3::X * 33. * bounce),
                (_, 2, "head") => pose.turn(part, Vec3::new(7. * bounce, 0., -11. * full)),
                _ => (),
            }
        }
    }
}

#[cfg(test)]
mod checks {
    use super::*;
    use crate::voxel::Library;
    use bomber_core::{Action, Rules};

    fn setup() -> (Library, Session) {
        let mut s = Session::with(
            Rules::default(),
            toml::from_str(include_str!("../../../config/zh.toml")).unwrap(),
            vec![],
            7,
        );
        s.pages.clear();
        s.phase = Phase::Play;
        (Library::load(&assets()).unwrap(), s)
    }

    #[test]
    fn three_distinct_gestures_per_role_and_no_motion_on_a_paused_clock() {
        let (library, s) = setup();
        let mut v = s.snapshot();
        for (i, role) in CAST.iter().enumerate() {
            let model = library.model(role);
            let mut samples = vec![];
            let mut details = Details::default();
            for n in 0..3 {
                let t = 3.19 + 4.4 * n as f32 - if i == 0 { 0. } else { 0.56 };
                v.now = t;
                let mut a = v.actors[i].clone();
                a.role = i;
                a.stance_age = t;
                let mut pose = Pose::default();
                details.animate(model, &mut pose, &a, &v, 0., 12.);
                let mut still = Pose::default();
                details.animate(model, &mut still, &a, &v, 0., 0.);
                let base = Pose::default();
                let changes: Vec<_> = (0..model.parts.len())
                    .filter(|&j| {
                        assert_eq!(pose.part(model, j), still.part(model, j));
                        pose.part(model, j) != base.part(model, j)
                    })
                    .collect();
                assert!(!changes.is_empty());
                assert!(!samples.contains(&changes));
                samples.push(changes);
            }
        }
    }
    #[test]
    fn only_imminent_nearby_charges_draw_attention() {
        let (library, mut s) = setup();
        s.world.step(&[Action {
            bomb: true,
            ..default()
        }]);
        s.previous = s.world.clone();
        let mut v = s.snapshot();
        let mut details = Details::default();
        let a = v.actors[0].clone();
        let model = library.model(CAST[0]);
        for (gap, left, near) in [(1., 1., false), (2., 0.4, false), (1., 0.4, true)] {
            v.bombs[0].at = a.at + Vec2::X * gap;
            v.bombs[0].left = left;
            v.bombs[0].quick = false;
            details.animate(model, &mut Pose::default(), &a, &v, 0., 15.);
            assert_eq!(details.danger > 0.8, near);
            assert_eq!(details.target > 10., near);
            if near {
                // Facing left while the charge sits on the right.
                let mut reverse = Details::default();
                reverse.animate(model, &mut Pose::default(), &a, &v, -90., 15.);
                assert!(reverse.target > 75.);
            }
        }
    }
}
