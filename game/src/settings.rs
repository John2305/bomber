//! Choices of the person at the keyboard, kept in `settings.toml`.
use crate::{bindings, language::Language};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MatchOptions {
    // Duels share the board but have an independent time limit.
    pub mode: Option<String>,
    pub duel_minutes: Option<u32>,
    pub board: String,
    pub opponents: Vec<String>,
    pub roles: Vec<usize>,
    pub wins: Option<u32>,
    pub minutes: Option<u32>,
    pub fuse: Option<u32>,
    pub shrink: Option<bool>,
    pub eggs: Option<bool>,
}

/// Loudest step of a volume.
pub const LOUD: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Low,
    Medium,
    High,
}
impl Quality {
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];
    /// Width of the shadow map.
    pub fn shadow(self) -> usize {
        [1024, 2048, 3072][self as usize]
    }
    /// Share of the loose cubes that are drawn.
    pub fn density(self) -> f32 {
        [0.45, 0.8, 1.][self as usize]
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub volume: u8,
    pub music: u8,
    pub effects: u8,
    pub fullscreen: bool,
    pub shake: bool,
    pub quality: Quality,
    pub language: Option<Language>,
    pub keys: [String; 10],
    pub last: MatchOptions,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 8,
            music: 6,
            effects: 8,
            fullscreen: true,
            shake: true,
            quality: Quality::High,
            language: None,
            keys: bindings::defaults(),
            last: MatchOptions::default(),
        }
    }
}
impl Settings {
    /// Falls back to the usual values, also for single missing ones.
    pub fn load(path: &Path) -> Self {
        let mut s: Self = std::fs::read_to_string(path)
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default();
        for v in [&mut s.volume, &mut s.music, &mut s.effects] {
            *v = (*v).min(LOUD);
        }
        if bindings::decode(&s.keys).is_none() {
            s.keys = bindings::defaults()
        }
        s
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, toml::to_string(self).unwrap())
    }
    /// Loudness from 0 to 1 of music and of everything else.
    pub fn gains(&self) -> [f32; 2] {
        // Steps are heard as even when the power grows with their square.
        let part = |v: u8| (v as f32 / LOUD as f32).powi(2);
        [self.music, self.effects].map(|v| part(v) * part(self.volume))
    }
}
