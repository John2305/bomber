//! Use the opening on a sorting lane while there is no lethal fire.
use super::*;
impl Pilot<'_> {
    pub(super) fn sorting_opening(&self) -> Option<Choice> {
        let (r, s) = (self.r, self.s);
        let me = &s.players[s.you];
        if me.quick_left < r.quick.saturating_sub(2)
            || s.tick > r.tick_rate * 3
            || s.players.iter().any(|p| p.quick_left == 0)
            || !s.thorns.is_empty()
        {
            return None;
        }
        let (pos, press) = self.project();
        let here = cell(pos, r.unit);
        let left = here[0] == 0;
        let (down, across) = if left {
            (Dir::Down, Dir::Right)
        } else {
            (Dir::Up, Dir::Left)
        };
        let start = if left {
            [0, 0]
        } else {
            [r.width - 1, r.height - 1]
        };
        let rail = down.offset(start, 1);
        let middle = across.offset(rail, 2);
        let pickup = down.offset(start, 2);
        if !r.map.features.sorting.contains(&middle)
            || here[0] != start[0]
            || distance(start, here) > 2
            || tile(s, middle) != b'.'
            || tile(s, across.offset(middle, 2)) != b'.'
        {
            return None;
        }
        // The two-throw opening needs a capacity box the first blast can reach.
        if me.bombs < 2
            && (r.map.layout[pickup[1] as usize].as_bytes()[pickup[0] as usize] != b'G'
                || tile(s, pickup) == b'E' && !reach(s, r, start, me.fire).contains(&pickup))
        {
            return None;
        }
        let (dir, bomb) = if me.quick_left == r.quick {
            (down, press.is_none())
        } else if me.bombs < 2 {
            if here == pickup {
                (Dir::Stay, false)
            } else {
                (down, false)
            }
        } else if (pos[1] - center(rail, r.unit)[1]).abs() > r.unit / 4 {
            (down.opposite(), false)
        } else {
            (
                across,
                me.pushing == Some(across) && me.bombs_free > 0 && press.is_none(),
            )
        };
        Some(Choice { dir, bomb })
    }
}
