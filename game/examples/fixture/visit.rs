//! Drive the regular menu and players from a list of key and gamepad actions.
//! Times count displayed frames, so waiting on a bot never eats a move.
//!
//! Every Pad1..Pad4 mentioned in the file is connected from frame zero.
//! Use `launch 0 Pad1.On 1` to include an idle pad. `launch 0 Pad2.Off 25`
//! connects the second pad on frame 25. `play 90 Pad2.Off 45` unplugs it
//! on frames 90..135 of play. Buttons still held on return are sampled.
//! Overlapping buttons combine. The latest active value wins on each axis.
//! For example, `play 0 Pad1.LRight 12` and `play 4 Pad1.LY=18000 5`
//! give a diagonal for five frames. Positive Y is up.
//! In the arena, table/1 starts when the first match or replay returns.
use super::{KeyCode, Page, Session};
use bomber_game::session::{PadSample, Phase};

#[derive(Clone, Copy)]
enum Since {
    Launch,
    Play,
    Break,
    Result,
    Table,
}

#[derive(Clone, Copy)]
enum Input {
    Key(KeyCode),
    Pad(usize, Control),
}

#[derive(Clone, Copy)]
enum Control {
    Off,
    Buttons(u16),
    Lx(i16),
    Ly(i16),
    Rx(i16),
    Ry(i16),
    Lt(u8),
    Rt(u8),
}

impl Control {
    fn read(name: &str) -> Self {
        use Control::*;
        match name {
            "Off" => Off,
            "On" => Buttons(0),
            "Up" => Buttons(0x0001),
            "Down" => Buttons(0x0002),
            "Left" => Buttons(0x0004),
            "Right" => Buttons(0x0008),
            "Start" | "Menu" => Buttons(0x0010),
            "Back" => Buttons(0x0020),
            "LS" => Buttons(0x0040),
            "RS" => Buttons(0x0080),
            "LB" => Buttons(0x0100),
            "RB" => Buttons(0x0200),
            "A" => Buttons(0x1000),
            "B" => Buttons(0x2000),
            "X" => Buttons(0x4000),
            "Y" => Buttons(0x8000),
            "LLeft" => Lx(i16::MIN),
            "LRight" => Lx(i16::MAX),
            "LUp" => Ly(i16::MAX),
            "LDown" => Ly(i16::MIN),
            "RLeft" => Rx(i16::MIN),
            "RRight" => Rx(i16::MAX),
            "RUp" => Ry(i16::MAX),
            "RDown" => Ry(i16::MIN),
            "LT" => Lt(u8::MAX),
            "RT" => Rt(u8::MAX),
            _ => match name.split_once('=') {
                Some(("LX", v)) => Lx(v.parse().expect("LX must be -32768..32767")),
                Some(("LY", v)) => Ly(v.parse().expect("LY must be -32768..32767")),
                Some(("RX", v)) => Rx(v.parse().expect("RX must be -32768..32767")),
                Some(("RY", v)) => Ry(v.parse().expect("RY must be -32768..32767")),
                Some(("LT", v)) => Lt(v.parse().expect("LT must be 0..255")),
                Some(("RT", v)) => Rt(v.parse().expect("RT must be 0..255")),
                _ => panic!("Unknown gamepad control: {name}"),
            },
        }
    }

    fn apply(self, port: &mut Option<PadSample>) {
        use Control::*;
        // Once unplugged, no other input can reconnect the pad this frame.
        let Some(pad) = port else { return };
        match self {
            Off => *port = None,
            Buttons(bits) => pad.buttons |= bits,
            Lx(v) => pad.lx = v,
            Ly(v) => pad.ly = v,
            Rx(v) => pad.rx = v,
            Ry(v) => pad.ry = v,
            Lt(v) => pad.lt = v,
            Rt(v) => pad.rt = v,
        }
    }
}

pub struct Steps {
    events: Vec<(Since, usize, u32, Input, u32)>,
    held: Vec<(u32, Input)>,
    ports: [Option<PadSample>; 4],
    previous: Option<(u64, Phase, Option<Page>)>,
    play: u32,
    gap: u32,
    result: u32,
    table: (usize, u32),
}
impl Steps {
    pub fn read(path: &str) -> Self {
        let file =
            std::fs::read_to_string(path).expect("Read the input sheet supplied with --file");
        Self::parse(&file)
    }

    fn parse(file: &str) -> Self {
        let mut events = Vec::new();
        let mut ports = [None; 4];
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
                "table" => Since::Table,
                _ => panic!("Unknown phase: {line}"),
            };
            let duration = duration.parse::<u32>().unwrap();
            assert!(duration > 0);
            let at = at.parse().unwrap();
            if let Some(pad) = name.strip_prefix("Pad") {
                let (id, button) = pad.split_once('.').expect("Expected Pad1.A or similar");
                let slot = match id {
                    "1" => 0,
                    "2" => 1,
                    "3" => 2,
                    "4" => 3,
                    _ => panic!("Expected Pad1 through Pad4: {line}"),
                };
                ports[slot] = Some(PadSample::default());
                let input = Input::Pad(slot, Control::read(button));
                events.push((phase, n, at, input, duration));
                continue;
            }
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
                "J" => KeyJ,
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
                "Tab" => Tab,
                "Del" => Delete,
                "Y" => KeyY,
                "R" => KeyR,
                "F9" => F9,
                "F11" => F11,
                "Esc" => Escape,
                "Enter" => Enter,
                "Space" => Space,
                "Back" => Backspace,
                _ => panic!("Unknown key: {line}"),
            };
            events.push((phase, n, at, Input::Key(code), duration))
        }
        Self {
            events,
            held: Vec::new(),
            ports,
            previous: None,
            play: 0,
            gap: 0,
            result: 0,
            table: (0, 0),
        }
    }
    pub fn visit(
        &mut self,
        s: &mut Session,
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
            if page == Some(Page::League) && prior.is_some_and(|p| p.1 != Phase::Menu) {
                self.table = (self.table.0 + 1, frame)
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
        if let Some(ports) = self.sample(frame, now, s.round() + 1, s.phase, page, due) {
            s.gamepads(ports);
        }
    }

    fn sample(
        &mut self,
        frame: u32,
        now: f64,
        current_round: usize,
        phase: Phase,
        page: Option<Page>,
        due: &mut Vec<(f64, KeyCode, bool)>,
    ) -> Option<[Option<PadSample>; 4]> {
        self.held.retain(|&(end, input)| {
            if frame >= end
                && let Input::Key(k) = input
            {
                due.push((now, k, false));
            }
            frame < end
        });
        for &(since, round, delay, input, duration) in &self.events {
            let index = if matches!(since, Since::Table) {
                self.table.0
            } else {
                current_round
            };
            if round > 0 && round != index {
                continue;
            }
            let at = match since {
                Since::Launch => 0,
                Since::Play if phase == Phase::Play => self.play,
                Since::Break if phase == Phase::Break => self.gap,
                Since::Result if page == Some(Page::Result) => self.result,
                Since::Table if page == Some(Page::League) && self.table.0 > 0 => self.table.1,
                _ => continue,
            };
            if frame.checked_sub(at) == Some(delay) {
                if let Input::Key(k) = input {
                    due.push((now, k, true));
                }
                self.held.push((frame.saturating_add(duration), input));
            }
        }
        if self.ports.iter().all(Option::is_none) {
            return None;
        }
        let mut ports = self.ports;
        for &(_, input) in &self.held {
            if let Input::Pad(slot, control) = input {
                control.apply(&mut ports[slot]);
            }
        }
        Some(ports)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workshop_sheet_triggers_all_four_mechanisms_and_leaves_the_draft_open() {
        use bomber_game::{sound::Score, theme::Theme};
        let mut sheet = Steps::parse(include_str!("workshop.txt"));
        let mut s = Session::with(Default::default(), Default::default(), vec![], 7);
        let mut score = Score::default();
        let mut heard = Vec::new();
        let mut keys = Vec::new();
        let t = Theme::load("mosaic").unwrap();
        for frame in 0..1394 {
            sheet.visit(&mut s, frame, frame as f64 / 60., &mut keys);
            for (_, key, down) in keys.drain(..) {
                // The film also saves a drawing in its disposable installation.
                // Unit tests must never write to a player's maps directory.
                if key != KeyCode::F5 {
                    s.key(key, down, false);
                }
            }
            s.advance(1. / 60.);
            if s.events.iter().any(|e| e.feature.is_some()) {
                let v = s.snapshot();
                let (_, hits) = score.frame(&s, &v, &t, &s.events, []);
                heard.extend(hits.into_iter().map(|h| (s.world.tick, h.name)));
            }
            s.events.clear();
            s.cues.clear();
        }
        assert_eq!(s.page(), Some(Page::Editor));
        let tick = |name: &str| {
            let mut cues = heard.iter().filter(|h| h.1 == name);
            let first = cues
                .next()
                .unwrap_or_else(|| panic!("Missing {name} in {heard:?}"));
            assert!(cues.next().is_none(), "Duplicate {name} in {heard:?}");
            first.0
        };
        assert!(tick("spike") < tick("spike_hit"));
        assert_eq!(tick("cheese"), tick("shutter"));
        assert_eq!(tick("breeze") - tick("breeze_warning"), 60);
        assert_eq!(tick("breeze"), tick("breeze_tail"));
    }

    #[test]
    fn plug_and_unplug_while_mixing_keys_and_two_pads() {
        let mut sheet = Steps::parse(
            "launch 0 Pad1.Off 1
             launch 1 Pad1.A 2
             launch 1 Pad1.Menu 1
             launch 0 Pad2.Left 5
             launch 1 Pad2.Off 2
             launch 1 Pad2.B 1
             launch 1 D 2",
        );
        let mut keys = Vec::new();
        let mut tick = |f| {
            sheet
                .sample(f, f as f64, 1, Phase::Menu, None, &mut keys)
                .unwrap()
        };
        let idle = Some(PadSample::default());
        let buttons = |bits| {
            Some(PadSample {
                buttons: bits,
                ..Default::default()
            })
        };
        assert_eq!(tick(0), [None, buttons(4), None, None]);
        assert_eq!(tick(1), [buttons(0x1010), None, None, None]);
        assert_eq!(tick(2), [buttons(0x1000), None, None, None]);
        assert_eq!(tick(3), [idle, buttons(4), None, None]);
        assert_eq!(tick(5), [idle, idle, None, None]);
        assert_eq!(
            keys,
            [(1., KeyCode::KeyD, true), (3., KeyCode::KeyD, false)]
        );
    }

    #[test]
    fn axes_override_then_return_to_the_held_value() {
        let mut sheet = Steps::parse(
            "launch 0 Pad1.On 1
             play/1 0 Pad2.A 5
             play/2 0 Pad3.LLeft 4
             play/2 1 Pad3.LX=-8500 2
             play/2 1 Pad3.LY=14000 2
             play 1 Pad4.RDown 2
             play 1 Pad4.RX=0 2
             play 1 Pad4.LT=80 2
             play 1 Pad4.RT 2",
        );
        sheet.play = 60;
        let mut tick = |f| {
            sheet
                .sample(f, 0., 2, Phase::Play, None, &mut Vec::new())
                .unwrap()
                .map(Option::unwrap)
        };
        assert_eq!(tick(60)[2].lx, i16::MIN);
        let [one, two, three, four] = tick(61);
        assert_eq!(one, PadSample::default());
        assert_eq!(two, PadSample::default());
        assert_eq!((three.lx, three.ly), (-8500, 14000));
        assert_eq!((four.rx, four.ry, four.lt, four.rt), (0, i16::MIN, 80, 255));
        assert_eq!(tick(63)[2].lx, i16::MIN);
        assert_eq!(tick(64), [PadSample::default(); 4]);
    }

    #[test]
    fn keyboard_only_sheets_skip_the_virtual_ports() {
        let mut sheet = Steps::parse("launch 0 Enter 1");
        let mut keys = Vec::new();
        assert_eq!(sheet.sample(0, 0., 1, Phase::Menu, None, &mut keys), None);
        assert_eq!(keys, [(0., KeyCode::Enter, true)]);
    }
}
