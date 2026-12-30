//! Menu, rounds and time. Everything here also runs without a window.
use crate::{
    input::{Keyboard, physically_down},
    menu::{Page, Row},
    settings::Settings,
    view::Happening,
};
use bevy::{input::keyboard::KeyboardInput, prelude::*, window::WindowFocused};
use bomber_core::{Event, EventKind, Rules, World as Arena};
use bomber_protocol::{
    Bot, discover,
    host::{Match, Mode},
    replay::Replay,
    report,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Mutex,
    time::SystemTime,
};

mod album;
mod boards;
mod bracket;
mod chains;
pub(crate) mod league;
mod pads;
mod preferences;
mod workshop;

pub use crate::input::pad_port::Sample as PadSample;

pub type Labels = BTreeMap<String, String>;

/// Most ticks made up for in one frame at normal speed. After a longer hitch
/// the round goes on from where it was.
const CATCH_UP: f64 = 5.;
/// Seconds between a decided round and the next one.
pub const BREAK: f64 = 0.82;
/// Seconds before the end of a match can be skipped, and until it gives way to
/// the result.
const SHOWN: f64 = 0.8;
const CHEER: f64 = 2.6;
/// Seconds of the countdown, and of each number in it.
pub const BEAT: f64 = 1.;
pub const LEAD: f64 = 3. * BEAT;
/// How long time runs slower after the deciding hit, in real seconds, and how
/// slow it gets.
const SLOW: f64 = 0.4;
const SLOWEST: f64 = 0.3;

const SETTINGS: &str = "settings.toml";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Menu,
    /// The board is up, some bot is still starting.
    Loading,
    /// Counting down.
    Ready,
    Play,
    /// A round is decided, the match goes on.
    Break,
    /// The match or the replay is over.
    Over,
}

/// Something to hear that is not part of the round itself.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Move,
    Change,
    Confirm,
    Back,
    Reserved,
    Editor(&'static str),
    /// Numbers of the countdown, 0 to start.
    Count(u8),
}
/// What a seat did during the match.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub charges: u32,
    pub boxes: u32,
    pub pickups: u32,
    pub kicks: u32,
    pub throws: u32,
    pub chain: u32,
}

#[derive(Resource)]
pub struct Session {
    pub language: Labels,
    local: Labels,
    pub binding: Option<usize>,
    pub rejected: bool,
    pub bots: Vec<Bot>,
    pub input: Vec<usize>,
    pub roles: Vec<usize>,
    pub characters: Vec<String>,
    /// Open pages with their chosen rows, the last one is on display.
    pub pages: Vec<(Page, usize)>,
    pub phase: Phase,
    pub paused: bool,
    pub settings: Settings,
    /// Chosen board (including a possible layout suffix), and installed choices.
    pub map: String,
    pub maps: Vec<String>,
    /// Tentative size in the carousel. Only confirmation changes the arena.
    pub(crate) preview_wide: bool,
    /// Draw once per match, never change the board between rounds.
    pub random_map: bool,
    /// Set when the program should end.
    pub quit: bool,
    pub debug: bool,
    pub speed: u32,
    /// State after the latest tick and the one before it.
    pub world: Arena,
    pub previous: Arena,
    /// Position of the display between those two, from 0 to 1.
    pub alpha: f32,
    /// Ticks of display time since the round was decided.
    pub after: f64,
    /// Seconds of the countdown so far.
    pub lead: f64,
    /// Countdown and slow motion, left out where only the rules matter.
    pub staged: bool,
    /// Real seconds since the deciding hit.
    decided: Option<f64>,
    focus: Vec2,
    skip_lead: bool,
    chains: chains::Chains,
    /// Changes with every board, also when a round is restarted.
    pub serial: u64,
    pub score: Vec<u32>,
    pub notes: Vec<String>,
    pub playback: bool,
    pub winner: Option<usize>,
    pub tally: Vec<Tally>,
    // A reload discards actions from the current round, not earlier rounds.
    prior_tally: Vec<Tally>,
    /// Label of the problem to show.
    pub error: Option<&'static str>,
    /// What happened since the last frame.
    pub events: Vec<Event>,
    pub cues: Vec<Cue>,
    pub keys: Keyboard,
    pads: pads::Pads,
    pub(crate) league: league::League,
    pub editor: crate::features::editor::Editor,
    trial: Option<Box<workshop::Previous>>,
    // Rules as last read from the file, to tell them from menu choices.
    base: Rules,
    seed: u64,
    rotation: usize,
    record: Replay,
    /// Where finished rounds are saved.
    store: Option<PathBuf>,
    host: Option<Mutex<Match>>,
    clock: f64,
}
/// Both a file opened directly and an arena round use the same compatibility
/// check. Preserve each screen's own message for other read errors.
fn replay_error(e: &std::io::Error, fallback: &'static str) -> &'static str {
    match e.to_string().as_str() {
        bomber_protocol::replay::OLD_MAP => "old_map",
        bomber_protocol::replay::OLD_MAP_V2 => "old_map_v2",
        _ => fallback,
    }
}

impl Session {
    pub fn new(path: Option<&Path>) -> Self {
        let text = std::fs::read_to_string("config/zh.toml")
            .unwrap_or_else(|_| include_str!("../../config/zh.toml").into());
        let language: Labels = toml::from_str(&text).unwrap_or_default();
        let seed = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let (rules, mut error) = match Rules::load() {
            Ok(r) => (r, None),
            Err(e) => {
                report(&format!("config/rules.toml ignored: {e}"));
                (Rules::default(), Some("error"))
            }
        };
        let mut settings = rules.clone();
        let replay = path.and_then(|p| {
            Replay::read(p, &mut settings)
                .map_err(|e| {
                    report(&format!("{}: {e}", p.display()));
                    error = Some(replay_error(&e, "replay_error"));
                })
                .ok()
        });
        let mut s = Self::with(rules, language, discover(), seed);
        s.store = Some("replays".into());
        s.settings = Settings::load(Path::new(SETTINGS));
        s.staged = true;
        s.maps = boards::installed(&s.world.rules);
        // One person at the keyboard meets a bot unless they choose otherwise.
        if !s.bots.is_empty() {
            s.input[1] = 1;
        }
        s.restore();
        s.error = error;
        if let Some((record, rotation)) = replay {
            s.playback = true;
            s.random_map = false;
            s.pages.clear();
            s.phase = Phase::Loading;
            (s.seed, s.rotation) = (record.seed, rotation);
            s.map = boards::choice(&settings);
            s.world = Arena::new(settings, record.seed, rotation);
            s.previous = s.world.clone();
            s.record = record;
        }
        s
    }
    /// Installed catalogue, but no personal settings, saved replays or writes.
    pub fn for_recording() -> Self {
        let text = std::fs::read_to_string("config/zh.toml").unwrap_or_default();
        let mut s = Self::with(
            Rules::load().unwrap_or_default(),
            toml::from_str(&text).unwrap_or_default(),
            discover(),
            1,
        );
        s.maps = boards::installed(&s.world.rules);
        if !s.bots.is_empty() {
            s.input[1] = 1;
        }
        s.staged = true;
        s.set_language(crate::language::Language::Zh);
        s
    }
    /// A menu with the supplied rules and local names.
    pub fn with(r: Rules, language: Labels, bots: Vec<Bot>, seed: u64) -> Self {
        let local = language;
        let language = crate::language::Language::Zh.labels(&local);
        let characters = language["characters"]
            .split('|')
            .map(str::to_owned)
            .collect();
        let world = Arena::new(r.clone(), seed, 0);
        let n = world.players.len();
        Self {
            language,
            local,
            binding: None,
            rejected: false,
            characters,
            bots,
            input: vec![0; n],
            roles: (0..n).collect(),
            pages: vec![(Page::Title, 0)],
            phase: Phase::Menu,
            paused: false,
            settings: Settings::default(),
            map: boards::choice(&r),
            maps: vec!["jungle".into()],
            preview_wide: false,
            random_map: false,
            quit: false,
            debug: false,
            speed: 1,
            previous: world.clone(),
            world,
            alpha: 0.,
            after: 0.,
            lead: 0.,
            staged: false,
            decided: None,
            focus: Vec2::ZERO,
            skip_lead: false,
            chains: chains::Chains::default(),
            serial: 0,
            score: vec![0; n],
            notes: vec![String::new(); n],
            playback: false,
            winner: None,
            tally: vec![Tally::default(); n],
            prior_tally: vec![Tally::default(); n],
            error: None,
            events: vec![],
            cues: vec![],
            keys: Keyboard::default(),
            pads: pads::Pads::default(),
            league: league::League::default(),
            editor: Default::default(),
            trial: None,
            record: Replay::new(seed, &r),
            store: None,
            base: r,
            seed,
            rotation: 0,
            host: None,
            clock: 0.,
        }
    }
    pub(crate) fn ticks_left(&self) -> u32 {
        self.world.duel.map_or_else(
            || self.world.rules.limit().saturating_sub(self.world.tick),
            |d| d.left,
        )
    }
    pub(crate) fn display_score(&self) -> [u32; 2] {
        self.world
            .duel
            .map_or_else(|| [self.score[0], self.score[1]], |d| d.score)
    }
    /// Rounds of this match before the current one.
    pub fn round(&self) -> usize {
        self.rotation
    }
    /// Per-seat response counters for a recorded game.
    pub fn driver_stats(&self) -> Vec<bomber_protocol::host::Stats> {
        self.host
            .as_ref()
            .map(|m| {
                m.lock()
                    .unwrap()
                    .seats
                    .iter()
                    .map(|seat| seat.stats)
                    .collect()
            })
            .unwrap_or_default()
    }
    pub fn spectator(&self) -> bool {
        self.playback || self.input.iter().all(|&n| n > 0)
    }
    /// Display time in ticks since the start of the round.
    pub fn now(&self) -> f64 {
        (self.world.tick as f64 - 1. + self.alpha as f64).max(0.) + self.after
    }
    /// Number and age of the same beat used for the sound cue. Snap the
    /// boundaries so that e.g. 180 steps at 60 Hz do not need a 181st.
    pub(crate) fn count(&self) -> (u8, f32) {
        let left = LEAD - self.lead;
        let n = (left / BEAT - 1e-9).ceil() as u8;
        (n, (f64::from(n) * BEAT - left).max(0.) as f32)
    }
    pub(crate) fn start_signal(&self) -> bool {
        self.phase == Phase::Ready
            || (self.phase == Phase::Play
                && self.staged
                && self.now() < 0.48 * self.world.rules.tick_rate as f64)
    }
    /// Start a match with the choices of the menu.
    pub(crate) fn begin(&mut self) {
        if self.store.is_some() {
            self.remember()
        }
        if self.random_map
            && let Err(e) = self.draw_map()
        {
            report(&e);
            self.error = Some("error");
            return;
        }
        let mut r = self.world.rules.clone();
        if self.store.is_some()
            && let Err(e) = self.prepare_map(&mut r)
        {
            report(&e);
            self.error = Some("error");
            return;
        }
        self.seed = self.seed.wrapping_add(1);
        self.rotation = 0;
        self.score.fill(0);
        self.tally.fill(Tally::default());
        self.new_round(r, true);
    }
    /// Replay restores the seed, while the display serial is local to a session.
    pub(crate) fn scenery_seed(&self) -> u64 {
        match self.theme_id() {
            "jungle" | "jungle_pixel" => self.seed,
            _ => self.serial,
        }
    }
    /// The same match, or the same replay, once more.
    pub(crate) fn again(&mut self) {
        if !self.playback {
            return self.begin();
        }
        self.world = Arena::new(self.world.rules.clone(), self.seed, self.rotation);
        self.score.fill(0);
        self.tally.fill(Tally::default());
        self.reset();
    }
    pub(crate) fn store_settings(&self) {
        if !self.testing_map()
            && self.store.is_some()
            && let Err(e) = self.settings.save(Path::new(SETTINGS))
        {
            report(&format!("{SETTINGS} not saved: {e}"))
        }
    }
    fn new_round(&mut self, mut r: Rules, reset: bool) {
        if let Err(e) = r.prepare_round(self.seed) {
            report(&e);
            if self.league.active() {
                self.return_league();
            } else {
                self.to_menu();
            }
            self.error = Some("error");
            return;
        }
        self.prior_tally.clone_from(&self.tally);
        // A fresh drawing needs a fresh greeting with the actual geometry.
        if reset || r.map_id() == "mosaic" {
            if let Some(host) = &mut self.host {
                host.get_mut().unwrap().close(&self.world.rules);
            }
            self.host = None;
            let drivers = self
                .input
                .iter()
                .map(|&i| i.checked_sub(1).map(|j| self.bots[j].clone()))
                .collect();
            let mode = if self.spectator() {
                Mode::Watch
            } else {
                Mode::Live
            };
            let mut host = Match::new(drivers, mode, PathBuf::from("logs/play"));
            host.score.clone_from(&self.score);
            host.round = self.rotation as u32;
            self.host = Some(Mutex::new(host));
        }
        self.host.as_mut().unwrap().get_mut().unwrap().begin(&r);
        self.record = Replay::new(self.seed, &r);
        self.world = Arena::new(r, self.seed, self.rotation);
        self.reset();
    }
    /// Put the new board on display.
    fn reset(&mut self) {
        self.previous = self.world.clone();
        self.serial += 1;
        self.phase = Phase::Loading;
        self.pages.clear();
        self.paused = false;
        self.error = None;
        self.winner = None;
        self.events.clear();
        self.notes.fill(String::new());
        self.clock = 0.;
        self.alpha = 0.;
        self.after = 0.;
        self.lead = 0.;
        self.decided = None;
        self.skip_lead = false;
        self.chains = chains::Chains::default();
        self.keys.flush();
    }
    fn next_round(&mut self, r: Rules, reset: bool) {
        self.seed = self.seed.wrapping_add(1);
        self.rotation += 1;
        self.new_round(r, reset);
    }
    /// Leave the match for the page where the next one is set up.
    pub(crate) fn to_menu(&mut self) {
        self.pads.clear_notice();
        if let Some(host) = &mut self.host {
            host.get_mut().unwrap().close(&self.world.rules)
        }
        self.host = None;
        if self.testing_map() {
            return self.return_editor();
        }
        let was_replay = self.playback;
        let r = if self.playback {
            self.random_map = false;
            self.map = boards::choice(&self.base);
            self.base.clone()
        } else {
            self.world.rules.clone()
        };
        self.playback = false;
        self.world = Arena::new(r, self.seed, 0);
        self.previous = self.world.clone();
        self.serial += 1;
        self.phase = Phase::Menu;
        self.paused = false;
        self.speed = 1;
        if was_replay {
            self.restore_match();
        }
        self.pages = vec![(Page::Title, 0), (Page::Setup, 0)];
        self.point(Row::Begin);
        self.events.clear();
    }
    /// Take new values from the file and keep what was chosen in the menu.
    pub fn reload(&mut self, mut r: Rules) {
        let now = &self.world.rules;
        let old = &self.base;
        let base = r.clone();
        if self.store.is_some()
            && let Err(e) = self.prepare_map(&mut r)
        {
            report(&e);
            self.error = Some("error");
            return;
        }
        r.duel = now.duel;
        if now.wins != old.wins {
            r.wins = now.wins
        }
        if now.minutes != old.minutes {
            r.minutes = now.minutes
        }
        if now.fuse != old.fuse {
            r.fuse = now.fuse
        }
        if now.eggs != old.eggs {
            r.eggs = now.eggs
        }
        if now.shrink != old.shrink {
            r.shrink = now.shrink
        }
        r.apply_duel_settings();
        self.base = base;
        self.error = None;
        match self.phase {
            Phase::Menu => {
                self.world = Arena::new(r, self.seed, 0);
                self.previous = self.world.clone();
                self.serial += 1;
            }
            // This round already counts.
            Phase::Break => self.next_round(r, true),
            _ => {
                self.tally.clone_from(&self.prior_tally);
                self.new_round(r, true)
            }
        }
    }
    /// Pass on what the latest tick brought.
    fn collect(&mut self) {
        for e in &self.world.events {
            let Some(t) = e.seat.and_then(|i| self.tally.get_mut(i)) else {
                continue;
            };
            match e.kind {
                EventKind::Place => t.charges += 1,
                EventKind::Break => t.boxes += 1,
                EventKind::Pickup => t.pickups += 1,
                EventKind::Kick => t.kicks += 1,
                EventKind::Throw => t.throws += 1,
                _ => (),
            }
        }
        self.chains
            .observe(&self.previous, &self.world, &mut self.tally);
        // A knockout in a duel is temporary. Keep the clock
        // and the other player's input running at full speed.
        if self.staged && self.decided.is_none() && self.world.duel.is_none() {
            let mut hits = 0;
            let mut midpoint = Vec2::ZERO;
            for e in self
                .world
                .events
                .iter()
                .filter(|e| e.kind == EventKind::Death)
            {
                hits += 1;
                midpoint += Vec2::new(e.px as f32, e.py as f32);
            }
            if hits != 0 {
                self.focus = midpoint / (hits * self.world.rules.unit) as f32;
                self.decided = Some(0.);
            }
        }
        // A wet impact still counts in the simulation. Present only its
        // splash, even when fast playback spans the change to a dry tile.
        let events = &self.world.events;
        self.events.extend(
            events
                .iter()
                .filter(|e| {
                    e.feature.as_deref() != Some("prism")
                        || !events.iter().any(|other| {
                            other.feature.as_deref() == Some("fizzle") && other.id == e.id
                        })
                })
                .cloned(),
        );
    }
    pub(crate) fn layouts(&self) -> [usize; 2] {
        let mut human = self
            .input
            .iter()
            .enumerate()
            .filter_map(|(i, &bot)| (bot == 0).then_some(i));
        match (human.next(), human.next()) {
            (Some(seat), None) => [seat; 2],
            _ => [0, 1],
        }
    }
    fn step(&mut self) {
        self.previous.clone_from(&self.world);
        if self.playback {
            if let Some(a) = self.record.actions.get(self.world.tick as usize) {
                self.world.step(a)
            }
            self.collect();
            if self.world.result.is_some() || self.world.tick as usize >= self.record.actions.len()
            {
                self.phase = Phase::Over;
                self.winner = self.world.result.as_ref().and_then(|v| v.winner);
                // Replays hold exactly one round, independent of the match score.
                if let Some(winner) = self.winner {
                    self.score[winner] = 1;
                }
            }
            return;
        }
        // One keyboard player may use either layout.
        let owner = self.layouts();
        let host = self.host.as_mut().unwrap().get_mut().unwrap();
        let actions = self.keys.read(owner, self.input.len());
        self.record
            .actions
            .push(host.step(&mut self.world, &actions));
        for (msg, s) in self.notes.iter_mut().zip(&host.seats) {
            msg.clone_from(&s.note)
        }
        self.collect();
        if self.world.result.is_some() {
            let host = self.host.as_mut().unwrap().get_mut().unwrap();
            let r = &self.world.rules;
            if self.league.active() {
                self.league
                    .save_round(&self.record, r, self.rotation, host.round);
            } else if self.trial.is_none()
                && let Some(root) = &self.store
                && let Err(e) = self.record.save(root, r, self.rotation, host.round)
            {
                report(&format!("Replay not saved: {e}"))
            }
            let done = host.end_round(&self.world);
            self.score.clone_from(&host.score);
            if self.league.active() && !done {
                if self.world.result.as_ref().and_then(|v| v.winner).is_none() {
                    self.league.draws += 1;
                } else {
                    self.league.draws = 0;
                }
                if self.league.draws >= 8 {
                    self.error = Some("cup_draws");
                    self.return_league();
                    return;
                }
            }
            if done || self.trial.is_some() {
                self.phase = Phase::Over;
                self.winner = host.winner(r);
                host.close(r);
                self.finish_bout();
            } else {
                self.phase = Phase::Break;
                self.winner = self.world.result.as_ref().and_then(|v| v.winner);
            }
        }
    }
    /// A single eased push, shared by both casualties in a draw.
    pub(crate) fn close_up(&self) -> Option<(Vec2, f32)> {
        let t = self.decided?;
        if t >= SLOW || !self.settings.shake {
            return None;
        }
        let strength = (t / SLOW * std::f64::consts::PI).sin().powi(2);
        Some((self.focus, strength as f32))
    }
    /// Speed of time right after the deciding hit.
    fn pace(&mut self, seconds: f64) -> f64 {
        let Some(t) = &mut self.decided else {
            return 1.;
        };
        *t += seconds;
        let back = (*t / SLOW).min(1.);
        SLOWEST + (1. - SLOWEST) * back * back
    }
    /// Let some seconds of real time pass.
    pub fn advance(&mut self, seconds: f64) {
        if self.phase == Phase::Menu || self.paused {
            return;
        }
        if self.league.skipping {
            return self.fast_bout();
        }
        let pace = self.pace(seconds);
        let rate = self.world.rules.tick_rate as f64 * self.speed as f64 * pace;
        match self.phase {
            // Nothing moves behind the result.
            _ if self.page() == Some(Page::Result) => return,
            Phase::Loading => {
                if !self.playback
                    && !self
                        .host
                        .as_mut()
                        .unwrap()
                        .get_mut()
                        .unwrap()
                        .ready(&self.world)
                {
                    return;
                }
                self.phase = Phase::Ready;
                if self.skip_lead {
                    self.go();
                } else if !self.staged {
                    self.play()
                } else {
                    self.cues.push(Cue::Count(self.count().0));
                }
                return;
            }
            Phase::Ready => {
                let before = self.count().0;
                self.lead += seconds * self.speed as f64;
                let now = self.count().0;
                if now == 0 {
                    self.go()
                } else if now < before {
                    self.cues.push(Cue::Count(now))
                }
                return;
            }
            Phase::Break | Phase::Over => {
                self.after += seconds * rate;
                let shown = self.after / self.world.rules.tick_rate as f64;
                if self.phase == Phase::Break && shown >= BREAK {
                    self.next_round(self.world.rules.clone(), false)
                } else if self.phase == Phase::Over && shown >= CHEER && self.pages.is_empty() {
                    self.end_screen()
                }
                return;
            }
            _ => (),
        }
        self.clock =
            (self.clock + seconds * rate).min(self.clock.fract() + CATCH_UP * self.speed as f64);
        while self.clock >= 1. && self.phase == Phase::Play {
            if !self.playback
                && !self
                    .host
                    .as_mut()
                    .unwrap()
                    .get_mut()
                    .unwrap()
                    .ready(&self.world)
            {
                // Both bots are on display and one is still thinking.
                self.clock = 1.;
                break;
            }
            self.clock -= 1.;
            self.step();
        }
        self.alpha = if self.phase == Phase::Play {
            self.clock as f32
        } else {
            1.
        };
    }
    fn go(&mut self) {
        self.lead = LEAD;
        self.cues.push(Cue::Count(0));
        self.play()
    }
    fn play(&mut self) {
        // Keep taps from the final input window. Menu keys were flushed at reset.
        self.phase = Phase::Play;
        self.events.extend_from_slice(&self.world.events);
    }
    fn input_frame(
        &mut self,
        change: Option<bool>,
        down: impl Fn(KeyCode) -> bool,
        events: impl Iterator<Item = (KeyCode, bool, bool)>,
    ) {
        // A held key can be reported as a fresh press on return. Restore
        // held keys first. A tap which ends this frame still gets through.
        if let Some(focused) = change {
            self.keys.sync(|key| focused && down(key));
        }
        for (key, pressed, repeat) in events {
            if change == Some(false) || (change == Some(true) && pressed && self.keys.held(key)) {
                continue;
            }
            self.key(key, pressed, repeat)
        }
    }
    fn live_input(&self) -> bool {
        // Give a short tap just ahead of "Go" the same grace as a placement.
        let r = &self.world.rules;
        let near_start =
            self.phase == Phase::Ready && LEAD - self.lead <= r.buffer as f64 / r.tick_rate as f64;
        (self.phase == Phase::Play || near_start) && !self.paused && !self.spectator()
    }
    pub fn key(&mut self, key: KeyCode, pressed: bool, repeat: bool) {
        self.keys.event(key, pressed, repeat, self.live_input());
        if !pressed || repeat {
            return;
        }
        self.keyboard_hint(key);
        self.command(key)
    }
    fn command(&mut self, key: KeyCode) {
        use KeyCode::*;
        if self.binding.is_some() {
            return self.capture_key(key);
        }
        if key == F5
            && !self.playback
            && !self.testing_map()
            && self.page() != Some(Page::Editor)
            && self.phase != Phase::Over
            && !self.league.active()
            && self.page() != Some(Page::League)
        {
            match Rules::load() {
                Ok(r) if r.spawns.len() == self.input.len() => self.reload(r),
                Ok(_) => self.error = Some("error"),
                Err(e) => {
                    report(&format!("config/rules.toml ignored: {e}"));
                    self.error = Some("error")
                }
            }
            return;
        }
        if key == F11 {
            self.settings.fullscreen = !self.settings.fullscreen;
            return self.store_settings();
        }
        if !self.pages.is_empty() {
            return self.page_key(key);
        }
        match key {
            KeyP | Escape if self.pausable() => self.pause(),
            KeyJ if self.league.active() => {
                self.league.skipping = !self.league.skipping;
                self.cues.push(Cue::Change);
            }
            Enter | NumpadEnter | Space if self.phase == Phase::Break => {
                self.next_round(self.world.rules.clone(), false);
                // Still wait for the drivers before announcing the start.
                self.skip_lead = true;
            }
            // Enter is also a charge key. Let the end be seen first.
            Enter | NumpadEnter | Space | Escape if self.phase == Phase::Over => {
                if self.after >= SHOWN * self.world.rules.tick_rate as f64 {
                    self.end_screen()
                }
            }
            F3 => self.debug = !self.debug,
            Digit1 if self.spectator() => self.speed = 1,
            Digit2 if self.spectator() => self.speed = 2,
            Digit4 if self.spectator() => self.speed = 4,
            _ => (),
        }
    }
}
pub fn update(
    mut s: ResMut<Session>,
    time: Res<Time<Real>>,
    mut keys: MessageReader<KeyboardInput>,
    mut focus: MessageReader<WindowFocused>,
    mut happenings: MessageWriter<Happening>,
    mut cues: MessageWriter<Cue>,
    mut even: Local<Even>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    if let Ok(w) = window.single() {
        s.poll_pads(w.focused, time.elapsed_secs_f64());
        if w.focused
            && s.page() == Some(Page::Editor)
            && let Some(mouse) = mouse.as_deref()
            && (mouse.just_pressed(MouseButton::Left) || mouse.just_pressed(MouseButton::Right))
            && let Some(at) = w.cursor_position()
        {
            s.editor_pointer(
                at.to_array(),
                [w.width(), w.height()],
                mouse.just_pressed(MouseButton::Right),
            );
        }
    }
    s.input_frame(
        focus.read().last().map(|e| e.focused),
        physically_down,
        keys.read()
            .map(|e| (e.key_code, e.state.is_pressed(), e.repeat)),
    );
    s.advance(even.step(time.delta_secs_f64()));
    let round = s.serial;
    for event in std::mem::take(&mut s.events) {
        happenings.write(Happening { round, event });
    }
    cues.write_batch(std::mem::take(&mut s.cues));
}

/// Pictures leave at even intervals, the measured times between frames jitter
/// around them. Small deviations are taken out of each step and handed back
/// little by little, so walking looks steady and time never runs away.
#[derive(Default)]
pub struct Even {
    usual: f64,
    owed: f64,
}
impl Even {
    pub fn step(&mut self, measured: f64) -> f64 {
        if self.usual == 0. || (measured - self.usual).abs() > 0.4 * self.usual {
            // A new rate or a hitch counts as it is.
            self.usual = if self.usual == 0. {
                measured
            } else {
                self.usual + (measured - self.usual) * 0.2
            };
            let step = measured + self.owed;
            self.owed = 0.;
            return step.max(0.);
        }
        self.usual += (measured - self.usual) * 0.02;
        self.owed += measured - self.usual;
        let back = self.owed * 0.06;
        self.owed -= back;
        self.usual + back
    }
}

#[cfg(test)]
mod tests;
