//! Duel decisions use the public score, spawn corners and protection clocks.
use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub(super) struct Pursuit {
    pub cost: Vec<i32>,
    pub shot: i32,
    pub can_score: bool,
}

impl Pilot<'_> {
    /// Ignore a short pause to turn. If both players have left the arena
    /// quiet while we pace within two cells, let one seat take the initiative.
    pub(super) fn standoff(&self, watch: &mut Option<(Point, u32)>) -> bool {
        let (s, r) = (self.s, self.r);
        let me = &s.players[s.you];
        if !r.duel
            || !s.bombs.is_empty()
            || !me.alive
            || !s.players[1 - s.you].alive
            || s.duel.as_ref().is_none_or(|d| d.shield[s.you] > 0)
        {
            *watch = None;
            return false;
        }
        let at = cell([me.px, me.py], r.unit);
        let (origin, since) = *watch.get_or_insert((at, s.tick));
        if distance(origin, at) > 2 {
            *watch = Some((at, s.tick));
            return false;
        }
        s.tick.saturating_sub(since) >= r.tick_rate * 2
            && (s.tick / r.tick_rate + s.you as u32).is_multiple_of(2)
    }

    /// Lead a moving opponent by one open cell. The rival can
    /// still turn, so keep the current cell as a second target.
    pub(super) fn intercept(&self, here: Point) -> Option<Point> {
        let (s, r) = (self.s, self.r);
        let d = s.duel.as_ref()?;
        let seat = 1 - s.you;
        let foe = &s.players[seat];
        if !foe.alive || !foe.moving || foe.dir == Dir::Stay || d.respawn[seat] > 0 {
            return None;
        }
        let at = cell([foe.px, foe.py], r.unit);
        let ahead = foe.dir.offset(at, 1);
        if ahead == here
            || tile(s, ahead) != b'.'
            || s.bombs
                .iter()
                .any(|b| [b.x, b.y] == ahead && b.land.is_none())
        {
            return None;
        }
        Some(ahead)
    }

    /// A downed opponent is not a target. Use the interval to collect upgrades
    /// and approach their likely corner, then aim again from public positions.
    pub(super) fn pursue(&self, here: Point, rival: Option<Point>, fuse: u32) -> Option<Pursuit> {
        let (s, r) = (self.s, self.r);
        let duel = s.duel.as_ref()?;
        let foe = 1 - s.you;
        let waiting = duel.respawn[foe] > 0;
        let goal = if waiting {
            *r.spawns
                .iter()
                .max_by_key(|&&p| (distance(here, p), p == duel.home[foe]))?
        } else {
            let target = rival?;
            let (me, other) = (&s.players[s.you], &s.players[foe]);
            // In a mirrored opening each step can change which bridge is
            // shortest for both players. Keep the far corner as the
            // destination until either player spends a starter charge or comes
            // within throwing range. Aim still follows the moving rival.
            if r.quick > 0
                && me.quick_left == r.quick
                && other.quick_left == r.quick
                && distance(here, cell([other.px, other.py], r.unit)) > r.stride + me.fire
            {
                duel.home[foe]
            } else {
                target
            }
        };
        let diff = duel.score[s.you].cmp(&duel.score[foe]);
        let urgent = diff.is_lt() || duel.overtime;
        let last_fuse = duel.left <= fuse + r.act_delay;
        // At a tie a charge can carry over into overtime. Otherwise use
        // the final moments to dodge, or kick a charge already on the board.
        let can_score = !last_fuse || diff.is_eq() && !duel.overtime;
        let gap = if waiting || !can_score || s.players[s.you].bombs_free == 0 {
            2
        } else {
            1
        };
        // Price each step above its walking cost. A plain Manhattan gradient
        // stalls at a post and, on a cleared board, can reward waiting forever.
        let id = |[x, y]: Point| (y * r.width + x) as usize;
        let mut cost = vec![i32::MAX; (r.width * r.height) as usize];
        cost[id(goal)] = 0;
        let mut queue = BinaryHeap::from([Reverse((0, goal))]);
        while let Some(Reverse((steps, p))) = queue.pop() {
            if cost[id(p)] != steps {
                continue;
            }
            for next in DIRS.map(|d| d.offset(p, 1)) {
                let weight = match tile(s, next) {
                    b'.' | b'x' => 1,
                    b'+' | b'E' => 3,
                    _ => continue,
                };
                let i = id(next);
                if steps + weight < cost[i] {
                    cost[i] = steps + weight;
                    queue.push(Reverse((cost[i], next)));
                }
            }
        }
        for steps in &mut cost {
            *steps = 3 * (*steps).clamp(gap, 64);
        }
        Some(Pursuit {
            cost,
            shot: if urgent { 23 } else { 18 },
            can_score,
        })
    }

    /// A shield lasts through the indicated step. An earlier blast might
    /// still catch the opponent later, but do not bank on that.
    pub(super) fn shot_at(&self, cells: &[Point], enemies: &[Point], time: u32) -> bool {
        let s = self.s;
        if let Some(d) = &s.duel
            && d.shield[1 - s.you] >= time
        {
            return false;
        }
        enemies.iter().any(|p| cells.contains(p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::World;

    fn pilot<'a>(r: &'a Rules, s: &'a State) -> Pilot<'a> {
        Pilot {
            r,
            s,
            active: Dir::Stay,
            last: Dir::Stay,
            bold: false,
        }
    }
    fn board() -> (Rules, State) {
        let r = Rules {
            duel: true,
            minutes: 3,
            shrink: false,
            ..Rules::default()
        };
        let mut s = State::read(&World::new(r.clone(), 14, 0), 0, vec![], vec![]);
        s.grid = vec![".".repeat(r.width as usize); r.height as usize];
        for p in &mut s.players {
            p.quick_left = 0;
        }
        (r, s)
    }

    #[test]
    fn early_distant_feints_do_not_reverse_the_approach() {
        let (r, mut s) = board();
        let here = [2, 0];
        let home = s.duel.as_ref().unwrap().home[1];
        let target = [r.width - 4, r.height - 1];
        [s.players[1].px, s.players[1].py] = center(target, r.unit);
        let route = |s: &State, p| pilot(&r, s).pursue(here, Some(p), r.fuse).unwrap().cost;
        for p in &mut s.players {
            p.quick_left = r.quick;
        }
        let start = route(&s, home);
        for dir in [Dir::Left, Dir::Right] {
            assert_eq!(route(&s, dir.offset(target, 1)), start);
        }
        for seat in 0..2 {
            s.players[seat].quick_left -= 1;
            assert_ne!(route(&s, target), start);
            s.players[seat].quick_left += 1;
        }
        // Keep tracking a rival who reaches us before the first charge.
        [s.players[1].px, s.players[1].py] = center([3, 0], r.unit);
        assert_ne!(route(&s, [4, 0]), start);
    }

    #[test]
    fn a_shared_lane_between_prisms_does_not_cancel_every_escape() {
        let (mut r, mut s) = board();
        r.map.features.prisms = vec![[3, 5], [9, 5]];
        s.grid[5] = "...#.....#...".into();
        for row in [4, 6] {
            s.grid[row] = ".....~.~.....".into();
        }
        for (x, seat) in [(5, 0), (7, 1)] {
            s.you = seat;
            // Give the selected seat the next placement turn. A small
            // offset makes the route start walking as it drops the charge.
            s.tick = (2 + seat as u32) * 2 * r.act_delay;
            for p in &mut s.players {
                [p.px, p.py] = center([x, 5], r.unit);
                p.px -= r.unit / 8;
                p.speed = r.speed + 2 * r.speed_gain;
                p.fire = 6;
                p.moving = false;
            }
            let mut bot = pilot(&r, &s);
            bot.bold = true;
            let plan = bot.choose(true);
            assert!(plan.bomb);
            assert_ne!(plan.dir, Dir::Stay);
            assert!(!pilot(&r, &s).guard_contact(plan).bomb);
            let action = bot.guard_contact(plan);
            assert!(action.bomb);
            assert_eq!(action.dir, plan.dir);
        }
    }

    #[test]
    fn pacing_without_a_charge_gives_only_one_seat_the_initiative() {
        let (r, mut s) = board();
        let mut watch = [None; 2];
        for tick in [0, r.tick_rate, 2 * r.tick_rate] {
            s.tick = tick;
            for (seat, window) in watch.iter_mut().enumerate() {
                s.you = seat;
                let x = if tick == r.tick_rate { 2 } else { 0 };
                [s.players[seat].px, s.players[seat].py] = center([x, 0], r.unit);
                let p = pilot(&r, &s);
                let act = p.standoff(window);
                assert_eq!(act, tick == 2 * r.tick_rate && seat == 0);
            }
        }
        s.tick += r.tick_rate;
        assert!(pilot(&r, &s).standoff(&mut watch[1]));
        [s.players[1].px, s.players[1].py] = center([3, 0], r.unit);
        assert!(!pilot(&r, &s).standoff(&mut watch[1]));
        s.duel.as_mut().unwrap().shield[1] = 1;
        assert!(!pilot(&r, &s).standoff(&mut watch[1]));
        assert_eq!(watch[1], None);
        s.players[0].alive = false;
        assert!(!pilot(&r, &s).standoff(&mut watch[0]));
        assert_eq!(watch[0], None);
        s.players[0].alive = true;
        s.duel = None;
        assert!(!pilot(&r, &s).standoff(&mut watch[1]));
    }

    #[test]
    fn rejoin_clears_stale_inputs_and_a_distant_enemy_still_draws_pursuit() {
        let (r, mut s) = board();
        [s.players[0].px, s.players[0].py] = center([0, 0], r.unit);
        [s.players[1].px, s.players[1].py] = center([r.width - 1, r.height - 1], r.unit);
        s.grid[0].replace_range(1..2, "#");
        s.players[0].alive = false;
        let order = pilot(&r, &s).choose(false);
        assert_eq!(order.dir, Dir::Stay);
        assert!(!order.bomb);
        s.players[0].alive = true;
        s.duel.as_mut().unwrap().shield[0] = r.tick_rate;
        assert_eq!(pilot(&r, &s).choose(false).dir, Dir::Down);
        s.players[1].alive = false;
        s.duel.as_mut().unwrap().respawn[1] = 2 * r.tick_rate;
        let order = pilot(&r, &s).choose(false);
        assert_eq!(order.dir, Dir::Down);
        assert!(!order.bomb);
    }

    #[test]
    fn aim_one_clear_step_ahead_of_a_running_rival_only_in_duels() {
        let (r, mut s) = board();
        let here = [0, 0];
        let p = &mut s.players[1];
        [p.px, p.py] = center([4, 2], r.unit);
        p.moving = false;
        p.dir = Dir::Right;
        assert_eq!(pilot(&r, &s).intercept(here), None);
        s.players[1].moving = true;
        assert_eq!(pilot(&r, &s).intercept(here), Some([5, 2]));
        assert_eq!(pilot(&r, &s).intercept([5, 2]), None);
        s.grid[2].replace_range(5..6, "#");
        assert_eq!(pilot(&r, &s).intercept(here), None);
        s.grid[2].replace_range(5..6, ".");
        s.players[1].alive = false;
        assert_eq!(pilot(&r, &s).intercept(here), None);
        s.players[1].alive = true;
        s.duel = None;
        assert_eq!(pilot(&r, &s).intercept(here), None);
    }

    #[test]
    fn protection_expires_and_does_not_make_an_attack_safe() {
        let (r, mut s) = board();
        s.duel.as_mut().unwrap().shield = [30, 15];
        let p = [0, 0];
        let b = Charge {
            at: [0, 1],
            time: 30,
            ground: 0,
            power: 2,
            quick: false,
        };
        let clear = Forecast::new(&s, &r, std::slice::from_ref(&b), 0).shielded(30);
        assert!(clear.safe(p, 0, 30));
        assert!(!clear.safe(p, 30, 31));
        assert!(!Forecast::new(&s, &r, &[b], 0).safe(p, 0, 30));
        assert!(!pilot(&r, &s).shot_at(&[p], &[p], 15));
        assert!(pilot(&r, &s).shot_at(&[p], &[p], 16));
    }

    #[test]
    fn a_tie_can_carry_a_charge_into_overtime_but_a_lead_cannot() {
        let (r, mut s) = board();
        s.duel.as_mut().unwrap().left = r.fuse;
        let chase = |s: &State| {
            pilot(&r, s)
                .pursue([0, 0], Some([2, 2]), r.fuse)
                .unwrap()
                .can_score
        };
        assert!(chase(&s));
        s.duel.as_mut().unwrap().score = [2, 1];
        assert!(!chase(&s));
        s.duel.as_mut().unwrap().score = [2, 2];
        s.duel.as_mut().unwrap().overtime = true;
        assert!(!chase(&s));
    }
}
