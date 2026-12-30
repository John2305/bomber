//! Everything a display module needs to know about the current frame.
//!
//! [`Snapshot`] is what exists, [`Happening`] is what just took place. Both are
//! ready before any system of the [`Present`] set runs. Positions are in cells,
//! x to the right and y down, with (0.5, 0.5) in the middle of the first cell.
//! Durations are in seconds of round time and stand still during a pause.
use crate::{
    menu::Page,
    session::{LEAD, Phase, Session},
};
use bevy::prelude::*;
use bomber_core::{Bomb, Deed, Dir, Event, Kind, Motion, Point, Stance, Tile, World as Arena};

/// Systems that draw or sound run in this set.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Present;

/// One event of the rules, delivered exactly once to every reader.
#[derive(Message, Clone, Debug)]
pub struct Happening {
    /// Matches [`Snapshot::round`] while that round is on display.
    pub round: u64,
    pub event: Event,
}

/// The single most telling pose. An act takes over for a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Stand,
    Walk,
    Push,
    Place,
    Kick,
    Throw,
    Win,
    Dead,
}
/// Ticks for which placing, kicking and throwing determine the pose.
fn span(d: Deed) -> f64 {
    match d {
        Deed::Place => 10.,
        Deed::Kick => 12.,
        Deed::Throw => 18.,
    }
}

#[derive(Clone, Debug)]
pub struct ActorView {
    pub seat: usize,
    pub role: usize,
    pub at: Vec2,
    pub facing: Dir,
    pub pose: Pose,
    /// Time since the pose began.
    pub age: f32,
    /// The stance below any act, for blending legs and arms.
    pub stance: Stance,
    pub stance_age: f32,
    /// A key can arrive before a tick. Only pose the upper body until it runs.
    pub intent: (Dir, bool),
    /// Latest act and the time since, however long ago.
    pub deed: Option<(Deed, f32)>,
    /// Cells covered on foot since the start of the round.
    pub travel: f32,
    /// Walking speed in cells per second.
    pub speed: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flight {
    Rest,
    Slide {
        dir: Dir,
    },
    Air {
        dir: Dir,
        from: Point,
        to: Point,
        /// From 0 at takeoff to 1 at touchdown of this hop.
        progress: f32,
        /// Duration of this hop.
        seconds: f32,
    },
}
#[derive(Clone, Debug)]
pub struct BombView {
    pub id: u64,
    pub owner: usize,
    pub quick: bool,
    pub fire: i32,
    /// Ground position, also in flight.
    pub at: Vec2,
    /// Time until it goes off, for a flying charge at least until it lands.
    pub left: f32,
    /// Full fuse length.
    pub total: f32,
    /// Hit by another blast and about to follow.
    pub triggered: bool,
    pub flight: Flight,
}
impl BombView {
    /// Height above the ground on an arc with the given peak.
    pub fn height(&self, peak: f32) -> f32 {
        match self.flight {
            Flight::Air { progress, .. } => peak * 4. * progress * (1. - progress),
            _ => 0.,
        }
    }
}
#[derive(Clone, Debug)]
pub struct FlameView {
    pub bomb: u64,
    pub owner: usize,
    pub quick: bool,
    pub at: Point,
    /// Stay in the center.
    pub dir: Dir,
    /// Cells from the center.
    pub reach: i32,
    /// Last cell of its arm.
    pub tip: bool,
    pub age: f32,
    pub left: f32,
}

#[derive(Resource, Clone, Debug)]
pub struct Snapshot {
    /// Changes with every board. Entities of an older round are obsolete.
    pub round: u64,
    /// Selects the appearance of breakable props independently of entity lifetime.
    pub(crate) scenery_seed: u64,
    /// Menu also while the result of a match is shown: there is no board.
    pub phase: Phase,
    /// Round time. Goes on after the decision until the board is replaced.
    pub now: f32,
    /// Time since the board was put up, countdown included. For everything
    /// that also moves before the start.
    pub clock: f32,
    /// Time until the start while counting down.
    pub waiting: Option<f32>,
    pub size: [i32; 2],
    /// Dynamic board features after the current simulation step.
    pub features: bomber_core::Features,
    /// Subunits along one cell, the scale of the positions in events.
    pub unit: f32,
    /// Cells of the field including its boundary, row by row.
    pub tiles: Vec<(Point, Tile)>,
    pub actors: Vec<ActorView>,
    pub bombs: Vec<BombView>,
    pub flames: Vec<FlameView>,
    pub items: Vec<(Point, Kind)>,
    /// Cell and time left until a delivery, in seconds.
    pub eggs: Vec<(Point, f32)>,
    /// Boxes on fire and the time until they are gone.
    pub burning: Vec<(Point, f32)>,
    /// Cells about to be overgrown and the time until then.
    pub warnings: Vec<(Point, f32)>,
    pub debug: bool,
}
impl Snapshot {
    /// World position of a point of the field, whose middle is the origin.
    pub fn ground(&self, at: Vec2, height: f32) -> Vec3 {
        Vec3::new(
            at.x - self.size[0] as f32 / 2.,
            height,
            at.y - self.size[1] as f32 / 2.,
        )
    }
    /// Position from an event, in cells.
    pub fn cells(&self, px: i32, py: i32) -> Vec2 {
        Vec2::new(px as f32, py as f32) / self.unit
    }
    pub fn tile(&self, at: Point, height: f32) -> Vec3 {
        self.ground(middle(at), height)
    }
}
pub fn middle([x, y]: Point) -> Vec2 {
    Vec2::new(x as f32 + 0.5, y as f32 + 0.5)
}
/// Unit vector of a direction in world space.
pub fn heading(d: Dir) -> Vec3 {
    let [x, y] = d.offset([0, 0], 1);
    Vec3::new(x as f32, 0., y as f32)
}

fn bomb(b: &Bomb, old: Option<&Bomb>, w: &Arena, alpha: f32) -> BombView {
    let rate = w.rules.tick_rate as f32;
    let cells = |p: Point| Vec2::new(p[0] as f32, p[1] as f32) / w.rules.unit as f32;
    // The interval on display belongs to the hop that was under way before the
    // latest tick, which may just have ended with a landing or a bounce.
    let hop = [old, Some(b)]
        .into_iter()
        .flatten()
        .find_map(|v| match v.motion {
            Motion::Air {
                dir,
                land,
                left,
                total,
            } => {
                let done = if old.is_some() {
                    (total - left) as f32 + alpha
                } else {
                    (total - left) as f32 * alpha
                };
                Some((v.pos, dir, land, total, done / total as f32))
            }
            _ => None,
        });
    let (at, flight) = if let Some((from, dir, to, total, progress)) = hop {
        let progress = progress.min(1.);
        (
            cells(from).lerp(middle(to), progress),
            Flight::Air {
                dir,
                from: w.at(from),
                to,
                progress,
                seconds: total as f32 / rate,
            },
        )
    } else {
        let at = cells(old.map_or(b.pos, |v| v.pos)).lerp(cells(b.pos), alpha);
        let flight = match b.motion {
            Motion::Slide(dir) => Flight::Slide { dir },
            _ => Flight::Rest,
        };
        (at, flight)
    };
    let air = match b.motion {
        Motion::Air { left, .. } => left,
        _ => 0,
    };
    BombView {
        id: b.id,
        owner: b.owner,
        quick: b.quick,
        fire: b.fire,
        at,
        left: (b.fuse.max(air) as f32 - alpha).max(0.) / rate,
        total: b.total as f32 / rate,
        triggered: b.triggered,
        flight,
    }
}

impl Session {
    pub fn snapshot(&self) -> Snapshot {
        let (w, old, alpha) = (&self.world, &self.previous, self.alpha);
        let r = &w.rules;
        let rate = r.tick_rate as f32;
        let unit = r.unit as f32;
        let now = self.now();
        let since = |tick: u32| ((now - tick as f64).max(0.)) as f32 / rate;
        let cells = |p: Point| Vec2::new(p[0] as f32, p[1] as f32) / unit;
        let layouts = self.layouts();
        let actors = w
            .players
            .iter()
            .zip(&old.players)
            .map(|(p, q)| {
                let stance = match p.stance {
                    Stance::Stand => Pose::Stand,
                    Stance::Walk => Pose::Walk,
                    Stance::Push => Pose::Push,
                    Stance::Win => Pose::Win,
                    Stance::Dead => Pose::Dead,
                };
                let act = p
                    .deed
                    .filter(|&(d, t)| p.alive && stance != Pose::Win && now - (t as f64) < span(d));
                let (pose, start) = match act {
                    Some((Deed::Place, t)) => (Pose::Place, t),
                    Some((Deed::Kick, t)) => (Pose::Kick, t),
                    Some((Deed::Throw, t)) => (Pose::Throw, t),
                    None => (stance, p.stance_since),
                };
                let intent = if self.phase == Phase::Play
                    && !self.paused
                    && !self.playback
                    && p.alive
                    && self.input[p.seat] == 0
                {
                    self.keys.intent(layouts, p.seat)
                } else {
                    (Dir::Stay, false)
                };
                ActorView {
                    intent,
                    seat: p.seat,
                    role: self.roles[p.seat],
                    at: if p.alive && !q.alive {
                        cells(p.pos)
                    } else {
                        cells(q.pos).lerp(cells(p.pos), alpha)
                    },
                    facing: p.dir,
                    pose,
                    age: since(start),
                    stance: p.stance,
                    stance_age: since(p.stance_since),
                    deed: p.deed.map(|(d, t)| (d, since(t))),
                    travel: (q.travel as f32 + (p.travel - q.travel) as f32 * alpha) / unit,
                    speed: p.speed as f32 * rate / unit,
                }
            })
            .collect();
        let bombs = w
            .bombs
            .iter()
            .map(|b| bomb(b, old.bombs.iter().find(|v| v.id == b.id), w, alpha))
            .collect();
        // Flames keep fading in the frozen board after the decision.
        let elapsed = alpha + self.after as f32;
        // Casualties are decided *before* cooling. The last damaging step
        // has already vanished from the new board, but still belongs to this
        // interpolation interval. Thorns clear their cells before casualties.
        let fade = |left: u32| (left as f32 + 1. - elapsed).max(0.) / rate;
        let ending = old
            .flames
            .iter()
            .filter(|f| f.left == 1 && old.tick + 1 == w.tick && w.tile(f.at) != Tile::Thorn)
            .map(|f| (f, 0));
        let flames: Vec<_> = w
            .flames
            .iter()
            .map(|f| (f, f.left))
            .chain(ending)
            .filter(|(_, left)| self.after == 0. || fade(*left) > 0.)
            .map(|(f, left)| FlameView {
                bomb: f.bomb,
                owner: f.owner,
                quick: f.quick,
                at: f.at,
                dir: f.dir,
                reach: f.reach,
                tip: f.tip,
                age: ((r.flame - 1).saturating_sub(left) as f32 + elapsed) / rate,
                left: fade(left),
            })
            .collect();
        let tiles: Vec<_> = (-1..=r.height)
            .flat_map(|y| (-1..=r.width).map(move |x| [x, y]))
            .map(|p| {
                let tile = w.tile(p);
                if self.after > 0. && tile == Tile::Burning && !flames.iter().any(|f| f.at == p) {
                    (p, Tile::Floor)
                } else {
                    (p, tile)
                }
            })
            .collect();
        let burning = tiles
            .iter()
            .filter(|t| t.1 == Tile::Burning)
            .map(|t| {
                let here = w.flames.iter().filter(|f| f.at == t.0);
                (t.0, fade(here.map(|f| f.left).max().unwrap_or(0)))
            })
            .collect();
        Snapshot {
            round: self.serial,
            scenery_seed: self.scenery_seed(),
            // The result has a stage of its own.
            phase: if self.page() == Some(Page::Result) {
                Phase::Menu
            } else {
                self.phase
            },
            now: now as f32 / rate,
            clock: self.lead as f32 + now as f32 / rate,
            waiting: matches!(self.phase, Phase::Loading | Phase::Ready)
                .then(|| (LEAD - self.lead) as f32),
            size: [r.width, r.height],
            features: w.features.clone(),
            unit,
            tiles,
            actors,
            bombs,
            flames,
            items: w.items.clone(),
            eggs: w
                .eggs
                .iter()
                .map(|e| (e.at, (e.left as f32 - alpha).max(0.) / rate))
                .collect(),
            burning,
            warnings: w
                .warnings()
                .map(|(p, t)| (p, (t as f32 - alpha).max(0.) / rate))
                .collect(),
            debug: self.debug,
        }
    }
}
pub fn capture(s: Res<Session>, mut view: ResMut<Snapshot>) {
    *view = s.snapshot()
}
