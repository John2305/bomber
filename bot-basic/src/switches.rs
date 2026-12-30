//! Wind moves an entire row at once, including grounded charges behind strings.
use super::*;

fn clear_downwind(s: &State, r: &Rules, mut p: Point, dir: Dir) -> bool {
    loop {
        p = dir.offset(p, 1);
        if tile(s, p) != b'.' {
            return false;
        }
        if !s.bombs.iter().any(|b| b.land.is_none() && [b.x, b.y] == p)
            && !s
                .players
                .iter()
                .any(|v| v.alive && cell([v.px, v.py], r.unit) == p)
        {
            return true;
        }
    }
}

pub fn drift(s: &State, r: &Rules, pos: Point, tick: u32) -> Point {
    let Some(wind) = s.features.as_ref().and_then(|f| f.breeze) else {
        return pos;
    };
    if tick == wind.left && clear_downwind(s, r, cell(pos, r.unit), wind.dir) {
        wind.dir.offset(pos, r.unit)
    } else {
        pos
    }
}

/// Aim at the location after the gust. The escape forecast checks the
/// underlying charge again, including other charges and opening crates.
pub fn target(s: &State, r: &Rules, c: &Charge) -> (Point, u32) {
    if let Some(w) = s.features.as_ref().and_then(|f| f.breeze)
        && (c.ground..=c.time).contains(&w.left)
    {
        let next = w.dir.offset(c.at, 1);
        if r.map.features.prism(next) {
            return (c.at, w.left);
        }
        if clear_downwind(s, r, c.at, w.dir) {
            return (next, c.time);
        }
    }
    (c.at, c.time)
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
        if r.map.features.prisms.is_empty() || !s.players[s.you].alive {
            return order;
        }
        let me = &s.players[s.you];
        let (pos, _) = self.project();
        let here = cell(pos, r.unit);
        let pinned = |at: Point, d: Dir, range: i32| {
            if d == Dir::Stay || tile(s, at) != b'.' {
                return false;
            }
            let mut from = at;
            let mut dir = d;
            for n in 0..range.min(3) {
                dir = r.map.features.exit(from, dir);
                if r.map.features.line(from, dir) {
                    return false;
                }
                let to = dir.offset(from, 1);
                if r.map.features.prism(to) {
                    let steps = ((n * r.unit) as u32).div_ceil(r.slide as u32).max(1);
                    let time = r.act_delay + steps;
                    return reach(s, r, from, range, time).contains(&here);
                }
                if tile(s, to) != b'.' {
                    return false;
                }
                from = to;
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
        // In a narrow lane a stationary rival sharing our cell can make
        // both exits look mined forever. During a duel standoff trust the
        // planned escape, but still check every real charge on that route.
        let stalled = r.duel && self.bold && cell([me.px, me.py], r.unit) == here;
        let risk = |d: Dir| {
            let q = d.offset(here, 1);
            s.bombs
                .iter()
                .any(|b| !b.quick && b.land.is_none() && [b.x, b.y] == q && pinned(q, d, b.fire))
                || foes().any(|v| {
                    let other = cell([v.px, v.py], r.unit);
                    v.bombs_free > 0
                        && v.quick_left == 0
                        && !(stalled && !v.moving && other == here)
                        && distance(q, other) <= 1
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
                // Leaving by a different route invalidates any escape
                // proof attached to the original placement.
                return Choice {
                    dir: d,
                    bomb: false,
                };
            }
        }
        if board.safe(here, delay, delay + r.decide_every) {
            return Choice::default();
        }
        order
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::{Breeze, Edge, World};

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
        r.map.features.prisms.push([4, 2]);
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
        s.players[1].bombs_free = 0;
        assert_eq!(run(&s).dir, Dir::Right);
    }

    #[test]
    fn a_duel_standoff_still_respects_a_real_charge_or_an_approaching_rival() {
        let (mut r, mut s) = board();
        r.duel = true;
        r.map.features.prisms.push([4, 2]);
        s.grid[2].replace_range(4..5, "#");
        for p in &mut s.players {
            [p.px, p.py] = center([2, 2], r.unit);
            p.quick_left = 0;
            p.moving = false;
        }
        let step = |s: &State| {
            Pilot {
                r: &r,
                s,
                last: Dir::Stay,
                active: Dir::Stay,
                bold: true,
            }
            .guard_contact(Choice {
                dir: Dir::Right,
                bomb: false,
            })
            .dir
        };
        assert_eq!(step(&s), Dir::Right);
        s.players[1].moving = true;
        assert_ne!(step(&s), Dir::Right);
        s.players[1].moving = false;
        s.players[1].px += r.unit;
        assert_ne!(step(&s), Dir::Right);
        s.players[1].px -= r.unit;
        let [px, py] = center([3, 2], r.unit);
        s.bombs.push(bomber_protocol::BombView {
            id: 1,
            x: 3,
            y: 2,
            px,
            py,
            owner: 1,
            fire: 2,
            fuse: r.fuse,
            quick: false,
            state: "rest".into(),
            dir: None,
            land: None,
        });
        assert_ne!(step(&s), Dir::Right);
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
    fn prism_impact_works_on_all_faces_and_a_string_does_not_stop_a_gust() {
        let (mut r, mut s) = board();
        let post = [6, 5];
        r.map.features.prisms.push(post);
        s.grid[5].replace_range(6..7, "#");
        for dir in DIRS {
            let at = dir.opposite().offset(post, 1);
            let [px, py] = center(at, r.unit);
            let b = bomber_protocol::BombView {
                id: 1,
                x: at[0],
                y: at[1],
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
            r.map.features.lines.clear();
            assert_eq!(slide(&s, &r, &b, dir, 8), (at, 9));
            r.map.features.lines.push(Edge {
                at: if dir.sign() < 0 { post } else { at },
                dir: if dir.sign() < 0 { dir.opposite() } else { dir },
                len: 1,
            });
            assert_eq!(slide(&s, &r, &b, dir, 8), (at, b.fuse));
            r.map.features.breeze = Some(Breeze::new([[2, 1], [10, 9]], dir));
            s.features = Some(r.map.features.state());
            s.features.as_mut().unwrap().breeze.as_mut().unwrap().left = 4;
            let c = charge(at);
            assert_eq!(target(&s, &r, &c), (at, 4));
            let f = Forecast::new(&s, &r, &[c], 0);
            assert!(!f.lit(at, 3) && f.lit(at, 4));
            assert!(f.safe(dir.offset(post, 1), 4, 4));
            assert!(!f.enter(post, 90));
        }
        r.map.features.lines = vec![Edge {
            at: [1, 3],
            dir: Dir::Right,
            len: 1,
        }];
        s.features.as_mut().unwrap().breeze.as_mut().unwrap().dir = Dir::Right;
        let c = charge([1, 3]);
        assert_eq!(target(&s, &r, &c), ([2, 3], c.time));
        let f = Forecast::new(&s, &r, &[c], 0);
        assert!(!f.lit([1, 4], 90) && f.lit([2, 4], 90));
    }
}
