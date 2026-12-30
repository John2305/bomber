//! Read movable posts from live observations, never from their original cells.
use super::*;

pub fn spike(s: &State, p: Point) -> bool {
    s.features
        .as_ref()
        .is_some_and(|f| f.spikes.iter().any(|n| n.at == p))
}

pub fn drift(s: &State, r: &Rules, pos: Point, tick: u32) -> Point {
    let Some(wind) = s.features.as_ref().and_then(|f| f.breeze) else {
        return pos;
    };
    if tick != wind.left {
        return pos;
    }
    let mut p = cell(pos, r.unit);
    loop {
        p = wind.dir.offset(p, 1);
        if tile(s, p) != b'.' {
            return pos;
        }
        if !s.bombs.iter().any(|b| b.land.is_none() && [b.x, b.y] == p)
            && !s
                .players
                .iter()
                .any(|v| v.alive && cell([v.px, v.py], r.unit) == p)
        {
            return wind.dir.offset(pos, r.unit);
        }
    }
}

impl Pilot<'_> {
    /// Keep looking for pickups and exits if a gust would move a lethal
    /// charge just before detonation, or carry us back into its flames.
    /// A blocked line can leave the charge behind. Budget a retreat to the
    /// bend and a second path out if the opposite lane lights up instead.
    pub(super) fn blast_near_gust(&self) -> bool {
        let (r, s) = (self.r, self.s);
        let Some(wind) = s.features.as_ref().and_then(|f| f.breeze) else {
            return false;
        };
        let me = &s.players[s.you];
        if me.quick_left > 0 || wind.left <= r.act_delay {
            return false;
        }
        let stride = (r.unit as u32).div_ceil(me.speed as u32);
        let escape = 2 * (me.fire as u32 + 2) * stride + r.decide_every + r.act_delay;
        let blast = r.act_delay + r.fuse;
        wind.left <= blast + r.flame && wind.left + escape >= blast
    }

    /// A move already on the wire can kick a charge that was not there
    /// when we chose to walk. Leave a little space near an armed opponent
    /// if that kick would explode before the next turn.
    pub(super) fn guard_contact(&self, mut order: Choice) -> Choice {
        let (r, s) = (self.r, self.s);
        if s.features.as_ref().is_none_or(|f| f.spikes.is_empty()) {
            return order;
        }
        let me = &s.players[s.you];
        let (pos, _) = self.project();
        let here = cell(pos, r.unit);
        let pinned = |at: Point, d: Dir, range: i32| {
            if d == Dir::Stay || tile(s, at) != b'.' {
                return false;
            }
            for n in 1..=range.min(3) {
                let from = d.offset(at, n - 1);
                if r.map.features.line(from, d) || r.map.features.exit(from, d) != d {
                    return false;
                }
                let to = d.offset(at, n);
                if spike(s, to) {
                    return true;
                }
                if tile(s, to) != b'.' || r.map.features.curtain(from, d) {
                    return false;
                }
            }
            false
        };
        let foes = || {
            s.players
                .iter()
                .filter(|v| v.alive && r.teams[v.seat] != r.teams[s.you])
        };
        if order.bomb
            && me.quick_left == 0
            && foes().any(|v| {
                let other = cell([v.px, v.py], r.unit);
                DIRS.iter()
                    .any(|&d| d.offset(other, 1) == here && pinned(here, d, me.fire))
            })
        {
            order.bomb = false;
        }
        let risk = |d: Dir| {
            let q = d.offset(here, 1);
            s.bombs
                .iter()
                .any(|b| !b.quick && b.land.is_none() && [b.x, b.y] == q && pinned(q, d, b.fire))
                || foes().any(|v| {
                    v.bombs_free > 0
                        && v.quick_left == 0
                        && distance(q, cell([v.px, v.py], r.unit)) <= 1
                        && pinned(q, d, v.fire)
                })
        };
        if !risk(order.dir) {
            return order;
        }
        let board = Forecast::new(s, r, &self.charges(), CAREFUL);
        let delay = r.act_delay;
        let step = (r.unit as u32).div_ceil(me.speed as u32);
        let mut turns = DIRS;
        turns.rotate_left(order.dir.axis());
        for d in turns {
            let q = d.offset(here, 1);
            if d != order.dir
                && !risk(d)
                && board.enter(q, delay)
                && board.safe(here, delay, delay + step / 2)
                && board.safe(q, delay + step / 2, delay + step)
            {
                order.dir = d;
                return order;
            }
        }
        if board.safe(here, delay, delay + r.decide_every) {
            return Choice::default();
        }
        order
    }

    /// Open a shortcut towards a rival only when it leads to a side exit
    /// and the whole press fits before the next hazard.
    pub(super) fn push_toward(&self, here: Point, enemy: Point, danger: &[Charge]) -> Option<Dir> {
        let (r, s) = (self.r, self.s);
        let live = s.features.as_ref()?;
        let hold = r.map.features.spikes.iter().map(|n| n.hold).max()?;
        let until = hold
            .saturating_add(r.act_delay)
            .saturating_add(r.decide_every);
        if live.breeze.is_some_and(|b| b.left <= until) {
            return None;
        }
        let me = &s.players[s.you];
        let clear = |p: Point| {
            tile(s, p) == b'.'
                && !s
                    .bombs
                    .iter()
                    .any(|b| [b.x, b.y] == p || b.land.as_ref().is_some_and(|l| [l.x, l.y] == p))
                && !s
                    .players
                    .iter()
                    .any(|v| v.alive && cell([v.px, v.py], r.unit) == p)
                && !s.flames.iter().any(|f| [f.x, f.y] == p)
        };
        for d in DIRS {
            let at = d.offset(here, 1);
            let dest = d.offset(at, 1);
            let Some(post) = live.spikes.iter().find(|v| v.at == at) else {
                continue;
            };
            let progressing = post.push.is_some_and(|p| p.dir == d && p.seat == s.you);
            if me.pushing == Some(d) && !progressing
                || distance(at, enemy) >= distance(here, enemy)
                || !clear(dest)
                // The grid already checked live posts. A vacated origin is floor.
                || r.map.features.occupies(dest) && !r.map.features.spike(dest)
                || s.items.iter().any(|v| [v.x, v.y] == dest)
                || s.eggs.iter().flatten().any(|e| [e.x, e.y] == dest)
                || !DIRS.iter().any(|turn| {
                    let q = turn.offset(at, 1);
                    turn.axis() != d.axis()
                        && clear(q)
                        && distance(q, enemy) < distance(here, enemy)
                })
            {
                continue;
            }
            let hazard = Forecast::new(s, r, danger, CAREFUL);
            if hazard.safe(here, 0, until) && hazard.safe(at, 0, until) {
                return Some(d);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::{Breeze, Shutter, Spike, World};

    fn board() -> (Rules, State) {
        let mut r = Rules::default();
        r.map.id = "custom_test".into();
        let mut s = State::read(&World::new(r.clone(), 1, 0), 0, vec![], vec![]);
        s.grid = vec![".".repeat(13); 11];
        (r, s)
    }
    fn charge(at: Point) -> Charge {
        Charge {
            at,
            ground: 0,
            time: 90,
            quick: false,
            power: 4,
        }
    }

    #[test]
    fn a_gust_near_ignition_delays_live_charges_but_preserves_safe_throws() {
        let (mut r, mut s) = board();
        let wait = |r: &Rules, s: &State| {
            Pilot {
                r,
                s,
                last: Dir::Stay,
                active: Dir::Stay,
                bold: false,
            }
            .blast_near_gust()
        };
        s.players[0].quick_left = 0;
        assert!(!wait(&r, &s));
        r.map.features.breeze = Some(Breeze::new([[2, 1], [10, 9]], Dir::Right));
        s.features = Some(r.map.features.state());
        let blast = r.fuse + r.act_delay;
        for left in [blast, blast - 20, blast - 90, blast + r.flame] {
            s.features.as_mut().unwrap().breeze.as_mut().unwrap().left = left;
            assert!(wait(&r, &s));
            s.players[0].quick_left = 1;
            assert!(!wait(&r, &s));
            s.players[0].quick_left = 0;
        }
        for left in [blast + r.flame + 1, r.act_delay, r.act_delay + 1] {
            s.features.as_mut().unwrap().breeze.as_mut().unwrap().left = left;
            assert!(!wait(&r, &s));
        }
    }

    #[test]
    fn leave_an_escape_when_the_other_player_can_drop_under_a_pending_step() {
        let (mut r, mut s) = board();
        r.map.features.spikes.push(Spike::new([4, 2]));
        s.features = Some(r.map.features.state());
        s.grid[2].replace_range(4..5, "#");
        for (seat, x) in [(0, 2), (1, 3)] {
            let p = &mut s.players[seat];
            [p.px, p.py] = center([x, 2], r.unit);
            p.quick_left = 0;
        }
        let run = |s: &State| {
            let pilot = Pilot {
                r: &r,
                s,
                last: Dir::Stay,
                active: Dir::Stay,
                bold: false,
            };
            pilot.guard_contact(Choice {
                dir: Dir::Right,
                bomb: false,
            })
        };
        assert_ne!(run(&s).dir, Dir::Right);
        s.players[1].quick_left = 1;
        assert_eq!(run(&s).dir, Dir::Right);
        s.players[1].quick_left = 0;
        s.features.as_mut().unwrap().spikes[0].at = [4, 1];
        assert_eq!(run(&s).dir, Dir::Right);
    }

    #[test]
    fn target_and_escape_agree_about_both_crates() {
        let (mut r, mut s) = board();
        s.grid[3].replace_range(3..5, "++");
        r.map.features.cheese.push([3, 3]);
        for dir in [Dir::Right, Dir::Left] {
            r.map.features.shutters = vec![Shutter { at: [4, 3], dir }];
            let f = Forecast::new(&s, &r, &[charge([2, 3])], 0);
            let targets = reach(&s, &r, [2, 3], 4);
            assert!(targets.contains(&[3, 3]));
            assert!(f.ever_open(f.id([3, 3]).unwrap()));
            assert_eq!(targets.contains(&[4, 3]), dir == Dir::Left);
            assert_eq!(f.ever_open(f.id([4, 3]).unwrap()), dir == Dir::Left);
            assert!(f.safe([5, 3], 0, 150));
        }
    }

    #[test]
    fn the_pending_gust_precedes_a_blast_and_respects_the_first_ground_step() {
        let (mut r, mut s) = board();
        r.map.features.breeze = Some(Breeze::new([[2, 1], [10, 9]], Dir::Right));
        s.features = Some(r.map.features.state());
        s.features.as_mut().unwrap().breeze.as_mut().unwrap().left = 4;
        let pilot = Pilot {
            r: &r,
            s: &s,
            last: Dir::Stay,
            active: Dir::Stay,
            bold: false,
        };
        assert_eq!(pilot.project().0, center([1, 0], r.unit));
        let f = Forecast::new(&s, &r, &[charge([2, 3])], 0);
        assert!(!f.enter([2, 3], 3) && f.enter([2, 3], 4));
        assert!(f.enter([3, 3], 3) && !f.enter([3, 3], 4));
        assert!(f.safe([2, 4], 80, 120));
        assert!(!f.safe([3, 4], 80, 120));
        assert!(!f.safe([2, 4], 0, 120));
        let f = Forecast::new(
            &s,
            &r,
            &[Charge {
                ground: 5,
                ..charge([2, 3])
            }],
            0,
        );
        assert!(!f.safe([2, 4], 80, 120));
    }

    #[test]
    fn live_spike_may_be_pushed_or_hit_but_never_used_to_throw() {
        let (mut r, mut s) = board();
        r.map.features.spikes.push(Spike::new([4, 3]));
        let mut pose = r.map.features.state();
        pose.spikes[0].at = [3, 3];
        s.features = Some(pose);
        s.grid[3].replace_range(3..4, "#");
        assert!(!spike(&s, [4, 3]));
        let pilot = Pilot {
            r: &r,
            s: &s,
            last: Dir::Stay,
            active: Dir::Stay,
            bold: false,
        };
        assert_eq!(pilot.push_toward([2, 3], [6, 5], &[]), Some(Dir::Right));
        assert_eq!(
            pilot.push_toward(
                [2, 3],
                [6, 5],
                &[Charge {
                    time: 12,
                    ..charge([2, 5])
                }]
            ),
            None
        );
        let [px, py] = center([2, 3], r.unit);
        let b = bomber_protocol::BombView {
            id: 1,
            x: 2,
            y: 3,
            px,
            py,
            owner: 0,
            fire: 2,
            fuse: 100,
            quick: false,
            state: "rest".into(),
            dir: None,
            land: None,
        };
        assert_eq!(slide(&s, &r, &b, Dir::Right, 8), ([2, 3], 9));
    }
}
