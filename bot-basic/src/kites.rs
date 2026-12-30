//! Two opening lanes offer a safe way to clear distant boxes with short fuses.
use super::*;

impl Pilot<'_> {
    pub(super) fn kite_opening(&self) -> Option<Choice> {
        let (s, r) = (self.s, self.r);
        let me = &s.players[s.you];
        if s.tick > 3 * r.tick_rate
            || r.quick < 2
            || me.quick_left + 2 < r.quick
            || !s.thorns.is_empty()
            || s.players.iter().any(|p| p.quick_left == 0)
        {
            return None;
        }
        let (start, across, along) = if me.px < r.width * r.unit / 2 {
            ([0, 0], Dir::Right, Dir::Down)
        } else {
            ([r.width - 1, r.height - 1], Dir::Left, Dir::Up)
        };
        let (pos, press) = self.project();
        let here = cell(pos, r.unit);
        let waiting = s
            .bombs
            .iter()
            .find(|b| b.owner == s.you && b.quick && b.state == "rest");
        let ready = press.or_else(|| waiting.map(|b| [b.x, b.y]));
        let due = waiting.map_or(r.act_delay + r.quick_fuse, |b| b.fuse);
        for lane in 0..2 {
            let foot = along.offset(start, lane * 2);
            let spot = across.offset(foot, 1);
            if ready != Some(spot) && (me.quick_left + lane as u32 != r.quick || ready.is_some()) {
                continue;
            }
            let end = across.offset(foot, 3);
            let target = across.offset(foot, 5);
            if !r.map.features.line(end, across)
                || (0..=4).any(|n| tile(s, across.offset(foot, n)) != b'.')
                || !b"+E".contains(&tile(s, target))
                || (1..=3).any(|n| {
                    let p = across.offset(foot, n);
                    r.map.features.exit(p, across) != across
                        || (p != end && r.map.features.line(p, across))
                })
                || !reach(s, r, end, me.fire, due).contains(&target)
            {
                return None;
            }
            if ready == Some(spot) {
                let dir = if here == spot {
                    across.opposite()
                } else if here == foot {
                    across
                } else {
                    return None;
                };
                return Some(Choice { dir, bomb: false });
            }
            let mut bomb = false;
            let dir = if here == spot {
                bomb = me.bombs_free > 0;
                if bomb { across.opposite() } else { Dir::Stay }
            } else if here[0] != start[0] {
                across.opposite()
            } else if (pos[1] - center(foot, r.unit)[1]).abs() > r.unit / 5 {
                along
            } else {
                across
            };
            return Some(Choice { dir, bomb });
        }
        None
    }
}
