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
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wide: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub eggs: bool,
    pub seed: u64,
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
            wide: r.wide(),
            eggs: r.eggs,
            seed,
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
        let mut out = io::BufWriter::new(fs::File::create(&path)?);
        serde_json::to_writer(&mut out, self)?;
        io::Write::flush(&mut out)?;
        Ok(path)
    }
    pub fn read(path: &Path, r: &mut Rules) -> io::Result<(Self, usize)> {
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let meta: Vec<_> = name.split('-').collect();
        let mut rotation = 0;
        if meta.len() == 6 {
            rotation = meta[2].parse().unwrap_or_default();
            r.minutes = meta[3].parse().unwrap_or(r.minutes);
            r.fuse = meta[4].parse().unwrap_or(r.fuse);
            r.shrink = meta[5] == "1";
        }
        let replay: Self = serde_json::from_slice(&fs::read(path)?)?;
        r.eggs = replay.eggs;
        let id = replay.map.as_deref().unwrap_or("jungle");
        if r.map_id() != id || r.wide() != replay.wide {
            r.select_map(id, replay.wide).map_err(io::Error::other)?;
        }
        if replay.rules != checksum(r) {
            return Err(io::Error::other(
                "The replay was recorded with different rules",
            ));
        }
        Ok((replay, rotation))
    }
}
