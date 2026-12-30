//! Wire format shared by the display, batch driver and external examples.
use bomber_core::*;
use serde::{Deserialize, Serialize};
use std::path::Path;
pub mod host;
pub mod replay;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pending {
    pub tick: u32,
    #[serde(flatten)]
    pub action: Action,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Item {
    pub x: i32,
    pub y: i32,
    pub kind: Kind,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Burning {
    pub x: i32,
    pub y: i32,
    pub left: u32,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Fire {
    pub x: i32,
    pub y: i32,
    pub left: u32,
    pub quick: bool,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Thorn {
    pub x: i32,
    pub y: i32,
    pub r#in: u32,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct PlayerView {
    pub seat: usize,
    pub px: i32,
    pub py: i32,
    pub dir: Dir,
    pub moving: bool,
    pub alive: bool,
    pub bombs: i32,
    pub bombs_free: i32,
    pub fire: i32,
    pub speed: i32,
    pub quick_left: u32,
    pub pushing: Option<Dir>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct BombView {
    pub id: u64,
    pub x: i32,
    pub y: i32,
    pub px: i32,
    pub py: i32,
    pub owner: usize,
    pub fire: i32,
    pub fuse: u32,
    pub quick: bool,
    pub state: String,
    pub dir: Option<Dir>,
    pub land: Option<Burning>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct State {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objective: Option<Objective>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eggs: Option<Vec<Burning>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<FeatureState>,
    pub tick: u32,
    pub time_left: Option<u32>,
    pub you: usize,
    pub grid: Vec<String>,
    pub burning: Vec<Burning>,
    pub items: Vec<Item>,
    pub bombs: Vec<BombView>,
    pub flames: Vec<Fire>,
    pub players: Vec<PlayerView>,
    pub thorns: Vec<Thorn>,
    pub pending: Vec<Pending>,
    pub events: Vec<Event>,
}
impl State {
    pub fn read(w: &World, you: usize, pending: Vec<Pending>, events: Vec<Event>) -> Self {
        let r = &w.rules;
        let mut burning = vec![];
        let mut grid = vec![];
        for y in 0..r.height {
            let mut row = String::new();
            for x in 0..r.width {
                let t = w.tile([x, y]);
                if t == Tile::Burning {
                    let left = w
                        .flames
                        .iter()
                        .filter(|f| f.at == [x, y])
                        .map(|f| f.left)
                        .max()
                        .unwrap_or(0);
                    burning.push(Burning { x, y, left });
                }
                // Only interior cells enter this grid. A wall here is water.
                row.push(if t == Tile::Wall { '~' } else { t.glyph() });
            }
            grid.push(row);
        }
        let players = w
            .players
            .iter()
            .map(|p| PlayerView {
                seat: p.seat,
                px: p.pos[0],
                py: p.pos[1],
                dir: p.dir,
                moving: p.moving,
                alive: p.alive,
                bombs: p.bombs,
                bombs_free: w.free(p.seat),
                fire: p.fire,
                speed: p.speed,
                quick_left: p.quick_left,
                pushing: p.pushing,
            })
            .collect();
        let bombs = w
            .bombs
            .iter()
            .map(|b| {
                let (state, dir, land) = match b.motion {
                    Motion::Rest => ("rest", None, None),
                    Motion::Slide(d) => ("slide", Some(d), None),
                    Motion::Air {
                        dir,
                        land: [x, y],
                        left,
                        ..
                    } => ("air", Some(dir), Some(Burning { x, y, left })),
                };
                let [px, py] = if let Motion::Air {
                    dir, left, total, ..
                } = b.motion
                {
                    dir.offset(
                        b.pos,
                        r.stride * r.unit * (total - left) as i32 / total as i32,
                    )
                } else {
                    b.pos
                };
                let [x, y] = w.at([px, py]);
                BombView {
                    id: b.id,
                    x,
                    y,
                    px,
                    py,
                    owner: b.owner,
                    fire: b.fire,
                    fuse: b.fuse,
                    quick: b.quick,
                    state: state.into(),
                    dir,
                    land,
                }
            })
            .collect();
        let flames = w
            .flames
            .iter()
            .map(|f| Fire {
                x: f.at[0],
                y: f.at[1],
                left: f.left,
                quick: f.quick,
            })
            .collect();
        let items = w
            .items
            .iter()
            .map(|&([x, y], kind)| Item { x, y, kind })
            .collect();
        let thorns = w
            .warnings()
            .map(|([x, y], t)| Thorn { x, y, r#in: t })
            .collect();
        Self {
            objective: w.objective.clone(),
            eggs: r.eggs.then(|| {
                w.eggs
                    .iter()
                    .map(|e| Burning {
                        x: e.at[0],
                        y: e.at[1],
                        left: e.left,
                    })
                    .collect()
            }),
            features: (r.map_id() != "jungle").then(|| w.features.state()),
            tick: w.tick,
            time_left: (r.minutes > 0).then(|| r.limit().saturating_sub(w.tick)),
            you,
            grid,
            burning,
            items,
            bombs,
            flames,
            players,
            thorns,
            pending,
            events,
        }
    }
}

#[test]
fn moving_posts_and_wind_are_visible_to_both_seats_without_changing_the_opening() {
    use bomber_core::{Action, Breeze, Dir, Features, Rules, Spike, World, mosaic::Blueprint};
    let mut layout = vec!["_".repeat(11); 9];
    layout[2] = "___#_______".into();
    layout[6] = "_______#___".into();
    let mut r = Rules::default();
    let a = [3, 2];
    r.apply_blueprint(
        "custom_dock",
        &Blueprint {
            layout,
            features: Features {
                breeze: Some(Breeze::new([[5, 1], [5, 7]], Dir::Right)),
                spikes: vec![Spike::new(a), Spike::new([7, 6])],
                ..Default::default()
            },
        },
    )
    .unwrap();
    let expected = r.digest();
    let mut w = World::new(r, 202, 0);
    w.players[0].pos = w.middle([2, 2]);
    let input = [Action {
        dir: Dir::Right,
        ..Default::default()
    }];
    let hold = w.features.spikes[0].hold;
    for n in 1..=hold {
        w.step(&input);
        for seat in 0..2 {
            let s = State::read(&w, seat, vec![], w.events.clone());
            let sent = serde_json::to_string(&s).unwrap();
            let read: State = serde_json::from_str(&sent).unwrap();
            let live = read.features.unwrap();
            assert_eq!(
                live.breeze,
                Some(w.rules.map.features.breeze.unwrap().state(n))
            );
            let pose = live.spikes[0];
            if n == hold {
                assert_eq!(pose.at, [4, 2]);
                assert!(pose.push.is_none());
                assert_eq!(&read.grid[2][3..5], ".#");
                assert!(
                    read.events
                        .iter()
                        .any(|e| e.feature.as_deref() == Some("spike"))
                );
            } else {
                assert_eq!(pose.at, a);
                assert_eq!(pose.push.unwrap().ticks, n);
                assert_eq!(&read.grid[2][3..5], "#.");
            }
        }
    }
    assert_eq!(w.rules.map.features.spikes[0].at, a);
    assert_eq!(w.rules.digest(), expected);
}

#[test]
fn generated_boards_expose_the_complete_public_state() {
    let mut r = Rules::default();
    for seed in 0..64 {
        r.select_mosaic(seed).unwrap();
        let w = World::new(r.clone(), seed, 0);
        let line = serde_json::json!({"type":"hello","protocol":1,"rules":r});
        let FromHost::Hello { rules } = serde_json::from_value(line).unwrap() else {
            panic!()
        };
        assert_eq!(rules.map, r.map);
        for seat in 0..2 {
            let s = State::read(&w, seat, vec![], vec![]);
            assert_eq!(s.features, Some(r.map.features.state()));
            assert_eq!(s.grid.len(), r.height as usize);
            for (y, row) in s.grid.iter().enumerate() {
                assert_eq!(row.len(), r.width as usize);
                for (x, c) in row.chars().enumerate() {
                    let t = w.tile([x as i32, y as i32]);
                    assert_eq!(c, if t == Tile::Wall { '~' } else { t.glyph() });
                }
            }
        }
    }
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Act {
    pub tick: u32,
    #[serde(rename = "move")]
    pub dir: Dir,
    pub alt: Option<Dir>,
    pub bomb: bool,
    #[serde(default)]
    pub note: String,
}
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FromBot {
    Ready { name: String, version: String },
    Act(Act),
}
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FromHost {
    Hello { rules: Rules },
    Round {},
    State(State),
    RoundEnd {},
    MatchEnd {},
}
#[derive(Clone, Debug, Deserialize)]
pub struct Bot {
    pub name: String,
    pub command: Vec<String>,
    pub author: String,
    pub version: String,
    #[serde(skip)]
    pub folder: std::path::PathBuf,
}
impl Bot {
    pub fn read(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path.join("bot.toml")).map_err(|e| e.to_string())?;
        let mut b: Self = toml::from_str(&text).map_err(|e| e.to_string())?;
        if b.command.is_empty() {
            return Err("Empty command".into());
        }
        b.folder = std::path::absolute(path).map_err(|e| e.to_string())?;
        Ok(b)
    }
}
pub fn discover() -> Vec<Bot> {
    #[derive(Deserialize)]
    struct Local {
        folders: Vec<std::path::PathBuf>,
    }
    let mut paths = vec![];
    if let Ok(entries) = std::fs::read_dir("bots") {
        paths.extend(entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()));
    }
    match std::fs::read_to_string("bots.local.toml") {
        Ok(s) => match toml::from_str::<Local>(&s) {
            Ok(l) => paths.extend(l.folders),
            Err(e) => report(&format!("bots.local.toml ignored: {e}")),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => report(&format!("bots.local.toml ignored: {e}")),
    }
    paths.sort();
    paths
        .into_iter()
        .filter_map(|p| {
            Bot::read(&p)
                .map_err(|e| report(&format!("Bot {} ignored: {e}", p.display())))
                .ok()
        })
        .collect()
}
/// Tell the operator. The game has no console, so a file gets a copy.
pub fn report(text: &str) {
    use std::io::Write;
    eprintln!("{text}");
    let _ = std::fs::create_dir_all("logs");
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("logs/host.log")
    {
        let _ = writeln!(f, "{text}");
    }
}

#[cfg(test)]
mod map_tests {
    use super::*;

    #[test]
    fn lines_travel_only_with_the_static_layout() {
        let mut r = Rules::default();
        r.map.id = "test".into();
        r.map.features.lines.push(bomber_core::Edge {
            at: [3, 0],
            dir: bomber_core::Dir::Right,
            len: 11,
        });
        let rules = serde_json::to_value(&r).unwrap();
        assert_eq!(rules["map"]["features"]["lines"][0]["len"], 11);
        let s = State::read(&World::new(r, 3, 0), 0, vec![], vec![]);
        let state = serde_json::to_value(s).unwrap();
        assert_eq!(state["features"], serde_json::json!({}));
    }

    #[test]
    fn a_bay_is_distinct_from_a_throwable_post() {
        let mut r = Rules::default();
        r.map.id = "test".into();
        r.map.layout[0].replace_range(4..5, "~");
        r.map.layout[10].replace_range(8..9, "~");
        let w = World::new(r, 55, 0);
        let s = State::read(&w, 0, vec![], vec![]);
        assert_eq!(s.grid[0].as_bytes()[4], b'~');
        assert_eq!(s.grid[10].as_bytes()[8], b'~');
        assert_eq!(s.grid[1].as_bytes()[1], b'#');
    }

    #[test]
    fn screen_poses_are_in_layout_order_and_do_not_mutate_the_opening() {
        let mut r = Rules::default();
        r.map.id = "test".into();
        r.map.features.screens.push(bomber_core::Screen {
            at: [2, 0],
            pillar: [1, 1],
            dir: Dir::Left,
            left: 0,
        });
        let mut w = World::new(r, 22, 0);
        w.features.screens[0].dir = Dir::Down;
        w.features.screens[0].left = 8;
        let json = serde_json::to_value(State::read(&w, 0, vec![], vec![])).unwrap();
        assert_eq!(
            json["features"]["screens"],
            serde_json::json!([{"dir":"down","left":8}])
        );
        let opening = serde_json::to_value(&w.rules.map.features).unwrap();
        assert_eq!(opening["screens"][0]["dir"], "left");
        assert!(opening["screens"][0].get("left").is_none());
    }
    #[test]
    fn only_map_interactions_identify_a_feature() {
        let mut w = World::new(Rules::default(), 71, 0);
        w.step(&[Action {
            bomb: true,
            ..Action::default()
        }]);
        let mut e = w.events[0].clone();
        let json = serde_json::to_value(&e).unwrap();
        assert!(json.get("feature").is_none());
        assert_eq!(serde_json::from_value::<Event>(json).unwrap(), e);
        e.kind = EventKind::Feature;
        e.feature = Some("bend".into());
        let json = serde_json::to_value(&e).unwrap();
        assert_eq!(json["kind"], "feature");
        assert_eq!(json["feature"], "bend");
        assert_eq!(serde_json::from_value::<Event>(json).unwrap(), e);
    }

    #[test]
    fn only_the_cell_and_remaining_ticks_are_public_until_impact() {
        for enabled in [false, true] {
            let r = Rules {
                eggs: enabled,
                ..Rules::default()
            };
            let mut w = World::new(r.clone(), 5, 0);
            for _ in 0..2220 {
                w.step(&[]);
            }
            let state = serde_json::to_value(State::read(&w, 0, vec![], w.events.clone())).unwrap();
            let tape = serde_json::to_value(replay::Replay::new(5, &r)).unwrap();
            assert_eq!(tape.get("eggs").is_some(), enabled);
            assert_eq!(
                serde_json::from_value::<replay::Replay>(tape).unwrap().eggs,
                enabled
            );
            if enabled {
                let at = w.eggs[0].at;
                assert_eq!(
                    state["eggs"],
                    serde_json::json!([{"x":at[0],"y":at[1],"left":180}])
                );
                assert_eq!(state["events"][0]["kind"], "egg_warning");
                assert!(state["events"][0]["item"].is_null());
            } else {
                assert!(state.get("eggs").is_none());
                assert!(
                    serde_json::from_value::<State>(state)
                        .unwrap()
                        .eggs
                        .is_none()
                );
            }
        }
    }

    #[test]
    fn optional_fields_keep_legacy_messages_and_tapes_unchanged() {
        for named in [false, true] {
            let mut r = Rules::default();
            if named {
                r.map.id = "test".into();
            }
            let rules = serde_json::to_value(&r).unwrap();
            assert_eq!(rules.get("map").is_some(), named);
            let w = World::new(r.clone(), 1, 0);
            let state = serde_json::to_value(State::read(&w, 0, vec![], vec![])).unwrap();
            assert_eq!(state.get("features").is_some(), named);
            let tape = serde_json::to_value(replay::Replay::new(1, &r)).unwrap();
            assert_eq!(tape.get("map").is_some(), named);
            assert!(tape.get("wide").is_none());
            assert_eq!(serde_json::from_value::<Rules>(rules).unwrap(), r);
            assert!(serde_json::from_value::<State>(state).is_ok());
            assert!(serde_json::from_value::<replay::Replay>(tape).is_ok());
        }
    }
}
