//! Fixed-step simulation. Internal decisions use only integers and ordered lists.
use serde::{Deserialize, Serialize};

pub mod access;
mod arena;
mod blast;
mod breeze;
pub use breeze::{Breeze, WindState};
mod edge;
pub use edge::Edge;
mod eggs;
pub use eggs::{EggTiming, FallingEgg};
mod grooves;
pub use grooves::Groove;
mod kites;
mod letterpress;
pub use letterpress::Letterpress;
mod maps;
pub use maps::{FeatureState, Features, Map};
mod duel;
pub mod mosaic;
mod motion;
mod opening;
pub use duel::Duel;
pub mod paint;
mod rooftops;
mod spray;
pub use spray::{Spray, SprayState};
#[cfg(test)]
mod tests;
mod water;
pub mod workshop;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Rules {
    pub width: i32,
    pub height: i32,
    pub spawns: Vec<[i32; 2]>,
    pub teams: Vec<usize>,
    pub boxes: usize,
    pub egg_pairs: usize,
    pub egg_zone: [i32; 4],
    pub drops: Vec<Kind>,
    pub per_half: Vec<usize>,
    pub tick_rate: u32,
    pub unit: i32,
    pub speed: i32,
    pub speed_gain: i32,
    pub speed_limit: i32,
    pub turn_percent: i32,
    pub lookahead: i32,
    pub lookbehind: i32,
    pub coast: u32,
    pub capacity: i32,
    pub capacity_limit: i32,
    pub fire: i32,
    pub fire_limit: i32,
    pub fuse: u32,
    pub fuses: Vec<u32>,
    pub buffer: u32,
    pub quick: u32,
    pub quick_fuse: u32,
    pub flame: u32,
    pub chain: u32,
    pub slide: i32,
    pub throw: u32,
    pub bounce: u32,
    pub stride: i32,
    pub settle: u32,
    pub minutes: u32,
    pub durations: Vec<u32>,
    pub wins: u32,
    pub targets: Vec<u32>,
    pub shrink: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub duel: bool,
    pub rings: Vec<u32>,
    pub growth: u32,
    pub warning: u32,
    pub decide_every: u32,
    pub act_delay: u32,
    pub reply_ms: u64,
    pub offline_ms: u64,
    pub ready_ms: u64,
    pub crash_limit: u32,
    pub note_limit: usize,
    #[serde(default, skip_serializing_if = "Map::is_original")]
    pub map: Map,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub eggs: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egg_timing: Option<EggTiming>,
}
impl Default for Rules {
    fn default() -> Self {
        toml::from_str(include_str!("../../config/rules.toml")).unwrap()
    }
}
impl Rules {
    pub fn load() -> Result<Self, String> {
        let text = match std::fs::read_to_string("config/rules.toml") {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.to_string()),
        };
        let mut r: Self = toml::from_str(&text).map_err(|e| e.to_string())?;
        // Report timing and movement errors against the rules file, not the map.
        r.check_motion_and_timing()?;
        r.select_map("jungle", false)?;
        Ok(r)
    }
    fn check_motion_and_timing(&self) -> Result<(), String> {
        if self.act_delay == 0 || self.act_delay.checked_mul(2).is_none() {
            return Err("act_delay must be between 1 and 2147483647".into());
        }
        if self.tick_rate == 0 || self.decide_every == 0 {
            return Err("tick_rate and decide_every must be positive".into());
        }
        if self.speed <= 0 || self.speed_gain < 0 || self.speed_limit < 0 {
            return Err("speed must be positive, speed_gain and speed_limit nonnegative".into());
        }
        // Turning uses squared speed and movement checks the next cell.
        let fastest = self
            .speed_gain
            .checked_mul(self.speed_limit)
            .and_then(|bonus| self.speed.checked_add(bonus));
        if fastest.is_none_or(|v| v >= self.unit || v.checked_mul(v).is_none()) {
            return Err("speed plus upgrades must stay below unit and at most 46340".into());
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), String> {
        let r = self;
        r.check_motion_and_timing()?;
        if r.unit < 2
            || r.unit % 2 != 0
            || r.stride <= 0
            || r.throw == 0
            || r.bounce == 0
            || r.spawns.len() != r.teams.len()
            || r.spawns.is_empty()
            || r.drops.len() != r.per_half.len()
            || r.drops.is_empty()
            || r.targets.is_empty()
            || r.durations.is_empty()
            || r.fuses.is_empty()
            || r.width < 3
            || r.height < 3
            || r.flame == 0
            || r.slide <= 0
            || r.slide >= r.unit / 2
        {
            return Err("Invalid rules".into());
        }
        // A cell owns its left and top border only. A charge that comes to rest on a
        // border for one tick would therefore behave differently by direction.
        if (r.unit / 2) % gcd(r.slide, r.unit) == 0 {
            return Err(format!(
                "slide = {} lands exactly on a cell border, choose another value",
                r.slide
            ));
        }
        if r.eggs && r.egg_timing.as_ref().is_none_or(|v| !v.valid(r.tick_rate)) {
            return Err("Invalid egg schedule".into());
        }
        if r.duel
            && (r.spawns.len() != 2
                || r.teams[0] == r.teams[1]
                || !matches!(r.minutes, 2 | 3 | 5)
                || r.shrink
                || r.tick_rate > u32::MAX / 360)
        {
            return Err(
                "Choose two opponents and a two, three or five minute duel without shrinking"
                    .into(),
            );
        }
        self.map.validate(self)
    }
    /// Identifies every setting that can change the course of a round.
    pub fn digest(&self) -> u64 {
        let mut r = self.clone();
        // Session, menu and transport settings never reach the simulation.
        r.wins = 0;
        r.boxes = self.opening_boxes();
        r.targets.clear();
        r.durations.clear();
        r.fuses.clear();
        (r.decide_every, r.act_delay, r.crash_limit) = (0, 0, 0);
        (r.reply_ms, r.offline_ms, r.ready_ms) = (0, 0, 0);
        r.note_limit = 0;
        if !r.eggs {
            r.egg_timing = None;
        }
        let text = toml::to_string(&r).unwrap();
        text.bytes().fold(0xcbf29ce484222325, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        })
    }
    pub fn limit(&self) -> u32 {
        self.minutes * 60 * self.tick_rate
    }
}
fn gcd(a: i32, b: i32) -> i32 {
    if b == 0 { a } else { gcd(b, a % b) }
}
pub type Point = [i32; 2];
pub fn cell(p: Point, u: i32) -> Point {
    p.map(|v| v.div_euclid(u))
}
pub fn center(p: Point, u: i32) -> Point {
    p.map(|v| v * u + u / 2)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dir {
    Up,
    Right,
    Down,
    Left,
    #[default]
    Stay,
}
pub const DIRS: [Dir; 4] = [Dir::Up, Dir::Right, Dir::Down, Dir::Left];
impl Dir {
    pub fn axis(self) -> usize {
        usize::from(matches!(self, Self::Up | Self::Down))
    }
    pub fn sign(self) -> i32 {
        match self {
            Self::Up | Self::Left => -1,
            Self::Right | Self::Down => 1,
            Self::Stay => 0,
        }
    }
    pub fn offset(self, mut p: Point, n: i32) -> Point {
        p[self.axis()] += self.sign() * n;
        p
    }
    pub fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Stay => Self::Stay,
        }
    }
    fn toward(a: usize, d: i32) -> Self {
        match (a, d > 0) {
            (0, true) => Self::Right,
            (0, false) => Self::Left,
            (_, true) => Self::Down,
            _ => Self::Up,
        }
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Action {
    #[serde(rename = "move")]
    pub dir: Dir,
    pub alt: Option<Dir>,
    pub bomb: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub forfeit: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Bomb,
    Fire,
    Speed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Floor,
    Pillar,
    Box,
    Egg,
    Burning,
    Thorn,
    Wall,
}
impl Tile {
    pub fn glyph(self) -> char {
        match self {
            Self::Floor => '.',
            Self::Pillar | Self::Wall => '#',
            Self::Box => '+',
            Self::Egg => 'E',
            Self::Burning => 'x',
            Self::Thorn => '^',
        }
    }
}
/// What the whole body is doing. It always lasts until the next change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    Stand,
    Walk,
    Push,
    Win,
    Dead,
}
/// A momentary act on top of the stance. Both are kept so that a display can
/// show a charge being dropped at full run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Place,
    Kick,
    Throw,
}
#[derive(Clone, Debug)]
pub struct Player {
    pub seat: usize,
    pub pos: Point,
    pub dir: Dir,
    pub moving: bool,
    pub alive: bool,
    pub bombs: i32,
    pub fire: i32,
    pub speed: i32,
    pub quick_left: u32,
    pub pushing: Option<Dir>,
    pub self_kill: bool,
    pub stance: Stance,
    /// Tick in which the stance began.
    pub stance_since: u32,
    /// Latest act and the tick in which it happened.
    pub deed: Option<(Deed, u32)>,
    /// Distance covered on foot in subunits, for matching steps to the ground.
    pub travel: i32,
    coast: u32,
    aligning: Option<Dir>,
    held_throw: Option<Dir>,
    retry: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Rest,
    Slide(Dir),
    Air {
        dir: Dir,
        land: Point,
        left: u32,
        total: u32,
    },
}
#[derive(Clone, Debug)]
pub struct Bomb {
    pub id: u64,
    pub pos: Point,
    pub owner: usize,
    pub fire: i32,
    pub fuse: u32,
    pub quick: bool,
    pub motion: Motion,
    pub triggered: bool,
    /// Fuse length when the charge was lit.
    pub total: u32,
    /// Tick in which the charge was lit.
    pub since: u32,
    settling: bool,
}
impl Bomb {
    pub fn grounded(&self) -> bool {
        !matches!(self.motion, Motion::Air { .. })
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    Start,
    Place,
    Throw,
    Bounce,
    Land,
    Kick,
    Stop,
    Explode,
    Break,
    Reveal,
    Pickup,
    Burn,
    Dud,
    Death,
    Warning,
    Thorn,
    #[serde(rename = "egg_warning")]
    EggWarning,
    #[serde(rename = "egg_land")]
    EggLand,
    #[serde(rename = "egg_fry")]
    EggFry,
    Feature,
    End,
}
/// One thing that happened. Fields that do not apply are empty.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Event {
    pub tick: u32,
    pub kind: EventKind,
    /// Cell.
    pub x: i32,
    pub y: i32,
    /// Exact position in subunits.
    pub px: i32,
    pub py: i32,
    /// Who acted, died or won. For fire, the owner of the charge.
    pub seat: Option<usize>,
    /// Charge.
    pub id: Option<u64>,
    pub item: Option<Kind>,
    pub quick: Option<bool>,
    /// Direction of a kick, throw, bounce or stopped slide.
    pub dir: Option<Dir>,
    /// Cells covered by an explosion going up, right, down and left.
    pub arms: Option<[i32; 4]>,
    /// Landing cell of a throw or bounce.
    pub land: Option<Point>,
    /// Ticks until a landing or thorn growth.
    pub ticks: Option<u32>,
    /// Whether a broken box was a guaranteed one.
    pub egg: Option<bool>,
    /// Name of a map-specific interaction. Absent on ordinary events.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flame {
    pub at: Point,
    pub left: u32,
    pub quick: bool,
    pub owner: usize,
    /// Charge that made it.
    pub bomb: u64,
    /// Arm it belongs to. Stay marks the center.
    pub dir: Dir,
    /// Cells from the center.
    pub reach: i32,
    /// Last cell of its arm.
    pub tip: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultInfo {
    pub winner: Option<usize>,
    pub reason: &'static str,
}

/// Per-round contact flags for the runner. Warnings and animations do not count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contacts {
    pub prism: bool,
    pub spray: bool,
    pub groove: bool,
    pub line: bool,
    pub wind: bool,
    pub wind_over_line: bool,
    pub wind_into_prism: bool,
}

#[derive(Clone)]
pub struct World {
    pub contacts: Contacts,
    pub rules: Rules,
    pub duel: Option<Duel>,
    pub features: Features,
    pub eggs: Vec<FallingEgg>,
    egg_clock: eggs::Clock,
    pub tick: u32,
    pub players: Vec<Player>,
    pub bombs: Vec<Bomb>,
    pub flames: Vec<Flame>,
    pub items: Vec<(Point, Kind)>,
    pub events: Vec<Event>,
    pub result: Option<ResultInfo>,
    plans: Vec<motion::Intent>,
    tiles: Vec<Tile>,
    hidden: Vec<Option<Kind>>,
    growth: Vec<(u32, Point)>,
    grown: usize,
    warned: usize,
    // Tick being simulated. The public counter already moves on before the verdict.
    stamp: u32,
    next: u64,
    ending: Option<u32>,
}
impl World {
    pub fn tile(&self, [x, y]: Point) -> Tile {
        if x < 0 || y < 0 || x >= self.rules.width || y >= self.rules.height {
            Tile::Wall
        } else {
            self.tiles[(x + y * self.rules.width) as usize]
        }
    }
    fn index(&self, [x, y]: Point) -> usize {
        (y * self.rules.width + x) as usize
    }
    pub fn at(&self, p: Point) -> Point {
        cell(p, self.rules.unit)
    }
    pub fn middle(&self, p: Point) -> Point {
        center(p, self.rules.unit)
    }
    pub fn bomb_at(&self, p: Point) -> Option<usize> {
        self.bombs
            .iter()
            .position(|b| b.grounded() && self.at(b.pos) == p)
    }
    pub fn free(&self, seat: usize) -> i32 {
        self.players[seat].bombs - self.bombs.iter().filter(|b| b.owner == seat).count() as i32
    }
    pub fn warnings(&self) -> impl Iterator<Item = (Point, u32)> + '_ {
        self.growth[self.grown..]
            .iter()
            .take_while(|(t, _)| *t <= self.tick + self.rules.warning)
            .map(|&(t, p)| (p, t - self.tick))
    }
    /// Record an event at an exact position. The caller fills in the rest.
    fn emit(&mut self, kind: EventKind, pos: Point) -> &mut Event {
        let [x, y] = self.at(pos);
        self.events.push(Event {
            tick: self.stamp,
            kind,
            x,
            y,
            px: pos[0],
            py: pos[1],
            seat: None,
            id: None,
            item: None,
            quick: None,
            dir: None,
            arms: None,
            land: None,
            ticks: None,
            egg: None,
            feature: None,
        });
        self.events.last_mut().unwrap()
    }
    fn emit_cell(&mut self, kind: EventKind, at: Point) -> &mut Event {
        self.emit(kind, self.middle(at))
    }
    fn take_stance(&mut self, seat: usize, stance: Stance) {
        let p = &mut self.players[seat];
        if p.stance != stance {
            p.stance = stance;
            p.stance_since = self.stamp;
        }
    }
    pub fn step(&mut self, actions: &[Action]) {
        if self.result.is_some() {
            return;
        }
        self.events.clear();
        self.stamp = self.tick;
        self.grow();
        self.sprinkle();
        if self.duel.is_some() {
            self.rejoin();
        }
        if self.ending.is_none() {
            self.place(actions)
        }
        self.walk(actions);
        self.blow();
        self.transport();
        if self.rules.eggs {
            self.deliver();
        }
        self.collect();
        self.detonate();
        self.casualties(actions);
        if self.duel.is_some() && !actions.iter().any(|a| a.forfeit) {
            self.play_duel();
        }
        self.cool();
        self.tick += 1;
        self.finish(actions);
        if self.ending.is_some() || self.result.is_some() {
            self.eggs.clear();
        }
    }
}

#[test]
fn reject_unusable_bot_timing_and_movement_settings() {
    let mut r = Rules::default();
    for delay in [0, 1 << 31] {
        r.act_delay = delay;
        assert!(r.validate().unwrap_err().contains("act_delay"));
    }
    r.act_delay = 1;
    r.validate().unwrap();
    for speed in [0, 20_000, 50_000, i32::MAX] {
        r.speed = speed;
        assert!(r.validate().unwrap_err().contains("speed"));
    }
    r.speed = 1;
    r.speed_gain = i32::MAX;
    assert!(r.validate().unwrap_err().contains("speed"));
}
