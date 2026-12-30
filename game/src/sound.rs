//! Score the same immutable frame the renderer uses. No timers on the audio thread.
#[cfg(test)]
mod checks;
pub mod mix;

use crate::{
    arena, bombs,
    session::{Cue, Phase, Session},
    theme::Theme,
    view::{Happening, Snapshot},
};
use bevy::prelude::*;
use bomber_core::{Event, EventKind, Kind, Stance, Tile};
use mix::{Bed, Hit};
use std::collections::HashMap;

pub fn tracks(theme: &Theme) -> [&str; 3] {
    let m = &theme.music;
    // The first objective themes borrowed the music of their scenery.
    // Upgrade those pairs only, keeping any custom soundtrack intact.
    match (theme.id.as_str(), m.battle.as_str(), m.tense.as_str()) {
        ("treasure", "letterpress_battle", "letterpress_tense") => {
            return [&m.menu, "treasure_battle", "treasure_tense"];
        }
        ("sweep", "kite_hill_battle", "kite_hill_tense") => {
            return [&m.menu, "sweep_battle", "sweep_tense"];
        }
        _ => (),
    }
    if from_workshop(&theme.id) && m.battle == "jungle_battle" {
        return [&m.menu, "mosaic_battle", "mosaic_tense"];
    }
    [&m.menu, &m.battle, &m.tense]
}

fn from_workshop(id: &str) -> bool {
    matches!(
        id,
        "mosaic" | "pinwheel" | "cloudstep" | "shuttle" | "windsock"
    )
}

// A broken special tile also emits a regular Break for scoring. A chain can
// strike the back and front together, or emit Break before its material cue.
fn brick_opened(events: &[&Event], tile: &Event) -> bool {
    events.iter().any(|e| {
        e.kind == EventKind::Feature
            && (e.tick, e.x, e.y) == (tile.tick, tile.x, tile.y)
            && match e.feature.as_deref() {
                Some("cheese") => true,
                Some("shutter") => e.land.is_some(),
                _ => false,
            }
    })
}

#[derive(Default)]
struct Wick {
    fire: i32,
    triggered: bool,
    beat: u32,
}
#[derive(Default)]
pub struct Score {
    board: Option<u64>,
    wicks: HashMap<u64, Wick>,
    drops: Vec<bomber_core::Point>,
    air_clock: Option<f32>,
    last_swell: Option<u32>,
    last_blast: Option<f32>,
    feet: Vec<(u32, bool)>,
    urgent: bool,
    note: u32,
    blast: u32,
}

pub fn point(s: &Session) -> bool {
    let target = s.world.rules.wins;
    target > 1 && s.score.iter().any(|v| *v + 1 == target)
}

impl Score {
    pub fn frame<'a>(
        &mut self,
        s: &Session,
        v: &Snapshot,
        theme: &Theme,
        events: impl IntoIterator<Item = &'a Event>,
        cues: impl IntoIterator<Item = Cue>,
    ) -> (Bed, Vec<Hit>) {
        let [music, effects] = s.settings.gains();
        let in_menu = v.phase == Phase::Menu;
        let mosaic = from_workshop(&theme.id);
        let post = theme.id == "post_office";
        let billiards = theme.id == "cue_hall";
        let baths = theme.id == "bathhouse";
        let printing = theme.id == "letterpress";
        let stage = theme.id == "shadow_theatre";
        let pier = theme.id == "dockyard";
        let kites = theme.id == "kite_hill";
        let roof = theme.id == "rooftops";
        let r = &s.world.rules;
        let left = r.limit().saturating_sub(s.world.tick);
        let last = r.minutes != 0 && left <= r.tick_rate * 30;
        // The last beetle or a handful of missing points can arrive well
        // before the final thirty seconds. A spill lets the music relax.
        let close = s
            .world
            .objective
            .as_ref()
            .is_some_and(|o| match r.map.goal {
                Some(bomber_core::Goal::Treasure { target, .. }) => {
                    o.score.iter().any(|&n| n + 4 >= target)
                }
                Some(bomber_core::Goal::Sweep { .. }) => o.score.contains(&1),
                _ => false,
            });
        let tight = if last || close {
            1.
        } else if point(s) {
            0.46
        } else {
            0.
        };
        let bed = Bed {
            menu: if in_menu { 1. } else { 0. },
            battle: if in_menu {
                0.
            } else if matches!(s.phase, Phase::Break | Phase::Over) {
                0.25
            } else {
                1. - tight * 0.15
            },
            tense: if matches!(v.phase, Phase::Play | Phase::Ready) {
                tight
            } else {
                0.
            },
            music,
            effects,
            pause: s.paused,
        };
        if self.board != Some(v.round) {
            *self = Self {
                board: Some(v.round),
                note: v.round as u32,
                ..Default::default()
            };
        }
        let mut hits = Vec::new();
        let middle = Vec2::new(v.size[0] as f32 * 0.5, v.size[1] as f32 * 0.5);
        let mut play = |name: &str, at: Vec2, gain: f32, jitter: f32| {
            self.note = self.note.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = ((self.note >> 8) as f32 / 8388608.) - 1.;
            let pan = ((at.x - middle.x) / middle.x.max(1.)).clamp(-1., 1.);
            let depth = ((at.y - middle.y) / middle.y.max(1.)).clamp(-1., 1.);
            hits.push(Hit {
                name: name.to_owned(),
                pan,
                gain: gain * (1. + 0.28 * depth),
                rate: 1. + noise * jitter,
            });
        };
        for c in cues {
            if s.league.skipping && matches!(c, Cue::Count(_)) {
                continue;
            }
            match c {
                Cue::Move => play("menu", middle, 0.55, 0.04),
                Cue::Editor(name) => play(
                    name,
                    middle,
                    if name == "editor_cursor" { 0.51 } else { 0.77 },
                    0.038,
                ),
                Cue::Change => play("change", middle, 0.6, 0.04),
                Cue::Confirm => play("confirm", middle, 0.83, 0.),
                Cue::Back => play("back", middle, 0.81, 0.),
                Cue::Reserved => {
                    play("back", middle, 0.43, 0.);
                    play(mix::RESERVED_PUSH, middle, 0.78, 0.);
                }
                Cue::Count(0) => play("start", middle, 0.97, 0.),
                Cue::Count(n) => {
                    if n == 3 && point(s) {
                        play("point", middle, 0.74, 0.)
                    }
                    play(&format!("count_{n}"), middle, 0.8, 0.);
                }
            }
        }
        if in_menu || s.paused || s.league.skipping {
            return (bed, hits);
        }
        if last && !self.urgent && s.phase == Phase::Play {
            self.urgent = true;
            play("thirty", middle, 0.94, 0.);
        }
        // Begin on the visible part of the fall. Track the cell so pauses,
        // high frame rates and spectator speed changes cannot replay the cue.
        self.drops.retain(|p| v.eggs.iter().any(|e| e.0 == *p));
        for &(p, left) in &v.eggs {
            if left <= 0.72 && !self.drops.contains(&p) && s.phase == Phase::Play {
                play("egg_fall", crate::view::middle(p), 0.72, 0.02);
                self.drops.push(p);
            }
        }
        let mut breaking = 0f32;
        let mut bursts = 0f32;
        let mut jets = [false; 2];
        let mut screens = [[false; 2]; 2];
        let mut bricks = [[false; 2]; 3];
        let mut gust = [false; 2];
        let mut contacts = [[false; 2]; 7];
        let mut impressed = false;
        let frame: Vec<_> = events.into_iter().collect();
        let mut events = frame.iter().copied().peekable();
        while let Some(e) = events.next() {
            let at = v.cells(e.px, e.py);
            use EventKind::*;
            match e.kind {
                Start => {
                    if !s.staged {
                        play("start", middle, 0.95, 0.)
                    }
                }
                Feature if s.world.objective.is_some() => {
                    let Some(name) = e.feature.as_deref() else {
                        continue;
                    };
                    let (i, gain, jitter) = match name {
                        "gem1" => (0, 0.86, 0.012),
                        "gem2" => (1, 0.92, 0.012),
                        "gem3" => (2, 1.00, 0.012),
                        "spill" => (3, 1.03, 0.035),
                        "respawn" => (4, 0.96, 0.009),
                        "bug_hit" => (5, 1.06, 0.053),
                        "bug_in" => (6, 0.84, 0.064),
                        _ => continue,
                    };
                    // A row of beetles can fall at once. Sound both banks
                    // once each, with the incoming one at its actual landing.
                    let seen = &mut contacts[i][usize::from(at.x >= middle.x)];
                    if !std::mem::replace(seen, true) {
                        play(name, at, gain, jitter);
                    }
                }
                Feature if matches!(e.feature.as_deref(), Some("breeze_warning" | "breeze")) => {
                    // One cue per board, even if several flags or players moved.
                    let warn = e.feature.as_deref() == Some("breeze_warning");
                    if std::mem::replace(&mut gust[usize::from(warn)], true) {
                        continue;
                    }
                    let [dx, _] = e.dir.unwrap_or_default().offset([0, 0], 1);
                    let side = Vec2::X * (dx as f32 * middle.x);
                    if warn {
                        play("breeze_warning", middle - side * 0.35, 0.86, 0.);
                    } else {
                        play("breeze", middle - side * 0.72, 0.92, 0.);
                        play("breeze_tail", middle + side * 0.72, 0.87, 0.);
                    }
                }
                Feature if matches!(e.feature.as_deref(), Some("cheese" | "shutter")) => {
                    let (i, name, gain) = if e.feature.as_deref() == Some("cheese") {
                        (0, "cheese", 0.94)
                    } else if e.land.is_some() {
                        (1, "shutter", 0.97)
                    } else if brick_opened(&frame, e) {
                        continue;
                    } else {
                        (2, "shutter_stop", 0.84)
                    };
                    // Preserve both sides, but a row of blocks should not
                    // cover up the detonation or the next wind warning.
                    let seen = &mut bricks[i][usize::from(at.x >= middle.x)];
                    if !std::mem::replace(seen, true) {
                        play(name, at, gain, 0.041);
                    }
                }
                Feature if e.feature.as_deref() == Some("spike") => {
                    play("spike", at, 0.91, 0.035);
                }
                Feature if e.feature.as_deref() == Some("spike_hit") => {
                    // Explode still contributes the weight of the blast.
                    play("spike_hit", at, 0.88, 0.022);
                }
                Feature if e.feature.as_deref() == Some("snag") => {
                    let name = if e.quick == Some(true) {
                        "twang_light"
                    } else {
                        "twang"
                    };
                    play(name, at, 0.98, 0.045);
                }
                Feature if e.feature.as_deref() == Some("bend") => {
                    let (name, gain) = if e.quick == Some(true) {
                        ("rail_light", 0.92)
                    } else {
                        ("rail", 1.01)
                    };
                    play(name, at, gain, 0.047);
                }
                Feature if matches!(e.feature.as_deref(), Some("screen" | "pivot")) => {
                    // The paper catches the flame now. Only the later rule event moves
                    // the hinge. Limit a chain to one of each cue on either side.
                    let moving = e.feature.as_deref() == Some("pivot");
                    let seen = &mut screens[usize::from(moving)][usize::from(at.x >= middle.x)];
                    if !*seen {
                        let (name, gain) = if moving {
                            ("hinge", if mosaic { 1.04 } else { 0.76 })
                        } else if e.quick == Some(true) {
                            ("paper_tap", 0.72)
                        } else {
                            ("paper_thump", 0.93)
                        };
                        play(name, at, gain, if moving { 0.026 } else { 0.063 });
                        *seen = true;
                    }
                }
                Feature if e.feature.as_deref() == Some("steam") => {
                    // Preserve both ends of the stereo field during a chain.
                    let seen = &mut jets[usize::from(at.x >= middle.x)];
                    if !*seen {
                        let (sound, gain) = if e.quick == Some(true) {
                            (
                                if e.id.unwrap_or(0) % 3 == 0 {
                                    "water_drop"
                                } else {
                                    "water_mist"
                                },
                                0.66,
                            )
                        } else {
                            ("steam", 0.87)
                        };
                        play(sound, at, gain, 0.097);
                        *seen = true;
                    }
                }
                Feature | EggWarning => (),
                EggLand => play("egg_crack", at, 0.59, 0.04),
                EggFry => play("egg_fry", at, 0.67, 0.025),
                Place if printing => play("typeset", at, 0.82, 0.077),
                Place => play("place", at, 0.94, 0.085),
                Kick if roof => play("slate_kick", at, 1.18, 0.055),
                Kick => play("kick", at, 1.23, 0.055),
                Throw => play("throw", at, 1., 0.065),
                Bounce => {
                    let sorted = (post || mosaic) && v.features.sorting.contains(&[e.x, e.y]);
                    play("bounce", at, if sorted { 0.58 } else { 0.84 }, 0.14);
                    if sorted {
                        play("stamp", at, 0.65, 0.062);
                    }
                }
                Land => play("land", at, 0.78, 0.065),
                // The line catch includes the stop. Do not double that transient.
                Stop if e.id.is_some()
                    && events.peek().is_some_and(|next| {
                        next.kind == Feature
                            && next.id == e.id
                            && next.feature.as_deref() == Some("snag")
                    }) =>
                {
                    ()
                }
                // Match the visible ripple, including on the long layout.
                Stop if roof
                    && e.dir.is_some_and(|d| d.axis() == 0)
                    && r.map.open_rows().any(|row| row == e.y) =>
                {
                    let cue = if e.quick == Some(true) {
                        "ridge_light"
                    } else {
                        "ridge_stop"
                    };
                    play(cue, at, 0.88, 0.053)
                }
                Stop => play("stop", at, 0.74, 0.08),
                Dud => play("dud", at, 0.95, 0.065),
                Explode => {
                    let wick = e.id.and_then(|id| self.wicks.get(&id));
                    let power = wick.map(|w| w.fire).unwrap_or_else(|| {
                        e.arms.unwrap_or_default().into_iter().max().unwrap_or(2)
                    });
                    let layer = match power {
                        ..=2 => 0,
                        3..=4 => 1,
                        _ => 2,
                    };
                    let gain = 1. / (1. + bursts * 0.44).sqrt();
                    bursts += 1.;
                    if wick.is_some_and(|w| w.triggered) {
                        play("chain", at, 0.86 * gain, 0.085);
                    }
                    if e.quick == Some(true) {
                        play("pollen", at, 0.68 * gain, 0.16);
                    } else {
                        let variant = [0, 2, 1, 3][(self.blast % 4) as usize];
                        self.blast = self.blast.wrapping_add(1);
                        // A chain of thrown charges often lands a few ticks apart.
                        // Keep the first attack and leave room for cord and water cues.
                        let clustered = (kites || roof || mosaic)
                            && self
                                .last_blast
                                .replace(v.clock)
                                .is_some_and(|then| (0.0..0.16).contains(&(v.clock - then)));
                        let power = if clustered && (roof || mosaic) {
                            0.45
                        } else if clustered {
                            0.53
                        } else if post || mosaic {
                            0.67
                        } else if roof {
                            0.70
                        } else if pier {
                            0.71
                        } else {
                            0.79
                        };
                        play(&format!("blast_{layer}_{variant}"), at, power * gain, 0.065);
                    }
                }
                Break if brick_opened(&frame, e) => (),
                Break => {
                    let name = if printing || mosaic {
                        // Several loose letters can fall in the same press stroke.
                        if !impressed
                            && v.features
                                .letterpress
                                .is_some_and(|cases| cases.contains([e.x, e.y]))
                        {
                            play("platen", at, 0.68, 0.054);
                            impressed = true;
                        }
                        if mosaic {
                            if e.egg == Some(true) {
                                "mosaic_open"
                            } else {
                                "mosaic_break"
                            }
                        } else if e.egg == Some(true) {
                            "type_gilt"
                        } else {
                            "type_loose"
                        }
                    } else if roof {
                        if e.egg == Some(true) {
                            "gold_lamp"
                        } else {
                            "wet_jar"
                        }
                    } else if kites {
                        if e.egg == Some(true) {
                            "spool"
                        } else {
                            "paper_fold"
                        }
                    } else if pier {
                        if e.egg == Some(true) {
                            "buoy_bell"
                        } else {
                            "fish_crate"
                        }
                    } else if stage {
                        if e.egg == Some(true) {
                            "lantern"
                        } else {
                            "lacquer"
                        }
                    } else if baths {
                        if e.egg == Some(true) { "duck" } else { "pail" }
                    } else if billiards {
                        if e.egg == Some(true) {
                            "rack_gold"
                        } else {
                            "rack"
                        }
                    } else if post {
                        if e.egg == Some(true) {
                            play("desk_bell", at, 0.72, 0.021);
                        }
                        "paper"
                    } else if e.egg == Some(true) {
                        "egg"
                    } else {
                        let prop = arena::dress(theme, v.round, [e.x, e.y], Tile::Box).0;
                        match prop.split('_').next() {
                            Some("tree") => "tree",
                            Some("pot") => "pot",
                            _ => "log",
                        }
                    };
                    let level = if (pier || kites || roof || mosaic) && e.egg == Some(true) {
                        0.84
                    } else if roof {
                        0.53
                    } else if baths || pier || kites {
                        0.72
                    } else if post {
                        0.35
                    } else {
                        0.54
                    };
                    play(name, at, level / (1. + breaking * 0.68).sqrt(), 0.11);
                    breaking += 1.;
                }
                Reveal => play("reveal", at, 0.65, 0.025),
                Pickup => play(
                    match e.item {
                        Some(Kind::Bomb) => "capacity",
                        Some(Kind::Fire) => "fire",
                        _ => "speed",
                    },
                    at,
                    1.03,
                    0.016,
                ),
                Burn => play("burn", at, 0.72, 0.12),
                Death if s.world.objective.is_some() => play("knocked", at, 0.81, 0.043),
                Death => play("death", at, 1.16, 0.045),
                Warning => play("warning", at, 0.53, 0.055),
                Thorn => play("thorn", at, 0.59, 0.1),
                End => play(
                    if e.seat.is_some() { "win" } else { "draw" },
                    Vec2::new(
                        middle.x
                            * e.seat.map_or(1., |i| {
                                let left = s
                                    .world
                                    .objective
                                    .as_ref()
                                    .map_or(i == 0, |o| o.home[i][0] < r.width / 2);
                                if left { 0.56 } else { 1.44 }
                            }),
                        middle.y,
                    ),
                    1.09,
                    0.,
                ),
            }
        }
        self.wicks
            .retain(|id, _| v.bombs.iter().any(|b| b.id == *id));
        if s.phase != Phase::Play {
            return (bed, hits);
        }
        // A very occasional pass along either hedge. The flight path
        // crosses the camera side of each hedge once per wing cycle.
        if matches!(theme.id.as_str(), "jungle" | "jungle_pixel") {
            let now = v.clock;
            if let Some(prev) = self.air_clock.replace(now)
                && now > prev
                && now - prev < 1.
                && !last
                && v.bombs.is_empty()
                && v.flames.is_empty()
            {
                let span = std::f32::consts::TAU / 1.16 * 5.;
                for (t, id, side, gain) in [
                    (1.45, "jungle_leaves", -0.56, 0.11),
                    (3.71, "jungle_wings", 0.83, 0.084),
                    (8.15, "jungle_wings", -0.83, 0.083),
                    (11.16, "jungle_leaves", 0.38, 0.09),
                    (21.62, "jungle_leaves", -0.35, 0.12),
                ] {
                    if ((now - t) / span).floor() != ((prev - t) / span).floor() {
                        play(id, middle + Vec2::X * middle.x * side, gain, 0.075);
                    }
                }
            }
        }
        // Wait briefly for the previous blast to clear. If the whole
        // interval is noisy, leave it quiet until the next wash.
        if (pier || roof) && !last {
            let played = (v.clock - s.lead as f32).max(0.);
            let spacing = if roof { 3.61 } else { 4.27 };
            let interval = (played / spacing) as u32;
            if self.last_swell != Some(interval)
                && (0.35..3.07).contains(&(played % spacing))
                && v.bombs.len() <= 2
                && v.flames.is_empty()
                && v.bombs.iter().all(|b| b.left > 0.45)
            {
                let (name, side, level) = match (roof, interval % 2) {
                    (true, 0) => ("gutter_0", 0.76, 0.29),
                    (true, _) => ("gutter_1", -0.72, 0.29),
                    (false, 0) => ("lapping_0", -0.58, 0.36),
                    (false, _) => ("lapping_1", 0.55, 0.36),
                };
                play(name, middle + Vec2::X * middle.x * side, level, 0.045);
                self.last_swell = Some(interval);
            }
        }
        let soften = 1. / (v.bombs.len().max(1) as f32).sqrt();
        for b in &v.bombs {
            let wick = self.wicks.entry(b.id).or_default();
            let (stage, beats) = bombs::stage(b);
            let beat = ((beats + 9.) / 26.) as u32;
            if !b.triggered && beat > wick.beat {
                play(
                    &format!("fuse_{stage}"),
                    b.at,
                    (0.28 + stage as f32 * 0.155) * soften,
                    0.15,
                );
            }
            *wick = Wick {
                fire: b.fire,
                triggered: b.triggered,
                beat,
            };
        }
        self.feet.resize(v.actors.len(), (0, false));
        for a in &v.actors {
            let Some((last, lean)) = self.feet.get_mut(a.seat) else {
                continue;
            };
            let step = (a.travel * 1.17 + 0.65) as u32;
            // The shell strike is the footfall. Do not double it with a step.
            let striking = matches!(a.deed, Some((bomber_core::Deed::Kick, age)) if age < 0.14);
            if step > *last && !striking {
                let p = (a.at.floor().x + a.at.floor().y) as i32;
                let mat = if roof {
                    "slate"
                } else if kites {
                    "turf"
                } else if pier {
                    "plank"
                } else if stage {
                    "stage"
                } else if printing {
                    "proof"
                } else if baths {
                    "wet"
                } else if billiards {
                    "felt"
                } else if post {
                    "tile"
                } else if p % 2 == 0 {
                    "grass"
                } else {
                    "soil"
                };
                if mosaic {
                    play("mosaic_step", a.at, 0.20, 0.13);
                } else {
                    play(
                        &format!("{mat}_{}", (step + a.seat as u32) % 3),
                        a.at,
                        0.175,
                        0.13,
                    );
                }
            }
            *last = step;
            let push = a.stance == Stance::Push;
            if !*lean && push {
                play(
                    if mosaic { "mosaic_bump" } else { "push" },
                    a.at,
                    0.54,
                    0.085,
                )
            }
            *lean = push;
        }
        (bed, hits)
    }
}

mod stream;
pub(crate) use stream::register;
pub use stream::{Print, play};
