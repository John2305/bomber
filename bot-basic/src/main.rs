//! A small, independent example client. All observations come from stdin.
//!
//! Every decision takes effect some ticks later. So the bot first works out where
//! it will be by then, forecasts all blasts, and only considers moves after which
//! it can still survive every one of them.
use bomber_core::{DIRS, Dir, Point, Rules, cell, center};
use bomber_protocol::{Act, FromHost, State};
use serde_json::json;
use std::io::{self, BufRead, Write};

mod duel;
mod forecast;
mod grooves;
mod kites;
mod route;
mod switches;
use forecast::{Charge, Forecast, reach, slide, tile};
use route::{Goal, Route, SCALE};

fn distance(p: Point, q: Point) -> i32 {
    (p[0] - q[0]).abs() + (p[1] - q[1]).abs()
}

/// Ticks by which a walk may be late without harm.
const CAREFUL: u32 = 3;
// What a cell is worth, measured in cells of extra walking.
const PICKUP: i32 = 30;
const SHOT: i32 = 12;
const BOXES: i32 = 6;
const PER_BOX: i32 = 3;
/// Loss for being where a blast is still due.
const HASTE: i32 = 15;
/// No need to come closer to an opponent than this.
const CLOSE: i32 = 3;

/// What the bot wants to do next.
#[derive(Clone, Copy, Default)]
struct Choice {
    dir: Dir,
    bomb: bool,
}

struct Pilot<'a> {
    r: &'a Rules,
    s: &'a State,
    /// Direction in effect right now, before the pending actions.
    active: Dir,
    /// Latest decision.
    last: Dir,
    /// Take a risk to end a standoff.
    bold: bool,
}
impl Pilot<'_> {
    /// Follow the actions already sent until this decision takes effect.
    /// Also tells where a pending press will leave a charge.
    fn project(&self) -> (Point, Option<Point>) {
        let (s, r) = (self.s, self.r);
        let me = &s.players[s.you];
        let mut pos = [me.px, me.py];
        let mut dir = self.active;
        let mut press = None;
        for tick in s.tick..s.tick + r.act_delay {
            pos = switches::drift(s, r, pos, tick - s.tick);
            if let Some(p) = s.pending.iter().find(|p| p.tick == tick) {
                dir = p.action.dir;
                if p.action.bomb && me.bombs_free > 0 {
                    press = Some(cell(pos, r.unit))
                }
            }
            if dir == Dir::Stay {
                continue;
            }
            let here = cell(pos, r.unit);
            let mid = center(here, r.unit);
            let next = dir.offset(here, 1);
            let blocked = tile(s, next) != b'.' || s.bombs.iter().any(|b| [b.x, b.y] == next);
            let (a, c) = (dir.axis(), 1 - dir.axis());
            if blocked {
                // Square up in front of the obstacle.
                for i in [a, c] {
                    pos[i] += (mid[i] - pos[i]).clamp(-me.speed, me.speed)
                }
            } else {
                // Returning to the lane uses up part of the speed.
                let most = (me.speed * me.speed / 2).isqrt();
                let side = (mid[c] - pos[c]).clamp(-most, most);
                pos[c] += side;
                pos[a] += dir.sign() * (me.speed * me.speed - side * side).isqrt();
            }
        }
        (switches::drift(s, r, pos, r.act_delay), press)
    }
    /// All charges on the board, placed where they will go off.
    fn charges(&self) -> Vec<Charge> {
        let (s, r) = (self.s, self.r);
        s.bombs
            .iter()
            .map(|b| {
                let (at, time) = match (&b.land, b.dir) {
                    (Some(l), _) => ([l.x, l.y], b.fuse.max(l.left)),
                    (None, Some(d)) => slide(s, r, b, d, 0),
                    _ => ([b.x, b.y], b.fuse),
                };
                Charge {
                    at,
                    ground: b.land.as_ref().map_or(0, |l| l.left + 1),
                    power: b.fire,
                    time,
                    quick: b.quick,
                }
            })
            .collect()
    }

    fn choose(&self, break_standoff: bool) -> Choice {
        let (s, r) = (self.s, self.r);
        if r.duel && !s.players[s.you].alive {
            return Choice::default();
        }
        if !r.map.features.lines.is_empty()
            && let Some(order) = self.kite_opening()
        {
            return order;
        }
        if !r.map.features.grooves.is_empty()
            && let Some(order) = self.bank_opening()
        {
            return order;
        }
        let me = &s.players[s.you];
        let mut enemies: Vec<Point> = s
            .players
            .iter()
            .filter(|p| p.alive && r.teams[p.seat] != r.teams[s.you])
            .map(|p| cell([p.px, p.py], r.unit))
            .collect();
        let (pos, press) = self.project();
        let here = cell(pos, r.unit);
        // Fire can still kill after the last opponent is gone, so keep dodging.
        let nearest = enemies.iter().copied().min_by_key(|&p| distance(here, p));
        let enemy = nearest.unwrap_or(here);
        // Both corners get mirrored preferences. Going on comes first.
        let mut order = DIRS;
        if here[0] + here[1] > (r.width + r.height) / 2 {
            order.rotate_left(2)
        }
        if let Some(i) = order.iter().position(|&d| d == self.last) {
            order.rotate_left(i)
        }
        let delay = r.act_delay;
        let fuse = if me.quick_left > 0 {
            r.quick_fuse
        } else {
            r.fuse
        };
        let mine = |at, time: u32| Charge {
            at,
            ground: time.saturating_sub(fuse) + 1,
            power: me.fire,
            time,
            quick: me.quick_left > 0,
        };
        let aim = self.intercept(here);
        enemies.extend(aim);
        let pursuit = self.pursue(here, aim.or(nearest), fuse);
        let shield = s.duel.as_ref().map_or(0, |duel| duel.shield[s.you]);
        let shield = if press.is_some() { 0 } else { shield };
        let mut charges = self.charges();
        if let Some(at) = press {
            charges.push(mine(at, delay + fuse))
        }
        let features = &r.map.features;
        let tricky_wind = self.blast_near_gust();
        let wind_play = !features.lines.is_empty() || !features.prisms.is_empty();
        let free = if (nearest.is_some() || pursuit.is_some())
            && pursuit.as_ref().is_none_or(|p| p.can_score)
            && (!tricky_wind || wind_play)
        {
            me.bombs_free - i32::from(press.is_some())
        } else {
            0
        };
        let taken = |p| charges.iter().any(|c| c.at == p);

        // What each cell is worth: closeness to the opponent, a pickup, or a
        // good place for the next charge.
        let targets = |c: &Charge| {
            let (at, time) = switches::target(s, r, c);
            // Near a dangerous gust, reserve placements for a deliberate
            // shot across a string or an early impact against a prism.
            if tricky_wind && time == c.time {
                let wind = s.features.as_ref().and_then(|f| f.breeze);
                if at == c.at || !wind.is_some_and(|w| features.line(c.at, w.dir)) {
                    return (0, false);
                }
            }
            let cells = reach(s, r, at, me.fire, time);
            // A guaranteed drop is worth a detour past ordinary crates. Use
            // only the public marker, including for throws across a post.
            let boxes = cells
                .iter()
                .map(|&p| match tile(s, p) {
                    b'E' => 3,
                    b'+' => 1,
                    _ => 0,
                })
                .sum::<i32>();
            (boxes, self.shot_at(&cells, &enemies, time))
        };
        // Opponents may drop a charge at any moment, where they are or one cell on.
        let mut threats = vec![];
        for p in &s.players {
            let foe = p.alive && r.teams[p.seat] != r.teams[s.you];
            if self.bold || !foe || p.bombs_free == 0 || p.quick_left > 0 {
                continue;
            }
            let at = cell([p.px, p.py], r.unit);
            for d in [Dir::Stay].into_iter().chain(DIRS) {
                let at = d.offset(at, i32::from(d != Dir::Stay));
                if tile(s, at) == b'.' && !taken(at) {
                    threats.push(Charge {
                        at,
                        ground: delay + 1,
                        power: p.fire,
                        time: delay + r.fuse,
                        quick: false,
                    })
                }
            }
        }
        let mut guarded = charges.clone();
        guarded.extend(threats.first().cloned());
        // A delivery is worth contesting if the approach and the wait both
        // fit. Route still has to find a way through every known blast.
        let delivery = s
            .eggs
            .as_ref()
            .and_then(|list| list.first())
            .and_then(|egg| {
                let at = [egg.x, egg.y];
                let eta =
                    delay + ((distance(pos, center(at, r.unit)) + me.speed - 1) / me.speed) as u32;
                let forecast = Forecast::new(s, r, &guarded, CAREFUL);
                (eta <= egg.left + r.decide_every
                    && !taken(at)
                    && forecast.safe(
                        at,
                        eta.min(egg.left),
                        egg.left + r.act_delay + r.decide_every,
                    ))
                .then_some((at, egg.left))
            });
        let waiting = delivery.is_some_and(|(at, _)| at == here);
        // Cells that can be walked to right now.
        let mut near = vec![here];
        let mut next = 0;
        while let Some(&p) = near.get(next) {
            next += 1;
            for q in DIRS.map(|d| d.offset(p, 1)) {
                if tile(s, q) == b'.' && !taken(q) && !near.contains(&q) {
                    near.push(q)
                }
            }
        }
        // Chasing a distant rival with starter pods cannot score. Keep the
        // route around walls, but let a reachable prize decide the first turn.
        let opening_race = pursuit.is_some()
            && free > 0
            && me.quick_left > 0
            && distance(here, enemy) > r.stride + me.fire
            && near.iter().any(|&p| {
                distance(here, p) < 6 && DIRS.iter().any(|d| tile(s, d.offset(p, 1)) == b'E')
            });
        // Only places with a way out afterwards are any good.
        let escapable = |p: Point| {
            let time = delay + (distance(here, p) * r.unit / me.speed) as u32;
            let mut all = guarded.clone();
            all.push(mine(p, time + fuse));
            let board = Forecast::new(s, r, &all, CAREFUL);
            !board.lit(p, time) && Route::new(&board, r, me.speed, order).survives(p, time)
        };
        let goals: Vec<Goal> = (0..r.width * r.height)
            .map(|i| {
                let p = [i % r.width, i / r.width];
                let mut basic = pursuit.as_ref().map_or_else(
                    || -distance(p, enemy).max(CLOSE),
                    |duel| -duel.cost[i as usize] / if opening_race { 3 } else { 1 },
                );
                if s.items.iter().any(|v| [v.x, v.y] == p) {
                    basic += PICKUP
                }
                let when = delay + (distance(here, p) * r.unit / me.speed) as u32;
                let (boxes, shot) = targets(&mine(p, when + fuse));
                let useful = near.contains(&p) && free > 0 && !taken(p) && (shot || boxes > 0);
                let bonus = match shot {
                    _ if !useful || !escapable(p) => 0,
                    true => pursuit.as_ref().map_or(SHOT, |duel| duel.shot),
                    false => BOXES + PER_BOX * boxes.min(3),
                };
                Goal {
                    hasty: (basic - HASTE) * SCALE,
                    calm: (basic + bonus) * SCALE,
                    delivery: delivery
                        .filter(|(at, _)| *at == p)
                        .map(|(_, due)| (due, PICKUP * SCALE)),
                }
            })
            .collect();
        // Best move given a set of charges. None means certain death.
        let plan = |charges: &[Charge], time: u32, goals: &[Goal], margin: u32, guard: u32| {
            let board = Forecast::new(s, r, charges, margin).shielded(guard);
            Route::new(&board, r, me.speed, order).choose(pos, time, goals)
        };
        let with = |extra: Charge| {
            let mut all = charges.clone();
            all.push(extra);
            let safe = threats.iter().all(|t| {
                let mut worse = all.clone();
                worse.push(t.clone());
                plan(&worse, delay, &goals, CAREFUL, 0).is_some()
            });
            plan(&all, delay, &goals, CAREFUL, 0).filter(|_| safe)
        };
        // In a tight spot any chance is better than none.
        let walk = plan(&guarded, delay, &goals, CAREFUL, shield)
            .or_else(|| plan(&charges, delay, &goals, CAREFUL, shield))
            .or_else(|| plan(&charges, delay, &goals, 0, shield));
        // A kick, throw or placement gives up protection before damage is
        // checked. Finish crossing live fire without spending the shield.
        if shield > delay
            && !Forecast::new(s, r, &charges, CAREFUL).safe(here, delay, delay + r.decide_every)
        {
            return Choice {
                dir: walk.map_or(Dir::Stay, |w| w.0),
                bomb: false,
            };
        }

        // Kick a charge at an opponent, or away when there is no other way out.
        let centered = pos == center(here, r.unit);
        for d in order.into_iter().filter(|_| centered || walk.is_none()) {
            let next = d.offset(here, 1);
            let Some(k) = s
                .bombs
                .iter()
                .position(|b| b.state == "rest" && [b.x, b.y] == next)
            else {
                continue;
            };
            let (end, time) = slide(s, r, &s.bombs[k], d, delay);
            if end == next && time == s.bombs[k].fuse || s.bombs[k].fuse <= delay {
                continue;
            }
            let mut moved = charges.clone();
            (moved[k].at, moved[k].time) = (end, time);
            let (aim, due) = switches::target(s, r, &moved[k]);
            let hits = reach(s, r, aim, s.bombs[k].fire, due);
            let doused = forecast::wet(s, r, aim, due);
            let useful = if s.bombs[k].quick {
                due < s.bombs[k].fuse
                    && !features.prisms.is_empty()
                    && hits.iter().any(|&p| b"+E".contains(&tile(s, p)))
            } else {
                if due < s.bombs[k].fuse
                    && !features.prisms.is_empty()
                    && due <= delay + r.decide_every
                    && hits.contains(&here)
                {
                    continue;
                }
                self.shot_at(&hits, &enemies, due)
                    || doused
                        && !Forecast::new(s, r, &charges, 0).safe(here, delay, s.bombs[k].fuse)
            };
            if walk.is_some() && !useful {
                continue;
            }
            if (!features.prisms.is_empty() || features.spray.is_some() || r.duel)
                && !Forecast::new(s, r, &moved, 0).safe(here, delay, delay + r.decide_every)
            {
                continue;
            }
            if walk.is_none() || plan(&moved, delay + r.decide_every, &goals, CAREFUL, 0).is_some()
            {
                return Choice {
                    dir: d,
                    bomb: false,
                };
            }
        }

        let (boxes, shot) = targets(&mine(here, delay + fuse));
        let settled = walk.is_some_and(|w| w.0 == Dir::Stay);
        if free > 0 && walk.is_some() && !waiting {
            // Over a pillar the blast cannot come back. Lean first, then press.
            for d in order {
                let land = d.offset(here, r.stride);
                if !centered
                    || tile(s, d.offset(here, 1)) != b'#'
                    || features.prism(d.offset(here, 1))
                    || tile(s, land) != b'.'
                    || taken(land)
                {
                    continue;
                }
                let mut thrown = mine(land, delay + fuse);
                thrown.ground = delay + r.throw + 1;
                let (far, hit) = targets(&thrown);
                if !(hit || settled && far > boxes) {
                    continue;
                }
                if with(thrown).is_some_and(|w| w.0 == Dir::Stay || hit) {
                    return Choice {
                        dir: d,
                        bomb: me.pushing == Some(d),
                    };
                }
            }
            let lit = Forecast::new(s, r, &charges, CAREFUL).lit(here, delay);
            // Two presses in one cell cancel each other. Take turns.
            let shared = here == enemy || cell([me.px, me.py], r.unit) == enemy;
            let turn = s.tick / (2 * delay) + s.you as u32;
            let clash = shared && !turn.is_multiple_of(2);
            if !taken(here)
                && !lit
                && !clash
                && (shot || break_standoff || boxes > 0 && (settled || me.quick_left > 0))
            {
                // Only with a way out.
                if let Some((dir, _)) = with(mine(here, delay + fuse)) {
                    return Choice { dir, bomb: true };
                }
            }
        }
        // Not a good place after all. Look for the next best one.
        let walk = if settled && free > 0 && (boxes > 0 || shot) && !waiting {
            let mut others = goals.clone();
            let own = &mut others[(here[1] * r.width + here[0]) as usize];
            own.calm = own.hasty;
            plan(&guarded, delay, &others, CAREFUL, shield).or(walk)
        } else {
            walk
        };
        Choice {
            dir: walk.map_or(Dir::Stay, |w| w.0),
            bomb: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::{Edge, FallingEgg, Groove, World};

    fn opening<'a>(r: &'a Rules, s: &'a State) -> Pilot<'a> {
        Pilot {
            r,
            s,
            active: Dir::Stay,
            last: Dir::Stay,
            bold: false,
        }
    }

    #[test]
    fn the_visible_prize_decides_the_opening_route_from_either_corner() {
        let mut r = Rules::default();
        for duel in [false, true] {
            r.duel = duel;
            r.apply_duel_settings();
            let world = World::new(r.clone(), 7, 0);
            for (seat, horizontal, vertical) in
                [(0, Dir::Right, Dir::Down), (1, Dir::Left, Dir::Up)]
            {
                let mut s = State::read(&world, seat, vec![], vec![]);
                for (prize, plain) in [(horizontal, vertical), (vertical, horizontal)] {
                    s.grid = vec![".".repeat(r.width as usize); r.height as usize];
                    for (dir, glyph) in [(prize, "E"), (plain, "+")] {
                        let [x, y] = dir.offset(r.spawns[seat], 3);
                        s.grid[y as usize].replace_range(x as usize..=x as usize, glyph);
                    }
                    let choice = opening(&r, &s).choose(false);
                    assert_eq!(choice.dir, prize, "duel={duel} seat={seat}");
                    assert!(!choice.bomb);
                }
            }
        }
    }

    #[test]
    fn mixed_boards_check_both_the_bend_and_the_blast_from_either_start() {
        for (width, height) in [(11, 9), (13, 11), (17, 9)] {
            let mut r = Rules {
                width,
                height,
                spawns: vec![[0, 0], [width - 1, height - 1]],
                fire: 2,
                boxes: 2,
                egg_pairs: 0,
                ..Rules::default()
            };
            r.per_half.fill(0);
            r.map.id = "example".into();
            r.map.layout = vec!["_".repeat(width as usize); height as usize];
            for seat in 0..2 {
                let [x, y] = r.spawns[seat];
                let (across, along) = if seat == 0 {
                    (Dir::Right, Dir::Down)
                } else {
                    (Dir::Left, Dir::Up)
                };
                let target = across.offset([x, y], 5)[0] as usize;
                r.map.layout[y as usize].replace_range(target..=target, "+");
                r.map.features.lines.push(Edge {
                    at: [if seat == 0 { 3 } else { x - 4 }, y],
                    dir: Dir::Right,
                    len: 1,
                });
                r.map.features.grooves.push(Groove {
                    at: across.offset(along.offset([x, y], 2), 2),
                    ends: [across.opposite(), along],
                });
            }
            r.validate().unwrap();
            let hello = json!({"type": "hello", "rules": r});
            let FromHost::Hello { rules: r } = serde_json::from_value(hello).unwrap() else {
                unreachable!();
            };
            let w = World::new(r.clone(), 31, 0);
            for seat in 0..2 {
                let s = State::read(&w, seat, vec![], vec![]);
                assert!(opening(&r, &s).kite_opening().is_some());
                assert!(opening(&r, &s).bank_opening().is_some());
                let mut blocked = r.clone();
                let [x, y] = blocked.map.features.grooves[seat].at;
                blocked.map.features.lines.push(Edge {
                    at: [x, y - seat as i32],
                    dir: Dir::Down,
                    len: 1,
                });
                assert!(opening(&blocked, &s).bank_opening().is_none());
                let jet = [4, 0];
                let mirror = |[x, y]: Point| [width - 1 - x, height - 1 - y];
                let other = [4, 1];
                let mut spray = bomber_core::Spray::new(vec![
                    vec![jet, mirror(jet)],
                    vec![other, mirror(other)],
                ]);
                spray.dry = r.act_delay + r.quick_fuse;
                blocked.map.features.spray = Some(spray);
                assert!(opening(&blocked, &s).kite_opening().is_none());
                blocked.map.features.spray = None;
                blocked.map.features.grooves[seat].at[1] = r.spawns[seat][1];
                assert!(opening(&blocked, &s).kite_opening().is_none());
            }
        }
    }

    #[test]
    fn kick_into_a_wet_cell_when_the_line_will_hold_it_there() {
        let mut r = Rules::default();
        let mut s = State::read(&World::new(r.clone(), 71, 0), 0, vec![], vec![]);
        s.grid = vec![".".repeat(r.width as usize); r.height as usize];
        [s.players[0].px, s.players[0].py] = center([2, 2], r.unit);
        let spray = bomber_core::Spray::new(vec![vec![[4, 2], [8, 8]], vec![[4, 3], [8, 7]]]);
        s.tick = spray.dry;
        r.map.features.spray = Some(spray);
        r.map.features.lines.push(Edge {
            at: [4, 2],
            dir: Dir::Right,
            len: 1,
        });
        let [px, py] = center([3, 2], r.unit);
        s.bombs.push(bomber_protocol::BombView {
            id: 1,
            x: 3,
            y: 2,
            px,
            py,
            owner: 1,
            fire: 2,
            fuse: r.act_delay + 40,
            quick: false,
            state: "rest".into(),
            dir: None,
            land: None,
        });
        let choice = opening(&r, &s).choose(false);
        assert_eq!(choice.dir, Dir::Right);
        assert!(!choice.bomb);
    }

    #[test]
    fn lean_and_throw_over_a_plain_pillar_but_never_over_a_prism() {
        let mut r = Rules::default();
        let mut s = State::read(&World::new(r.clone(), 31, 0), 0, vec![], vec![]);
        s.grid = vec![".".repeat(r.width as usize); r.height as usize];
        s.grid[2].replace_range(3..4, "#");
        [s.players[0].px, s.players[0].py] = center([2, 2], r.unit);
        [s.players[1].px, s.players[1].py] = center([2 + r.stride, 2], r.unit);
        s.players[0].pushing = Some(Dir::Right);
        s.players[0].quick_left = 0;
        s.players[1].bombs_free = 0;
        assert!(opening(&r, &s).choose(false).bomb);
        r.map.features.prisms.push([3, 2]);
        assert!(!opening(&r, &s).choose(false).bomb);
    }

    #[test]
    fn collect_on_arrival_but_do_not_walk_through_fire() {
        let r = Rules::default();
        let mut w = World::new(r.clone(), 27, 0);
        w.eggs.push(FallingEgg {
            at: [0, 3],
            left: 120,
        });
        let mut s = State::read(&w, 0, vec![], vec![]);
        s.grid = vec![".".repeat(r.width as usize); r.height as usize];
        let decide = |s: &State| {
            Pilot {
                r: &r,
                s,
                active: Dir::Stay,
                last: Dir::Stay,
                bold: false,
            }
            .choose(false)
        };
        assert_eq!(decide(&s).dir, Dir::Down);
        s.flames.push(bomber_protocol::Fire {
            x: 0,
            y: 1,
            quick: false,
            left: 60,
        });
        assert_ne!(decide(&s).dir, Dir::Down);
        s.flames.clear();
        [s.players[0].px, s.players[0].py] = center([0, 3], r.unit);
        s.eggs.as_mut().unwrap()[0].left = 16;
        let hold = decide(&s);
        assert_eq!(hold.dir, Dir::Stay);
        assert!(!hold.bomb);
    }

    #[test]
    fn a_long_detour_can_miss_a_nearby_delivery() {
        let r = Rules::default();
        let w = World::new(r.clone(), 37, 0);
        let mut s = State::read(&w, 0, vec![], vec![]);
        s.grid = vec![".".repeat(r.width as usize); r.height as usize];
        s.grid[1].replace_range(..2, "##");
        let f = Forecast::new(&s, &r, &[], CAREFUL);
        let route = Route::new(&f, &r, r.speed, DIRS);
        let mut goals = vec![Goal::default(); f.cells()];
        // Exactly two cells away, six steps on foot.
        let id = f.id([0, 2]).unwrap();
        goals[id].delivery = Some((45, PICKUP * SCALE));
        assert_eq!(
            route.choose(center([0, 0], r.unit), 0, &goals).unwrap().0,
            Dir::Stay
        );
        goals[id].delivery = Some((120, PICKUP * SCALE));
        assert_eq!(
            route.choose(center([0, 0], r.unit), 0, &goals).unwrap().0,
            Dir::Right
        );
    }
}

fn main() -> io::Result<()> {
    let mut rules = Rules::default();
    // Directions sent so far. The one from `act_delay` ticks ago is in effect.
    let mut sent: Vec<(u32, Dir)> = vec![];
    // Two careful players can wait for each other forever. After a while one of
    // them gets bold. The seats take turns at that.
    let (mut idle, mut bold_until) = (0, 0);
    let mut watch = None;
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let msg: FromHost = serde_json::from_str(&line?)?;
        let response = match msg {
            FromHost::Hello { rules: r } => {
                rules = r;
                json!({"type":"ready","name":"Basic","version":env!("CARGO_PKG_VERSION")})
            }
            FromHost::Round {} => {
                sent.clear();
                watch = None;
                (idle, bold_until) = (0, 0);
                continue;
            }
            FromHost::State(s) => {
                if rules.duel && !s.players[s.you].alive {
                    sent.clear();
                    (idle, bold_until) = (0, 0);
                }
                let quiet = s.bombs.is_empty() && sent.last().is_some_and(|v| v.1 == Dir::Stay);
                idle = if quiet { idle + 1 } else { 0 };
                let turn = s.tick / rules.tick_rate + s.you as u32;
                if idle * rules.decide_every > rules.tick_rate && turn.is_multiple_of(2) {
                    bold_until = s.tick + rules.tick_rate * 3;
                    idle = 0;
                }
                let active = sent.iter().rev().find(|v| v.0 < s.tick);
                let pilot = Pilot {
                    r: &rules,
                    s: &s,
                    active: active.map_or(Dir::Stay, |v| v.1),
                    last: sent.last().map_or(Dir::Stay, |v| v.1),
                    bold: s.tick < bold_until,
                };
                let choice = pilot.guard_contact(pilot.choose(pilot.standoff(&mut watch)));
                sent.push((s.tick + rules.act_delay, choice.dir));
                let act = Act {
                    tick: s.tick,
                    dir: choice.dir,
                    alt: None,
                    bomb: choice.bomb,
                    note: String::new(),
                };
                let mut v = serde_json::to_value(act)?;
                v["type"] = json!("act");
                v
            }
            FromHost::RoundEnd {} => continue,
            FromHost::MatchEnd {} => break,
        };
        writeln!(out, "{response}")?;
        out.flush()?;
    }
    Ok(())
}
