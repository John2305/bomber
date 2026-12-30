//! Pages with rows to choose from. What a row does is decided here, how it
//! looks in `interface`.
use crate::{
    session::{Cue, Phase, Session},
    settings::{LOUD, Quality},
};
use bevy::prelude::KeyCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Title,
    Editor,
    League,
    Setup,
    Maps,
    Options,
    Bindings,
    Help,
    Pause,
    Result,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Start,
    Editor,
    League,
    Options,
    Help,
    Quit,
    Control(usize),
    Role(usize),
    Wins,
    Minutes,
    Fuse,
    Shrink,
    Eggs,
    Mode,
    Map,
    Begin,
    Volume,
    Music,
    Effects,
    Fullscreen,
    Shake,
    Quality,
    Language,
    Bindings,
    Bind(usize),
    Defaults,
    Back,
    Resume,
    Leave,
    Again,
    Change,
    Home,
}
impl Row {
    /// Whether left and right change its value.
    pub fn adjustable(self) -> bool {
        use Row::*;
        matches!(
            self,
            Control(_)
                | Role(_)
                | Wins
                | Minutes
                | Fuse
                | Shrink
                | Eggs
                | Mode
                | Map
                | Volume
                | Music
                | Effects
                | Fullscreen
                | Shake
                | Quality
                | Language
        )
    }
}
fn cycle<T: PartialEq + Copy>(values: &[T], value: T, delta: isize) -> T {
    let n = values.iter().position(|v| v == &value).unwrap_or(0);
    values[(n as isize + delta).rem_euclid(values.len() as isize) as usize]
}
fn slide(v: u8, delta: isize) -> u8 {
    (v as isize + delta).clamp(0, LOUD as isize) as u8
}

impl Session {
    pub fn page(&self) -> Option<Page> {
        self.pages.last().map(|p| p.0)
    }
    /// Chosen row of the current page.
    pub fn row(&self) -> Option<Row> {
        let &(page, at) = self.pages.last()?;
        self.rows(page).get(at).copied()
    }
    pub fn rows(&self, page: Page) -> Vec<Row> {
        use Row::*;
        match page {
            Page::Title => vec![Start, Options, Help, Editor, League, Quit],
            Page::Editor => vec![Editor],
            Page::League => vec![League],
            Page::Setup => (0..self.input.len())
                .flat_map(|i| [Control(i), Role(i)])
                .chain([Wins, Minutes, Fuse, Shrink, Eggs, Mode, Map, Begin, Back])
                .filter(|row| {
                    self.world.rules.map.goal.is_none()
                        || !matches!(row, Minutes | Shrink | Eggs | Map)
                })
                .collect(),
            Page::Maps => vec![Map; self.map_cards().count() + 1],
            Page::Options => vec![
                Volume, Music, Effects, Fullscreen, Shake, Quality, Language, Bindings, Back,
            ],
            Page::Bindings => (0..10).map(Bind).chain([Defaults, Back]).collect(),
            // Each sheet uses Back as its only action, including on a pad.
            Page::Help => vec![Back; 2],
            Page::Pause => vec![Resume, Options, Help, Leave],
            Page::Result if self.playback => vec![Again, Home],
            Page::Result => vec![Again, Change, Home],
        }
    }
    pub fn open(&mut self, page: Page) {
        self.pages.push((page, 0))
    }
    /// Move the cursor of the current page to a row.
    pub fn point(&mut self, row: Row) {
        if let Some(page) = self.page()
            && let Some(at) = self.rows(page).iter().position(|r| *r == row)
        {
            self.pages.last_mut().unwrap().1 = at
        }
    }
    /// Close the current page.
    fn back(&mut self) {
        match self.page() {
            Some(Page::Title) => self.point(Row::Quit),
            Some(Page::Result) => self.home(Page::Title),
            Some(Page::Options) => {
                self.store_settings();
                self.pages.pop();
            }
            _ => {
                self.pages.pop();
            }
        }
        self.settle();
        self.cues.push(Cue::Back);
    }
    /// A pause lasts as long as its page is open.
    fn settle(&mut self) {
        self.paused = self.pages.iter().any(|p| p.0 == Page::Pause);
        self.keys.flush();
    }
    pub fn pause(&mut self) {
        if self.paused {
            self.pages.clear();
            self.cues.push(Cue::Back);
        } else {
            self.open(Page::Pause);
            self.cues.push(Cue::Confirm);
        }
        self.settle();
    }
    /// One key press while a page is open.
    pub(crate) fn page_key(&mut self, key: KeyCode) {
        use KeyCode::*;
        let Some(&(page, at)) = self.pages.last() else {
            return;
        };
        if page == Page::League {
            return self.league_key(key);
        }
        if page == Page::Editor {
            return self.editor_key(key);
        }
        let n = self.rows(page).len();
        if page == Page::Maps
            && matches!(key, ArrowUp | KeyW | ArrowDown | KeyS)
            && matches!(self.sizes(at), Some((_, Some(_))))
        {
            self.preview_wide = !self.preview_wide;
            self.cues.push(Cue::Change);
            return;
        }
        let mut step = |to: usize| {
            self.pages.last_mut().unwrap().1 = to;
            self.cues.push(Cue::Move);
        };
        match key {
            ArrowLeft | KeyA | ArrowRight | KeyD if page == Page::Bindings && at < 10 => {
                step((at + 5) % 10)
            }
            ArrowRight | KeyD if matches!(page, Page::Maps | Page::Help) => step((at + 1) % n),
            ArrowLeft | KeyA if matches!(page, Page::Maps | Page::Help) => step((at + n - 1) % n),
            ArrowDown | KeyS => step((at + 1) % n),
            ArrowUp | KeyW => step((at + n - 1) % n),
            Escape | Backspace => self.back(),
            KeyP if self.paused => self.pause(),
            KeyQ if page == Page::Pause => self.home(Page::Setup),
            ArrowLeft | KeyA => self.adjust(-1),
            ArrowRight | KeyD => self.adjust(1),
            Enter | NumpadEnter | Space => self.confirm(),
            _ => (),
        }
    }
    // A first ring due at tick zero takes both spawn corners before
    // either player can move. Keep recorded games and their rules intact.
    pub(crate) fn thorns_at_start(&self) -> bool {
        let r = &self.world.rules;
        r.shrink && r.minutes > 0 && r.rings.first().is_some_and(|sec| r.minutes * 60 <= *sec)
    }
    fn confirm(&mut self) {
        let Some(row) = self.row() else { return };
        if row == Row::Map {
            if let Some(&(Page::Maps, at)) = self.pages.last() {
                if let Err(e) = self.choose_index(at) {
                    bomber_protocol::report(&e);
                    self.error = Some("error");
                    return;
                }
                self.pages.pop();
                self.point(Row::Begin);
            } else {
                self.preview_wide = self.chosen_map().ends_with("_wide");
                self.pages.push((Page::Maps, self.map_index()));
            }
            self.cues.push(Cue::Confirm);
            if self.page() == Some(Page::Setup) {
                self.remember();
            }
            return;
        }
        if row.adjustable() {
            return self.adjust(1);
        }
        let mut cue = Cue::Confirm;
        match row {
            Row::Start => {
                self.open(Page::Setup);
                self.point(Row::Begin);
            }
            Row::Options => self.open(Page::Options),
            Row::League => self.enter_league(),
            Row::Editor => {
                self.error = None;
                self.open(Page::Editor);
            }
            Row::Bindings => self.open(Page::Bindings),
            Row::Bind(i) => {
                self.binding = Some(i);
                self.rejected = false;
            }
            Row::Defaults => self.reset_keys(),
            Row::Help => self.open(Page::Help),
            Row::Quit => self.quit = true,
            Row::Begin if self.thorns_at_start() => {
                self.point(Row::Shrink);
                cue = Cue::Move;
            }
            Row::Begin => self.begin(),
            Row::Again => self.again(),
            Row::Change | Row::Leave => self.home(Page::Setup),
            Row::Home => self.home(Page::Title),
            Row::Resume => return self.pause(),
            Row::Back => return self.back(),
            _ => cue = Cue::Move,
        }
        self.settle();
        self.cues.push(cue);
    }
    fn adjust(&mut self, delta: isize) {
        let Some(row) = self.row().filter(|r| r.adjustable()) else {
            return;
        };
        let r = &mut self.world.rules;
        let o = &mut self.settings;
        match row {
            Row::Control(seat) => {
                let n = self.bots.len() as isize + 1;
                self.input[seat] = (self.input[seat] as isize + delta).rem_euclid(n) as usize;
            }
            Row::Role(seat) => {
                let n = self.characters.len() as isize;
                let next = (self.roles[seat] as isize + delta).rem_euclid(n) as usize;
                if let Some(j) = self.roles.iter().position(|&k| k == next) {
                    self.roles.swap(j, seat)
                } else {
                    self.roles[seat] = next
                }
            }
            Row::Wins => r.wins = cycle(&r.targets, r.wins, delta),
            Row::Minutes => r.minutes = cycle(&r.durations, r.minutes, delta),
            Row::Fuse => r.fuse = cycle(&r.fuses, r.fuse, delta),
            Row::Shrink => r.shrink = !r.shrink,
            Row::Eggs => {
                if r.egg_timing.is_none() {
                    r.egg_timing = bomber_core::Rules::default().egg_timing;
                }
                r.eggs = !r.eggs;
            }
            Row::Mode => {
                if let Err(e) = self.switch_mode(delta) {
                    bomber_protocol::report(&e);
                    self.error = Some("error");
                }
                self.point(Row::Mode);
            }
            Row::Map => {
                let n = (self.map_cards().count() + 1) as isize;
                let next = (self.map_index() as isize + delta).rem_euclid(n) as usize;
                if let Err(e) = self.choose_index(next) {
                    bomber_protocol::report(&e);
                    self.error = Some("error");
                }
            }
            Row::Language => {
                let lang = cycle(
                    &crate::language::Language::ALL,
                    o.language.unwrap_or_default(),
                    delta,
                );
                self.set_language(lang);
            }
            Row::Volume => o.volume = slide(o.volume, delta),
            Row::Music => o.music = slide(o.music, delta),
            Row::Effects => o.effects = slide(o.effects, delta),
            Row::Fullscreen => o.fullscreen = !o.fullscreen,
            Row::Shake => o.shake = !o.shake,
            Row::Quality => o.quality = cycle(&Quality::ALL, o.quality, delta),
            _ => (),
        }
        if self.page() == Some(Page::Setup) {
            self.remember()
        } else {
            self.store_settings();
        }
        self.cues.push(Cue::Change);
    }
    /// Leave whatever is going on for a page of the menu.
    fn home(&mut self, page: Page) {
        if self.league.active() {
            return self.return_league();
        }
        self.to_menu();
        if page == Page::Title {
            self.pages.truncate(1)
        }
    }
    /// Whether the round on display can be interrupted.
    pub fn pausable(&self) -> bool {
        !matches!(self.phase, Phase::Menu | Phase::Over)
    }
}
