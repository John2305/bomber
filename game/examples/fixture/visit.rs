//! Drive the regular menu and players from a list of physical key presses.
//! Times count displayed frames, so waiting on a bot never eats a move.
use super::{KeyCode, Page, Session};
use bomber_game::session::Phase;

#[derive(Clone, Copy)]
enum Since {
    Launch,
    Play,
    Break,
    Result,
}

pub struct Steps {
    events: Vec<(Since, usize, u32, KeyCode, u32)>,
    up: Vec<(u32, KeyCode)>,
    previous: Option<(u64, Phase, Option<Page>)>,
    play: u32,
    gap: u32,
    result: u32,
}
impl Steps {
    pub fn read(path: &str) -> Self {
        let mut events = Vec::new();
        let file = std::fs::read_to_string(path).expect("Read the key sheet supplied with --file");
        for line in file.lines() {
            use KeyCode::*;
            let fields = line
                .split('#')
                .next()
                .unwrap()
                .split_whitespace()
                .collect::<Vec<_>>();
            if fields.is_empty() {
                continue;
            }
            let [source, at, name, duration] = fields[..] else {
                panic!("Expected phase frame key duration: {line}")
            };
            let (phase, n) = source.split_once('/').unwrap_or((source, "0"));
            let n = n.parse::<usize>().unwrap();
            let phase = match phase {
                "launch" => Since::Launch,
                "play" => Since::Play,
                "break" => Since::Break,
                "result" => Since::Result,
                _ => panic!("Unknown phase: {line}"),
            };
            let code = match name {
                "Left" => ArrowLeft,
                "Right" => ArrowRight,
                "Up" => ArrowUp,
                "Down" => ArrowDown,
                "W" => KeyW,
                "A" => KeyA,
                "S" => KeyS,
                "D" => KeyD,
                "P" => KeyP,
                "Q" => KeyQ,
                "I" => KeyI,
                "E" => KeyE,
                "F" => KeyF,
                "G" => KeyG,
                "Z" => KeyZ,
                "1" => Digit1,
                "2" => Digit2,
                "4" => Digit4,
                "F3" => F3,
                "F5" => F5,
                "F11" => F11,
                "Esc" => Escape,
                "Enter" => Enter,
                "Space" => Space,
                "Back" => Backspace,
                _ => panic!("Unknown key: {line}"),
            };
            let duration = duration.parse::<u32>().unwrap();
            assert!(duration > 0);
            events.push((phase, n, at.parse().unwrap(), code, duration))
        }
        Self {
            events,
            up: Vec::new(),
            previous: None,
            play: 0,
            gap: 0,
            result: 0,
        }
    }
    pub fn visit(
        &mut self,
        s: &Session,
        frame: u32,
        now: f64,
        due: &mut Vec<(f64, KeyCode, bool)>,
    ) {
        let page = s.page();
        let state = (s.serial, s.phase, page);
        if self.previous != Some(state) {
            let prior = self.previous.replace(state);
            if s.phase == Phase::Play
                && prior.is_none_or(|it| it.0 != s.serial || it.1 != Phase::Play)
            {
                self.play = frame
            }
            if s.phase == Phase::Break {
                self.gap = frame
            }
            if page == Some(Page::Result) {
                self.result = frame
            }
            let r = &s.world.rules;
            println!(
                "visit {frame} {:?} {page:?} {} round={} tick={} seats={:?} roles={:?} wins={} minutes={} fuse={} shrink={} eggs={} score={:?} {:?}",
                s.phase,
                s.map,
                s.round() + 1,
                s.world.tick,
                s.input,
                s.roles,
                r.wins,
                r.minutes,
                r.fuse,
                r.shrink,
                r.eggs,
                s.score,
                s.settings
            );
        }
        self.up.retain(|&(end, k)| {
            if frame == end {
                due.push((now, k, false));
                false
            } else {
                true
            }
        });
        for &(since, round, delay, k, duration) in &self.events {
            if round > 0 && round != s.round() + 1 {
                continue;
            }
            let at = match since {
                Since::Launch => 0,
                Since::Play if self.play > 0 && s.phase == Phase::Play => self.play,
                Since::Break if s.phase == Phase::Break => self.gap,
                Since::Result if page == Some(Page::Result) => self.result,
                _ => continue,
            };
            if frame == at + delay {
                due.push((now, k, true));
                self.up.push((frame + duration, k));
            }
        }
    }
}
