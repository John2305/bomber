//! Local input between two ticks. No press is lost and none waits longer
//! than the next tick. Held keys are tracked at all times, also in menus.
use crate::bindings::DEFAULTS;
pub use crate::bindings::physically_down;
use bevy::prelude::KeyCode;
use bomber_core::{Action, Dir};

pub(crate) mod pad_port;

// An unplug or a keyboard release must not cancel the other device.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Switch {
    Key(KeyCode),
    Pad(usize, usize),
}

/// Each layout has four directions and a charge key.
const ACTIONS: [Dir; 5] = [Dir::Up, Dir::Left, Dir::Down, Dir::Right, Dir::Stay];

pub struct Keyboard {
    bindings: [KeyCode; 10],
    /// Keys that are down, oldest press first.
    held: Vec<Switch>,
    /// Presses since the last tick in order, including released ones.
    fresh: Vec<Switch>,
}
impl Default for Keyboard {
    fn default() -> Self {
        Self {
            bindings: DEFAULTS,
            held: vec![],
            fresh: vec![],
        }
    }
}
impl Keyboard {
    pub fn bind(&mut self, keys: [KeyCode; 10]) {
        self.bindings = keys;
        self.held.retain(|k| matches!(k, Switch::Pad(..)));
        self.flush();
    }
    fn meaning(&self, button: Switch) -> Option<(usize, Dir)> {
        let key = match button {
            Switch::Pad(player, index) => return Some((player, ACTIONS[index])),
            Switch::Key(key) => key,
        };
        self.bindings
            .iter()
            .position(|k| *k == key)
            .map(|i| (i / 5, ACTIONS[i % 5]))
    }
    /// Follow one key. Presses count as input only while `live`.
    pub fn event(&mut self, key: KeyCode, pressed: bool, repeat: bool, live: bool) {
        self.track(Switch::Key(key), pressed, repeat, live)
    }
    pub fn layout(&self, key: KeyCode) -> Option<usize> {
        self.meaning(Switch::Key(key)).map(|(i, _)| i)
    }
    pub fn pad(&mut self, player: usize, index: usize, pressed: bool, live: bool) {
        self.track(Switch::Pad(player, index), pressed, false, live)
    }
    pub fn release_pad(&mut self, player: usize) {
        let keep = |k: &Switch| !matches!(*k, Switch::Pad(p, _) if p == player);
        self.held.retain(keep);
        self.fresh.retain(keep);
    }
    fn track(&mut self, key: Switch, pressed: bool, repeat: bool, live: bool) {
        if self.meaning(key).is_none() || pressed && self.held.contains(&key) {
            return;
        }
        self.held.retain(|&k| k != key);
        if pressed {
            self.held.push(key);
            // A repeat of an unknown key means that it went down elsewhere.
            if live && !repeat {
                self.fresh.push(key)
            }
        }
    }
    /// Adopt the physical state, for example when the window regains focus.
    pub fn sync(&mut self, down: impl Fn(KeyCode) -> bool) {
        self.held.retain(|&k| match k {
            Switch::Key(key) => down(key),
            Switch::Pad(..) => true,
        });
        for key in self.bindings {
            if down(key) && !self.held(key) {
                self.held.push(Switch::Key(key))
            }
        }
    }
    pub fn held(&self, key: KeyCode) -> bool {
        self.held.contains(&Switch::Key(key))
    }
    /// Visual intent before the next simulation step. Reading it consumes nothing.
    pub fn intent(&self, layouts: [usize; 2], seat: usize) -> (Dir, bool) {
        let mut dir = Dir::Stay;
        let mut bomb = false;
        for (which, action) in self.fresh.iter().filter_map(|&key| self.meaning(key)) {
            if layouts[which] != seat {
                continue;
            }
            if action == Dir::Stay {
                bomb = true
            } else {
                dir = action
            }
        }
        (dir, bomb)
    }
    /// Forget pending presses. Held keys stay held.
    pub fn flush(&mut self) {
        self.fresh.clear()
    }
    /// Input for one tick. `owner` names the seat that uses each layout.
    pub fn read(&mut self, owner: [usize; 2], seats: usize) -> Vec<Action> {
        let mut later = vec![];
        let actions = (0..seats)
            .map(|seat| {
                let mine = |key: &Switch| {
                    self.meaning(*key)
                        .filter(|v| owner[v.0] == seat)
                        .map(|v| (*key, v.1))
                };
                let steer = |key: &Switch| mine(key).filter(|v| v.1 != Dir::Stay);
                // Newest press first. A key tapped between two ticks still
                // steers for one tick, ahead of the keys held before it.
                let recent = self.fresh.iter().rev().filter_map(steer);
                let older = self
                    .held
                    .iter()
                    .rev()
                    .filter(|k| !self.fresh.contains(k))
                    .filter_map(steer);
                let dirs: Vec<Dir> = recent.chain(older).map(|v| v.1).collect();
                let dir = dirs.first().copied().unwrap_or_default();
                let alt = dirs
                    .iter()
                    .copied()
                    .find(|&d| d != dir && d != dir.opposite());
                let mut shots = self
                    .fresh
                    .iter()
                    .filter_map(mine)
                    .filter(|v| v.1 == Dir::Stay);
                let bomb = shots.next().is_some();
                later.extend(shots.map(|v| v.0));
                Action {
                    dir,
                    alt,
                    bomb,
                    forfeit: false,
                }
            })
            .collect();
        self.fresh = later;
        actions
    }
}
