//! Store stable names, not indices into the current bot and board directories.
use super::*;
use crate::{bindings, language::Language};

impl Session {
    pub fn set_language(&mut self, lang: Language) {
        self.language = lang.labels(&self.local);
        self.characters = self.language["characters"]
            .split('|')
            .map(str::to_owned)
            .collect();
        self.settings.language = Some(lang);
    }
    pub fn key_name(&self, i: usize) -> &str {
        match self.settings.keys[i].as_str() {
            "Space" => &self.language["space"],
            "Enter" => &self.language["enter"],
            key => key,
        }
    }
    pub(super) fn restore(&mut self) {
        self.set_language(self.settings.language.unwrap_or_else(Language::system));
        self.keys
            .bind(bindings::decode(&self.settings.keys).unwrap_or(bindings::DEFAULTS));
        self.restore_match();
    }
    pub(super) fn restore_match(&mut self) {
        let last = self.settings.last.clone();
        let count = self.input.len();
        for (slot, name) in self.input.iter_mut().zip(&last.opponents) {
            if name.is_empty() {
                *slot = 0
            } else if let Some(i) = self.bots.iter().position(|b| b.name == *name) {
                *slot = i + 1
            }
        }
        if last.roles.len() == count
            && last.roles.iter().all(|&i| i < self.characters.len())
            && last
                .roles
                .iter()
                .enumerate()
                .all(|(i, r)| !last.roles[..i].contains(r))
        {
            self.roles = last.roles;
        }
        let r = &mut self.world.rules;
        if let Some(n) = last.wins.filter(|n| r.targets.contains(n)) {
            r.wins = n
        }
        if let Some(n) = last.minutes.filter(|n| r.durations.contains(n)) {
            r.minutes = n
        }
        if let Some(n) = last.fuse.filter(|n| r.fuses.contains(n)) {
            r.fuse = n
        }
        if let Some(on) = last.eggs {
            if on && r.egg_timing.is_none() {
                r.egg_timing = Rules::default().egg_timing;
            }
            r.eggs = on;
        }
        if let Some(on) = last.shrink {
            r.shrink = on
        }

        if last.board == "random" && !self.maps.is_empty() {
            self.random_map = true;
        } else if self.maps.contains(&last.board) && self.map != last.board {
            if let Err(e) = self.select_map(&last.board, false) {
                report(&e)
            }
        }
        if let Some(id @ ("treasure" | "sweep")) = last.mode.as_deref()
            && let Err(e) = self.select_map(id, false)
        {
            report(&e)
        }
    }
    pub(super) fn classic_options(&self, r: &mut Rules) {
        let last = &self.settings.last;
        r.minutes = last
            .minutes
            .filter(|n| r.durations.contains(n))
            .unwrap_or(self.base.minutes);
        r.shrink = last.shrink.unwrap_or(self.base.shrink);
        r.eggs = last.eggs.unwrap_or(self.base.eggs);
        if r.eggs && r.egg_timing.is_none() {
            r.egg_timing = Rules::default().egg_timing;
        }
    }
    pub(super) fn keep_classic(&mut self, board: String) {
        let last = &mut self.settings.last;
        let r = &self.world.rules;
        last.board = if self.random_map {
            "random".into()
        } else {
            board
        };
        last.minutes = Some(r.minutes);
        last.shrink = Some(r.shrink);
        last.eggs = Some(r.eggs);
    }
    pub(crate) fn remember(&mut self) {
        if !self.playback && !self.testing_map() {
            let special = self.world.rules.map.goal.is_some();
            if !special {
                self.keep_classic(self.map.clone());
            }
            let last = &mut self.settings.last;
            last.mode = special.then(|| self.map.clone());
            last.opponents = self
                .input
                .iter()
                .map(|&n| {
                    n.checked_sub(1)
                        .and_then(|i| self.bots.get(i))
                        .map(|b| b.name.clone())
                        .unwrap_or_default()
                })
                .collect();
            last.roles.clone_from(&self.roles);
            last.wins = Some(self.world.rules.wins);
            last.fuse = Some(self.world.rules.fuse);
        }
        self.store_settings();
    }
    pub(crate) fn capture_key(&mut self, key: KeyCode) {
        let Some(index) = self.binding else { return };
        if key == KeyCode::Escape {
            self.binding = None;
            self.rejected = false;
            self.cues.push(Cue::Back);
        } else if let Some(name) = bindings::name(key) {
            let keys = &mut self.settings.keys;
            if let Some(j) = keys.iter().position(|k| k == name) {
                keys.swap(j, index)
            } else {
                keys[index] = name.into()
            }
            self.keys
                .bind(bindings::decode(keys).expect("Unique controls"));
            self.binding = None;
            self.rejected = false;
            self.cues.push(Cue::Confirm);
            self.store_settings();
        } else {
            self.rejected = true;
            self.cues.push(Cue::Reserved);
        }
    }
    pub(crate) fn reset_keys(&mut self) {
        self.settings.keys = bindings::defaults();
        self.keys.bind(bindings::DEFAULTS);
        self.store_settings();
    }
}
