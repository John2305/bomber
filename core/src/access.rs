//! Structural checks shared by generated boards and the map editor.
use crate::{DIRS, Dir, Features, Point, Rules, Tile};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The corner or one of its two exits is not reserved floor.
    Start,
    /// A charge at the corner leaves no immediate route around a bend.
    Escape,
    /// No way to open this cell from the first corner was found.
    Unreachable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Issue {
    pub at: Point,
    pub kind: Problem,
}

fn symbol(layout: &[String], [x, y]: Point) -> Option<u8> {
    layout.get(y as usize)?.as_bytes().get(x as usize).copied()
}

/// Even though quick fire is harmless, require room to practice getting off
/// both arms of the cross before it lights. The shortest route to the first
/// bend is always a straight run followed by one perpendicular step.
fn can_turn(layout: &[String], start: Point, [a, b]: [Dir; 2]) -> bool {
    static STEPS: LazyLock<i32> = LazyLock::new(|| {
        let rules = Rules::default();
        rules.quick_fuse as i32 * rules.speed / rules.unit
    });
    [(a, b), (b, a)].into_iter().any(|(run, turn)| {
        for n in 1..*STEPS {
            let p = run.offset(start, n);
            if symbol(layout, p) != Some(b'_') {
                break;
            }
            if symbol(layout, turn.offset(p, 1)) == Some(b'_') {
                return true;
            }
        }
        false
    })
}

/// Check a rectangular, half-turn symmetric layout with validated features.
/// Treat every random box site as occupied. The proof needs no kicks, throws,
/// upgrades, favorable drops, or help from the other player.
pub fn issues(layout: &[String], features: &Features) -> Vec<Issue> {
    let width = layout.first().map_or(0, String::len);
    if width < 2 || layout.len() < 2 || layout.iter().any(|row| row.len() != width) {
        return vec![Issue {
            at: [0, 0],
            kind: Problem::Start,
        }];
    }
    let far = [width as i32 - 1, layout.len() as i32 - 1];
    let mut out = Vec::new();
    for (start, dirs) in [
        ([0, 0], [Dir::Right, Dir::Down]),
        (far, [Dir::Left, Dir::Up]),
    ] {
        let [a, b] = dirs;
        let before = out.len();
        for at in [start, a.offset(start, 1), b.offset(start, 1)] {
            if symbol(layout, at) != Some(b'_') {
                out.push(Issue {
                    at,
                    kind: Problem::Start,
                });
            }
        }
        if out.len() == before && !can_turn(layout, start, dirs) {
            out.push(Issue {
                at: start,
                kind: Problem::Escape,
            });
        }
    }
    if out.iter().any(|i| i.kind == Problem::Start) {
        return out;
    }

    // Grow a connected patch of open floor. From any reached cell a charge
    // can break an adjacent box unless a curtain cuts that specific edge.
    // Never mark a blocked approach as visited: another side may work.
    // Screens in either pose span reserved floor only. Walking ignores them,
    // curtains, grooves and kite lines. A single origin is essential: flooding
    // from both corners together would accept two disconnected halves.
    let mut reached = vec![false; width * layout.len()];
    let mut open = vec![[0, 0]];
    reached[0] = true;
    while let Some(p) = open.pop() {
        for d in DIRS {
            let q = d.offset(p, 1);
            let Some(c) = symbol(layout, q) else {
                continue;
            };
            let i = q[1] as usize * width + q[0] as usize;
            if reached[i]
                || Tile::fixed(c).is_some()
                || c != b'_' && features.curtain(p, d)
                || c == b'+' && !features.opens(q, d)
            {
                continue;
            }
            reached[i] = true;
            open.push(q);
        }
    }
    for (i, c) in layout.iter().flat_map(|row| row.bytes()).enumerate() {
        if !reached[i] && Tile::fixed(c).is_none() {
            out.push(Issue {
                at: [(i % width) as i32, (i / width) as i32],
                kind: Problem::Unreachable,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Edge, Screen, World};

    fn board(rows: [&str; 5]) -> Vec<String> {
        rows.into_iter().map(String::from).collect()
    }

    fn problem(kind: Problem, at: Point) -> Issue {
        Issue { at, kind }
    }

    #[test]
    fn mark_the_blocked_exits_before_searching() {
        let rows = board(["_+_____", "_______", "_______", "_______", "_____+_"]);
        assert_eq!(
            issues(&rows, &Features::default()),
            [
                problem(Problem::Start, [1, 0]),
                problem(Problem::Start, [5, 4])
            ]
        );
    }

    #[test]
    fn a_random_box_or_a_late_turn_is_not_a_starting_refuge() {
        for rows in [
            board(["__.....", "_#.....", "...E...", ".....#_", ".....__"]),
            board(["_____..", "_###_..", "...E...", ".._###_", ".._____"]),
        ] {
            assert_eq!(
                issues(&rows, &Features::default()),
                [
                    problem(Problem::Escape, [0, 0]),
                    problem(Problem::Escape, [6, 4])
                ]
            );
        }
    }

    #[test]
    fn last_allowed_turn_works_in_both_directions_in_play() {
        let rows = board(["____...", "_##_...", "...E...", "..._##_", "...____"]);
        let text = format!(
            "theme='test'\n[[boards]]\nlayout={rows:?}\nboxes=0\negg_pairs=0\n\
             egg_zone=[0,0,0,0]\nper_half=[0,0,0]\n"
        );
        let mut r = Rules::default();
        r.apply_map("test", false, &text).unwrap();
        assert!(issues(&rows, &r.map.features).is_empty());
        let turn = (3 * r.unit / r.speed) as u32;
        let mut world = World::new(r, 1, 0);
        for t in 0..world.rules.quick_fuse {
            let dir = if t < turn { Dir::Right } else { Dir::Down };
            world.step(&[dir, dir.opposite()].map(|dir| Action {
                dir,
                bomb: t == 0,
                ..Default::default()
            }));
        }
        assert!(!world.flames.is_empty());
        for (seat, at) in [[3, 1], [3, 3]].into_iter().enumerate() {
            assert_eq!(world.at(world.players[seat].pos), at);
            assert!(!world.flames.iter().any(|f| f.at == at));
        }
    }

    #[test]
    fn find_an_island_even_when_both_players_can_meet() {
        let rows = board(["_______", "___#___", "__~_~__", "___#___", "_______"]);
        assert_eq!(
            issues(&rows, &Features::default()),
            [problem(Problem::Unreachable, [3, 2])]
        );
    }

    #[test]
    fn two_separate_playable_halves_are_not_enough() {
        let rows = board(["__~____", "__~____", "~~~_~~~", "____~__", "____~__"]);
        let found = issues(&rows, &Features::default());
        assert!(found.contains(&problem(Problem::Unreachable, [6, 4])));
    }

    #[test]
    fn curtains_guard_boxes_but_never_block_walking() {
        let pair = [2, 3].map(|x| Edge {
            at: [x, 2],
            dir: Dir::Right,
            len: 1,
        });
        let mut features = Features {
            curtains: pair.to_vec(),
            ..Default::default()
        };
        let boxed = board(["_______", "___#___", "__+E+__", "___#___", "_______"]);
        let floor = board(["_______", "___#___", "__+_+__", "___#___", "_______"]);
        let detour = board(["_______", "_______", "__+E+__", "_______", "_______"]);
        assert_eq!(
            issues(&boxed, &features),
            [problem(Problem::Unreachable, [3, 2])]
        );
        assert!(issues(&floor, &features).is_empty());
        assert!(issues(&detour, &features).is_empty());
        features.lines = std::mem::take(&mut features.curtains);
        assert!(issues(&boxed, &features).is_empty());
    }

    #[test]
    fn both_screen_stops_allow_walking_to_the_next_box() {
        let rows = board(["___....", "_#_....", "...E...", "...._#_", "....___"]);
        let mut features = Features {
            screens: vec![
                Screen {
                    pillar: [1, 1],
                    at: [2, 0],
                    dir: Dir::Left,
                    left: 0,
                },
                Screen {
                    pillar: [5, 3],
                    at: [4, 4],
                    dir: Dir::Right,
                    left: 0,
                },
            ],
            ..Default::default()
        };
        for _ in 0..2 {
            features
                .validate_screens(7, 5, rows.concat().as_bytes())
                .unwrap();
            assert!(issues(&rows, &features).is_empty());
            for screen in &mut features.screens {
                screen.dir = screen.other();
            }
        }
    }
}
