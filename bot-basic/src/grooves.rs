//! Send the first short fuse along the open rail towards a distant crate.
use super::*;
impl Pilot<'_> {
    pub(super) fn bank_opening(&self) -> Option<Choice> {
        let (s, r) = (self.s, self.r);
        let me = &s.players[s.you];
        if s.tick > r.tick_rate * 2
            || me.quick_left + 1 < r.quick
            || !s.thorns.is_empty()
            || s.players.iter().any(|p| p.quick_left == 0)
        {
            return None;
        }
        let start = if me.px < r.width * r.unit / 2 {
            [0, 0]
        } else {
            [r.width - 1, r.height - 1]
        };
        let (along, across) = if start == [0, 0] {
            (Dir::Down, Dir::Right)
        } else {
            (Dir::Up, Dir::Left)
        };
        let rail = along.offset(start, 2);
        let spot = across.offset(rail, 1);
        let corner = across.offset(rail, 2);
        let features = &r.map.features;
        if features.exit(spot, across) != across
            || features.line(spot, across)
            || features.exit(corner, across) != along
            || features.line(corner, along)
            || [rail, spot, corner].iter().any(|&p| tile(s, p) != b'.')
        {
            return None;
        }
        let (pos, press) = self.project();
        let at = cell(pos, r.unit);
        let waiting = s
            .bombs
            .iter()
            .any(|b| b.owner == s.you && b.quick && b.state == "rest" && [b.x, b.y] == spot);
        let (dir, bomb) = if me.quick_left == r.quick && press.is_none() {
            if at == spot {
                (across.opposite(), true)
            } else if at[0] == start[0] && (pos[1] - center(rail, r.unit)[1]).abs() > r.unit / 5 {
                (along, false)
            } else if at == rail {
                (across, false)
            } else {
                return None;
            }
        } else if press == Some(spot) || waiting {
            (
                if at == spot {
                    across.opposite()
                } else {
                    across
                },
                false,
            )
        } else {
            return None;
        };
        Some(Choice { dir, bomb })
    }
}
