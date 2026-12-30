//! Port identity stays stable when the other controller comes and goes.
//! Menu commands never pass through the user's remappable keyboard bindings.
use super::*;
use crate::input::pad_port::poll;

const DPAD: [u16; 4] = [1, 4, 2, 8];
const MOVE: [KeyCode; 4] = [
    KeyCode::ArrowUp,
    KeyCode::ArrowLeft,
    KeyCode::ArrowDown,
    KeyCode::ArrowRight,
];
const START: u16 = 0x10;
const BACK: u16 = 0x20;
const LB: u16 = 0x100;
const RB: u16 = 0x200;
const A: u16 = 0x1000;
const B: u16 = 0x2000;
const X: u16 = 0x4000;
const Y: u16 = 0x8000;
const TRIGGER: u16 = 0x0400;
const LEFT_TRIGGER: u16 = 0x0800;

#[derive(Clone, Copy, Default)]
struct State {
    bits: u16,
    primary: Option<usize>,
}
impl State {
    fn read(self, sample: PadSample) -> Self {
        let mut bits = sample.buttons & !(TRIGGER | LEFT_TRIGGER);
        if sample.lt
            >= if self.bits & LEFT_TRIGGER == 0 {
                84
            } else {
                50
            }
        {
            bits |= LEFT_TRIGGER;
        }
        if sample.rt >= if self.bits & TRIGGER == 0 { 84 } else { 50 } {
            bits |= TRIGGER;
        }
        // Prefer a physical cross over either stick. Use two thresholds to keep
        // resting thumbs out of the input buffer. Keep the turn as a fallback
        // in the diagonal band and give the stronger axis the last press.
        let mut primary = None;
        if bits & 15 == 0 {
            let mut axes = [sample.lx as i32, sample.ly as i32];
            let right = [sample.rx as i32, sample.ry as i32];
            let strength = |[x, y]: [i32; 2]| x.abs().max(y.abs());
            if strength(right) > strength(axes) {
                axes = right;
            }
            let [x, y] = axes;
            let mag = [y, -x, -y, x];
            let peak = strength(axes);
            for (i, &button) in DPAD.iter().enumerate() {
                let held = self.bits & button != 0;
                let cutoff = if held { 8200 } else { 12300 };
                if mag[i] >= cutoff && mag[i] * 10 >= peak * if held { 5 } else { 7 } {
                    bits |= button;
                    if mag[i] == peak {
                        primary = Some(i);
                    }
                }
            }
            if let Some(i) = self.primary
                && bits & DPAD[i] != 0
                && peak - mag[i] <= 3000
            {
                primary = Some(i)
            }
        } else {
            primary = DPAD
                .iter()
                .position(|&b| bits & !self.bits & b != 0)
                .or_else(|| self.primary.filter(|&i| bits & DPAD[i] != 0))
                .or_else(|| DPAD.iter().position(|&b| bits & b != 0));
        }
        State { bits, primary }
    }
}

#[derive(Default)]
pub(super) struct Pads {
    slots: [Option<usize>; 2],
    preferred: [Option<usize>; 2],
    previous: [Option<State>; 4],
    // Last input, separately for navigating and for the two panels.
    menu: bool,
    played: [bool; 2],
    initialized: bool,
    disconnected: Option<usize>,
    away: bool,
    probe: usize,
    next: f64,
}

impl Pads {
    pub(super) fn clear_notice(&mut self) {
        self.disconnected = None;
    }
}
impl Session {
    pub(super) fn poll_pads(&mut self, focused: bool, now: f64) {
        if !focused {
            if !self.pads.away {
                self.keys.release_pad(0);
                self.keys.release_pad(1);
                self.pads.away = true;
            }
            return;
        }
        let mut ports = self.pads.previous.map(|p| p.is_some());
        if self.pads.next == 0. || self.pads.away {
            ports.fill(true);
            self.pads.next = now + 0.125;
        } else if now >= self.pads.next {
            // Empty ports can be slow to query. Stagger their discovery.
            self.pads.next = now + 0.125;
            ports[self.pads.probe] = true;
            self.pads.probe = (self.pads.probe + 1) % ports.len();
        }
        self.gamepads(poll(ports));
    }

    pub(crate) fn using_pad(&self) -> bool {
        self.pads.menu
    }
    pub(crate) fn pad_hint(&self, normal: &'static str, pad: &'static str) -> &str {
        &self.language[if self.using_pad() { pad } else { normal }]
    }
    pub(crate) fn pad_lost(&self) -> Option<usize> {
        self.pads.disconnected.filter(|_| self.paused)
    }
    pub(crate) fn pad_for(&self, seat: usize) -> Option<usize> {
        if self.spectator() || self.input[seat] != 0 {
            return None;
        }
        let owners = self.layouts();
        (0..2)
            .find(|&i| owners[i] == seat && self.pads.played[i] && self.pads.slots[i].is_some())
            .and_then(|i| self.pads.slots[i])
    }
    pub(super) fn keyboard_hint(&mut self, key: KeyCode) {
        self.pads.menu = false;
        self.pads.initialized = true;
        self.pads.disconnected = None;
        if self.page().is_some() {
            if !self.paused {
                self.pads.played.fill(false);
            }
        } else if let Some(i) = self.keys.layout(key) {
            for (slot, owner) in self.layouts().into_iter().enumerate() {
                if owner == self.layouts()[i] {
                    self.pads.played[slot] = false;
                }
            }
        }
    }

    /// Feed a complete frame, whether from the window or a recorded visit.
    pub fn gamepads(&mut self, samples: [Option<PadSample>; 4]) {
        let prev = self.pads.previous;
        let returning = std::mem::take(&mut self.pads.away);
        let now: [Option<State>; 4] = std::array::from_fn(|i| {
            samples[i].map(|sample| prev[i].unwrap_or_default().read(sample))
        });
        let mut slots = self.pads.slots;
        let mut lost = false;
        for (i, owner) in self.layouts().into_iter().enumerate() {
            if slots[i].is_some_and(|port| now[port].is_none()) {
                self.keys.release_pad(i);
                if self.pads.played[i]
                    && !self.spectator()
                    && self.pausable()
                    && self.phase != Phase::Break
                    && !self.paused
                {
                    self.pause();
                    self.pads.disconnected = Some(owner);
                    lost = true;
                }
                slots[i] = None;
                self.pads.played[i] = false;
            }
        }
        let mut added = false;
        // Recover both known ports first, including a lone pad moved to P2.
        for (i, &port) in self.pads.preferred.iter().enumerate() {
            if let Some(port) = port
                && slots[i].is_none()
                && now[port].is_some()
                && !slots.contains(&Some(port))
            {
                slots[i] = Some(port);
                added = true;
            }
        }
        for (port, state) in now.iter().enumerate() {
            if state.is_some()
                && !slots.contains(&Some(port))
                && let Some(i) = self
                    .pad_lost()
                    .filter(|&seat| slots[seat].is_none())
                    .or_else(|| slots.iter().position(Option::is_none))
            {
                slots[i] = Some(port);
                self.pads.preferred[i] = Some(port);
                added = true;
            }
        }
        self.pads.slots = slots;
        self.pads.previous = now;
        if slots.iter().all(Option::is_none) {
            self.pads.menu = false;
        } else if added && (!self.pads.initialized || self.pad_lost().is_some()) {
            self.pads.menu = true;
            self.pads.played = slots.map(|v| v.is_some());
        }
        if added {
            self.pads.initialized = true;
        }
        if let Some(seat) = self.pad_lost()
            && self.pad_for(seat).is_some()
        {
            self.pads.disconnected = None;
        }
        // A shared menu receives one command per frame. Two people pressing
        // confirm simultaneously must not also launch the newly opened page.
        let mut menu_taken = lost;
        let playing = self.live_input();
        for (i, slot) in slots.into_iter().enumerate() {
            let Some(port) = slot else { continue };
            let state = now[port].unwrap();
            let restored = prev[port].is_none() || returning;
            let old = prev[port].unwrap_or_default();
            let down = if restored { 0 } else { state.bits & !old.bits };
            let turn = if restored {
                None
            } else {
                state
                    .primary
                    .filter(|&p| old.primary != Some(p) && state.bits & DPAD[p] != 0)
            };
            let live = playing && !self.paused;
            // Preserve held movement when focus returns. An attached or
            // returning controller must release its action button before firing.
            for (k, &button) in DPAD.iter().enumerate() {
                let restart = state.primary == Some(k) && turn.is_some();
                if state.bits & button == 0 || restart {
                    self.keys.pad(i, k, false, false);
                }
            }
            for main in [false, true] {
                for (k, &button) in DPAD.iter().enumerate() {
                    if state.bits & button != 0 && (state.primary == Some(k)) == main {
                        if !main
                            && old.primary == state.primary
                            && old.bits & button == 0
                            && let Some(p) = state.primary
                        {
                            // Keep the primary direction first on a small diagonal.
                            self.keys.pad(i, p, false, false);
                        }
                        self.keys.pad(i, k, true, live && turn == Some(k));
                    }
                }
            }
            self.keys
                .pad(i, 4, state.bits & (A | TRIGGER) != 0, live && !restored);
            if down == 0 && turn.is_none() {
                continue;
            }
            self.pads.menu = true;
            if self.page().is_some() {
                self.pads.played = self.pads.slots.map(|p| p.is_some());
            } else {
                if self.layouts()[0] == self.layouts()[1] {
                    self.pads.played.fill(false);
                }
                self.pads.played[i] = true;
            }
            if menu_taken {
                continue;
            }
            if self.page() == Some(Page::Setup) && down & X != 0 {
                if self.input.iter().any(|&v| v != 0) {
                    self.input.fill(0);
                    self.remember();
                } else {
                    self.keys.release_pad(0);
                    self.keys.release_pad(1);
                    self.pads.slots.swap(0, 1);
                    self.pads.preferred.swap(0, 1);
                    self.pads.played.swap(0, 1);
                }
                self.cues.push(Cue::Change);
                break;
            }
            let command = if self.binding.is_some() {
                (down & (B | BACK) != 0).then_some(KeyCode::Escape)
            } else if self.page() == Some(Page::Editor) {
                use KeyCode::*;
                if state.bits & BACK != 0 {
                    [(X, F5), (Y, F9), (A, Tab)]
                        .into_iter()
                        .find_map(|(button, key)| (down & button != 0).then_some(key))
                } else {
                    [
                        (B, Escape),
                        (START, Enter),
                        (A, Space),
                        (X, Delete),
                        (Y, KeyR),
                        (LB, KeyQ),
                        (RB, KeyE),
                        (LEFT_TRIGGER, KeyZ),
                        (TRIGGER, KeyY),
                    ]
                    .into_iter()
                    .find_map(|(button, key)| (down & button != 0).then_some(key))
                    .or_else(|| turn.map(|k| MOVE[k]))
                }
            } else if self.page().is_some() {
                if down & (B | BACK) != 0 {
                    Some(KeyCode::Escape)
                } else if down & START != 0 && self.paused {
                    Some(KeyCode::KeyP)
                } else if down & (A | START) != 0 {
                    Some(KeyCode::Enter)
                } else {
                    turn.map(|k| MOVE[k])
                }
            } else if down & (START | BACK | B) != 0 {
                Some(KeyCode::Escape)
            } else if matches!(self.phase, Phase::Break | Phase::Over) && down & A != 0 {
                Some(KeyCode::Enter)
            } else if self.league.active() && down & X != 0 {
                Some(KeyCode::KeyJ)
            } else if self.spectator() && down & (LB | RB | Y) != 0 {
                Some(if down & LB != 0 {
                    KeyCode::Digit1
                } else if down & RB != 0 {
                    KeyCode::Digit4
                } else {
                    KeyCode::Digit2
                })
            } else {
                None
            };
            if let Some(key) = command {
                menu_taken = true;
                self.command(key);
            }
            if !self.paused {
                self.pads.disconnected = None;
            }
        }
    }
}
