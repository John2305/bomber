//! A tournament owns only two live drivers at a time. An archive stores their
//! display names and the finished rounds. Playback never starts a driver.
use super::album::{Album, Bout, Shelf};
use super::bracket::Bracket;
use super::*;
use std::time::{Duration, Instant};

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum Stage {
    #[default]
    Setup,
    Maps,
    Table,
    Archive,
}

#[derive(Debug)]
pub(crate) struct Draft {
    pub count: usize,
    pub knockout: bool,
    pub target: u32,
    pub duel: bool,
    pub minutes: u32,
    pub entries: [usize; 8],
    pub selected: Vec<String>,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            count: 3,
            knockout: false,
            target: 1,
            duel: false,
            minutes: 3,
            entries: [0; 8],
            selected: Vec::new(),
        }
    }
}
pub(crate) struct Season {
    pub album: Album,
    pub bracket: Bracket,
    pub shelf: Option<Shelf>,
    pub stored: bool,
    pub archive: bool,
    pub index: usize,
    pub round: usize,
}
impl Season {
    pub fn next(&self) -> Option<[usize; 2]> {
        if self.archive {
            None
        } else {
            self.bracket.next()
        }
    }
    pub fn next_map(&self) -> &str {
        &self.album.maps[self.bracket.played() % self.album.maps.len()]
    }
    pub fn bout(&self) -> Option<&Bout> {
        self.album.bouts.get(self.index)
    }
    fn load(shelf: Shelf) -> Result<Self, String> {
        let album = shelf.read()?;
        let mut bracket = Bracket::new(album.entrants.len(), album.knockout);
        for item in &album.bouts {
            if bracket.next() != Some(item.players)
                || item.map != album.maps[bracket.played() % album.maps.len()]
            {
                return Err("Unexpected tournament match".into());
            }
            if album.duel_minutes.is_some() {
                bracket.record_score(item.score)?;
            } else {
                bracket.record(item.score)?;
            }
        }
        Ok(Self {
            album,
            bracket,
            shelf: Some(shelf),
            stored: true,
            archive: true,
            index: 0,
            round: 0,
        })
    }
}

struct Restore {
    seed: u64,
    rotation: usize,
    input: Vec<usize>,
    rules: Rules,
    map: String,
    random: bool,
    speed: u32,
    roles: Vec<usize>,
    score: Vec<u32>,
}

#[derive(Default)]
pub(crate) struct League {
    pub stage: Stage,
    pub cursor: usize,
    pub draft: Draft,
    pub shelves: Vec<Shelf>,
    pub titles: std::collections::BTreeMap<usize, Option<Summary>>,
    pub season: Option<Season>,
    pub pair: Option<[usize; 2]>,
    pub skipping: bool,
    pub revision: u64,
    restore: Option<Restore>,
    paths: Vec<String>,
    pub(super) draws: u32,
    pace: u32,
}

fn shifted(n: usize, step: isize, len: usize) -> usize {
    (n as isize + step).rem_euclid(len.max(1) as isize) as usize
}

pub(crate) struct Summary {
    pub knockout: bool,
    pub duel: bool,
    pub played: usize,
    pub total: usize,
    pub leaders: Vec<(usize, String)>,
}

impl League {
    fn show(&mut self, stage: Stage, cursor: usize) {
        self.stage = stage;
        self.cursor = cursor;
        self.revision += 1;
        if stage == Stage::Archive {
            // Parse only newly visible rows. The draw loop never reads files.
            let start = cursor
                .saturating_sub(4)
                .min(self.shelves.len().saturating_sub(8));
            for i in start..(start + 8).min(self.shelves.len()) {
                self.titles.entry(i).or_insert_with(|| {
                    let s = Season::load(self.shelves[i].clone()).ok()?;
                    Some(Summary {
                        knockout: s.album.knockout,
                        duel: s.album.duel_minutes.is_some(),
                        played: s.bracket.played(),
                        total: s.bracket.total(),
                        leaders: s
                            .bracket
                            .standings()
                            .iter()
                            .take_while(|r| r.rank == 1)
                            .map(|r| (r.player, s.album.entrants[r.player].clone()))
                            .collect(),
                    })
                });
            }
        }
    }
    pub fn active(&self) -> bool {
        self.pair.is_some()
    }
    pub fn entrant(&self, seat: usize) -> Option<(&str, usize)> {
        let n = *self.pair?.get(seat)?;
        Some((self.season.as_ref()?.album.entrants.get(n)?, n))
    }
    pub(super) fn save_round(
        &mut self,
        record: &Replay,
        rules: &Rules,
        rotation: usize,
        round: u32,
    ) {
        let Some(season) = self.season.as_mut() else {
            return;
        };
        let Some(shelf) = &season.shelf else { return };
        let saved = record
            .save(&shelf.root(), rules, rotation, round)
            .map_err(|e| e.to_string())
            .and_then(|path| shelf.relative(&path));
        match saved {
            Ok(name) => self.paths.push(name),
            Err(e) => {
                season.stored = false;
                report(&format!("Tournament replay: {e}"))
            }
        }
    }
}

impl Session {
    pub(crate) fn enter_league(&mut self) {
        self.error = None;
        let d = &mut self.league.draft;
        if d.selected.is_empty() {
            d.count = self.bots.len().clamp(3, 8);
            d.entries = std::array::from_fn(|i| i % self.bots.len().max(1));
            d.selected = self.maps.clone();
        }
        d.selected.retain(|id| self.maps.contains(id));
        self.league.season = None;
        self.league.show(Stage::Setup, 0);
        self.open(Page::League);
    }

    pub(crate) fn league_key(&mut self, key: KeyCode) {
        use KeyCode::*;
        self.error = None;
        let stage = self.league.stage;
        let at = self.league.cursor;
        let rows = match stage {
            Stage::Setup => self.league.draft.count + 8,
            Stage::Maps => self.maps.len() + 3,
            Stage::Archive => self.league.shelves.len() + 1,
            Stage::Table => 5,
        };
        let delta = match key {
            ArrowLeft | KeyA => -1,
            ArrowRight | KeyD => 1,
            Enter | NumpadEnter | Space => 0,
            _ => {
                match key {
                    ArrowUp | KeyW | ArrowDown | KeyS => {
                        let delta = if matches!(key, ArrowUp | KeyW) { -1 } else { 1 };
                        self.league.show(stage, shifted(at, delta, rows));
                        self.cues.push(Cue::Move);
                    }
                    Escape | Backspace => {
                        self.league_back();
                        self.cues.push(Cue::Back);
                    }
                    _ => (),
                }
                return;
            }
        };
        self.league.revision += 1;
        let result = match stage {
            Stage::Setup => self.league_setup(at, delta),
            Stage::Maps => self.league_maps(at, delta),
            Stage::Table => self.league_table(at, delta),
            Stage::Archive => self.league_archive(at, delta),
        };
        match result {
            Err(key) => {
                self.error = Some(key);
                self.cues.push(Cue::Reserved)
            }
            Ok(()) => self.cues.push(if delta == 0 {
                Cue::Confirm
            } else {
                Cue::Change
            }),
        }
    }

    fn league_back(&mut self) {
        match self.league.stage {
            Stage::Setup => {
                self.pages.pop();
                self.league.season = None;
            }
            Stage::Maps => self.league.show(Stage::Setup, 5),
            Stage::Archive => self.league.show(Stage::Setup, 6 + self.league.draft.count),
            Stage::Table => {
                if self.league.season.take().is_some_and(|s| s.archive) {
                    self.league.show(Stage::Archive, 0);
                } else {
                    self.league.show(Stage::Setup, 0);
                }
            }
        }
    }
    fn league_setup(&mut self, at: usize, delta: isize) -> Result<(), &'static str> {
        let n = self.bots.len();
        let d = &mut self.league.draft;
        let step = if delta == 0 { 1 } else { delta };
        match at {
            0 if delta == 0 => {
                if n == 0 {
                    return Err("cup_no_bots");
                }
                if d.selected.is_empty() {
                    return Err("cup_no_maps");
                }
                let entrants = d.entries[..d.count]
                    .iter()
                    .map(|&i| self.bots[i].name.clone())
                    .collect();
                let bracket = Bracket::new(d.count, d.knockout);
                let maps = self
                    .maps
                    .iter()
                    .filter(|id| d.selected.contains(id))
                    .cloned()
                    .collect();
                let mut album = Album::new(
                    entrants,
                    d.knockout,
                    if d.duel { 1 } else { d.target },
                    maps,
                );
                album.duel_minutes = d.duel.then_some(d.minutes);
                let shelf = self
                    .store
                    .as_deref()
                    .and_then(|root| Shelf::create(root).map_err(|e| report(&e)).ok());
                let stored = shelf.is_some();
                self.league.season = Some(Season {
                    album,
                    bracket,
                    shelf,
                    stored,
                    archive: false,
                    index: 0,
                    round: 0,
                });
                self.league.pace = 1;
                self.begin_bout()?;
            }
            1 => d.count = 3 + shifted(d.count - 3, step, 6),
            2 => d.knockout = !d.knockout,
            3 => d.duel = !d.duel,
            4 if d.duel => {
                let times = [2, 3, 5];
                let i = times.iter().position(|&m| m == d.minutes).unwrap_or(1);
                d.minutes = times[shifted(i, step, times.len())];
            }
            4 => d.target = 1 + shifted(d.target as usize - 1, step, 5) as u32,
            5 => self.league.show(Stage::Maps, 0),
            x if x < 6 + d.count && x >= 6 => {
                if n == 0 {
                    return Err("cup_no_bots");
                }
                d.entries[x - 6] = shifted(d.entries[x - 6], step, n);
            }
            x if x == 6 + d.count && delta == 0 => {
                self.league.shelves = self.store.as_deref().map(Shelf::list).unwrap_or_default();
                self.league.titles.clear();
                self.league.show(Stage::Archive, 0);
            }
            x if x == 7 + d.count && delta == 0 => self.league_back(),
            _ => (),
        }
        Ok(())
    }
    fn league_maps(&mut self, at: usize, delta: isize) -> Result<(), &'static str> {
        let selected = &mut self.league.draft.selected;
        if at == 0 {
            if selected.is_empty() {
                return Err("cup_no_maps");
            }
            self.league_back();
        } else if at == 1 {
            *selected = self.maps.clone();
        } else if at == 2 {
            selected.clear();
        } else if let Some(map) = self.maps.get(at - 3) {
            let on = selected.contains(map);
            if delta < 0 || (delta == 0 && on) {
                selected.retain(|id| id != map)
            } else if !on {
                selected.push(map.clone())
            }
        }
        Ok(())
    }

    fn league_archive(&mut self, at: usize, delta: isize) -> Result<(), &'static str> {
        if delta != 0 {
            self.league.show(
                Stage::Archive,
                shifted(at, delta * 8, self.league.shelves.len() + 1),
            );
        } else if let Some(shelf) = self.league.shelves.get(at).cloned() {
            self.league.season = Some(Season::load(shelf).map_err(|e| {
                report(&e);
                "cup_damaged"
            })?);
            self.league.pace = 1;
            self.league.show(Stage::Table, 1);
        } else {
            self.league_back()
        }
        Ok(())
    }

    fn league_table(&mut self, at: usize, delta: isize) -> Result<(), &'static str> {
        let season = self.league.season.as_mut().unwrap();
        let step = if delta == 0 { 1 } else { delta };
        match at {
            0 if delta == 0 && season.next().is_some() => self.begin_bout()?,
            0 | 4 if delta == 0 => self.league_back(),
            1 => {
                season.index = shifted(season.index, step, season.album.bouts.len());
                season.round = 0;
            }
            2 => {
                let n = season.bout().map_or(0, |b| b.rounds.len());
                season.round = shifted(season.round, step, n);
            }
            3 if delta == 0 => self.watch_round()?,
            _ => (),
        }
        Ok(())
    }
    fn remember_normal(&mut self, pair: [usize; 2]) {
        self.league.restore = Some(Restore {
            seed: self.seed,
            rotation: self.rotation,
            input: self.input.clone(),
            rules: self.world.rules.clone(),
            map: self.map.clone(),
            random: self.random_map,
            speed: self.speed,
            roles: self.roles.clone(),
            score: self.score.clone(),
        });
        self.random_map = false;
        self.speed = self.league.pace.max(1);
        self.roles = vec![0, 1];
        self.league.pair = Some(pair);
        self.league.skipping = false;
        self.league.paths.clear();
        self.league.draws = 0;
        self.score.fill(0);
        self.tally.fill(Tally::default());
    }

    fn begin_bout(&mut self) -> Result<(), &'static str> {
        let season = self.league.season.as_ref().unwrap();
        let pair = season.next().ok_or("cup_damaged")?;
        let board = season.next_map().to_string();
        let target = season.album.target;
        let minutes = season.album.duel_minutes;
        let ids = pair.map(|i| self.league.draft.entries[i] + 1);
        self.remember_normal(pair);
        if let Err(e) = self.select_map(&board, false) {
            report(&e);
            self.return_league();
            return Err("cup_no_maps");
        }
        self.input = ids.to_vec();
        let mut rules = self.world.rules.clone();
        rules.wins = target;
        if let Some(time) = minutes {
            rules.duel = true;
            rules.minutes = time;
            rules.apply_duel_settings();
        } else {
            if rules.duel {
                rules.minutes = self.settings.last.minutes.unwrap_or(self.base.minutes);
                rules.shrink = self.settings.last.shrink.unwrap_or(self.base.shrink);
            }
            rules.duel = false;
            // Keep unlimited-time settings out of automated classic matches.
            if rules.minutes == 0 || self.thorns_at_start() {
                rules.minutes = 3;
            }
        }
        self.seed = self.seed.wrapping_add(1);
        self.rotation = 0;
        self.new_round(rules, true);
        Ok(())
    }
    fn watch_round(&mut self) -> Result<(), &'static str> {
        let season = self.league.season.as_ref().unwrap();
        let shelf = season.shelf.as_ref().ok_or("cup_no_replay")?;
        let bout = season.bout().ok_or("cup_no_replay")?;
        let name = bout.rounds.get(season.round).ok_or("cup_no_replay")?;
        let path = shelf.replay(name).map_err(|e| {
            report(&e);
            "cup_damaged"
        })?;
        let mut rules = self.base.clone();
        rules.wins = season.album.target;
        let (record, rotation) = Replay::read(&path, &mut rules).map_err(|e| {
            report(&e.to_string());
            if e.to_string() == bomber_protocol::replay::OLD_MAP {
                "old_map"
            } else {
                "cup_damaged"
            }
        })?;
        if rules.duel != season.album.duel_minutes.is_some()
            || season
                .album
                .duel_minutes
                .is_some_and(|m| m != rules.minutes)
            || rules.spawns.len() != 2
            || record.actions.is_empty()
            || record.actions.iter().any(|a| a.len() != 2)
        {
            return Err("cup_damaged");
        }
        let pair = bout.players;
        let board = bout.map.clone();
        self.remember_normal(pair);
        self.map = board;
        self.playback = true;
        self.seed = record.seed;
        self.rotation = rotation;
        self.record = record;
        self.world = Arena::new(rules, self.seed, rotation);
        self.reset();
        Ok(())
    }

    /// End the current match, including its replay list, before advancing the
    /// schedule. A bot crash is shown as a forfeit instead of a fictitious win.
    pub(super) fn finish_bout(&mut self) {
        let Some(pair) = self.league.pair else { return };
        let season = self.league.season.as_mut().unwrap();
        let duel = season.album.duel_minutes.is_some();
        let mut score = if let Some(d) = self.world.duel {
            d.score
        } else {
            [self.score[0], self.score[1]]
        };
        let mut forfeit = false;
        if let Some(winner) = self.winner {
            forfeit = if duel {
                score[winner] <= score[1 - winner]
            } else {
                score[winner] < season.album.target
            };
            if forfeit {
                score[winner] = season.album.target;
                score[1 - winner] = score[1 - winner].min(season.album.target - 1);
            }
        } else if !duel || score[0] != score[1] {
            self.error = Some("cup_interrupted");
            return;
        }
        let result = if duel {
            season.bracket.record_score(score)
        } else {
            season.bracket.record(score)
        };
        if let Err(e) = result {
            report(&e);
            self.error = Some("cup_interrupted");
            return;
        }
        season.album.bouts.push(Bout {
            players: pair,
            score,
            map: self.map.clone(),
            rounds: std::mem::take(&mut self.league.paths),
            forfeit,
        });
        season.index = season.album.bouts.len() - 1;
        season.round = 0;
        if let Some(shelf) = &season.shelf
            && let Err(e) = shelf.write(&season.album)
        {
            report(&e);
            season.stored = false;
        }
        self.league.revision += 1;
    }

    pub(crate) fn return_league(&mut self) {
        let Some(old) = self.league.restore.take() else {
            return;
        };
        if let Some(host) = &mut self.host
            && self.phase != Phase::Over
        {
            host.get_mut().unwrap().close(&self.world.rules);
        }
        self.host = None;
        let watching = self.playback;
        self.playback = false;
        if watching {
            self.seed = old.seed;
        }
        self.rotation = old.rotation;
        self.input = old.input;
        self.roles = old.roles;
        self.map = old.map;
        self.random_map = old.random;
        self.league.pace = self.speed;
        self.speed = old.speed;
        self.score = old.score;
        self.world = Arena::new(old.rules, self.seed, 0);
        self.previous = self.world.clone();
        self.serial += 1;
        self.phase = Phase::Menu;
        self.paused = false;
        self.pages = vec![(Page::Title, 0)];
        self.point(Row::League);
        self.open(Page::League);
        self.events.clear();
        self.keys.flush();
        self.notes.fill(String::new());
        self.league.skipping = false;
        self.league.pair = None;
        self.league.paths.clear();
        self.league.show(Stage::Table, if watching { 3 } else { 0 });
    }

    pub(super) fn end_screen(&mut self) {
        if self.testing_map() {
            self.to_menu()
        } else if self.league.active() {
            self.return_league()
        } else {
            self.open(Page::Result)
        }
    }

    /// Skip the presentation only. Both drivers still see the same states,
    /// submit real actions and produce ordinary replay files. Keep an input
    /// frame between batches so cancel and pause remain responsive.
    pub(super) fn fast_bout(&mut self) {
        let until = Instant::now() + Duration::from_millis(9);
        for _ in 0..4096 {
            if Instant::now() >= until {
                break;
            }
            match self.phase {
                Phase::Over => {
                    self.return_league();
                    break;
                }
                Phase::Break => self.next_round(self.world.rules.clone(), false),
                Phase::Ready => self.play(),
                Phase::Loading | Phase::Play => {
                    if !self.playback
                        && !self
                            .host
                            .as_mut()
                            .unwrap()
                            .get_mut()
                            .unwrap()
                            .ready(&self.world)
                    {
                        std::thread::yield_now();
                        continue;
                    }
                    if self.phase == Phase::Loading {
                        self.play()
                    } else {
                        self.step()
                    }
                }
                Phase::Menu => break,
            }
            self.events.clear();
        }
        // A score sheet write can take us past the batch deadline. Still
        // switch to the table this frame, without a one-frame victory card.
        if self.phase == Phase::Over {
            self.return_league();
        }
        self.alpha = 1.;
    }
}
