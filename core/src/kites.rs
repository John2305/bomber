//! A low kite line catches a rolling charge at the last cell center.
//! A post can sit beside the string so an airborne throw can clear it.
use super::*;

impl Features {
    pub fn line(&self, p: Point, travel: Dir) -> bool {
        self.lines.iter().any(|edge| edge.crosses(p, travel))
    }

    pub(super) fn validate_lines(&self, w: i32, h: i32, cells: &[u8]) -> Result<(), String> {
        if self.lines.is_empty() {
            return Ok(());
        }
        let ground: Vec<_> = cells
            .iter()
            .map(|&c| if c == b'#' { b'_' } else { c })
            .collect();
        Edge::validate_all(&self.lines, w, h, &ground)?;
        let post = |[x, y]: Point| cells[(y * w + x) as usize] == b'#';
        for edge in &self.lines {
            let clear = (0..edge.len).any(|i| {
                let a = edge.near(i);
                let b = edge.dir.offset(a, 1);
                // One short cord can cover a prism face in a drawing.
                (!post(a) && (!post(b) || self.prism(b))) || (!post(b) && self.prism(a))
            });
            if !clear {
                return Err("A kite line needs a gap or a reachable prism face".into());
            }
        }
        Ok(())
    }
}

impl World {
    pub(super) fn snag(&mut self, p: Point, dir: Dir, id: u64, owner: usize, quick: bool) {
        self.contacts.line = true;
        let event = self.emit_cell(EventKind::Feature, p);
        event.feature = Some("snag".into());
        event.id = Some(id);
        event.seat = Some(owner);
        event.quick = Some(quick);
        event.dir = Some(dir);
    }
}
