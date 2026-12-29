//! Real bot processes from the installation. Fixed opening for repeatable
//! motion checks. All commands use the same input path as a live keyboard.
use super::{GO, KeyCode, Page, Row, Rules, Script, Session};

pub fn round(human: bool, seed: u64) -> (Session, Script, f64) {
    let labels = std::fs::read_to_string("config/zh.toml").expect("Installed language");
    let basic = bomber_protocol::discover()
        .into_iter()
        .find(|b| b.name == "Basic")
        .expect("Install Basic");
    let mut rules = Rules::load().expect("Installed rules");
    rules.wins = 1;
    let mut s = Session::with(
        rules,
        toml::from_str(&labels).unwrap(),
        vec![basic],
        seed.wrapping_sub(1),
    );
    super::choose_board(&mut s);
    s.staged = true;
    s.input = vec![usize::from(!human), 1];
    s.pages = vec![(Page::Title, 0), (Page::Setup, 0)];
    s.point(Row::Begin);
    s.key(KeyCode::Enter, true, false);
    s.key(KeyCode::Enter, false, false);
    let mut script = vec![];
    if human {
        use KeyCode::*;
        // Circle the corner, push, clear boxes, retrace and turn back.
        for (t, k, d) in [
            (0., KeyD, 0.25),
            (0.25, KeyS, 0.39),
            (0.48, Space, 0.06),
            (0.64, KeyA, 0.27),
            (0.91, KeyS, 0.5),
            (1.42, Space, 0.05),
            (1.43, KeyW, 0.52),
            (1.95, KeyD, 0.48),
            (2.43, KeyA, 0.5),
            (2.93, KeyS, 0.46),
            (3.45, Space, 0.06),
            (3.46, KeyW, 0.56),
            (4.01, KeyD, 0.49),
            (4.52, KeyS, 0.51),
            (5.03, Space, 0.08),
            (5.05, KeyW, 0.52),
            (5.57, KeyA, 0.55),
            (6.12, KeyS, 0.54),
            (6.65, Space, 0.08),
            (6.75, KeyW, 0.52),
            (7.27, KeyD, 0.45),
            (7.73, KeyS, 0.57),
            (8.3, Space, 0.07),
            (8.34, KeyW, 0.55),
            (8.91, KeyA, 0.5),
            (9.41, KeyS, 0.5),
            (10., Space, 0.05),
        ] {
            script.push((GO + t, k, GO + t + d));
        }
    }
    (s, script, 0.)
}
