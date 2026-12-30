//! A single drawing survives playtesting and leaving the workshop.
//! Menu input and match setup belong to the host. All controls, including
//! pointer presses, go through the same editing operations.
use bomber_core::{
    Dir, Point, Rules,
    access::{self, Issue},
    mosaic::{Blueprint, SIZES},
    paint::{self, TOOLS, Tool},
    workshop,
};
use geometry::{ACTIONS, Grid, ROWS};
use std::collections::VecDeque;

mod badges;
mod geometry;
mod ui;
pub use ui::mount;
#[cfg(test)]
mod tests;

/// Workshop tool art in palette order. Unknown indices use the eraser.
pub(crate) fn tool_badge(index: usize) -> bevy::prelude::Image {
    badges::image(TOOLS.get(index).copied().unwrap_or(Tool::Erase) as usize)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Move(Dir),
    Paint,
    Erase,
    Turn,
    Prev,
    Next,
    Undo,
    Redo,
    Size,
    Save,
    Load,
    Test,
    Back,
}

#[derive(Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum Reply {
    None,
    Moved,
    Changed,
    Error,
    Saved,
    Loaded,
    Test(Rules),
    Back,
}

#[derive(Clone, Debug)]
enum Notice {
    Saved(String),
    Loaded(String),
    Migrated,
    Missing,
    Io,
    Conflict(Vec<Point>),
}
#[derive(Clone, Debug)]
struct Picker {
    ids: Vec<String>,
    selected: usize,
}
impl Picker {
    fn start(&self) -> usize {
        self.selected / ROWS * ROWS
    }
}

fn blank([w, h]: Point) -> Blueprint {
    Blueprint {
        layout: vec!["_".repeat(w as usize); h as usize],
        features: Default::default(),
    }
}

#[derive(Clone, Debug)]
pub struct Editor {
    board: Blueprint,
    at: Point,
    brush: usize,
    turn: u8,
    spray_group: u8,
    undo: VecDeque<Blueprint>,
    redo: Vec<Blueprint>,
    problems: Vec<Issue>,
    invalid: bool,
    notice: Option<Notice>,
    picker: Option<Picker>,
    revision: u64,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            board: blank(SIZES[1]),
            at: [2, 2],
            brush: Tool::Crate as usize,
            turn: 0,
            spray_group: 0,
            undo: VecDeque::new(),
            redo: Vec::new(),
            problems: Vec::new(),
            invalid: false,
            notice: None,
            picker: None,
            revision: 0,
        }
    }
}

impl Editor {
    fn group_count(&self) -> u8 {
        self.board
            .features
            .spray
            .as_ref()
            .map_or(0, |s| s.groups.len() as u8)
    }
    fn group_choices(&self) -> u8 {
        (self.group_count() + 1).min(3)
    }
    fn brush_setting(&self, tool: Tool) -> u8 {
        if tool == Tool::Spray {
            self.spray_group
        } else {
            self.turn
        }
    }
    fn playtest(&self, base: &Rules) -> Result<Rules, String> {
        workshop::check_pair(&self.board)?;
        let mut r = base.clone();
        r.apply_blueprint("custom_preview", &self.board)?;
        Ok(r)
    }
    fn check(&mut self, base: &Rules) {
        self.spray_group = self.spray_group.min(self.group_choices() - 1);
        self.problems = access::issues(&self.board.layout, &self.board.features);
        self.invalid = !self.problems.is_empty() || self.playtest(base).is_err();
        let [w, h] = self.board.size();
        self.at = [self.at[0].clamp(0, w - 1), self.at[1].clamp(0, h - 1)];
    }
    fn replace(&mut self, board: Blueprint, base: &Rules) -> Reply {
        if self.board == board {
            return Reply::None;
        }
        if self.undo.len() == 96 {
            self.undo.pop_front();
        }
        self.undo
            .push_back(std::mem::replace(&mut self.board, board));
        self.redo.clear();
        self.check(base);
        Reply::Changed
    }
    fn stamp(&mut self, tool: Tool, base: &Rules) -> Reply {
        let mut next = self.board.clone();
        match paint::paint(&mut next, tool, self.at, self.brush_setting(tool)) {
            Ok(()) => self.replace(next, base),
            Err(mut cells) => {
                if !cells.contains(&self.at) {
                    cells.push(self.at);
                }
                self.notice = Some(Notice::Conflict(cells));
                Reply::Error
            }
        }
    }
    fn files(&mut self, cmd: Command, base: &Rules) -> Reply {
        use Command::*;
        let Some(picker) = &mut self.picker else {
            return Reply::None;
        };
        let len = picker.ids.len();
        match cmd {
            Back => self.picker = None,
            Prev | Move(Dir::Up) => picker.selected = (picker.selected + len - 1) % len,
            Next | Move(Dir::Down) => picker.selected = (picker.selected + 1) % len,
            Move(Dir::Left | Dir::Right) => {
                let pages = len.div_ceil(ROWS);
                let step = if cmd == Move(Dir::Left) { pages - 1 } else { 1 };
                let page = (picker.selected / ROWS + step) % pages;
                picker.selected = (page * ROWS + picker.selected % ROWS).min(len - 1);
            }
            Load | Paint | Test => {
                let id = picker.ids[picker.selected].clone();
                self.picker = None;
                return match workshop::load_with_notice(&id) {
                    Ok((board, migrated)) => {
                        self.replace(board, base);
                        self.notice = Some(if migrated {
                            Notice::Migrated
                        } else {
                            Notice::Loaded(id)
                        });
                        Reply::Loaded
                    }
                    Err(_) => {
                        self.notice = Some(Notice::Io);
                        Reply::Error
                    }
                };
            }
            _ => return Reply::None,
        }
        Reply::Moved
    }
    pub fn input(&mut self, cmd: Command, base: &Rules) -> Reply {
        use Command::*;
        self.revision = self.revision.wrapping_add(1);
        self.notice = None;
        if self.picker.is_some() {
            return self.files(cmd, base);
        }
        match cmd {
            Back => return Reply::Back,
            Move(dir) => {
                let [w, h] = self.board.size();
                let [x, y] = dir.offset(self.at, 1);
                self.at = [x.rem_euclid(w), y.rem_euclid(h)];
            }
            Paint => return self.stamp(TOOLS[self.brush], base),
            Erase => return self.stamp(Tool::Erase, base),
            Turn if TOOLS[self.brush] == Tool::Spray => {
                self.spray_group = (self.spray_group + 1) % self.group_choices();
            }
            Turn => self.turn = (self.turn + 1) % 4,
            Prev => self.brush = (self.brush + TOOLS.len() - 1) % TOOLS.len(),
            Next => self.brush = (self.brush + 1) % TOOLS.len(),
            Size => {
                let index = SIZES
                    .iter()
                    .position(|&size| size == self.board.size())
                    .unwrap_or(0);
                return self.replace(blank(SIZES[(index + 1) % SIZES.len()]), base);
            }
            Undo => {
                let Some(board) = self.undo.pop_back() else {
                    return Reply::None;
                };
                self.redo.push(std::mem::replace(&mut self.board, board));
                self.check(base);
                return Reply::Changed;
            }
            Redo => {
                let Some(board) = self.redo.pop() else {
                    return Reply::None;
                };
                self.undo
                    .push_back(std::mem::replace(&mut self.board, board));
                self.check(base);
                return Reply::Changed;
            }
            Load => {
                let mut ids = workshop::editable();
                if ids.is_empty() {
                    self.notice = Some(Notice::Missing);
                    return Reply::Error;
                }
                ids.reverse();
                self.picker = Some(Picker { ids, selected: 0 });
            }
            Save | Test => {
                let Ok(r) = self.playtest(base) else {
                    self.check(base);
                    return Reply::Error;
                };
                if cmd == Test {
                    return Reply::Test(r);
                }
                return match workshop::save(&self.board) {
                    Ok(id) => {
                        self.notice = Some(Notice::Saved(id));
                        Reply::Saved
                    }
                    Err(_) => {
                        self.notice = Some(Notice::Io);
                        Reply::Error
                    }
                };
            }
        }
        Reply::Moved
    }

    pub fn pointer(
        &mut self,
        pos: [f32; 2],
        viewport: [f32; 2],
        erase: bool,
        base: &Rules,
    ) -> Reply {
        let Some((k, [x, y])) = geometry::fit(viewport) else {
            return Reply::None;
        };
        let p = [(pos[0] - x) / k, (pos[1] - y) / k];
        if let Some(list) = &mut self.picker {
            if list.ids.len() > ROWS && !erase {
                for (i, d) in [Dir::Left, Dir::Right].into_iter().enumerate() {
                    if geometry::page(i).inside(p) {
                        return self.input(Command::Move(d), base);
                    }
                }
            }
            for i in 0..ROWS {
                let idx = list.start() + i;
                if geometry::row(i).inside(p) && idx < list.ids.len() && !erase {
                    list.selected = idx;
                    return self.input(Command::Load, base);
                }
            }
            for (i, cmd) in [
                Command::Move(Dir::Up),
                Command::Move(Dir::Down),
                Command::Load,
                Command::Back,
            ]
            .into_iter()
            .enumerate()
            {
                if geometry::picker(i).inside(p) && !erase {
                    return self.input(cmd, base);
                }
            }
            return Reply::None;
        }
        if let Some(at) = Grid::new(self.board.size()).at(p) {
            self.at = at;
            return self.input(
                if erase {
                    Command::Erase
                } else {
                    Command::Paint
                },
                base,
            );
        }
        if erase {
            return Reply::None;
        }
        for i in 0..TOOLS.len() {
            if geometry::tool(i).inside(p) {
                self.brush = i;
                self.notice = None;
                self.revision = self.revision.wrapping_add(1);
                return Reply::Moved;
            }
        }
        for i in 0..self.group_choices() {
            if geometry::group(i).inside(p) {
                self.brush = Tool::Spray as usize;
                self.spray_group = i;
                self.notice = None;
                self.revision = self.revision.wrapping_add(1);
                return Reply::Moved;
            }
        }
        for (i, &cmd) in ACTIONS.iter().enumerate() {
            if geometry::button(i).inside(p) {
                return self.input(cmd, base);
            }
        }
        Reply::None
    }
}
