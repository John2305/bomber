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
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub duel: bool,
    #[serde(default)]
    pub board_revision: u8,
    pub seed: u64,
    /// Older recordings carry the rotation only in the filename.
    #[serde(default, skip_serializing)]
    rotation: Option<u32>,
    /// Checksum of the rules the round was played with.
    #[serde(default)]
    pub rules: String,
    pub actions: Vec<Vec<Action>>,
}
pub const OLD_MAP: &str = "This replay uses an older map. Open it with v1.1.0.";
pub const OLD_MAP_V2: &str = "This replay uses an older map. Open it with v2.0.0.";
const BOARD_REVISION: u8 = 2;

// Revision zero was also used in 2.0 for the four unchanged boards.
// Check this before trying to load a possibly removed map or drawing.
fn older_player(revision: u8, id: &str, wide: bool) -> Option<&'static str> {
    match revision {
        0 if matches!(id, "jungle" | "jungle_pixel" | "letterpress")
            || id == "rooftops" && !wide =>
        {
            Some(OLD_MAP_V2)
        }
        0 => Some(OLD_MAP),
        1 => Some(OLD_MAP_V2),
        _ => None,
    }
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
            duel: r.duel,
            board_revision: BOARD_REVISION,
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
        let replay: Self = match serde_json::from_slice(&bytes) {
            Ok(t) => t,
            // Older drawings may contain stamps no longer accepted by the
            // simulator. Read only their envelope to explain the mismatch.
            Err(error) => {
                #[derive(Deserialize)]
                struct Envelope {
                    map: String,
                    #[serde(default)]
                    board_revision: u8,
                }
                if let Ok(meta) = serde_json::from_slice::<Envelope>(&bytes)
                    && (meta.map == "mosaic" || mosaic::custom_id(&meta.map))
                    && let Some(player) = older_player(meta.board_revision, &meta.map, false)
                {
                    return Err(io::Error::other(player));
                }
                return Err(error.into());
            }
        };
        let id = replay.map.as_deref().unwrap_or("jungle");
        if let Some(player) = older_player(replay.board_revision, id, replay.wide) {
            return Err(io::Error::other(player));
        }
        if replay.board_revision != BOARD_REVISION {
            return Err(invalid("map revision"));
        }
        if replay.seed != seed {
            return Err(invalid("seed"));
        }
        if replay.rotation.is_some_and(|value| value != rotation) {
            return Err(invalid("rotation"));
        }
        // Commit only after all replay metadata and actions have checked out.
        let mut loaded = r.clone();
        loaded.minutes = meta[3].parse().map_err(|_| invalid("minutes"))?;
        loaded.fuse = meta[4].parse().map_err(|_| invalid("fuse"))?;
        loaded.shrink = match meta[5] {
            "0" => false,
            "1" => true,
            _ => return Err(invalid("shrink flag")),
        };
        loaded.eggs = replay.eggs;
        loaded.duel = replay.duel;
        if replay.duel && (!matches!(loaded.minutes, 2 | 3 | 5) || loaded.shrink) {
            return Err(invalid("duel settings"));
        }
        loaded.apply_duel_settings();
        if let Some(board) = &replay.board {
            if replay.wide {
                return Err(io::Error::other("A drawing has a single size"));
            }
            loaded
                .apply_blueprint(id, board)
                .map_err(io::Error::other)?;
        } else if loaded.map_id() != id || loaded.wide() != replay.wide {
            loaded
                .select_map(id, replay.wide)
                .map_err(io::Error::other)?;
        }
        if replay.rules != checksum(&loaded) {
            return Err(io::Error::other(
                "The replay was recorded with different rules",
            ));
        }
        let seats = loaded.spawns.len();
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
        *r = loaded;
        Ok((replay, rotation as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duel_replays_keep_the_live_score_and_clock() {
        use crate::State;
        let mut r = Rules::default();
        let original = World::new(r.clone(), 15, 0);
        for v in [
            serde_json::to_value(&r).unwrap(),
            serde_json::to_value(Replay::new(15, &r)).unwrap(),
            serde_json::to_value(State::read(&original, 0, vec![], vec![])).unwrap(),
        ] {
            assert!(v.get("duel").is_none());
        }
        r.duel = true;
        r.apply_duel_settings();
        let mut tape = Replay::new(15, &r);
        let mut w = World::new(r.clone(), 15, 1);
        for i in 0..780 {
            let pair = vec![
                Action {
                    bomb: i % 151 == 0,
                    ..Default::default()
                },
                Action::default(),
            ];
            w.step(&pair);
            tape.actions.push(pair);
        }
        let root = PathBuf::from(format!("logs/replay-duel-{}", std::process::id()));
        let path = tape.save(&root, &r, 1, 1).unwrap();
        let mut loaded = Rules::default();
        let (copy, side) = Replay::read(&path, &mut loaded).unwrap();
        let again = copy.run(&loaded, side);
        assert!(w.duel.unwrap().score[1] > 0);
        assert_eq!(w.duel, again.duel);
        for seat in 0..2 {
            let msg = serde_json::to_vec(&State::read(&w, seat, vec![], vec![])).unwrap();
            let decoded: State = serde_json::from_slice(&msg).unwrap();
            assert_eq!(decoded.duel, w.duel);
            assert_eq!(decoded.time_left, Some(w.duel.unwrap().left));
        }
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn every_old_opening_names_the_last_compatible_player() {
        let root = PathBuf::from(format!("logs/replay-revision-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let path = root.join("1-15-0-3-150-0.json");
        let rules = Rules::default();
        let mut loaded = rules.clone();
        let fresh = serde_json::to_value(Replay::new(15, &rules)).unwrap();
        assert_eq!(fresh["board_revision"], 2);
        for (id, wide, oldest) in [
            ("jungle", false, OLD_MAP_V2),
            ("jungle_pixel", false, OLD_MAP_V2),
            ("letterpress", false, OLD_MAP_V2),
            ("rooftops", false, OLD_MAP_V2),
            ("rooftops", true, OLD_MAP),
            ("post_office", false, OLD_MAP),
            ("mosaic", false, OLD_MAP),
            ("custom_sketch", false, OLD_MAP),
        ] {
            for (revision, message) in [(0, oldest), (1, OLD_MAP_V2)] {
                let mut json = fresh.clone();
                if revision == 0 {
                    json.as_object_mut().unwrap().remove("board_revision");
                } else {
                    json["board_revision"] = revision.into();
                }
                if id != "jungle" {
                    json["map"] = id.into();
                }
                json["wide"] = wide.into();
                if id == "mosaic" || mosaic::custom_id(id) {
                    json["board"] = serde_json::json!({"layout":[],"features":{"obsolete":[]}});
                }
                fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
                let error = Replay::read(&path, &mut loaded).err().unwrap();
                assert_eq!(error.to_string(), message, "{id} {revision}");
                assert_eq!(loaded, rules);
            }
        }
        let mut future = fresh;
        future["board_revision"] = (BOARD_REVISION + 1).into();
        fs::write(&path, serde_json::to_vec(&future).unwrap()).unwrap();
        let error = Replay::read(&path, &mut loaded).err().unwrap();
        assert!(error.to_string().contains("revision"));
        assert_eq!(loaded, rules);
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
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
