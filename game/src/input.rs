//! Keyboard state between two ticks. No press is lost and none waits longer
//! than the next tick. Held keys are tracked at all times, also in menus.
use bevy::prelude::KeyCode;
use bomber_core::{Action, Dir};

/// Keys of the left and the right layout. Stay stands for the charge key.
const KEYS: [(KeyCode, usize, Dir); 10] = [
    (KeyCode::KeyW, 0, Dir::Up),
    (KeyCode::KeyA, 0, Dir::Left),
    (KeyCode::KeyS, 0, Dir::Down),
    (KeyCode::KeyD, 0, Dir::Right),
    (KeyCode::Space, 0, Dir::Stay),
    (KeyCode::ArrowUp, 1, Dir::Up),
    (KeyCode::ArrowLeft, 1, Dir::Left),
    (KeyCode::ArrowDown, 1, Dir::Down),
    (KeyCode::ArrowRight, 1, Dir::Right),
    (KeyCode::Enter, 1, Dir::Stay),
];
fn meaning(key: KeyCode) -> Option<(usize, Dir)> {
    KEYS.iter().find(|k| k.0 == key).map(|k| (k.1, k.2))
}

#[derive(Default)]
pub struct Keyboard {
    /// Keys that are down, oldest press first.
    held: Vec<KeyCode>,
    /// Presses since the last tick in order, including released ones.
    fresh: Vec<KeyCode>,
}
impl Keyboard {
    /// Follow one key. Presses count as input only while `live`.
    pub fn event(&mut self, key: KeyCode, pressed: bool, repeat: bool, live: bool) {
        if meaning(key).is_none() || pressed && self.held.contains(&key) {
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
        self.held.retain(|&k| down(k));
        for (key, ..) in KEYS {
            if down(key) && !self.held.contains(&key) {
                self.held.push(key)
            }
        }
    }
    pub fn held(&self, key: KeyCode) -> bool {
        self.held.contains(&key)
    }
    /// Visual intent before the next simulation step. Reading it consumes nothing.
    pub fn intent(&self, layouts: [usize; 2], seat: usize) -> (Dir, bool) {
        let mut dir = Dir::Stay;
        let mut bomb = false;
        for (which, action) in self.fresh.iter().filter_map(|&key| meaning(key)) {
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
                let mine = |key: &KeyCode| {
                    meaning(*key)
                        .filter(|v| owner[v.0] == seat)
                        .map(|v| (*key, v.1))
                };
                let steer = |key: &KeyCode| mine(key).filter(|v| v.1 != Dir::Stay);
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

/// Whether a key is physically down right now, independent of window focus.
#[cfg(windows)]
pub fn physically_down(key: KeyCode) -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetAsyncKeyState(key: i32) -> i16;
        fn MapVirtualKeyW(code: u32, kind: u32) -> u32;
    }
    // Letters are identified by position, like everywhere else in the game.
    let letter = |scan| unsafe { MapVirtualKeyW(scan, 3) as i32 };
    let code = match key {
        KeyCode::KeyW => letter(0x11),
        KeyCode::KeyA => letter(0x1e),
        KeyCode::KeyS => letter(0x1f),
        KeyCode::KeyD => letter(0x20),
        KeyCode::Space => 0x20,
        KeyCode::Enter => 0x0d,
        KeyCode::ArrowLeft => 0x25,
        KeyCode::ArrowUp => 0x26,
        KeyCode::ArrowRight => 0x27,
        KeyCode::ArrowDown => 0x28,
        _ => return false,
    };
    unsafe { GetAsyncKeyState(code) < 0 }
}
#[cfg(not(windows))]
pub fn physically_down(_: KeyCode) -> bool {
    false
}
