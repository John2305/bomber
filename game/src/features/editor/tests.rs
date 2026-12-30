use super::*;
use bomber_core::{Tile, World, access::Problem};
use geometry::{Area, SIZE, button, tool};

fn click(e: &mut Editor, a: Area, r: &Rules) -> Reply {
    e.pointer(a.center(), SIZE, false, r)
}

#[test]
fn pointer_and_keys_edit_the_same_cells_at_every_aspect() {
    let r = Rules::default();
    for viewport in [
        [1366., 768.],
        [1920., 1080.],
        [1280., 1024.],
        [3840., 2160.],
        [3440., 1440.],
    ] {
        for size in SIZES {
            let mut e = Editor::default();
            e.board = blank(size);
            let [w, h] = size;
            let (k, [x, y]) = geometry::fit(viewport).unwrap();
            let project = |a: Area| [x + a.center()[0] * k, y + a.center()[1] * k];
            let grid = Grid::new(size);
            for y in 0..h {
                for x in 0..w {
                    let at = [x, y];
                    assert_eq!(grid.at(grid.cell(at).center()), Some(at));
                }
            }
            assert_eq!(
                e.pointer(project(tool(1)), viewport, false, &r),
                Reply::Moved
            );
            assert_eq!(
                e.pointer(project(grid.cell([2, 2])), viewport, false, &r),
                Reply::Changed
            );
            assert_eq!(e.board.layout[2].as_bytes()[2], b'#');
            assert_eq!(
                e.board.layout[h as usize - 3].as_bytes()[w as usize - 3],
                b'#'
            );
            assert_eq!(e.input(Command::Undo, &r), Reply::Changed);
            assert_eq!(e.board, blank(size));
            assert_eq!(
                e.pointer(project(button(2)), viewport, false, &r),
                Reply::Changed
            );
            assert_eq!(
                e.pointer(project(grid.cell([w - 3, h - 3])), viewport, true, &r),
                Reply::Changed
            );
            assert_eq!(e.board, blank(size));
            assert_eq!(e.pointer([-1., 0.], viewport, false, &r), Reply::None);
            assert_eq!(e.pointer([0., 1.], [0., 0.], false, &r), Reply::None);
        }
    }
}

#[test]
fn a_bad_opening_is_highlighted_and_never_sent_to_the_match() {
    let r = Rules::default();
    let mut e = Editor::default();
    let g = Grid::new(e.board.size());
    click(&mut e, g.cell([1, 0]), &r);
    assert!(e.invalid);
    assert_eq!(e.problems[0].kind, Problem::Start);
    assert_eq!(e.input(Command::Test, &r), Reply::Error);
    assert_eq!(e.input(Command::Save, &r), Reply::Error);
    e.input(Command::Undo, &r);
    for cell in [[1, 1], [2, 0], [0, 2]] {
        click(&mut e, g.cell(cell), &r);
    }
    assert_eq!(e.problems[0].kind, Problem::Escape);
    e.input(Command::Undo, &r);
    assert!(!e.invalid);
    assert_eq!(e.input(Command::Redo, &r), Reply::Changed);
    assert!(e.invalid);
    assert_eq!(e.input(Command::Erase, &r), Reply::Changed);
    assert_eq!(e.input(Command::Redo, &r), Reply::None);
    assert!(!e.invalid);
}

#[test]
fn test_and_resize_preserve_the_original_drawing() {
    let mut r = Rules::default();
    r.shrink = true;
    let mut e = Editor::default();
    let g = Grid::new(e.board.size());
    for (stamp, p) in [
        (Tool::Crate, [6, 5]),
        (Tool::Pool, [3, 2]),
        (Tool::Screen, [5, 3]),
        (Tool::Curtain, [4, 5]),
        (Tool::Groove, [9, 2]),
    ] {
        click(&mut e, tool(stamp as usize), &r);
        assert_eq!(click(&mut e, g.cell(p), &r), Reply::Changed);
    }
    let before = e.board.clone();
    assert_eq!(click(&mut e, button(3), &r), Reply::Changed);
    assert_eq!(e.board, blank(SIZES[2]));
    e.input(Command::Undo, &r);
    assert_eq!(before, e.board);
    let Reply::Test(test) = click(&mut e, button(6), &r) else {
        panic!("playable")
    };
    assert!(test.shrink);
    assert_eq!(test.blueprint(), Some(before.clone()));
    let mut game = World::new(test, 77, 0);
    for _ in 0..180 {
        game.step(&[Default::default(); 2]);
    }
    assert_eq!(game.tile([6, 5]), Tile::Egg);
    assert_eq!(e.board, before);
    assert_eq!(r.map_id(), "jungle");
}

#[test]
fn islands_and_rejected_stamps_remain_editable() {
    let r = Rules::default();
    let mut e = Editor::default();
    let g = Grid::new(e.board.size());
    click(&mut e, tool(Tool::Pool as usize), &r);
    for point in [[5, 5], [6, 4]] {
        click(&mut e, g.cell(point), &r);
    }
    assert_eq!(
        e.problems,
        [Issue {
            kind: Problem::Unreachable,
            at: [6, 5]
        }]
    );
    e.input(Command::Erase, &r);
    assert!(!e.invalid);
    e.input(Command::Next, &r);
    let before = e.board.clone();
    assert_eq!(click(&mut e, g.cell([0, 1]), &r), Reply::Error);
    assert_eq!(e.board, before);
    assert!(matches!(e.notice, Some(Notice::Conflict(_))));
    e.input(Command::Move(Dir::Left), &r);
    assert_eq!(e.at, [12, 1]);
    assert!(e.notice.is_none());
}

#[test]
fn file_panel_keeps_edits_safe_and_reaches_the_last_page() {
    let mut e = Editor::default();
    let r = Rules::default();
    e.picker = Some(Picker {
        ids: (0..ROWS + 2).map(|i| format!("custom_test_{i}")).collect(),
        selected: 0,
    });
    assert_eq!(e.input(Command::Move(Dir::Up), &r), Reply::Moved);
    assert_eq!(e.picker.as_ref().unwrap().selected, ROWS + 1);
    assert_eq!(click(&mut e, geometry::page(0), &r), Reply::Moved);
    assert_eq!(e.picker.as_ref().unwrap().selected, 1);
    assert_eq!(click(&mut e, geometry::picker(0), &r), Reply::Moved);
    assert_eq!(e.picker.as_ref().unwrap().selected, 0);
    assert_eq!(e.input(Command::Erase, &r), Reply::None);
    assert_eq!(e.input(Command::Back, &r), Reply::Moved);
    assert!(e.picker.is_none());
    assert_eq!(e.input(Command::Back, &r), Reply::Back);
}

#[test]
fn bindings_cycle_all_brush_orientations() {
    let mut e = Editor::default();
    let r = Rules::default();
    for i in 0..TOOLS.len() {
        click(&mut e, tool(i), &r);
        assert_eq!(e.brush, i);
        e.input(Command::Prev, &r);
        e.input(Command::Next, &r);
        assert_eq!(e.brush, i);
        for n in 1..=4 {
            e.input(Command::Turn, &r);
            assert_eq!(e.turn, n % 4);
        }
    }
}

#[test]
fn repeated_shortcuts_cannot_bypass_drawing_checks_or_change_only_one_side() {
    let r = Rules::default();
    let mut n = 924_u64;
    let mut pick = |limit: usize| {
        n = n.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((n >> 32) as usize) % limit
    };
    let mut e = Editor::default();
    for _ in 0..4096 {
        let [w, h] = e.board.size();
        e.at = [pick(w as usize) as i32, pick(h as usize) as i32];
        e.brush = pick(TOOLS.len());
        e.turn = pick(4) as u8;
        let cmd = match pick(64) {
            0 => Command::Size,
            1..=5 => Command::Undo,
            6..=9 => Command::Redo,
            10..=19 => Command::Erase,
            _ => Command::Paint,
        };
        let before = e.board.clone();
        let reply = e.input(cmd, &r);
        if reply != Reply::Changed {
            assert_eq!(before, e.board);
        }
        let layout = e.board.layout.concat();
        assert!(layout.bytes().eq(layout.bytes().rev()));
        assert!(e.undo.len() + e.redo.len() <= 96);
        let invalid = e.invalid;
        let test = e.input(Command::Test, &r);
        assert_eq!(test == Reply::Error, invalid);
        if let Reply::Test(r) = test {
            assert_eq!(r.blueprint().as_ref(), Some(&e.board));
        }
    }
}
