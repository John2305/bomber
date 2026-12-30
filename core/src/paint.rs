//! Symmetric drawing tools. The preview, collision checks and eraser all
//! use the same footprint, including any floor a mechanism must keep open.
use crate::mosaic::{Blueprint, SIZES};
use crate::{
    Breeze, DIRS, Dir, Edge, Features, Groove, Letterpress, Point, Screen, Shutter, Spike,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Tool {
    Erase,
    Pillar,
    Crate,
    Pool,
    Sort,
    Groove,
    Curtain,
    Press,
    Screen,
    Line,
    Cheese,
    Shutter,
    Breeze,
    Spike,
}

pub const TOOLS: [Tool; 14] = [
    Tool::Erase,
    Tool::Pillar,
    Tool::Crate,
    Tool::Pool,
    Tool::Sort,
    Tool::Groove,
    Tool::Curtain,
    Tool::Press,
    Tool::Screen,
    Tool::Line,
    Tool::Cheese,
    Tool::Shutter,
    Tool::Breeze,
    Tool::Spike,
];

#[derive(Clone, Copy)]
enum Stamp {
    Cell(Point, u8),
    Sort(Point),
    Groove(Groove),
    Curtain(Edge),
    Press(Letterpress),
    Screen(Screen),
    Line(Edge),
    Cheese(Point),
    Shutter(Shutter),
    Breeze(Breeze),
    Spike(Spike),
}

impl Stamp {
    fn existing(f: &Features) -> impl Iterator<Item = Self> + '_ {
        f.sorting
            .iter()
            .copied()
            .map(Self::Sort)
            .chain(f.grooves.iter().copied().map(Self::Groove))
            .chain(f.curtains.iter().copied().map(Self::Curtain))
            .chain(f.letterpress.map(Self::Press))
            .chain(f.screens.iter().copied().map(Self::Screen))
            .chain(f.lines.iter().copied().map(Self::Line))
            .chain(f.cheese.iter().copied().map(Self::Cheese))
            .chain(f.shutters.iter().copied().map(Self::Shutter))
            .chain(f.breeze.map(Self::Breeze))
            .chain(f.spikes.iter().copied().map(Self::Spike))
    }

    fn record(self, f: &mut Features) {
        match self {
            Self::Cell(..) => (),
            Self::Sort(p) => f.sorting.push(p),
            Self::Groove(g) => f.grooves.push(g),
            Self::Curtain(e) => f.curtains.push(e),
            Self::Press(t) => f.letterpress = Some(t),
            Self::Screen(s) => f.screens.push(s),
            Self::Line(e) => f.lines.push(e),
            Self::Cheese(p) => f.cheese.push(p),
            Self::Shutter(s) => f.shutters.push(s),
            Self::Breeze(b) => f.breeze = Some(b),
            Self::Spike(s) => f.spikes.push(s),
        }
    }

    fn tiles(self, [w, h]: Point) -> Vec<(Point, u8)> {
        match self {
            Self::Cell(p, c) => vec![(p, c)],
            Self::Cheese(p) => vec![(p, b'+')],
            Self::Shutter(s) => vec![(s.at, b'+')],
            Self::Breeze(b) => b.anchors.map(|p| (p, b'_')).to_vec(),
            Self::Spike(s) => vec![(s.at, b'#')],
            Self::Sort([x, y]) => vec![
                ([x - 2, y], b'_'),
                ([x - 1, y], b'#'),
                ([x, y], b'_'),
                ([x + 1, y], b'#'),
                ([x + 2, y], b'_'),
                ([x, y - 1], b'_'),
                ([x, y + 1], b'_'),
            ],
            Self::Groove(g) => vec![
                (g.at, b'_'),
                (g.ends[0].offset(g.at, 1), b'_'),
                (g.ends[1].offset(g.at, 1), b'_'),
            ],
            Self::Screen(s) => vec![
                (s.at, b'_'),
                (s.pillar, b'#'),
                (s.dir.offset(s.at, 1), b'_'),
                (s.other().offset(s.at, 1), b'_'),
            ],
            Self::Curtain(e) | Self::Line(e) => (0..e.len)
                .flat_map(|n| {
                    let p = e.near(n);
                    [(p, b'_'), (e.dir.offset(p, 1), b'_')]
                })
                .collect(),
            Self::Press(t) => (0..h)
                .flat_map(|y| (0..w).map(move |x| [x, y]))
                .filter(|&p| t.contains(p))
                .map(|p| (p, b'+'))
                .collect(),
        }
    }
}

fn stamp(tool: Tool, at: Point, partner: Point, turn: usize) -> Stamp {
    let dir = DIRS[turn % 4];
    let next = DIRS[(turn + 1) % 4];
    match tool {
        Tool::Erase => Stamp::Cell(at, b'_'),
        Tool::Pillar => Stamp::Cell(at, b'#'),
        Tool::Pool => Stamp::Cell(at, b'~'),
        Tool::Crate => Stamp::Cell(at, if at == partner { b'E' } else { b'+' }),
        Tool::Cheese => Stamp::Cheese(at),
        Tool::Shutter => Stamp::Shutter(Shutter { at, dir }),
        Tool::Breeze => Stamp::Breeze(Breeze::new([at, partner], dir)),
        Tool::Spike => Stamp::Spike(Spike::new(at)),
        Tool::Sort => Stamp::Sort(at),
        Tool::Groove => Stamp::Groove(Groove {
            at,
            ends: [dir, next],
        }),
        Tool::Screen => Stamp::Screen(Screen {
            at,
            dir,
            pillar: next.offset(dir.offset(at, 1), 1),
            left: 0,
        }),
        Tool::Curtain | Tool::Line => {
            // The saved normal always points right or down.
            let edge = if matches!(dir, Dir::Up | Dir::Left) {
                Edge {
                    at: dir.offset(at, 1),
                    dir: dir.opposite(),
                    len: 1,
                }
            } else {
                Edge { at, dir, len: 1 }
            };
            if tool == Tool::Line {
                Stamp::Line(edge)
            } else {
                Stamp::Curtain(edge)
            }
        }
        Tool::Press => Stamp::Press(Letterpress {
            rows: [at[1].min(partner[1]), at[1].max(partner[1])],
            columns: [at[0].min(partner[0]), at[0].max(partner[0])],
        }),
    }
}

#[derive(Default)]
struct Edit {
    tiles: BTreeMap<Point, u8>,
    features: Features,
    errors: BTreeSet<Point>,
}

fn plan(board: &Blueprint, tool: Tool, at: Point, turn: u8) -> Edit {
    let mut edit = Edit::default();
    let [w, h] = board.size();
    let inside = |[x, y]: Point| (0..w).contains(&x) && (0..h).contains(&y);
    if !inside(at) || !SIZES.contains(&[w, h]) {
        edit.errors.insert(at);
        return edit;
    }
    let other = [w - 1 - at[0], h - 1 - at[1]];
    let pair = [at, other];
    let mut reserved = BTreeSet::new();
    for old in Stamp::existing(&board.features) {
        let tiles = old.tiles([w, h]);
        if tool == Tool::Erase && tiles.iter().any(|(p, _)| pair.contains(p)) {
            edit.tiles.extend(tiles.into_iter().map(|(p, _)| (p, b'_')));
        } else {
            old.record(&mut edit.features);
            reserved.extend(tiles.into_iter().map(|(p, _)| p));
        }
    }
    if tool == Tool::Erase {
        edit.tiles.extend(pair.map(|p| (p, b'_')));
        // An imported drawing may share a support with another stamp.
        edit.tiles.retain(|p, _| !reserved.contains(p));
        return edit;
    }

    let center = [w / 2, h / 2];
    if matches!(
        tool,
        Tool::Cheese | Tool::Shutter | Tool::Breeze | Tool::Spike
    ) && (at == center || pair.contains(&[0, 0]))
    {
        edit.errors.extend(pair);
    }
    if tool == Tool::Breeze
        && let Some(old) = board.features.breeze
    {
        // A second pair must not silently move the existing wind markers.
        edit.errors.extend(old.anchors);
        edit.errors.extend(pair);
    }
    if tool == Tool::Press && (0..2).any(|i| at[i].min(other[i]) < 2 || at[i] == center[i]) {
        edit.errors.extend(pair);
        edit.tiles.extend(pair.map(|p| (p, b'+')));
        return edit;
    }
    let turn = usize::from(turn);
    for (a, b, angle) in [(at, other, turn), (other, at, turn + 2)] {
        let new = stamp(tool, a, b, angle);
        for (p, tile) in new.tiles([w, h]) {
            if !inside(p) {
                edit.errors.extend(pair);
                continue;
            }
            if edit.tiles.insert(p, tile).is_some()
                || reserved.contains(&p)
                || p == center && !matches!(tile, b'E' | b'_')
            {
                edit.errors.insert(p);
            }
        }
        new.record(&mut edit.features);
        // Tracks and wind markers already include both halves of the board.
        if matches!(tool, Tool::Press | Tool::Breeze)
            || at == other && matches!(new, Stamp::Cell(..))
        {
            break;
        }
    }
    edit
}

/// All on-board tiles touched by the stroke, including its half-turn copy.
pub fn footprint(board: &Blueprint, tool: Tool, at: Point, turn: u8) -> Vec<Point> {
    plan(board, tool, at, turn).tiles.into_keys().collect()
}

/// Place a pair atomically. A turn of zero faces up, then clockwise. Grooves
/// and panels also use the next clockwise side. Sorting lanes are horizontal.
/// Shutters face the incoming fire. Both wind markers point downwind.
/// Stamps may replace loose tiles. Erase an existing mechanism before changing
/// it. The editor checks starts and reachability separately as the user draws.
pub fn paint(board: &mut Blueprint, tool: Tool, at: Point, turn: u8) -> Result<(), Vec<Point>> {
    let edit = plan(board, tool, at, turn);
    if !edit.errors.is_empty() {
        return Err(edit.errors.into_iter().collect());
    }
    let [w, h] = board.size();
    if board
        .layout
        .iter()
        .any(|s| s.len() != w as usize || !s.is_ascii())
    {
        return Err(vec![at]);
    }
    let mut cells: Vec<_> = board.layout.iter().flat_map(|row| row.bytes()).collect();
    for (&[x, y], &tile) in &edit.tiles {
        cells[(y * w + x) as usize] = tile;
    }
    // Even removing an unrelated wall can complete a rolling circuit.
    if edit.features.validate_grooves(w, h, &cells).is_err() {
        return Err(edit.tiles.into_keys().collect());
    }
    board.layout = cells
        .chunks(w as usize)
        .map(|row| String::from_utf8(row.to_vec()).unwrap())
        .collect();
    board.features = edit.features;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Rules, access};

    fn empty([w, h]: Point) -> Blueprint {
        Blueprint {
            layout: vec!["_".repeat(w as usize); h as usize],
            features: Features::default(),
        }
    }

    fn refused(b: &mut Blueprint, tool: Tool, p: Point, turn: u8) -> Vec<Point> {
        let before = b.clone();
        let bad = paint(b, tool, p, turn).unwrap_err();
        assert!(!bad.is_empty());
        assert_eq!(*b, before);
        bad
    }

    #[test]
    fn every_part_of_each_stamp_erases_the_whole_pair() {
        let mut rules = Rules::default();
        let at = [3, 2];
        for [w, h] in SIZES {
            let base = empty([w, h]);
            let tracks = (2 * (w + h) - 4) as usize;
            let counts = [2, 2, 2, 2, 14, 6, 4, tracks, 8, 4, 2, 2, 2, 2];
            for (index, tool) in TOOLS.into_iter().enumerate() {
                assert_eq!(index, tool as usize);
                for turn in 0..4 {
                    let mut b = base.clone();
                    let preview = footprint(&b, tool, at, turn);
                    assert_eq!(preview.len(), counts[index]);
                    paint(&mut b, tool, at, turn).unwrap();
                    rules.apply_blueprint("custom_test", &b).unwrap();
                    let dir = DIRS[turn as usize];
                    let f = &b.features;
                    let other = [w - 1 - at[0], h - 1 - at[1]];
                    match tool {
                        Tool::Cheese => assert_eq!(f.cheese, [at, other]),
                        Tool::Shutter => assert_eq!(
                            f.shutters,
                            [
                                Shutter { at, dir },
                                Shutter {
                                    at: other,
                                    dir: dir.opposite(),
                                },
                            ]
                        ),
                        Tool::Breeze => assert_eq!(f.breeze, Some(Breeze::new([at, other], dir))),
                        Tool::Spike => assert_eq!(f.spikes, [at, other].map(Spike::new)),
                        Tool::Line => assert!(f.line(at, dir)),
                        Tool::Curtain => assert!(f.curtain(at, dir)),
                        Tool::Screen => assert!(f.screens[0].crosses(at, dir)),
                        Tool::Groove => {
                            assert_eq!(f.exit(at, dir.opposite()), DIRS[(turn as usize + 1) % 4])
                        }
                        _ => (),
                    }
                    for &p in &preview {
                        let mut copy = b.clone();
                        assert_eq!(footprint(&copy, Tool::Erase, p, 0), preview);
                        paint(&mut copy, Tool::Erase, p, 0).unwrap();
                        assert_eq!(copy, base);
                    }
                }
            }
        }
    }

    #[test]
    fn special_tiles_keep_their_pairs_and_only_one_wind() {
        let mut b = empty([11, 9]);
        for (tool, p) in [
            (Tool::Cheese, [2, 2]),
            (Tool::Shutter, [4, 2]),
            (Tool::Breeze, [6, 2]),
            (Tool::Spike, [8, 2]),
        ] {
            for reserved in [[0, 0], [10, 8], [5, 4]] {
                assert!(refused(&mut b, tool, reserved, 1).contains(&reserved));
            }
            paint(&mut b, tool, p, 1).unwrap();
            refused(&mut b, tool, p, 3);
            refused(&mut b, Tool::Crate, p, 0);
        }
        assert_eq!(b.layout[2], "__+_+___#__");
        assert_eq!(b.layout[6], "__#___+_+__");
        let wind = b.features.breeze.unwrap();
        let conflicts = refused(&mut b, Tool::Breeze, [5, 3], 0);
        assert!(wind.anchors.iter().all(|p| conflicts.contains(p)));
        paint(&mut b, Tool::Erase, [4, 6], 0).unwrap();
        assert_eq!(b.features.breeze, None);
        assert_eq!(b.features.cheese.len(), 2);
        assert_eq!(b.features.shutters.len(), 2);
        assert_eq!(b.features.spikes.len(), 2);
        paint(&mut b, Tool::Breeze, [5, 3], 0).unwrap();
        assert_eq!(b.features.breeze.unwrap().anchors, [[5, 3], [5, 5]]);
    }

    #[test]
    fn center_crate_is_unique_and_start_errors_are_repairable() {
        let mut b = empty([11, 9]);
        let mid = [5, 4];
        paint(&mut b, Tool::Crate, mid, 0).unwrap();
        assert_eq!(b.layout[4], "_____E_____");
        for tool in [Tool::Pillar, Tool::Pool, Tool::Sort, Tool::Groove] {
            assert!(refused(&mut b, tool, mid, 0).contains(&mid));
        }
        refused(&mut b, Tool::Line, [5, 3], 2);
        paint(&mut b, Tool::Pillar, [1, 0], 0).unwrap();
        assert_eq!(access::issues(&b.layout, &b.features).len(), 2);
        paint(&mut b, Tool::Erase, [9, 8], 0).unwrap();
        Rules::default().apply_blueprint("custom_mid", &b).unwrap();
    }

    #[test]
    fn reject_partial_and_overlapping_stamps_before_changing_any_tiles() {
        let mut b = empty([11, 9]);
        refused(&mut b, Tool::Line, [i32::MIN, i32::MAX], 255);
        refused(&mut b, Tool::Curtain, [0, 0], 3);
        refused(&mut b, Tool::Press, [1, 2], 0);
        refused(&mut b, Tool::Press, [3, 4], 0);
        refused(&mut b, Tool::Sort, [9, 2], 0);
        paint(&mut b, Tool::Pool, [2, 1], 0).unwrap();
        paint(&mut b, Tool::Groove, [2, 2], 0).unwrap();
        assert_eq!(b.layout, empty([11, 9]).layout);
        assert_eq!(refused(&mut b, Tool::Pillar, [2, 1], 0), [[2, 1], [8, 7]]);
        refused(&mut b, Tool::Screen, [4, 2], 3);
        refused(&mut b, Tool::Press, [3, 3], 0);
        refused(&mut b, Tool::Line, [8, 7], 0);
        paint(&mut b, Tool::Sort, [3, 5], 0).unwrap();
        refused(&mut b, Tool::Crate, [3, 6], 0);
        paint(&mut b, Tool::Erase, [3, 6], 0).unwrap();
        assert_eq!(b.features.grooves.len(), 2);
        assert!(b.features.sorting.is_empty());
    }

    #[test]
    fn removing_a_wall_must_not_close_a_rolling_loop() {
        let mut b = empty([11, 9]);
        paint(&mut b, Tool::Groove, [2, 2], 1).unwrap();
        refused(&mut b, Tool::Groove, [8, 2], 2);
        paint(&mut b, Tool::Pillar, [5, 2], 0).unwrap();
        paint(&mut b, Tool::Groove, [8, 2], 2).unwrap();
        refused(&mut b, Tool::Erase, [5, 6], 0);
        refused(&mut b, Tool::Crate, [5, 2], 0);
    }

    #[test]
    fn erase_long_spans_from_a_generated_board_without_disturbing_other_tiles() {
        let mut b = empty([11, 9]);
        paint(&mut b, Tool::Crate, [1, 5], 0).unwrap();
        let before = b.clone();
        b.features.lines = [[2, 1], [7, 4]]
            .map(|at| Edge {
                at,
                dir: Dir::Right,
                len: 4,
            })
            .to_vec();
        assert_eq!(footprint(&b, Tool::Erase, [8, 5], 0).len(), 16);
        paint(&mut b, Tool::Erase, [8, 5], 0).unwrap();
        assert_eq!(b, before);
    }
}
