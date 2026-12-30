//! The same stereo bus is used for replay prints and the device.
use std::{collections::HashMap, io, path::Path, sync::Arc};
pub const RATE: usize = 24000;
pub(super) const RESERVED_PUSH: &str = "reserved_push";
type Clip = Arc<Vec<f32>>;
#[derive(Default, Clone)]
pub struct Bank(HashMap<String, Clip>);
impl Bank {
    pub fn load(dir: &Path) -> io::Result<Self> {
        let mut tracks = HashMap::new();
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.extension().is_none_or(|s| s != "wav") {
                continue;
            }
            let bytes = std::fs::read(&path)?;
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let stereo = ["_menu", "_battle", "_tense"]
                .iter()
                .any(|suffix| name.ends_with(suffix));
            let bad =
                || io::Error::new(io::ErrorKind::InvalidData, format!("Invalid sound: {name}"));
            if bytes.len() < 48
                || &bytes[..4] != b"RIFF"
                || &bytes[8..16] != b"WAVEfmt "
                || &bytes[36..40] != b"data"
                || bytes[20..22] != 1u16.to_le_bytes()
                || bytes[22..24] != (1 + u16::from(stereo)).to_le_bytes()
                || bytes[24..28] != (RATE as u32).to_le_bytes()
                || bytes[34..36] != 16u16.to_le_bytes()
                || u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize
                    != bytes.len() - 44
                || (bytes.len() - 44) % (if stereo { 4 } else { 2 }) != 0
            {
                return Err(bad());
            }
            let pcm = bytes[44..]
                .chunks_exact(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.)
                .collect();
            tracks.insert(name, Arc::new(pcm));
        }
        Ok(Self(tracks))
    }
    fn beds(&self, keys: [&str; 3]) -> [Clip; 3] {
        let [mut menu, mut play, mut urgent] = keys.map(|key| self.clip(key));
        if menu.is_empty() {
            menu = self.clip("jungle_menu");
        }
        if play.is_empty() || play.len() != urgent.len() {
            play = self.clip("jungle_battle");
            urgent = self.clip("jungle_tense");
        }
        [menu, play, urgent]
    }
    pub fn clip(&self, key: &str) -> Clip {
        // The reserved-key warning reuses the actor's push sample.
        let key = if key == RESERVED_PUSH { "push" } else { key };
        self.0.get(key).cloned().unwrap_or_default()
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Bed {
    pub menu: f32,
    pub battle: f32,
    pub tense: f32,
    pub music: f32,
    pub effects: f32,
    pub pause: bool,
}
#[derive(Clone, Debug)]
pub struct Hit {
    pub name: String,
    pub pan: f32,
    pub gain: f32,
    pub rate: f32,
}
struct Voice {
    clip: Clip,
    index: f32,
    step: f32,
    gains: [f32; 2],
    level: f32,
    menu: bool,
    boom: bool,
    death: bool,
    clock: bool,
}

pub struct Mixer {
    bank: Bank,
    music: [Clip; 3],
    cursor: [usize; 2],
    weights: [f32; 3],
    voices: Vec<Voice>,
    bed: Bed,
    duck: f32,
    volume: [f32; 2],
    impact: f32,
    action_gain: f32,
    running: f32,
}
impl Mixer {
    pub fn new(bank: Bank, keys: [&str; 3]) -> Self {
        Self {
            music: bank.beds(keys),
            bank,
            cursor: [0; 2],
            weights: [0.; 3],
            voices: Vec::with_capacity(48),
            bed: Bed::default(),
            duck: 0.,
            volume: [0.; 2],
            impact: 1.,
            action_gain: 1.,
            running: 1.,
        }
    }
    pub fn switch(&mut self, keys: [&str; 3]) {
        let next = self.bank.beds(keys);
        // Browsing the boards should not restart a shared menu score.
        if !Arc::ptr_eq(&self.music[0], &next[0]) {
            self.cursor[0] = 0;
            self.weights[0] = 0.;
        }
        if !Arc::ptr_eq(&self.music[1], &next[1]) {
            self.cursor[1] = 0;
            self.weights[1] = 0.;
            self.weights[2] = 0.;
        }
        self.music = next;
    }
    pub fn push(&mut self, bed: Bed, hits: impl IntoIterator<Item = Hit>) {
        self.bed = bed;
        for mut hit in hits {
            let clip = self.bank.clip(&hit.name);
            if clip.is_empty() {
                continue;
            }
            let menu = hit.name.starts_with("editor_")
                || matches!(
                    hit.name.as_str(),
                    "menu" | "change" | "confirm" | "back" | RESERVED_PUSH
                );
            // Rapid adjustment can overlap the previous tap. Leave the
            // confirmation and back cues at their normal levels.
            if matches!(hit.name.as_str(), "menu" | "change")
                && self
                    .voices
                    .iter()
                    .any(|v| v.menu && v.index < RATE as f32 * 0.21)
            {
                hit.gain *= 0.63;
            }
            let x = hit.pan.clamp(-1., 1.);
            let gains = [(1. - x) * 0.5, (1. + x) * 0.5].map(|v| v.sqrt() * hit.gain);
            if self.voices.len() >= 48 {
                let weakest = self
                    .voices
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| a.level.total_cmp(&b.level))
                    .unwrap()
                    .0;
                if self.voices[weakest].level > hit.gain {
                    continue;
                }
                self.voices.swap_remove(weakest);
            }
            self.voices.push(Voice {
                clip,
                index: 0.,
                step: hit.rate,
                gains,
                level: hit.gain,
                menu,
                boom: hit.name.starts_with("blast_") || hit.name == "chain",
                death: hit.name == "death",
                clock: matches!(hit.name.as_str(), "duel_tick" | "duel_final" | "duel_extra"),
            });
        }
    }
    pub fn next_frame(&mut self) -> [f32; 2] {
        let mut fx = [0.; 2];
        let mut song = [0.; 2];
        let paused = self.bed.pause;
        self.running += (if paused { 0. } else { 1. } - self.running) * 0.024;
        let mut charge = 0.;
        let mut explosions = [0.; 2];
        let mut clock = [0.; 2];
        let mut ticking = false;
        let mut fell = false;
        self.voices.retain_mut(|v| {
            if !v.menu && paused && self.running < 0.0001 {
                return true;
            }
            let i = v.index as usize;
            if i + 1 >= v.clip.len() {
                return false;
            }
            let x = v.clip[i] + (v.clip[i + 1] - v.clip[i]) * (v.index - i as f32);
            let x = x * if v.menu { 1. } else { self.running };
            if v.death && v.index < (RATE as f32 * 0.54) {
                fell = true;
            }
            let bus = if v.clock {
                ticking |= i < (RATE as f32 * 0.135) as usize;
                &mut clock
            } else if v.boom {
                if v.index < RATE as f32 * 0.28 {
                    charge += 0.5f32;
                }
                &mut explosions
            } else {
                &mut fx
            };
            bus[0] += x * v.gains[0];
            bus[1] += x * v.gains[1];
            v.index += v.step;
            v.level *= 0.99986;
            true
        });
        let target = if fell { 0.48 } else { 1. } / charge.max(1.).sqrt();
        self.impact += (target - self.impact) * if target < self.impact { 0.018 } else { 0.00067 };
        // Give the time signal room even on a frame with a gust and a chain.
        // Smooth both edges and keep the whole mix on the effects control.
        let target = if ticking { 0.46 } else { 1. };
        self.action_gain += (target - self.action_gain) * if ticking { 0.019 } else { 0.00056 };
        for c in 0..2 {
            fx[c] = clock[c] + (fx[c] + explosions[c] * self.impact) * self.action_gain;
        }
        for (i, target) in [self.bed.menu, self.bed.battle, self.bed.tense]
            .into_iter()
            .enumerate()
        {
            self.weights[i] += (target - self.weights[i]) * 0.00032;
            let cursor = self.cursor[i.min(1)];
            let clip = &self.music[i];
            if clip.is_empty() {
                continue;
            }
            for ch in 0..2 {
                song[ch] += clip[(cursor + ch) % clip.len()] * self.weights[i];
            }
        }
        if self.weights[0] > 0.0001 {
            self.cursor[0] = self.cursor[0].wrapping_add(2)
        }
        if self.weights[1] > 0.0001 && self.running > 0.0001 {
            self.cursor[1] = self.cursor[1].wrapping_add(2)
        }
        song = song.map(|x| x * self.running);
        for (v, target) in self
            .volume
            .iter_mut()
            .zip([self.bed.music, self.bed.effects])
        {
            *v += (target - *v) * 0.006;
        }
        let excite = fx[0].abs().max(fx[1].abs()) * self.volume[1];
        self.duck = (self.duck * 0.99962).max(excite);
        let bg = self.volume[0] * 0.60 / (1. + 1.8 * self.duck);
        let mut out = [0.; 2];
        for c in 0..2 {
            let raw = fx[c] * self.volume[1] + song[c] * bg;
            out[c] = 0.93 * (raw / 0.93).tanh();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_clock_cuts_through_a_blast_and_gust_then_restores_the_action() {
        let mut bank = Bank::default();
        for key in ["blast_1_0", "breeze", "duel_final"] {
            bank.0.insert(key.into(), Arc::new(vec![0.2; RATE]));
        }
        let mut mixer = Mixer::new(bank, [""; 3]);
        let hit = |name: &str, pan: f32| Hit {
            name: name.into(),
            pan,
            gain: 1.,
            rate: 1.,
        };
        let bed = Bed {
            effects: 1.,
            ..Default::default()
        };
        mixer.push(
            bed,
            [
                hit("blast_1_0", -1.),
                hit("breeze", -1.),
                hit("duel_final", 1.),
            ],
        );
        for _ in 0..RATE / 10 {
            mixer.next_frame();
        }
        let [action, clock] = mixer.next_frame();
        assert!(clock > 0.18 && action < clock && action > 0.15);
        for _ in 0..RATE / 3 {
            mixer.next_frame();
        }
        let [action, clock] = mixer.next_frame();
        assert!(action > 1.8 * clock);
        mixer.push(Bed::default(), []);
        for _ in 0..RATE / 10 {
            mixer.next_frame();
        }
        assert!(mixer.next_frame().iter().all(|v| v.abs() < 0.0001));
    }

    #[test]
    fn paused_warnings_finish_without_restarting_the_actor_push() {
        let mut bank = Bank::default();
        bank.0.insert("push".into(), Arc::new(vec![0.25; 1024]));
        let mut mixer = Mixer::new(bank, [""; 3]);
        let hit = |name: &str| Hit {
            name: name.into(),
            pan: 0.,
            gain: 1.,
            rate: 1.,
        };
        let active = Bed {
            effects: 1.,
            ..Default::default()
        };
        let paused = Bed {
            pause: true,
            ..active
        };
        mixer.push(active, [hit("push")]);
        mixer.push(paused, []);
        for _ in 0..1024 {
            mixer.next_frame();
        }
        let frozen = mixer.voices[0].index;
        for _ in 0..12 {
            mixer.push(paused, [hit(RESERVED_PUSH)]);
            assert!(mixer.next_frame()[0] > 0.1);
            for _ in 1..1024 {
                mixer.next_frame();
            }
            assert_eq!(mixer.voices.len(), 1);
            assert_eq!(mixer.voices[0].index, frozen);
        }
        mixer.push(active, []);
        assert!(mixer.next_frame()[0] > 0.);
        assert_eq!(mixer.voices[0].index, frozen + 1.);
    }
    #[test]
    fn switching_boards_keeps_the_same_menu_playhead() {
        let bank = Bank::load(&crate::voxel::assets().join("sound")).unwrap();
        let mut m = Mixer::new(bank, ["jungle_menu", "jungle_battle", "jungle_tense"]);
        m.cursor = [1002, 1002];
        m.weights = [0.82, 0.18, 0.];
        m.switch(["jungle_menu", "post_office_battle", "post_office_tense"]);
        assert_eq!(m.cursor, [1002, 0]);
        assert_eq!(m.weights, [0.82, 0., 0.]);
        assert!(m.music[1].len() >= RATE * 120);
        assert_eq!(m.music[1].len(), m.music[2].len());
    }
    #[test]
    fn rapid_adjustments_are_quieter_until_the_row_is_confirmed() {
        let bank = Bank::load(&crate::voxel::assets().join("sound")).unwrap();
        let mut m = Mixer::new(bank, ["jungle_menu", "jungle_battle", "jungle_tense"]);
        let feed = |m: &mut Mixer, name: &str| {
            m.push(
                Bed::default(),
                [Hit {
                    name: name.into(),
                    pan: 0.,
                    gain: 1.,
                    rate: 1.,
                }],
            );
            m.voices.last().unwrap().level
        };
        assert_eq!(feed(&mut m, "menu"), 1.);
        for _ in 0..RATE / 8 {
            m.next_frame();
        }
        assert!(feed(&mut m, "change") < 0.7);
        assert_eq!(feed(&mut m, "confirm"), 1.);
        for _ in 0..RATE {
            m.next_frame();
        }
        assert_eq!(feed(&mut m, "change"), 1.);
    }
    #[test]
    fn chain_and_separation() {
        let bank = Bank::load(&crate::voxel::assets().join("sound")).unwrap();
        let keys = ["jungle_menu", "jungle_battle", "jungle_tense"];
        let tracks = keys.map(|k| bank.clip(k));
        assert!(tracks.iter().all(|v| v.len() > RATE * 120));
        assert_eq!(tracks[1].len(), tracks[2].len());
        let fallback = bank.beds(["missing_menu", "missing_battle", "missing_tense"]);
        for (planned, original) in fallback.iter().zip(tracks.iter()) {
            assert!(Arc::ptr_eq(planned, original));
        }
        let mut m = Mixer::new(bank, keys);
        let h = Hit {
            name: "blast_2_0".into(),
            pan: -1.,
            gain: 1.,
            rate: 1.,
        };
        m.push(
            Bed {
                effects: 1.,
                ..Default::default()
            },
            vec![h; 10],
        );
        let mut peak = 0f32;
        for _ in 0..RATE * 2 {
            let [l, r] = m.next_frame();
            assert!(l.is_finite() && l.abs() <= 0.931);
            assert_eq!(r, 0.);
            peak = peak.max(l.abs());
        }
        assert!(peak > 0.75);
        assert!(m.voices.is_empty());
    }
}
