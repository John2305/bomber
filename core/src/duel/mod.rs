//! Timed duels use the same arena, drops and live charges as classic rounds.
use super::*;
use std::cmp::Ordering;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Duel {
    /// Starting corners by seat, including the rotation of this round.
    pub home: [Point; 2],
    pub score: [u32; 2],
    pub self_kills: [u32; 2],
    /// Opponent knockouts since the last death and the best run so far.
    pub streak: [u32; 2],
    pub best: [u32; 2],
    pub respawn: [u32; 2],
    pub shield: [u32; 2],
    pub overtime: bool,
    /// Ticks left in the current period.
    pub left: u32,
}

impl Rules {
    /// Limit the opening in dense duels without changing the map underneath
    /// the mode selector. Fixed drawings and guaranteed drops take precedence.
    pub fn opening_boxes(&self) -> usize {
        const DUEL_LIMIT: usize = 60;
        if !self.duel || self.boxes <= DUEL_LIMIT {
            return self.boxes;
        }
        let fixed = self
            .map
            .layout
            .iter()
            .flat_map(|row| row.bytes())
            .filter(|&c| matches!(c, b'+' | b'G'))
            .count();
        // Guaranteed pickups can use the fixed crates themselves.
        let minimum = fixed.max(2 * self.egg_pairs);
        let drops = 2 * self.per_half.iter().sum::<usize>();
        self.boxes.min(DUEL_LIMIT.max(minimum).max(drops))
    }

    pub fn apply_duel_settings(&mut self) {
        if self.duel {
            self.wins = 1;
            self.shrink = false;
            if !matches!(self.minutes, 2 | 3 | 5) {
                self.minutes = 3;
            }
        }
    }
}

fn distance(a: Point, b: Point) -> i32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs()
}

impl World {
    pub(super) fn start_duel(&mut self) {
        self.duel = self.rules.duel.then(|| Duel {
            home: [0, 1].map(|seat| self.at(self.players[seat].pos)),
            left: self.rules.limit(),
            ..Duel::default()
        });
    }

    /// Called on an actual placement, kick or throw, before checking for fire.
    pub(super) fn cancel_shield(&mut self, seat: usize) {
        if let Some(d) = &mut self.duel {
            d.shield[seat] = 0;
        }
    }

    fn return_cell(&self, d: &Duel, seat: usize) -> Option<Point> {
        let other = &self.players[1 - seat];
        let away = d.home[1 - seat];
        let mut home = d.home[seat];
        if other.alive {
            let at = self.at(other.pos);
            if distance(away, at) > distance(home, at) {
                home = away;
            }
        }
        let clear = |p| {
            self.tile(p) == Tile::Floor
                && !self.flames.iter().any(|f| f.at == p)
                && !self.bombs.iter().any(|b| match b.motion {
                    Motion::Air { land, .. } => land == p,
                    _ => self.at(b.pos) == p,
                })
                && !(other.alive && self.at(other.pos) == p)
        };
        if clear(home) {
            return Some(home);
        }
        // Break equal distances in the corner's own coordinates so that
        // rotating the board also rotates the chosen neighboring cell.
        let w = self.rules.width;
        (0..self.rules.height)
            .flat_map(|y| (0..w).map(move |x| [x, y]))
            .filter(|&p| clear(p))
            .min_by_key(|&p| (distance(home, p), (home[0] - p[0]).abs()))
    }

    pub(super) fn rejoin(&mut self) {
        let Some(mut d) = self.duel.take() else {
            return;
        };
        // Choose both returns against the same board. With just one free
        // floor cell, neither player receives priority by seat number.
        let targets = [0, 1].map(|seat| {
            if d.respawn[seat] == 1 {
                self.return_cell(&d, seat)
            } else {
                None
            }
        });
        for (seat, target) in targets.into_iter().enumerate() {
            d.shield[seat] = d.shield[seat].saturating_sub(1);
            if d.respawn[seat] > 1 {
                d.respawn[seat] -= 1;
                continue;
            }
            let Some(at) = target else { continue };
            if targets[1 - seat] == Some(at) {
                continue;
            }
            let pos = self.middle(at);
            let p = &mut self.players[seat];
            p.pos = pos;
            p.dir = if at[0] <= self.rules.width / 2 {
                Dir::Right
            } else {
                Dir::Left
            };
            p.alive = true;
            p.moving = false;
            p.pushing = None;
            p.self_kill = false;
            p.deed = None;
            p.aligning = None;
            p.held_throw = None;
            p.retry = 0;
            p.coast = 0;
            self.take_stance(seat, Stance::Stand);
            d.respawn[seat] = 0;
            d.shield[seat] = self.rules.tick_rate * 3 / 2;
            let e = self.emit_cell(EventKind::Feature, at);
            e.seat = Some(seat);
            e.feature = Some("respawn".into());
            e.ticks = Some(d.shield[seat]);
        }
        self.duel = Some(d);
    }

    /// Score both victims before resetting either streak or checking the clock.
    pub(super) fn play_duel(&mut self) {
        let Some(d) = &mut self.duel else { return };
        let down = [0, 1].map(|i| !self.players[i].alive && d.respawn[i] == 0);
        for seat in 0..2 {
            if down[1 - seat] {
                d.score[seat] += 1;
                if !self.players[1 - seat].self_kill {
                    d.streak[seat] += 1;
                    d.best[seat] = d.best[seat].max(d.streak[seat]);
                }
            }
            if down[seat] {
                d.self_kills[seat] += u32::from(self.players[seat].self_kill);
                d.streak[seat] = 0;
                d.respawn[seat] = self.rules.tick_rate * 2;
                d.shield[seat] = 0;
            }
        }
        let elapsed = self.tick + 1;
        let limit = self.rules.limit();
        if elapsed >= limit && d.score[0] == d.score[1] {
            d.overtime = true;
        }
        let extra = if d.overtime {
            60 * self.rules.tick_rate
        } else {
            0
        };
        d.left = (limit + extra).saturating_sub(elapsed);
    }

    pub(super) fn duel_result(&self) -> Option<ResultInfo> {
        let d = self.duel.as_ref()?;
        if d.left > 0 && (!d.overtime || d.score[0] == d.score[1]) {
            return None;
        }
        let winner = match d.score[0].cmp(&d.score[1]) {
            Ordering::Greater => Some(0),
            Ordering::Less => Some(1),
            Ordering::Equal => None,
        };
        Some(ResultInfo {
            winner,
            reason: if winner.is_none() {
                "draw"
            } else if d.overtime {
                "overtime"
            } else {
                "time"
            },
        })
    }
}
