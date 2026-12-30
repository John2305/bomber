use bomber_core::*;
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
pub struct Replay {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board: Option<mosaic::Blueprint>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wide: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub eggs: bool,
    pub seed: u64,
    /// Older recordings carry the rotation only in the filename.
    #[serde(default, skip_serializing)]
    rotation: Option<u32>,
    /// Checksum of the rules the round was played with.
    #[serde(default)]
    pub rules: String,
    pub actions: Vec<Vec<Action>>,
}
fn checksum(r: &Rules) -> String {
    format!("{:016x}", r.digest())
}
impl Replay {
    pub fn new(seed: u64, r: &Rules) -> Self {
        Self {
            map: (r.map_id() != "jungle").then(|| r.map_id().to_owned()),
            board: r.blueprint(),
            wide: r.wide(),
            eggs: r.eggs,
            seed,
            rotation: None,
            rules: checksum(r),
            actions: vec![],
        }
    }
    pub fn run(&self, r: &Rules, rotation: usize) -> World {
        let mut w = World::new(r.clone(), self.seed, rotation);
        for actions in &self.actions {
            w.step(actions)
        }
        w
    }
    pub fn save(&self, root: &Path, r: &Rules, rotation: usize, round: u32) -> io::Result<PathBuf> {
        let rotation = u32::try_from(rotation).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "replay rotation exceeds the round counter",
            )
        })?;
        fs::create_dir_all(root)?;
        let name = format!(
            "{}-{}-{}-{}-{}-{}.json",
            round,
            self.seed,
            rotation,
            r.minutes,
            r.fuse,
            u8::from(r.shrink)
        );
        let path = if let Some(id) = &self.map {
            let dir = root.join(if self.wide {
                format!("{id}_wide")
            } else {
                id.clone()
            });
            fs::create_dir_all(&dir)?;
            dir.join(name)
        } else {
            root.join(name)
        };
        // A repeated seed must never truncate a round from another run.
        let mut out = io::BufWriter::new(fs::File::create_new(&path)?);
        #[derive(Serialize)]
        struct Recording<'a> {
            rotation: u32,
            #[serde(flatten)]
            tape: &'a Replay,
        }
        serde_json::to_writer(
            &mut out,
            &Recording {
                rotation,
                tape: self,
            },
        )?;
        io::Write::flush(&mut out)?;
        Ok(path)
    }
    pub fn read(path: &Path, r: &mut Rules) -> io::Result<(Self, usize)> {
        let bytes = fs::read(path)?;
        let invalid = |field: &str| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "invalid replay {field}: keep the original round-seed-rotation-minutes-fuse-shrink.json filename"
                ),
            )
        };
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let meta: Vec<_> = name.split('-').collect();
        if meta.len() != 6
            || meta
                .iter()
                .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(invalid("filename"));
        }
        meta[0].parse::<u32>().map_err(|_| invalid("round"))?;
        let seed = meta[1].parse::<u64>().map_err(|_| invalid("seed"))?;
        // Display sessions keep increasing the rotation between rounds, even
        // beyond the number of seats. Their round counter is a u32.
        let rotation = meta[2].parse::<u32>().map_err(|_| invalid("rotation"))?;
        let replay: Self = serde_json::from_slice(&bytes)?;
        if replay.seed != seed {
            return Err(invalid("seed"));
        }
        if replay.rotation.is_some_and(|value| value != rotation) {
            return Err(invalid("rotation"));
        }
        r.minutes = meta[3].parse().map_err(|_| invalid("minutes"))?;
        r.fuse = meta[4].parse().map_err(|_| invalid("fuse"))?;
        r.shrink = match meta[5] {
            "0" => false,
            "1" => true,
            _ => return Err(invalid("shrink flag")),
        };
        r.eggs = replay.eggs;
        let id = replay.map.as_deref().unwrap_or("jungle");
        if matches!(id, "treasure" | "sweep")
            && (r.minutes != 3 || r.shrink || replay.wide || replay.eggs)
        {
            return Err(invalid("objective board settings"));
        }
        if let Some(board) = &replay.board {
            if replay.wide {
                return Err(io::Error::other("A drawing has a single size"));
            }
            r.apply_blueprint(id, board).map_err(io::Error::other)?;
        } else if r.map_id() != id || r.wide() != replay.wide {
            r.select_map(id, replay.wide).map_err(io::Error::other)?;
        }
        if replay.rules != checksum(r) {
            return Err(io::Error::other(
                "The replay was recorded with different rules",
            ));
        }
        let seats = r.spawns.len();
        if (rotation as usize)
            .checked_add(seats.saturating_sub(1))
            .is_none()
        {
            return Err(invalid("rotation"));
        }
        if let Some((tick, actions)) = replay
            .actions
            .iter()
            .enumerate()
            .find(|(_, row)| row.len() != seats)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "tick {tick}: expected {seats} player actions, found {}",
                    actions.len()
                ),
            ));
        }
        Ok((replay, rotation as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objective_observations_match_the_replayed_world_after_a_refill() {
        use crate::State;
        use bomber_core::{Dir, Goal};
        let mut r = Rules::default();
        let classic = World::new(r.clone(), 15, 0);
        let old = serde_json::to_value(State::read(&classic, 0, vec![], vec![])).unwrap();
        assert!(old.get("objective").is_none());
        assert!(
            serde_json::from_value::<State>(old)
                .unwrap()
                .objective
                .is_none()
        );
        r.map.id = "treasure".into();
        r.map.theme = r.map.id.clone();
        r.map.layout = vec!["_".repeat(13); 11];
        r.boxes = 0;
        r.egg_pairs = 0;
        r.per_half.fill(0);
        r.map.goal = Some(Goal::Treasure {
            target: 22,
            refill: 180,
            starts: [[1, 0], [2, 2], [4, 2]],
        });
        r.apply_goal_settings();
        r.validate().unwrap();
        let json = serde_json::to_value(&r).unwrap();
        assert_eq!(json["map"]["goal"]["kind"], "treasure");
        assert_eq!(serde_json::from_value::<Rules>(json).unwrap(), r);
        let mut w = World::new(r.clone(), 15, 1);
        let mut tape = Replay::new(15, &r);
        for tick in 0..400 {
            let mut row = vec![Action::default(); 2];
            if tick < 14 {
                row[1].dir = Dir::Right;
            }
            w.step(&row);
            tape.actions.push(row);
        }
        assert_eq!(w.objective.as_ref().unwrap().score, [0, 1]);
        let replay = tape.run(&r, 1);
        for seat in 0..2 {
            let obs = State::read(&w, seat, vec![], vec![]);
            let msg = serde_json::to_string(&obs).unwrap();
            assert_eq!(
                serde_json::from_str::<State>(&msg).unwrap().objective,
                replay.objective
            );
        }
        assert!(r.blueprint().is_none());
        assert_eq!(tape.map.as_deref(), Some("treasure"));
    }

    #[test]
    fn reject_extra_or_missing_seats_and_keep_existing_files() {
        let root = PathBuf::from(format!("logs/replay-shape-{}", std::process::id()));
        fs::create_dir_all("logs").unwrap();
        fs::create_dir(&root).unwrap();
        let mut rules = Rules::default();
        let mut replay = Replay::new(42, &rules);
        replay.actions.push(vec![Action::default(); 2]);
        let original = replay.save(&root, &rules, 1, 1).unwrap();
        let bytes = fs::read(&original).unwrap();
        replay.actions[0].push(Action {
            forfeit: true,
            ..Action::default()
        });
        let conflict = replay.save(&root, &rules, 1, 1).unwrap_err();
        assert_eq!(conflict.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&original).unwrap(), bytes);
        assert_eq!(Replay::read(&original, &mut rules).unwrap().1, 1);
        for seats in [3, 1, 0] {
            replay.actions[0].truncate(seats);
            let path = replay.save(&root, &rules, 1, seats as u32 + 2).unwrap();
            let error = Replay::read(&path, &mut rules).err().unwrap();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
            assert!(error.to_string().contains("tick 0"));
            fs::remove_file(path).unwrap();
        }
        fs::remove_file(original).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn filenames_carry_the_original_controls_and_must_agree_with_the_tape() {
        let root = PathBuf::from(format!("logs/replay-name-{}", std::process::id()));
        fs::create_dir_all("logs").unwrap();
        fs::create_dir(&root).unwrap();
        let mut rules = Rules::default();
        let replay = Replay::new(7, &rules);
        let path = replay.save(&root, &rules, 3, 4).unwrap();
        let name = path.file_name().unwrap().to_str().unwrap();
        let mut parts = name.split('-').collect::<Vec<_>>();
        assert_eq!(Replay::read(&path, &mut rules).unwrap().1, 3);
        for (i, value) in [
            (0, "bad"),
            (1, "8"),
            (2, "oops"),
            (2, "4294967296"),
            (2, "0"),
            (3, ""),
            (4, "bad"),
            (5, "9.json"),
        ] {
            let old = std::mem::replace(&mut parts[i], value);
            let edited = root.join(parts.join("-"));
            fs::copy(&path, &edited).unwrap();
            let msg = Replay::read(&edited, &mut rules).err().unwrap().to_string();
            assert!(msg.contains("original"), "{msg}");
            fs::remove_file(edited).unwrap();
            parts[i] = old;
        }
        let renamed = root.join("renamed.json");
        fs::copy(&path, &renamed).unwrap();
        assert!(Replay::read(&renamed, &mut rules).is_err());
        fs::remove_file(renamed).unwrap();
        // Tapes before rotation was stored must still open by their original name.
        fs::write(&path, serde_json::to_vec(&replay).unwrap()).unwrap();
        assert_eq!(Replay::read(&path, &mut rules).unwrap().1, 3);
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
