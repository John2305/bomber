//! Score the public objectives, then use the same timed escape search as in duels.
use super::*;
use bomber_core::{Bug, Objective};

const DIRECT_HIT: i32 = 30;
const EARLIEST_NEXT_HOP: u32 = 92;
const WIN: u32 = 22;

// A lone remaining target may be on the far side of the board. Keep
// distance as a tie-breaker without letting idling beat a long walk.
fn route_value(value: i32) -> i32 {
    if value > 0 { (value + 24) * SCALE } else { 0 }
}

// The announced hop is reliable. After that, aim down a lane that covers
// as many onward exits as possible. The next choice is not public yet.
fn hit_value(s: &State, b: &Bug, wave: &[Point], impact: u32, flame: u32) -> i32 {
    let end = impact + flame;
    if end <= b.wake {
        return 0;
    }
    let hop = b.wake + b.left;
    if impact < hop && wave.contains(&b.at) {
        return DIRECT_HIT;
    }
    if end <= hop {
        return 0;
    }
    if impact < hop + EARLIEST_NEXT_HOP {
        return DIRECT_HIT * i32::from(wave.contains(&b.to));
    }
    let mut exits = 0;
    let mut hits = 0;
    for p in DIRS.map(|d| d.offset(b.to, 1)) {
        if p != b.at && tile(s, p) == b'.' {
            exits += 1;
            hits += i32::from(wave.contains(&p));
        }
    }
    if exits == 0 {
        24 * i32::from(wave.contains(&b.at))
    } else {
        24 * hits / exits + 3 * i32::from(wave.contains(&b.to))
    }
}

impl Pilot<'_> {
    pub(super) fn play_objective(
        &self,
        o: &Objective,
        pos: Point,
        press: Option<Point>,
        order: [Dir; 4],
    ) -> Choice {
        let (s, r) = (self.s, self.r);
        let me = &s.players[s.you];
        if !me.alive || o.respawn[s.you] > 0 {
            return Choice::default();
        }
        let sweep = r.map_id() == "sweep";
        let other = 1 - s.you;
        let rival = &s.players[other];
        let enemy = (!sweep && rival.alive).then(|| cell([rival.px, rival.py], r.unit));
        let occupied = cell([me.px, me.py], r.unit);
        let here = cell(pos, r.unit);
        let delay = r.act_delay;
        let step = ((r.unit + me.speed - 1) / me.speed) as u32;
        let quick = me.quick_left > u32::from(press.is_some());
        let mine = |at, fast| Charge {
            at,
            power: me.fire,
            quick: fast,
            ground: delay + 1,
            time: delay + if fast { r.quick_fuse } else { r.fuse },
        };
        let mut charges = self.charges();
        if let Some(at) = press {
            charges.push(mine(at, me.quick_left != 0));
        }
        let free = me.bombs_free > i32::from(press.is_some());
        // Walk towards the next launch even while the last bomb is ticking.
        let ready = if free {
            delay
        } else {
            s.bombs
                .iter()
                .filter(|b| b.owner == s.you)
                .map(|b| b.fuse)
                .chain(press.map(|at| mine(at, me.quick_left != 0).time))
                .min()
                .unwrap_or(delay)
        };
        let board = Forecast::new(s, r, &charges, CAREFUL);
        let taken = |p| charges.iter().any(|c| c.at == p);
        let mut bugs: Vec<_> = o.bugs.iter().filter(|b| b.seat == s.you).collect();
        if sweep {
            // Spare a second bomb when the advertised path is already covered.
            for c in &charges {
                let wave = reach(s, r, c.at, c.power);
                bugs.retain(|b| hit_value(s, b, &wave, c.time, r.flame) != DIRECT_HIT);
            }
        }
        let mut plant = 0;
        let mut goals = vec![Goal::default(); board.cells()];
        for (i, goal) in goals.iter_mut().enumerate() {
            let p = board.point(i);
            if tile(s, p) != b'.' || taken(p) {
                continue;
            }
            let eta = delay + distance(here, p) as u32 * step;
            let impact = ready.max(eta) + if quick { r.quick_fuse } else { r.fuse };
            let wave = reach(s, r, p, me.fire);
            let boxes = wave
                .iter()
                .filter(|&&q| b"+E".contains(&tile(s, q)))
                .filter(|&&q| board.id(q).is_some_and(|j| !board.ever_open(j)))
                .count() as i32;
            let loot = 18 * i32::from(s.items.iter().any(|v| [v.x, v.y] == p));
            let mut claim: i32 = 0;
            let shot: i32 = if sweep {
                bugs.iter()
                    .map(|b| hit_value(s, b, &wave, impact, r.flame))
                    .sum()
            } else {
                for g in o.gems.iter().filter(|g| g.at == p) {
                    // When a stone remains under both players, neither is
                    // closer to its center. One keeps contesting it while
                    // the other heads for the next opening.
                    if g.left == 0
                        && p == occupied
                        && enemy == Some(p)
                        && !(s.tick / (2 * r.act_delay) + s.you as u32).is_multiple_of(2)
                    {
                        continue;
                    }
                    let wait = g.left.saturating_sub(eta) / step;
                    let race = enemy
                        .is_some_and(|q| g.left < eta && distance(q, p) + 2 < distance(here, p));
                    let worth = if o.score[s.you] + g.value >= WIN {
                        76
                    } else {
                        30 + 7 * g.value as i32
                    };
                    claim += (worth - 2 * wait as i32 - 12 * i32::from(race)).max(0);
                }
                if !quick && o.shield[other] <= impact && enemy.is_some_and(|q| wave.contains(&q)) {
                    14 + o.score[other].min(16) as i32
                } else {
                    0
                }
            };
            let harvest = if boxes > 0 { 8 + boxes * 3 } else { 0 };
            let setup = shot.max(harvest) + shot.min(harvest) / 3;
            let reward = claim.max(loot);
            goal.calm = route_value(reward.max(setup));
            goal.hasty = route_value(reward) - HASTE * SCALE;
            if p == here && free && claim == 0 && setup > 0 {
                // Spend a quick bomb on a passing crate in treasure, but save
                // one in sweep if there is a much better shot around the corner.
                plant = if shot >= 8 || (quick && !sweep) {
                    i32::MAX
                } else {
                    route_value(setup + 8)
                };
                goal.calm = route_value(reward);
            }
        }
        // Reserve the rival's current square as a possible ordinary bomb.
        let mut guarded = charges.clone();
        if let Some(at) = enemy
            && !self.bold
            && rival.quick_left == 0
            && rival.bombs_free > 0
            && !taken(at)
        {
            guarded.push(Charge {
                at,
                ground: delay + 1,
                power: rival.fire,
                time: delay + r.fuse,
                quick: false,
            });
        }
        let plan = |all: &[Charge], margin| {
            let f = Forecast::new(s, r, all, margin);
            Route::new(&f, r, me.speed, order).choose(pos, delay, &goals)
        };
        let walk = plan(&guarded, CAREFUL)
            .or_else(|| plan(&charges, CAREFUL))
            .or_else(|| plan(&charges, 0));
        let turn = s.tick / (2 * delay) + s.you as u32;
        let clash = enemy == Some(here) && !turn.is_multiple_of(2);
        if plant > 0
            && walk.is_some_and(|(_, score)| score <= plant)
            && !clash
            && press.is_none()
            && !board.lit(here, delay)
        {
            let threat = guarded.len() != charges.len();
            charges.push(mine(here, quick));
            guarded.push(mine(here, quick));
            if let Some((dir, _)) = plan(&charges, CAREFUL)
                && (!threat || plan(&guarded, CAREFUL).is_some())
                && (dir != Dir::Stay || me.pushing.is_none())
            {
                return Choice { dir, bomb: true };
            }
        }
        Choice {
            dir: walk.map_or(Dir::Stay, |w| w.0),
            bomb: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::{Gem, World};

    fn field(mode: &str) -> (Rules, State) {
        let mut r = Rules::default();
        let mut s = State::read(&World::new(r.clone(), 10, 0), 0, vec![], vec![]);
        r.map.id = mode.into();
        s.grid.fill(".".repeat(r.width as usize));
        s.items.clear();
        s.objective = Some(Objective::default());
        s.players[0].quick_left = 1;
        (r, s)
    }

    fn play(r: &Rules, s: &State) -> Choice {
        Pilot {
            r,
            s,
            active: Dir::Stay,
            last: Dir::Stay,
            bold: false,
        }
        .choose()
    }

    #[test]
    fn break_a_dead_heat_instead_of_camping_on_the_same_stone() {
        let (r, mut s) = field("treasure");
        let [px, py] = center([0, 0], r.unit);
        for p in &mut s.players {
            p.px = px;
            p.py = py;
        }
        s.objective.as_mut().unwrap().gems = vec![
            Gem {
                at: [0, 0],
                value: 3,
                ..Default::default()
            },
            Gem {
                at: [0, 2],
                value: 1,
                ..Default::default()
            },
        ];
        assert_eq!(play(&r, &s).dir, Dir::Stay);
        s.tick = 2 * r.act_delay;
        assert_eq!(play(&r, &s).dir, Dir::Down);
    }

    #[test]
    fn race_for_points_unless_the_nearer_gem_wins() {
        let (r, mut s) = field("treasure");
        s.objective.as_mut().unwrap().gems = vec![
            Gem {
                at: [1, 0],
                value: 1,
                left: 0,
                ..Gem::default()
            },
            Gem {
                at: [0, 2],
                value: 3,
                left: 0,
                ..Gem::default()
            },
        ];
        assert_eq!(play(&r, &s).dir, Dir::Down);
        s.objective.as_mut().unwrap().score[0] = 21;
        assert_eq!(play(&r, &s).dir, Dir::Right);
        s.flames.push(bomber_protocol::Fire {
            x: 1,
            y: 0,
            left: 90,
            quick: false,
        });
        assert_eq!(play(&r, &s).dir, Dir::Down);
    }

    #[test]
    fn wait_for_a_falling_gem_and_ignore_inputs_during_respawn() {
        let (r, mut s) = field("treasure");
        s.grid[0].replace_range(1..2, "+");
        assert!(play(&r, &s).bomb);
        s.objective.as_mut().unwrap().gems.push(Gem {
            at: [0, 0],
            value: 2,
            left: 24,
            ..Gem::default()
        });
        let wait = play(&r, &s);
        assert_eq!(wait.dir, Dir::Stay);
        assert!(!wait.bomb);
        let o = s.objective.as_mut().unwrap();
        o.gems.clear();
        o.respawn[0] = 50;
        assert!(!play(&r, &s).bomb);
    }

    #[test]
    fn aim_at_the_announced_landing_only_on_our_side() {
        let (r, mut s) = field("sweep");
        let mut bug = Bug {
            seat: 1,
            at: [2, 1],
            to: [2, 0],
            left: 30,
            ..Bug::default()
        };
        s.objective.as_mut().unwrap().bugs.push(bug);
        assert!(!play(&r, &s).bomb);
        bug.seat = 0;
        s.objective.as_mut().unwrap().bugs.push(bug);
        assert!(play(&r, &s).bomb);
        bug.wake = 36;
        assert_eq!(hit_value(&s, &bug, &[bug.at], 10, 18), 0);
        assert!(hit_value(&s, &bug, &[bug.at], 40, 18) > 0);
        assert!(hit_value(&s, &bug, &[bug.to], 60, 18) > 0);
    }

    #[test]
    fn require_an_escape_for_an_ordinary_bomb_even_on_the_last_bug() {
        let (r, mut s) = field("sweep");
        s.players[0].quick_left = 0;
        s.objective.as_mut().unwrap().bugs.push(Bug {
            at: [1, 0],
            to: [0, 0],
            left: 100,
            ..Bug::default()
        });
        assert!(play(&r, &s).bomb);
        s.grid.fill("#".repeat(r.width as usize));
        s.grid[0].replace_range(0..2, "..");
        assert!(!play(&r, &s).bomb);
    }
}
