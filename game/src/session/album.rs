//! An arena archive contains display names, results and local replay names only.
//! A new score sheet is appended after each match, leaving older sheets intact.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const VERSION: u32 = 1;
const MAX_ROUNDS: usize = 256;
const MAX_SHEET: u64 = 2 * 1024 * 1024;
const MAX_REPLAY: u64 = 32 * 1024 * 1024;
// A truncated TOML document can still parse as an album with fewer matches.
const END: &str = "\n# End of score sheet\n";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Album {
    version: u32,
    pub entrants: Vec<String>,
    pub knockout: bool,
    pub target: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duel_minutes: Option<u32>,
    pub maps: Vec<String>,
    pub bouts: Vec<Bout>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Bout {
    pub players: [usize; 2],
    pub score: [u32; 2],
    pub map: String,
    pub rounds: Vec<String>,
    pub forfeit: bool,
}

impl Album {
    pub(crate) fn new(
        entrants: Vec<String>,
        knockout: bool,
        target: u32,
        maps: Vec<String>,
    ) -> Self {
        Self {
            version: VERSION,
            entrants,
            knockout,
            target,
            duel_minutes: None,
            maps,
            bouts: Vec::new(),
        }
    }

    fn valid(&self) -> bool {
        let n = self.entrants.len();
        if self.version != VERSION
            || !(3..=8).contains(&n)
            || !(1..=5).contains(&self.target)
            || self
                .duel_minutes
                .is_some_and(|m| self.target != 1 || !matches!(m, 2 | 3 | 5))
            || !(1..=256).contains(&self.maps.len())
            || !self.maps.iter().all(|m| map_id(m))
            || self.entrants.iter().any(|s| {
                s.len() > 256
                    || s.trim().is_empty()
                    || s.contains(['/', '\\', ':'])
                    || s.chars().any(char::is_control)
            })
        {
            return false;
        }
        let limit = if self.knockout {
            n - 1
        } else {
            n * (n - 1) / 2
        };
        self.bouts.len() <= limit
            && self.bouts.iter().all(|b| {
                let [a, opponent] = b.players;
                let [left, right] = b.score;
                // Pixel jungle and jungle share the same replay directory.
                let board = match b.map.as_str() {
                    "jungle_pixel" => "jungle",
                    id => id,
                };
                a < n
                    && opponent < n
                    && a != opponent
                    && if let Some(minutes) = self.duel_minutes {
                        // Even an immediate KO still needs a two-second return.
                        left.max(right) <= 1 + 30 * (minutes + 1)
                            && b.rounds.len() <= 1 && (!b.forfeit || left != right)
                    } else {
                        left != right && left.max(right) == self.target
                    }
                    && self.maps.contains(&b.map)
                    // A failed replay save must not lose the match result.
                    && b.rounds.len() <= MAX_ROUNDS
                    && b.rounds.iter().all(|r| replay_board(r) == Some(board))
            })
    }
}

fn map_id(id: &str) -> bool {
    (1..=96).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

// Replay::save writes at most one board directory and six numeric fields.
// Validate the portable spelling before letting the OS interpret any path.
fn replay_board(name: &str) -> Option<&str> {
    if name.len() > 192 {
        return None;
    }
    let (board, file) = name.split_once('/').unwrap_or(("jungle", name));
    let stem = file.strip_suffix(".json")?;
    if !map_id(board) || !stem.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
        return None;
    }
    let mut parts = stem.split('-');
    parts.next()?.parse::<u32>().ok()?;
    parts.next()?.parse::<u64>().ok()?;
    let rotation = parts.next()?.parse::<usize>().ok()?;
    let minutes = parts.next()?.parse::<u32>().ok()?;
    let fuse = parts.next()?.parse::<u32>().ok()?;
    (rotation < usize::MAX
        && minutes > 0
        && fuse > 0
        && matches!(parts.next(), Some("0" | "1"))
        && parts.next().is_none())
    .then_some(board)
}

fn plain(path: &Path) -> io::Result<fs::Metadata> {
    let meta = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Junctions and other reparse points can also redirect a lookup.
        if meta.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("Unexpected archive reparse point"));
        }
    }
    if meta.is_symlink() {
        return Err(io::Error::other("Unexpected archive link"));
    }
    Ok(meta)
}

// Walk from the root down, so no child is accessed through a linked parent.
fn directory(path: &Path, create: bool) -> Result<(), String> {
    let chain: Vec<_> = path
        .ancestors()
        .filter(|p| !p.as_os_str().is_empty())
        .collect();
    for dir in chain.into_iter().rev() {
        let mut meta = plain(dir);
        if create && matches!(&meta, Err(e) if e.kind() == io::ErrorKind::NotFound) {
            if let Err(e) = fs::create_dir(dir)
                && e.kind() != io::ErrorKind::AlreadyExists
            {
                return Err(e.to_string());
            }
            meta = plain(dir);
        }
        if !meta.map_err(|e| e.to_string())?.is_dir() {
            return Err("Expected an archive directory".into());
        }
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub(crate) struct Shelf {
    pub id: String,
    dir: PathBuf,
}

impl Shelf {
    pub(crate) fn create(root: &Path) -> Result<Self, String> {
        let arena = root.join("arena");
        directory(&arena, true)?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        for stamp in now..now + 1024 {
            let id = stamp.to_string();
            let dir = arena.join(&id);
            match fs::create_dir(&dir) {
                Ok(()) => return Ok(Self { id, dir }),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        Err("Could not reserve a new arena directory".into())
    }

    pub(crate) fn root(&self) -> PathBuf {
        self.dir.clone()
    }

    pub(crate) fn list(root: &Path) -> Vec<Self> {
        let arena = root.join("arena");
        if directory(&arena, false).is_err() {
            return vec![];
        }
        let Ok(entries) = fs::read_dir(arena) else {
            return vec![];
        };
        let mut shelves = vec![];
        for entry in entries.flatten() {
            let Ok(id) = entry.file_name().into_string() else {
                continue;
            };
            if !(1..=24).contains(&id.len()) || !id.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let shelf = Self {
                id,
                dir: entry.path(),
            };
            if shelf.sheets().is_ok_and(|v| !v.is_empty()) {
                shelves.push(shelf);
            }
        }
        shelves.sort_by(|a, b| b.id.len().cmp(&a.id.len()).then_with(|| b.id.cmp(&a.id)));
        shelves
    }

    fn sheets(&self) -> Result<Vec<u64>, String> {
        directory(&self.dir, false)?;
        let mut numbers = vec![];
        for entry in fs::read_dir(&self.dir)
            .map_err(|e| e.to_string())?
            .flatten()
        {
            let name = entry.file_name();
            if let Some(stem) = name
                .to_str()
                .and_then(|s| s.strip_prefix("score-"))
                .and_then(|s| s.strip_suffix(".toml"))
                && let Ok(n) = stem.parse::<u64>()
                && n.to_string() == stem
            {
                numbers.push(n);
            }
        }
        numbers.sort_unstable();
        Ok(numbers)
    }

    pub(crate) fn write(&self, album: &Album) -> Result<(), String> {
        if !album.valid() {
            return Err("Invalid arena results".into());
        }
        let mut text = toml::to_string(album).map_err(|e| e.to_string())?;
        text.push_str(END);
        if text.len() as u64 > MAX_SHEET {
            return Err("Arena score sheet is too large".into());
        }
        let mut last = self.sheets()?.pop().unwrap_or_default();
        loop {
            last = last.checked_add(1).ok_or("No more score sheet numbers")?;
            match fs::File::create_new(self.dir.join(format!("score-{last}.toml"))) {
                Ok(mut file) => {
                    return file
                        .write_all(text.as_bytes())
                        .and_then(|_| file.sync_all())
                        .map_err(|e| e.to_string());
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
    }

    pub(crate) fn read(&self) -> Result<Album, String> {
        for n in self.sheets()?.into_iter().rev() {
            let path = self.dir.join(format!("score-{n}.toml"));
            if !plain(&path).is_ok_and(|m| m.is_file() && m.len() <= MAX_SHEET) {
                continue;
            }
            let mut text = String::new();
            if let Ok(file) = fs::File::open(path)
                && let Ok(bytes) = file.take(MAX_SHEET + 1).read_to_string(&mut text)
                && bytes as u64 <= MAX_SHEET
                && let Some(body) = text.strip_suffix(END)
                && let Ok(album) = toml::from_str::<Album>(body)
                && album.valid()
            {
                return Ok(album);
            }
        }
        Err("No complete arena score sheet".into())
    }

    pub(crate) fn relative(&self, path: &Path) -> Result<String, String> {
        let base = std::path::absolute(&self.dir).map_err(|e| e.to_string())?;
        let rel = path
            .strip_prefix(&self.dir)
            .or_else(|_| path.strip_prefix(&base))
            .unwrap_or(path);
        let name = rel.to_str().ok_or("Invalid replay name")?;
        let name = name.replace(std::path::MAIN_SEPARATOR, "/");
        self.replay(&name)?;
        Ok(name)
    }

    pub(crate) fn replay(&self, name: &str) -> Result<PathBuf, String> {
        replay_board(name).ok_or("Invalid arena replay name")?;
        let path = self.dir.join(name);
        directory(
            path.parent().ok_or("Invalid arena replay directory")?,
            false,
        )?;
        let meta = plain(&path).map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.len() > MAX_REPLAY {
            return Err("Invalid arena replay file".into());
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomber_core::Rules;
    use bomber_protocol::replay::Replay;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let base = Path::new("replays/check");
            directory(base, true).unwrap();
            let tick = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let i = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = base.join(format!("album-{}-{tick}-{i}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            if directory(&self.0, false).is_ok()
                && let Ok(base) = fs::canonicalize("replays/check")
                && let Ok(path) = fs::canonicalize(&self.0)
                && path.parent() == Some(base.as_path())
                && path.file_name() == self.0.file_name()
            {
                fs::remove_dir_all(path).unwrap();
            }
        }
    }

    fn sample() -> Album {
        let mut album = Album::new(
            vec!["One".into(), "二".into(), "三号".into()],
            false,
            2,
            vec!["jungle_pixel".into(), "rooftops_wide".into()],
        );
        album.bouts.push(Bout {
            players: [0, 1],
            score: [2, 1],
            map: "jungle_pixel".into(),
            rounds: vec![],
            forfeit: false,
        });
        album
    }

    #[test]
    fn new_sheets_never_replace_old_ones_and_interrupted_saves_are_skipped() {
        let tmp = Scratch::new();
        let first = Shelf::create(&tmp.0).unwrap();
        let next = Shelf::create(&tmp.0).unwrap();
        assert_ne!(first.id, next.id);
        let mut album = sample();
        first.write(&album).unwrap();
        let original = first.root().join("score-1.toml");
        let before = fs::read(&original).unwrap();
        next.write(&album).unwrap();
        let list = Shelf::list(&tmp.0);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, next.id);
        assert_eq!(list[1].read().unwrap().entrants, album.entrants);
        album.bouts.push(Bout {
            players: [1, 2],
            score: [0, 2],
            map: "rooftops_wide".into(),
            rounds: vec![],
            forfeit: true,
        });
        let partial = first.root().join("score-2.toml");
        let body = toml::to_string(&album).unwrap();
        fs::write(&partial, &body).unwrap();
        assert_eq!(first.read().unwrap().bouts.len(), 1);
        first.write(&album).unwrap();
        assert_eq!(first.read().unwrap().bouts.len(), 2);
        assert_eq!(fs::read(&original).unwrap(), before);
        assert_eq!(fs::read_to_string(partial).unwrap(), body);
        fs::write(first.root().join("score-4.toml"), [0xff, 0]).unwrap();
        assert!(first.read().unwrap().bouts[1].forfeit);
    }

    #[test]
    fn real_replay_names_round_trip_without_the_install_path() {
        let tmp = Scratch::new();
        let shelf = Shelf::create(&tmp.0).unwrap();
        let mut album = sample();
        let rules = Rules::default();
        let mut record = Replay::new(u64::MAX, &rules);
        let path = record.save(&shelf.root(), &rules, 1, 2).unwrap();
        let name = shelf.relative(&path).unwrap();
        assert_eq!(shelf.replay(&name).unwrap(), path);
        assert_eq!(
            shelf
                .relative(&std::path::absolute(&path).unwrap())
                .unwrap(),
            name
        );
        album.bouts[0].rounds.push(name.clone());
        record.map = Some("rooftops".into());
        record.wide = true;
        let path = record.save(&shelf.root(), &rules, 2, 3).unwrap();
        let wide = shelf.relative(&path).unwrap();
        assert!(wide.starts_with("rooftops_wide/") && !wide.contains('\\'));
        assert_eq!(shelf.replay(&wide).unwrap(), path);
        album.bouts.push(Bout {
            players: [2, 0],
            score: [1, 2],
            map: "rooftops_wide".into(),
            rounds: vec![wide],
            forfeit: false,
        });
        shelf.write(&album).unwrap();
        fs::remove_file(path).unwrap();
        let saved = shelf.read().unwrap();
        assert_eq!(saved.bouts[0].rounds, [name]);
        assert!(shelf.replay(&saved.bouts[1].rounds[0]).is_err());
    }

    #[test]
    fn invalid_fields_and_foreign_paths_are_rejected() {
        let changes: &[fn(&mut Album)] = &[
            |a: &mut Album| a.version = 0,
            |a: &mut Album| a.entrants.clear(),
            |a: &mut Album| a.entrants.resize(9, "A".into()),
            |a: &mut Album| a.entrants[1] = "../command".into(),
            |a: &mut Album| a.target = 0,
            |a: &mut Album| a.target = 6,
            |a: &mut Album| a.maps.clear(),
            |a: &mut Album| a.maps.push("../elsewhere".into()),
            |a: &mut Album| a.bouts[0].map = "other".into(),
            |a: &mut Album| a.bouts[0].players = [1, 1],
            |a: &mut Album| a.bouts[0].players = [0, usize::MAX],
            |a: &mut Album| a.bouts[0].score = [2, 2],
            |a: &mut Album| a.bouts[0].score = [1, 0],
            |a: &mut Album| a.bouts[0].score = [u32::MAX, 1],
            |a: &mut Album| a.bouts[0].rounds = vec!["1-2-3-4-5-1.json".into(); MAX_ROUNDS + 1],
        ];
        for change in changes {
            let mut album = sample();
            change(&mut album);
            assert!(!album.valid());
        }
        for name in [
            "",
            "/1-2-3-4-5-1.json",
            "../1-2-3-4-5-1.json",
            "./1-2-3-4-5-1.json",
            "other/../1-2-3-4-5-1.json",
            "Z:/1-2-3-4-5-1.json",
            r"other\1-2-3-4-5-1.json",
            "other/file.json",
            "1-2-3-4-5-1.json:stream",
            "1-2-3-4-5-1.json.json",
            "1-2-3-4-5-2.json",
            "1-2-18446744073709551615-4-5-1.json",
        ] {
            assert_eq!(replay_board(name), None, "{name}");
        }
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn linked_replays_and_linked_board_directories_are_refused() {
        #[cfg(unix)]
        use std::os::unix::fs::{symlink as link_dir, symlink as link_file};
        #[cfg(windows)]
        use std::os::windows::fs::{symlink_dir as link_dir, symlink_file as link_file};

        let tmp = Scratch::new();
        let shelf = Shelf::create(&tmp.0).unwrap();
        let name = "1-2-3-4-5-1.json";
        let source = std::path::absolute(&tmp.0).unwrap();
        fs::write(source.join(name), "{}").unwrap();
        let linked = link_file(source.join(name), shelf.root().join(name));
        // Windows may require developer mode or a privilege for creating links.
        if cfg!(windows)
            && linked
                .as_ref()
                .is_err_and(|e| e.raw_os_error() == Some(1314))
        {
            return;
        }
        linked.unwrap();
        assert!(shelf.replay(name).is_err());
        link_dir(&source, shelf.root().join("board")).unwrap();
        assert!(shelf.replay(&format!("board/{name}")).is_err());
    }
}
