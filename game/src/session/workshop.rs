//! The editor owns the drawing. A test flight borrows the current seats,
//! keeps at least one human, and leaves no score, replay or board preference.
use super::*;
use crate::features::editor::{Command, Reply};
use bomber_core::Dir;

pub(super) struct Previous {
    rules: Rules,
    map: String,
    seed: u64,
    rotation: usize,
    random: bool,
    input: Vec<usize>,
    score: Vec<u32>,
    tally: Vec<Tally>,
    speed: u32,
}

impl Session {
    pub(crate) fn testing_map(&self) -> bool {
        self.trial.is_some()
    }

    pub(crate) fn editor_key(&mut self, key: KeyCode) {
        use Command::*;
        use KeyCode::*;
        let action = match key {
            ArrowUp | KeyW => Move(Dir::Up),
            ArrowDown | KeyS => Move(Dir::Down),
            ArrowLeft | KeyA => Move(Dir::Left),
            ArrowRight | KeyD => Move(Dir::Right),
            Space => Paint,
            Delete | Backspace => Erase,
            KeyQ => Prev,
            KeyE => Next,
            KeyR => Turn,
            KeyZ => Command::Undo,
            KeyY => Command::Redo,
            Tab => Size,
            F5 => Save,
            F9 => Load,
            Enter | NumpadEnter => Test,
            Escape => Back,
            _ => return,
        };
        let reply = self.editor.input(action, &self.world.rules);
        self.editor_reply(reply, action)
    }

    pub fn editor_pointer(&mut self, pos: [f32; 2], viewport: [f32; 2], erase: bool) {
        if self.page() != Some(Page::Editor) {
            return;
        }
        self.keyboard_hint(KeyCode::Space);
        let reply = self.editor.pointer(pos, viewport, erase, &self.world.rules);
        self.editor_reply(
            reply,
            if erase {
                Command::Erase
            } else {
                Command::Paint
            },
        );
    }

    fn editor_reply(&mut self, reply: Reply, action: Command) {
        let cue = match reply {
            Reply::None => return,
            Reply::Back => {
                self.pages.pop();
                self.keys.flush();
                Cue::Back
            }
            Reply::Moved if action == Command::Turn => Cue::Editor("editor_turn"),
            Reply::Moved => Cue::Editor("editor_cursor"),
            Reply::Changed if matches!(action, Command::Erase | Command::Undo) => {
                Cue::Editor("editor_erase")
            }
            Reply::Changed => Cue::Editor("editor_paint"),
            Reply::Saved | Reply::Loaded => {
                if self.maps.iter().any(|name| name == "mosaic") {
                    self.maps
                        .retain(|name| !bomber_core::mosaic::custom_id(name));
                    self.maps.extend(bomber_core::workshop::installed());
                }
                Cue::Editor(if reply == Reply::Saved {
                    "editor_save"
                } else {
                    "editor_load"
                })
            }
            Reply::Error => Cue::Back,
            Reply::Test(mut rules) => {
                rules.duel = self.world.rules.duel;
                self.trial = Some(Box::new(Previous {
                    rules: self.world.rules.clone(),
                    map: self.map.clone(),
                    seed: self.seed,
                    rotation: self.rotation,
                    random: self.random_map,
                    input: self.input.clone(),
                    score: self.score.clone(),
                    tally: self.tally.clone(),
                    speed: self.speed,
                }));
                self.map = rules.map_id().into();
                self.random_map = false;
                self.speed = 1;
                self.seed = self.seed.wrapping_add(1);
                self.rotation = 0;
                self.score.fill(0);
                self.tally.fill(Tally::default());
                if self.spectator() {
                    self.input[0] = 0;
                }
                rules.wins = 1;
                if rules.duel {
                    rules.minutes = self.world.rules.minutes;
                    rules.apply_duel_settings();
                } else {
                    rules.minutes = 3;
                }
                self.new_round(rules, true);
                Cue::Confirm
            }
        };
        self.cues.push(cue);
    }

    pub(super) fn return_editor(&mut self) {
        let Some(old) = self.trial.take() else { return };
        self.map = old.map;
        self.seed = old.seed;
        self.rotation = old.rotation;
        self.random_map = old.random;
        self.input = old.input;
        self.score = old.score;
        self.tally = old.tally;
        self.speed = old.speed;
        self.world = Arena::new(old.rules, self.seed, 0);
        self.reset();
        self.phase = Phase::Menu;
        self.open(Page::Title);
        self.point(Row::Editor);
        self.open(Page::Editor);
    }
}
