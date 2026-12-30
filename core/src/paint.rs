//! Symmetric drawing tools. The preview, collision checks and eraser all
//! use the same footprint, including any floor a mechanism must keep open.
use crate::mosaic::{Blueprint, SIZES};
use crate::{Breeze, DIRS, Dir, Edge, Features, Groove, Letterpress, Point, Spray};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Tool {
    Erase,
    Pillar,
    Crate,
    Pool,
    Groove,
    Line,
    Breeze,
    Prism,
    Spray,
}

pub const TOOLS: [Tool; 9] = [
    Tool::Erase,
    Tool::Pillar,
    Tool::Crate,
    Tool::Pool,
    Tool::Groove,
    Tool::Line,
    Tool::Breeze,
    Tool::Prism,
    Tool::Spray,
];

#[derive(Clone, Copy)]
enum Stamp {
    Cell(Point, u8),
    Groove(Groove),
    Press(Letterpress),
    Line(Edge),
    Breeze(Breeze),
    Prism(Point),
}

impl Stamp {
    fn existing(f: &Features) -> impl Iterator<Item = Self> + '_ {
        f.grooves
            .iter()
            .copied()
            .map(Self::Groove)
            .chain(f.letterpress.map(Self::Press))
            .chain(f.lines.iter().copied().map(Self::Line))
            .chain(f.breeze.map(Self::Breeze))
            .chain(f.prisms.iter().copied().map(Self::Prism))
    }

    fn record(self, f: &mut Features) {
        match self {
            Self::Cell(..) => (),
            Self::Groove(g) => f.grooves.push(g),
            Self::Press(t) => f.letterpress = Some(t),
            Self::Line(e) => f.lines.push(e),
            Self::Breeze(b) => f.breeze = Some(b),
            Self::Prism(p) => f.prisms.push(p),
        }
    }

    fn tiles(self, [w, h]: Point) -> Vec<(Point, u8)> {
        match self {
            Self::Cell(p, c) => vec![(p, c)],
            Self::Breeze(b) => b.anchors.map(|p| (p, b'_')).to_vec(),
            Self::Prism(p) => vec![(p, b'#')],
            Self::Groove(g) => vec![
                (g.at, b'_'),
                (g.ends[0].offset(g.at, 1), b'_'),
                (g.ends[1].offset(g.at, 1), b'_'),
            ],
            Self::Line(e) => (0..e.len)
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
        Tool::Erase | Tool::Spray => Stamp::Cell(at, b'_'),
        Tool::Pillar => Stamp::Cell(at, b'#'),
        Tool::Pool => Stamp::Cell(at, b'~'),
        Tool::Crate => Stamp::Cell(at, if at == partner { b'E' } else { b'+' }),
        Tool::Breeze => Stamp::Breeze(Breeze::new([at, partner], dir)),
        Tool::Prism => Stamp::Prism(at),
        Tool::Groove => Stamp::Groove(Groove {
            at,
            ends: [dir, next],
        }),
        Tool::Line => {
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
            Stamp::Line(edge)
        }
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
    // A target at a groove mouth is independently erasable. Clicking the
    // bend itself removes the track but leaves both of its targets in place.
    let sprayed = |p: Point| {
        board
            .features
            .spray
            .as_ref()
            .is_some_and(|s| s.groups.iter().any(|g| g.contains(&p)))
    };
    if tool == Tool::Erase && (sprayed(at) || board.features.prism(at)) {
        edit.features = board.features.clone();
        if let Some(s) = &mut edit.features.spray {
            for group in &mut s.groups {
                group.retain(|p| !pair.contains(p));
            }
            s.groups.retain(|g| !g.is_empty());
            if s.groups.is_empty() {
                edit.features.spray = None;
            }
        }
        edit.features.prisms.retain(|p| !pair.contains(p));
        edit.tiles.extend(pair.map(|p| (p, b'_')));
        return edit;
    }
    edit.features.spray = board.features.spray.clone();
    let mut reserved = BTreeSet::new();
    if let Some(spray) = &edit.features.spray {
        reserved.extend(spray.groups.iter().flatten().copied());
    }
    for old in Stamp::existing(&board.features) {
        let tiles = old.tiles([w, h]);
        if tool == Tool::Erase && tiles.iter().any(|(p, _)| pair.contains(p)) {
            edit.tiles.extend(tiles.into_iter().map(|(p, _)| (p, b'_')));
        } else {
            old.record(&mut edit.features);
            match old {
                Stamp::Groove(g) if matches!(tool, Tool::Prism | Tool::Spray) => {
                    reserved.insert(g.at);
                }
                Stamp::Line(_) if tool == Tool::Prism => {}
                _ => reserved.extend(tiles.into_iter().map(|(p, _)| p)),
            }
        }
    }
    if tool == Tool::Erase {
        edit.tiles.extend(pair.map(|p| (p, b'_')));
        // An imported drawing may share a support with another stamp.
        edit.tiles.retain(|p, _| !reserved.contains(p));
        return edit;
    }

    let center = [w / 2, h / 2];
    // Apply placement limits only to new strokes. Imported drawings may
    // already have more water or retired posts converted into prisms.
    if tool == Tool::Prism
        && (board.features.prisms.len() >= 6 || pair.iter().any(|p| p[0] + p[1] < 3))
    {
        edit.errors.extend(pair);
    }
    if matches!(tool, Tool::Breeze | Tool::Prism | Tool::Spray)
        && (at == center || pair.contains(&[0, 0]))
    {
        edit.errors.extend(pair);
    }
    let tile_at = |[x, y]: Point| board.layout[y as usize].as_bytes().get(x as usize).copied();
    if tool == Tool::Pool {
        let water = board
            .layout
            .iter()
            .flat_map(|s| s.bytes())
            .filter(|&c| c == b'~')
            .count();
        let extra = pair.iter().filter(|&&p| tile_at(p) != Some(b'~')).count();
        if (water + extra) * 8 > (w * h) as usize {
            edit.errors.extend(pair);
        }
    }
    if tool == Tool::Spray {
        let n = usize::from(turn);
        let capacity = if w * h >= 143 { 4 } else { 2 };
        let spray = edit
            .features
            .spray
            .get_or_insert_with(|| Spray::new(Vec::new()));
        if n >= 3 || n > spray.groups.len() || pair.iter().any(|&p| tile_at(p) != Some(b'_')) {
            edit.errors.extend(pair);
        } else if n == spray.groups.len() {
            spray.groups.push(pair.to_vec());
        } else if spray.groups[n].len() >= capacity {
            edit.errors.extend(&spray.groups[n]);
            edit.errors.extend(pair);
        } else {
            spray.groups[n].extend(pair);
        }
    }
    if tool == Tool::Breeze
        && let Some(old) = board.features.breeze
    {
        // A second pair must not silently move the existing wind markers.
        edit.errors.extend(old.anchors);
        edit.errors.extend(pair);
    }
    let turn = usize::from(turn);
    for (a, b, angle) in [(at, other, turn), (other, at, turn + 2)] {
        let new = stamp(tool, a, b, angle);
        for (p, tile) in new.tiles([w, h]) {
            if !inside(p) {
                edit.errors.extend(pair);
                continue;
            }
            let mouth = matches!(new, Stamp::Groove(g) if p != g.at);
            let face = (mouth || matches!(new, Stamp::Line(_))) && board.features.prism(p);
            let shared = face || mouth && sprayed(p);
            let tile = if face { b'#' } else { tile };
            if edit.tiles.insert(p, tile).is_some()
                || reserved.contains(&p) && !shared
                || p == center && !matches!(tile, b'E' | b'_')
            {
                edit.errors.insert(p);
            }
        }
        new.record(&mut edit.features);
        // Wind markers already include both halves of the board.
        if tool == Tool::Breeze || at == other && matches!(new, Stamp::Cell(..)) {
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
/// also use the next clockwise side. Both wind markers point downwind.
/// For spray, turn selects a zero-based group. Draw the first pair of a group
/// before starting the next one. Only clear floor can be sprayed. The editor
/// disallows testing or saving until there are two or three groups.
/// Grooves may end at a spray cell or a prism. Other stamps may replace loose
/// tiles. The editor checks starts and reachability separately as the user draws.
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
    if edit.features.validate_grooves(w, h, &cells).is_err()
        || edit.features.validate_lines(w, h, &cells).is_err()
    {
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
            let counts = [2, 2, 2, 2, 6, 4, 2, 2, 2];
            for (index, tool) in TOOLS.into_iter().enumerate() {
                assert_eq!(index, tool as usize);
                let turns = if tool == Tool::Spray { 1 } else { 4 };
                for turn in 0..turns {
                    let mut b = base.clone();
                    let preview = footprint(&b, tool, at, turn);
                    assert_eq!(preview.len(), counts[index]);
                    paint(&mut b, tool, at, turn).unwrap();
                    let applied = rules.apply_blueprint("custom_test", &b);
                    if tool == Tool::Spray {
                        assert!(applied.is_err());
                    } else {
                        applied.unwrap();
                    }
                    let dir = DIRS[turn as usize];
                    let f = &b.features;
                    let other = [w - 1 - at[0], h - 1 - at[1]];
                    match tool {
                        Tool::Breeze => assert_eq!(f.breeze, Some(Breeze::new([at, other], dir))),
                        Tool::Prism => assert_eq!(f.prisms, [at, other]),
                        Tool::Line => assert!(f.line(at, dir)),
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
    fn a_short_kite_line_can_shield_a_prism_in_either_drawing_order() {
        let post = [4, 3];
        let approach = [3, 3];
        for first in [true, false] {
            let mut b = empty([13, 11]);
            if first {
                paint(&mut b, Tool::Line, approach, 1).unwrap();
            }
            paint(&mut b, Tool::Prism, post, 0).unwrap();
            if !first {
                paint(&mut b, Tool::Line, approach, 1).unwrap();
            }
            assert_eq!(b.layout[3].as_bytes()[4], b'#');
            assert!(b.features.line(approach, Dir::Right) && b.features.prism(post));
            assert!(!b.features.line([5, 3], Dir::Left));
            Rules::default().apply_blueprint("custom_test", &b).unwrap();
            refused(&mut b, Tool::Prism, approach, 0);
            let mut clear = b.clone();
            paint(&mut clear, Tool::Erase, approach, 0).unwrap();
            assert!(clear.features.lines.is_empty() && clear.features.prism(post));
            paint(&mut b, Tool::Erase, post, 0).unwrap();
            assert!(b.features.prisms.is_empty() && b.features.line(approach, Dir::Right));
        }
    }

    #[test]
    fn spray_groups_are_ordered_and_remove_only_the_selected_pair() {
        for [w, h] in SIZES {
            let base = empty([w, h]);
            let mut b = base.clone();
            let mut r = Rules::default();
            let a = [2, 2];
            let z = [w - 3, h - 3];
            refused(&mut b, Tool::Spray, a, 1);
            refused(&mut b, Tool::Spray, [0, 0], 0);
            refused(&mut b, Tool::Spray, [w / 2, h / 2], 0);
            paint(&mut b, Tool::Spray, a, 0).unwrap();
            assert!(r.apply_blueprint("custom_test", &b).is_err());
            refused(&mut b, Tool::Spray, z, 1);
            refused(&mut b, Tool::Crate, z, 0);
            refused(&mut b, Tool::Prism, a, 0);
            refused(&mut b, Tool::Breeze, a, 0);
            if w * h >= 143 {
                paint(&mut b, Tool::Spray, [3, 2], 0).unwrap();
                refused(&mut b, Tool::Spray, [4, 2], 0);
            } else {
                refused(&mut b, Tool::Spray, [3, 2], 0);
            }
            paint(&mut b, Tool::Spray, [4, 2], 1).unwrap();
            r.apply_blueprint("custom_test", &b).unwrap();
            paint(&mut b, Tool::Spray, [5, 2], 2).unwrap();
            r.apply_blueprint("custom_test", &b).unwrap();
            let s = b.features.spray.as_ref().unwrap();
            assert_eq!(s.groups.len(), 3);
            assert!(s.covers(a, s.dry));
            assert!(s.covers([4, 2], s.dry * 2 + s.wet));
            assert!(s.covers([5, 2], s.dry * 3 + s.wet * 2));
            refused(&mut b, Tool::Spray, [6, 2], 3);
            assert_eq!(footprint(&b, Tool::Erase, z, 0), [a, z]);
            paint(&mut b, Tool::Erase, z, 0).unwrap();
            if w * h >= 143 {
                assert_eq!(
                    b.features.spray.as_ref().unwrap().groups[0],
                    [[3, 2], [w - 4, h - 3]]
                );
                paint(&mut b, Tool::Erase, [3, 2], 0).unwrap();
            }
            r.apply_blueprint("custom_test", &b).unwrap();
            assert_eq!(b.features.spray.as_ref().unwrap().groups[0][0], [4, 2]);
            paint(&mut b, Tool::Erase, [4, 2], 0).unwrap();
            assert!(r.apply_blueprint("custom_test", &b).is_err());
            paint(&mut b, Tool::Erase, [5, 2], 0).unwrap();
            assert_eq!(b, base);
        }
    }

    #[test]
    fn sprays_do_not_displace_solid_tiles_or_other_features() {
        for brush in [
            Tool::Crate,
            Tool::Pool,
            Tool::Pillar,
            Tool::Prism,
            Tool::Breeze,
            Tool::Groove,
        ] {
            let mut b = empty([13, 11]);
            paint(&mut b, brush, [3, 2], 1).unwrap();
            refused(&mut b, Tool::Spray, [3, 2], 0);
        }
    }

    #[test]
    fn groove_mouths_accept_targets_in_either_drawing_order() {
        let mut targets = empty([13, 11]);
        let track = [3, 3];
        let prism = [3, 2];
        let spray = [4, 3];
        paint(&mut targets, Tool::Prism, prism, 0).unwrap();
        paint(&mut targets, Tool::Spray, spray, 0).unwrap();
        paint(&mut targets, Tool::Spray, [5, 2], 1).unwrap();
        let mut combined = targets.clone();
        paint(&mut combined, Tool::Groove, track, 0).unwrap();
        Rules::default()
            .apply_blueprint("custom_test", &combined)
            .unwrap();
        let mut reversed = empty([13, 11]);
        paint(&mut reversed, Tool::Groove, track, 0).unwrap();
        paint(&mut reversed, Tool::Prism, prism, 0).unwrap();
        paint(&mut reversed, Tool::Spray, spray, 0).unwrap();
        paint(&mut reversed, Tool::Spray, [5, 2], 1).unwrap();
        assert_eq!(reversed, combined);
        paint(&mut combined, Tool::Erase, track, 0).unwrap();
        assert_eq!(combined, targets);
        paint(&mut reversed, Tool::Erase, spray, 0).unwrap();
        paint(&mut reversed, Tool::Erase, prism, 0).unwrap();
        assert_eq!(reversed.features.grooves.len(), 2);
        assert_eq!(reversed.features.spray.as_ref().unwrap().groups.len(), 1);
        assert!(reversed.features.prisms.is_empty());
    }

    #[test]
    fn new_water_and_prism_limits_only_apply_to_their_own_brush() {
        let mut b = empty([11, 9]);
        for x in 2..8 {
            paint(&mut b, Tool::Pool, [x, 1], 0).unwrap();
        }
        refused(&mut b, Tool::Pool, [8, 1], 0);
        for x in 2..5 {
            paint(&mut b, Tool::Prism, [x, 3], 0).unwrap();
        }
        refused(&mut b, Tool::Prism, [5, 3], 0);
        paint(&mut b, Tool::Crate, [5, 3], 0).unwrap();
        paint(&mut b, Tool::Erase, [2, 1], 0).unwrap();
        paint(&mut b, Tool::Pool, [8, 1], 0).unwrap();
    }

    #[test]
    fn special_tiles_keep_their_pairs_and_only_one_wind() {
        let mut b = empty([11, 9]);
        for (tool, p) in [(Tool::Breeze, [6, 2]), (Tool::Prism, [8, 2])] {
            for reserved in [[0, 0], [10, 8], [5, 4]] {
                assert!(refused(&mut b, tool, reserved, 1).contains(&reserved));
            }
            paint(&mut b, tool, p, 1).unwrap();
            refused(&mut b, tool, p, 3);
            refused(&mut b, Tool::Crate, p, 0);
        }
        assert_eq!(b.layout[2], "________#__");
        assert_eq!(b.layout[6], "__#________");
        let wind = b.features.breeze.unwrap();
        let conflicts = refused(&mut b, Tool::Breeze, [5, 3], 0);
        assert!(wind.anchors.iter().all(|p| conflicts.contains(p)));
        paint(&mut b, Tool::Erase, [4, 6], 0).unwrap();
        assert_eq!(b.features.breeze, None);
        assert_eq!(b.features.prisms.len(), 2);
        paint(&mut b, Tool::Breeze, [5, 3], 0).unwrap();
        assert_eq!(b.features.breeze.unwrap().anchors, [[5, 3], [5, 5]]);
    }

    #[test]
    fn center_crate_is_unique_and_start_errors_are_repairable() {
        let mut b = empty([11, 9]);
        let mid = [5, 4];
        paint(&mut b, Tool::Crate, mid, 0).unwrap();
        assert_eq!(b.layout[4], "_____E_____");
        for tool in [Tool::Pillar, Tool::Pool, Tool::Prism, Tool::Groove] {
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
        refused(&mut b, Tool::Line, [0, 0], 3);
        assert!(refused(&mut b, Tool::Prism, [0, 1], 0).contains(&[0, 1]));
        refused(&mut b, Tool::Prism, [1, 1], 0);
        paint(&mut b, Tool::Pool, [2, 1], 0).unwrap();
        paint(&mut b, Tool::Groove, [2, 2], 0).unwrap();
        assert_eq!(b.layout, empty([11, 9]).layout);
        assert_eq!(refused(&mut b, Tool::Pillar, [2, 1], 0), [[2, 1], [8, 7]]);
        refused(&mut b, Tool::Line, [8, 7], 0);
        paint(&mut b, Tool::Prism, [3, 5], 0).unwrap();
        refused(&mut b, Tool::Crate, [3, 5], 0);
        paint(&mut b, Tool::Erase, [3, 5], 0).unwrap();
        assert_eq!(b.features.grooves.len(), 2);
        assert!(b.features.prisms.is_empty());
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
