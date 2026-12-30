use super::*;
use bomber_core::mosaic::Blueprint;

fn turn(d: Dir) -> u8 {
    match d {
        Dir::Up | Dir::Stay => 0,
        Dir::Right => 1,
        Dir::Down => 2,
        Dir::Left => 3,
    }
}
fn edge(cell: Area, d: Dir) -> [f32; 2] {
    let mut point = cell.center();
    point[d.axis()] += d.sign() as f32 * cell.2 * 0.5;
    point
}

fn tile_icon(board: &Blueprint, at @ [x, y]: Point) -> Option<(usize, u8)> {
    let f = &board.features;
    match board.layout[y as usize].as_bytes()[x as usize] {
        b'#' if f.prism(at) => Some((Tool::Prism as usize, 0)),
        b'#' => Some((Tool::Pillar as usize, 0)),
        b'+' => Some((Tool::Crate as usize, 0)),
        b'~' => Some((Tool::Pool as usize, 0)),
        b'E' | b'G' => Some((badges::REWARD, 0)),
        _ if at == [0, 0] => Some((badges::NEAR_START, 0)),
        _ if at == board.size().map(|n| n - 1) => Some((badges::FAR_START, 0)),
        _ => f
            .breeze
            .filter(|b| b.anchors.contains(&at))
            .map(|b| (Tool::Breeze as usize, turn(b.dir))),
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn board(&mut self, e: &Editor) {
        let b = &e.board;
        let [w, h] = b.size();
        let g = Grid::new([w, h]);
        let f = &b.features;
        let step = g.side;
        self.chip(g.field.pad(-10.), 14., COPPER, WOOD);
        self.block(g.field.pad(-5.), 10., 0x281d2b);
        for y in 0..h {
            for x in 0..w {
                let at = [x, y];
                let cell = g.cell(at);
                let ink = if (x + y) % 2 == 0 { 0x59485c } else { 0x504157 };
                self.block(cell.pad(1.2), 5., ink);
                if f.letterpress.is_some_and(|t| t.contains(at)) {
                    self.border(cell.pad(2.), 4., 2.5, GOLD);
                }
                if let Some((index, angle)) = tile_icon(b, at) {
                    self.icon(index, cell.pad(0.8), angle);
                }
            }
        }

        if let Some(jets) = &f.spray {
            for (i, group) in jets.groups.iter().enumerate() {
                for &p in group {
                    let cell = g.cell(p);
                    self.border(cell.pad(4.), 5., 2.5, 0x65eaff);
                    self.icon(Tool::Spray as usize, cell.pad(step * 0.1), 0);
                    let badge = Area(cell.0 + cell.2 - 24., cell.1 + cell.3 - 24., 22., 22.);
                    self.block(badge, 11., 0x8deaff);
                    self.text(badge, &(i + 1).to_string(), 18., DARK);
                }
            }
        }
        for groove in &f.grooves {
            let [a, b] = groove.ends.map(turn);
            let t = if (a + 1) % 4 == b { a } else { b };
            self.icon(Tool::Groove as usize, g.cell(groove.at), t);
        }
        for line in &f.lines {
            for n in 0..line.len {
                let [x, y] = edge(g.cell(line.near(n)), line.dir);
                self.icon(
                    Tool::Line as usize,
                    Area(x - step * 0.5, y - step * 0.5, step, step),
                    turn(line.dir) % 2,
                );
            }
        }
        let tool = TOOLS[e.brush];
        for p in paint::footprint(b, tool, e.at, e.brush_setting(tool)) {
            self.border(g.cell(p).pad(1.5), 5., 1.7, 0xb09f79);
        }
        let [x, y] = e.at;
        let other = [w - 1 - x, h - 1 - y];
        let mirrored = if tool == Tool::Breeze {
            e.turn
        } else {
            (e.turn + 2) % 4
        };
        for (p, ink, r) in [(other, MINT, mirrored), (e.at, GOLD, e.turn)] {
            let cell = g.cell(p);
            let primary = p == e.at;
            self.border(cell.pad(1.3), 6., if primary { 4. } else { 2.3 }, ink);
            let paired = tool == Tool::Breeze;
            if tool == Tool::Spray {
                let marker = Area(cell.0 + 3., cell.1 + 3., 22., 22.);
                self.block(marker, 11., INK);
                self.text(marker, &(e.spray_group + 1).to_string(), 18., ink);
            }
            if directional(tool) && (primary || paired) {
                let [x, y] = if paired {
                    [cell.0 + 11., cell.1 + cell.3 - 11.]
                } else {
                    cell.center()
                };
                let marker = Area(x - 12., y - 12., 24., 24.);
                self.block(marker, 12., INK);
                self.text(marker, ["↑", "→", "↓", "←"][r as usize], 21., ink);
            }
        }

        let mark = |this: &mut Self, p: Point| {
            if !(0..w).contains(&p[0]) || !(0..h).contains(&p[1]) {
                return;
            }
            let a = g.cell(p);
            this.border(a.pad(2.), 5., 4., RED);
            let badge = Area(a.0 + a.2 - 21., a.1 - 2., 23., 23.);
            this.block(badge, 11.5, 0xa9263c);
            this.text(badge, "!", 19., 0xffffff);
        };
        for issue in &e.problems {
            mark(self, issue.at);
        }
        if let Some(Notice::Conflict(cells)) = &e.notice {
            for &p in cells {
                mark(self, p)
            }
        } else if e.invalid && e.problems.is_empty() && e.group_count() != 1 {
            mark(self, e.at);
        }
    }
}

#[test]
fn tools_and_board_symbols_use_distinct_art_and_follow_the_saved_direction() {
    let mut board = super::super::blank([11, 9]);
    for (x, tool, angle, mirror) in [
        (2, Tool::Crate, 0, 0),
        (4, Tool::Pillar, 0, 0),
        (6, Tool::Breeze, 1, 1),
        (8, Tool::Prism, 0, 0),
    ] {
        let i = tool as usize;
        paint::paint(&mut board, tool, [x, 2], 1).unwrap();
        assert_eq!(tile_icon(&board, [x, 2]), Some((i, angle)));
        assert_eq!(tile_icon(&board, [10 - x, 6]), Some((i, mirror)));
    }
    paint::paint(&mut board, Tool::Crate, [5, 4], 0).unwrap();
    assert_eq!(tile_icon(&board, [5, 4]), Some((badges::REWARD, 0)));
    assert_eq!(tile_icon(&board, [0, 0]), Some((badges::NEAR_START, 0)));
    assert_eq!(tile_icon(&board, [10, 8]), Some((badges::FAR_START, 0)));
}
