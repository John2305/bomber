//! Reads the movements of `assets/voxel/anim` and works out where every part
//! of a model goes. The format is described in `assets/voxel/README.md`.
use crate::voxel::{Model, TILE};
use bevy::prelude::*;
use std::{collections::HashMap, f32::consts::PI, path::Path};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ease {
    Smooth,
    Linear,
    In,
    Out,
    Step,
}
#[derive(Clone, Copy, Debug)]
struct Key {
    tick: f32,
    value: Vec3,
    ease: Ease,
}
const ROT: usize = 0;
const POS: usize = 1;
const SCALE: usize = 2;
fn rest(channel: usize) -> Vec3 {
    if channel == SCALE {
        Vec3::ONE
    } else {
        Vec3::ZERO
    }
}
#[derive(Clone, Debug)]
struct Track {
    /// 0 is the whole model, then its parts in order.
    part: usize,
    channel: usize,
    keys: Vec<Key>,
}
#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub length: f32,
    pub looped: bool,
    /// Replaces only the parts it names.
    pub over: bool,
    /// Cubes covered on foot in one loop.
    pub stride: f32,
    tracks: Vec<Track>,
}
/// Rotation in degrees, shift in cubes and scale of every part. Index 0 moves
/// the whole model. Empty means at rest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pose(Vec<[Option<Vec3>; 3]>);

impl Clip {
    pub fn sample(&self, tick: f32) -> Pose {
        let tick = if self.looped {
            tick.rem_euclid(self.length)
        } else {
            tick.clamp(0., self.length)
        };
        let mut pose = Pose::default();
        for t in &self.tracks {
            pose.entry(t.part)[t.channel] = Some(self.value(&t.keys, tick));
        }
        pose
    }
    fn value(&self, keys: &[Key], mut tick: f32) -> Vec3 {
        let last = keys.len() - 1;
        let (a, b, span) = match keys.iter().position(|k| k.tick > tick) {
            None if !self.looped => return keys[last].value,
            Some(0) if !self.looped => return keys[0].value,
            None => (last, 0, self.length - keys[last].tick + keys[0].tick),
            Some(0) => {
                tick += self.length;
                (last, 0, self.length - keys[last].tick + keys[0].tick)
            }
            Some(i) => (i - 1, i, keys[i].tick - keys[i - 1].tick),
        };
        let t = if span > 0. {
            (tick - keys[a].tick) / span
        } else {
            1.
        };
        let t = match keys[b].ease {
            Ease::Smooth => t * t * (3. - 2. * t),
            Ease::Linear => t,
            Ease::In => t * t,
            Ease::Out => 1. - (1. - t) * (1. - t),
            Ease::Step => 0.,
        };
        keys[a].value.lerp(keys[b].value, t)
    }
}
impl Pose {
    fn entry(&mut self, part: usize) -> &mut [Option<Vec3>; 3] {
        if self.0.len() <= part {
            self.0.resize(part + 1, [None; 3])
        }
        &mut self.0[part]
    }
    fn get(&self, part: usize) -> [Option<Vec3>; 3] {
        self.0.get(part).copied().unwrap_or_default()
    }
    /// Take over every part that the other pose mentions.
    pub fn cover(&mut self, over: &Pose) {
        for (i, move_) in over.0.iter().enumerate() {
            if move_.iter().any(Option::is_some) {
                *self.entry(i) = *move_;
            }
        }
    }
    /// From this pose (share 0) to the other one (share 1), for the moment
    /// between two clips. Hidden parts are never blended.
    pub fn blend(&self, to: &Pose, share: f32, model: &Model) -> Pose {
        let mut out = Pose::default();
        for i in 0..self.0.len().max(to.0.len()) {
            let (a, b) = (self.get(i), to.get(i));
            // A clip may name parts that this model does not have.
            if i > 0 && model.parts.get(i - 1).is_some_and(|p| p.hidden) {
                *out.entry(i) = b;
                continue;
            }
            for channel in 0..3 {
                if a[channel].is_none() && b[channel].is_none() {
                    continue;
                }
                let mut p = a[channel].unwrap_or(rest(channel));
                let q = b[channel].unwrap_or(rest(channel));
                if channel == ROT {
                    // Whole turns do not count.
                    p += ((q - p) / 360.).round() * 360.;
                }
                out.entry(i)[channel] = Some(p.lerp(q, share));
            }
        }
        out
    }
    /// Add to the rotation of a part, in degrees.
    pub fn turn(&mut self, part: usize, by: Vec3) {
        let v = &mut self.entry(part)[ROT];
        *v = Some(v.unwrap_or_default() + by);
    }
    pub fn shift(&mut self, part: usize, by: Vec3) {
        let v = &mut self.entry(part)[POS];
        *v = Some(v.unwrap_or_default() + by);
    }
    pub fn stretch(&mut self, part: usize, by: Vec3) {
        let v = &mut self.entry(part)[SCALE];
        *v = Some(v.unwrap_or(Vec3::ONE) * by);
    }
    /// Keep a part at least as wide as at rest along x, and along z if asked.
    pub fn fill(&mut self, part: usize, both: bool) {
        let v = &mut self.entry(part)[SCALE];
        let mut s = v.unwrap_or(Vec3::ONE);
        s.x = s.x.max(1.02);
        if both {
            s.z = s.z.max(1.02);
        }
        *v = Some(s);
    }
    /// Placement of the whole model around its foot.
    pub fn root(&self) -> Transform {
        self.place(0, Vec3::ZERO)
    }
    /// Placement of a part relative to its parent. None while it is hidden.
    pub fn part(&self, model: &Model, i: usize) -> Option<Transform> {
        let p = &model.parts[i];
        if p.hidden && self.get(i + 1)[SCALE].is_none() {
            return None;
        }
        Some(self.place(i + 1, p.joint))
    }
    fn place(&self, i: usize, joint: Vec3) -> Transform {
        let [rot, pos, scale] = self.get(i);
        let r = rot.unwrap_or_default() * PI / 180.;
        Transform {
            translation: (joint + pos.unwrap_or_default()) / TILE,
            rotation: Quat::from_euler(EulerRot::YXZ, r.y, r.x, r.z),
            // A scale of zero has no inverse.
            scale: scale.unwrap_or(Vec3::ONE).max(Vec3::splat(1e-4)),
        }
    }
}

/// All clips of one file, for models whose parts have these names.
pub struct Clips(HashMap<String, Clip>);
impl Clips {
    pub fn load(root: &Path, file: &str, parts: &[&str]) -> Result<Self, String> {
        let path = root.join("voxel/anim").join(file);
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text, parts).map_err(|e| format!("{}: {e}", path.display()))
    }
    pub fn parse(text: &str, parts: &[&str]) -> Result<Self, String> {
        let mut clips = HashMap::new();
        let mut name = String::new();
        let (mut tick, mut ease) = (0., Ease::Smooth);
        for (i, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap();
            let word: Vec<_> = line.split_whitespace().collect();
            let Some(&head) = word.first() else { continue };
            let fail = |why: &str| format!("line {}: {why}", i + 1);
            let number = |i: usize| -> Result<f32, String> {
                word.get(i)
                    .and_then(|w| w.parse().ok())
                    .ok_or_else(|| fail("number wanted"))
            };
            if head == "clip" {
                name = word.get(1).copied().unwrap_or_default().to_owned();
                clips.insert(name.clone(), Clip::default());
                continue;
            }
            let clip: &mut Clip = clips.get_mut(&name).ok_or_else(|| fail("no clip yet"))?;
            match head {
                "length" => clip.length = number(1)?,
                "stride" => clip.stride = number(1)?,
                "loop" => clip.looped = true,
                "over" => clip.over = true,
                "key" => {
                    tick = number(1)?;
                    ease = match word.get(2) {
                        None | Some(&"smooth") => Ease::Smooth,
                        Some(&"linear") => Ease::Linear,
                        Some(&"in") => Ease::In,
                        Some(&"out") => Ease::Out,
                        Some(&"step") => Ease::Step,
                        _ => return Err(fail("unknown ease")),
                    };
                }
                _ => {
                    let part = if head == "root" {
                        0
                    } else {
                        1 + parts
                            .iter()
                            .position(|p| *p == head)
                            .ok_or_else(|| fail(&format!("no part {head}")))?
                    };
                    let mut at = 1;
                    while at < word.len() {
                        let channel = match word[at] {
                            "rot" => ROT,
                            "pos" => POS,
                            "scale" => SCALE,
                            _ => return Err(fail("rot, pos or scale wanted")),
                        };
                        let count = word[at + 1..]
                            .iter()
                            .take_while(|w| w.parse::<f32>().is_ok())
                            .count();
                        let value = match count {
                            1 if channel == SCALE => Vec3::splat(number(at + 1)?),
                            3 => Vec3::new(number(at + 1)?, number(at + 2)?, number(at + 3)?),
                            _ => return Err(fail("three numbers wanted")),
                        };
                        at += count + 1;
                        let old = clip
                            .tracks
                            .iter()
                            .position(|t| (t.part, t.channel) == (part, channel));
                        let track = old.unwrap_or_else(|| {
                            clip.tracks.push(Track {
                                part,
                                channel,
                                keys: vec![],
                            });
                            clip.tracks.len() - 1
                        });
                        let keys = &mut clip.tracks[track].keys;
                        keys.retain(|k| k.tick != tick);
                        keys.push(Key { tick, value, ease });
                        keys.sort_by(|a, b| a.tick.total_cmp(&b.tick));
                    }
                }
            }
        }
        Ok(Self(clips))
    }
    pub fn get(&self, name: &str) -> &Clip {
        self.0
            .get(name)
            .unwrap_or_else(|| panic!("clip {name} is missing"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voxel::{Library, assets};

    fn names(m: &Model) -> Vec<&str> {
        m.parts.iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn all_movements_are_read_and_loops_close() {
        let library = Library::load(&assets()).unwrap();
        for who in ["tide", "star"] {
            let m = library.model(who);
            let clips = Clips::load(&assets(), &format!("{who}.txt"), &names(m)).unwrap();
            for name in [
                "idle", "walk", "place", "kick", "push", "throw", "win", "die", "spawn",
            ] {
                let c = clips.get(name);
                assert!(c.length > 0., "{who} {name}");
                if !c.looped {
                    continue;
                }
                let (a, b) = (c.sample(0.), c.sample(c.length - 1e-3));
                for i in 0..m.parts.len() {
                    let (Some(a), Some(b)) = (a.part(m, i), b.part(m, i)) else {
                        continue;
                    };
                    if m.parts[i].hidden {
                        continue;
                    }
                    let gap = a.translation.distance(b.translation) * TILE;
                    assert!(gap < 0.1, "{who} {name} {} jumps by {gap}", m.parts[i].name);
                    let turn = a.rotation.angle_between(b.rotation);
                    assert!(turn < 0.03, "{who} {name} {} turns", m.parts[i].name);
                }
            }
            assert!(clips.get("walk").stride > 20.);
        }
        let props = Clips::load(&assets(), "props.txt", &["main", "nut"]).unwrap();
        assert_eq!(props.get("blaze").length, 18.);
    }

    #[test]
    fn push_keeps_the_bow_clear_of_the_hair() {
        let library = Library::load(&assets()).unwrap();
        let m = library.model("tide");
        let names = names(m);
        let clips = Clips::load(&assets(), "tide.txt", &names).unwrap();
        let index = |name| names.iter().position(|&n| n == name).unwrap();
        let (bow, hair, head) = (index("bow"), index("hair"), index("head"));
        let (a, b) = (&m.parts[bow], &m.parts[hair]);
        let mut worst = [0; 3];
        for tick in 0..72 {
            for (i, yaw) in [-26., 0., 26.].into_iter().enumerate() {
                let mut p = clips.get("push").sample(tick as f32 * 0.5);
                p.turn(head + 1, Vec3::Y * yaw);
                // Both hang from the torso. Express the bow's occupied voxel
                // centres in the moving hair's local grid.
                let part = |id| p.part(m, id).unwrap().compute_affine();
                let relative = (part(head) * part(hair)).inverse() * part(bow);
                let mut hits = 0;
                for y in 0..a.size[1] {
                    for z in 0..a.size[2] {
                        for x in 0..a.size[0] {
                            if a.cell([x, y, z]) == 0 {
                                continue;
                            }
                            let local =
                                (Vec3::new(x as f32, y as f32, z as f32) + 0.5 - a.pivot) / TILE;
                            let grid = relative.transform_point3(local) * TILE + b.pivot;
                            hits += usize::from(b.cell(grid.floor().as_ivec3().to_array()) != 0);
                        }
                    }
                }
                worst[i] = worst[i].max(hits);
            }
        }
        println!("Max bow centres inside the hair during a push {worst:?}");
        assert_eq!(worst, [0; 3]);
    }

    /// While the body moves on by its stride, the standing foot stays put.
    #[test]
    fn feet_do_not_slide() {
        let library = Library::load(&assets()).unwrap();
        for who in ["tide", "star"] {
            let m = library.model(who);
            let names = names(m);
            let clips = Clips::load(&assets(), &format!("{who}.txt"), &names).unwrap();
            let c = clips.get("walk");
            let leg = names.iter().position(|n| *n == "leg_l").unwrap();
            // Middle of the sole, from the pivot of the leg.
            let sole = Vec3::new(0., -9., 1.) / TILE;
            let at = |tick: f32| {
                let place = c.sample(tick).part(m, leg).unwrap();
                place.transform_point(sole).z * TILE + tick / c.length * c.stride
            };
            for t in 0..11 {
                let slip = (at(t as f32 + 1.) - at(t as f32)).abs();
                assert!(slip < 0.8, "{who} slips by {slip} at {t}");
            }
        }
    }

    #[test]
    fn blending_ends_where_it_should() {
        let library = Library::load(&assets()).unwrap();
        // Only one of the pickups has the second part of this clip.
        let props = Clips::load(&assets(), "props.txt", &["main", "nut"]).unwrap();
        for name in ["item_bomb", "item_fire", "item_speed"] {
            let c = props.get("item");
            let pose = c.sample(3.).blend(&c.sample(40.), 0.5, library.model(name));
            assert!(pose.part(library.model(name), 0).is_some());
        }
        let m = library.model("tide");
        let clips = Clips::load(&assets(), "tide.txt", &names(m)).unwrap();
        let (a, b) = (clips.get("walk").sample(5.), clips.get("push").sample(9.));
        let end = a.blend(&b, 1., m);
        for i in 0..m.parts.len() {
            let (Some(p), Some(q)) = (end.part(m, i), b.part(m, i)) else {
                continue;
            };
            assert!(p.rotation.angle_between(q.rotation) < 0.01);
            assert!(p.translation.distance(q.translation) < 0.01);
        }
    }
}
