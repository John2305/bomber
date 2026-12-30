//! Player drawings live in maps/, separate from the built-in boards.
use crate::Rules;
use crate::mosaic::{Blueprint, custom_id};
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Write};
use std::path::Path;

const MAX_BYTES: u64 = 64 * 1024;

/// Only offer playable drawings. One broken file must not hide its neighbors.
pub fn installed() -> Vec<String> {
    installed_in(Path::new("maps"))
}

/// Allow a player to open an older drawing whose other mechanism was retired.
pub fn editable() -> Vec<String> {
    list_in(Path::new("maps"), true)
}

pub fn needs_partner(board: &Blueprint) -> bool {
    let f = &board.features;
    !f.lines.is_empty()
        && f.breeze.is_none()
        && f.prisms.is_empty()
        && f.grooves.is_empty()
        && f.spray.is_none()
}

pub fn check_pair(board: &Blueprint) -> Result<(), String> {
    if needs_partner(board) {
        return Err("Combine a kite line with another mechanism".into());
    }
    Ok(())
}

/// Every save creates a separate drawing, including edits to an existing one.
pub fn save(board: &Blueprint) -> Result<String, String> {
    save_in(Path::new("maps"), board)
}

pub fn load(id: &str) -> Result<Blueprint, String> {
    load_in(Path::new("maps"), id)
}

/// Report any changes made while importing a drawing, without writing the file.
pub fn load_with_notice(id: &str) -> Result<(Blueprint, bool), String> {
    import(Path::new("maps"), id)
}

fn name(id: &str) -> Result<&str, String> {
    if !custom_id(id) {
        return Err("Invalid drawing ID".into());
    }
    let name = &id["custom_".len()..];
    if matches!(name, "con" | "prn" | "aux" | "nul")
        || matches!(
            name.as_bytes(),
            [b'c', b'o', b'm', b'1'..=b'9'] | [b'l', b'p', b't', b'1'..=b'9']
        )
    {
        return Err("Reserved drawing name".into());
    }
    Ok(name)
}

fn metadata(path: &Path) -> Result<fs::Metadata, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if meta.is_symlink() {
        return Err("Linked drawings and folders are not supported".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Junctions can redirect the entire maps directory.
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err("Redirected drawings and folders are not supported".into());
        }
    }
    Ok(meta)
}

fn check_dir(dir: &Path) -> Result<(), String> {
    if !metadata(dir)?.is_dir() {
        return Err("Expected a maps directory".into());
    }
    Ok(())
}

fn installed_in(dir: &Path) -> Vec<String> {
    list_in(dir, false)
}

fn list_in(dir: &Path, editing: bool) -> Vec<String> {
    if check_dir(dir).is_err() {
        return Vec::new();
    }
    let Ok(files) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut ids: Vec<_> = files
        .flatten()
        .filter_map(|file| {
            let filename = file.file_name();
            let stem = filename.to_str()?.strip_suffix(".toml")?;
            let id = format!("custom_{stem}");
            let (drawing, _) = import(dir, &id).ok()?;
            (editing || !needs_partner(&drawing)).then_some(id)
        })
        .collect();
    ids.sort_unstable();
    ids
}

fn load_in(dir: &Path, id: &str) -> Result<Blueprint, String> {
    let (board, _) = import(dir, id)?;
    check_pair(&board)?;
    Ok(board)
}
fn import(dir: &Path, id: &str) -> Result<(Blueprint, bool), String> {
    let path = dir.join(format!("{}.toml", name(id)?));
    check_dir(dir)?;
    let meta = metadata(&path)?;
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return Err("Expected a drawing file of at most 64 KiB".into());
    }
    // Bound the read even if a different program is still writing the file.
    let mut text = String::new();
    let file = File::open(path).map_err(|e| e.to_string())?;
    let bytes = file
        .take(MAX_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if bytes as u64 > MAX_BYTES {
        return Err("Drawing exceeds 64 KiB".into());
    }
    // Keep the original supports, crate cells and floor. Old edge decorations
    // have no physics of their own in a newly loaded drawing.
    let mut raw: toml::Table = toml::from_str(&text).map_err(|e| e.to_string())?;
    let mut migrated = false;
    if let Some(f) = raw.get_mut("features").and_then(toml::Value::as_table_mut) {
        for key in ["cheese", "shutters", "screens", "curtains", "sorting"] {
            migrated |= f.remove(key).is_some();
        }
        if let Some(posts) = f.remove("spikes") {
            if f.contains_key("prisms") {
                return Err("Ambiguous post data".into());
            }
            let positions = posts
                .as_array()
                .ok_or("Expected a list of posts")?
                .iter()
                .map(|s| s.get("at").cloned().ok_or("Missing post position"))
                .collect::<Result<Vec<_>, _>>()?;
            f.insert("prisms".into(), toml::Value::Array(positions));
            migrated = true;
        }
    }
    let board: Blueprint = raw.try_into().map_err(|e: toml::de::Error| e.to_string())?;
    Rules::default().apply_blueprint(id, &board)?;
    Ok((board, migrated))
}

fn save_in(dir: &Path, board: &Blueprint) -> Result<String, String> {
    check_pair(board)?;
    Rules::default().apply_blueprint("custom_sketch_0001", board)?;
    let text = toml::to_string_pretty(board).map_err(|e| e.to_string())?;
    if text.len() as u64 > MAX_BYTES {
        return Err("Drawing exceeds 64 KiB".into());
    }
    match fs::create_dir(dir) {
        Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e.to_string()),
        _ => check_dir(dir)?,
    }
    for n in 1..=u32::MAX {
        let stem = format!("sketch_{n:04}");
        let path = dir.join(format!("{stem}.toml"));
        let mut file = match File::create_new(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        };
        if let Err(e) = file
            .write_all(text.as_bytes())
            .and_then(|_| file.sync_all())
        {
            drop(file);
            let _ = fs::remove_file(path);
            return Err(e.to_string());
        }
        return Ok(format!("custom_{stem}"));
    }
    Err("No drawing numbers left".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn with_folder(test: impl FnOnce(&Path)) {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "bomber-workshop-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        test(&root.join("maps"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn importing_an_old_drawing_keeps_its_original_bytes_and_ordinary_crates() {
        with_folder(|dir| {
            fs::create_dir(dir).unwrap();
            let path = dir.join("earlier.toml");
            let raw = r#"layout=["__#________","___________","___+_+_____","___________","___________","___________","_____+_+___","___________","________#__"]
[features]
spikes=[{at=[2,0],hold=24},{at=[8,8],hold=24}]
cheese=[[3,2],[7,6]]
shutters=[{at=[5,2],dir="left"},{at=[5,6],dir="right"}]
curtains=[{at=[4,1],dir="down",len=3}]
screens=[{at=[2,3],dir="right",len=2}]
sorting=[{at=[4,4]}]"#;
            fs::write(&path, raw).unwrap();
            let (drawing, converted) = import(dir, "custom_earlier").unwrap();
            assert!(converted);
            assert_eq!(drawing.features.prisms, [[2, 0], [8, 8]]);
            assert_eq!(&drawing.layout[2], "___+_+_____");
            assert_eq!(&drawing.layout[6], "_____+_+___");
            assert_eq!(installed_in(dir), ["custom_earlier"]);
            let saved = save_in(dir, &drawing).unwrap();
            assert_eq!(import(dir, &saved).unwrap(), (drawing, false));
            assert_eq!(fs::read_to_string(path).unwrap(), raw);
        });
    }

    #[test]
    fn a_drawing_left_with_only_a_cord_remains_editable() {
        use crate::paint::{Tool, paint};
        with_folder(|dir| {
            fs::create_dir(dir).unwrap();
            let path = dir.join("old.toml");
            let mut b = Blueprint {
                layout: vec!["_".repeat(11); 9],
                features: Default::default(),
            };
            paint(&mut b, Tool::Line, [3, 2], 1).unwrap();
            let mut raw = toml::to_string(&b).unwrap();
            raw.push_str("\n[[features.screens]]\nat = [3, 2]\ndir = \"right\"\nlen = 2\n");
            fs::write(&path, &raw).unwrap();
            let (mut drawing, notice) = import(dir, "custom_old").unwrap();
            assert!(notice && needs_partner(&drawing));
            assert_eq!(list_in(dir, true), ["custom_old"]);
            assert!(installed_in(dir).is_empty());
            assert!(save_in(dir, &drawing).is_err());
            paint(&mut drawing, Tool::Breeze, [2, 2], 1).unwrap();
            let id = save_in(dir, &drawing).unwrap();
            assert_eq!(installed_in(dir), [id]);
            assert_eq!(fs::read_to_string(path).unwrap(), raw);
        });
    }

    #[test]
    fn adding_spray_to_an_imported_map_preserves_old_posts_and_original_file() {
        use crate::paint::{Tool, paint};
        with_folder(|dir| {
            fs::create_dir(dir).unwrap();
            let path = dir.join("sketch_0001.toml");
            let raw = r#"layout=["__#________","___________","___________","___________","___________","___________","___________","___________","________#__"]
[features]
spikes=[{at=[2,0],hold=24},{at=[8,8],hold=24}]
grooves=[{at=[3,3],ends=["up","right"]},{at=[7,5],ends=["down","left"]}]"#;
            fs::write(&path, raw).unwrap();
            let (mut b, changed) = import(dir, "custom_sketch_0001").unwrap();
            assert!(changed);
            assert_eq!(b.features.grooves.len(), 2);
            paint(&mut b, Tool::Spray, [4, 3], 0).unwrap();
            assert!(save_in(dir, &b).is_err());
            assert_eq!(installed_in(dir), ["custom_sketch_0001"]);
            paint(&mut b, Tool::Spray, [3, 2], 1).unwrap();
            paint(&mut b, Tool::Spray, [4, 2], 2).unwrap();
            assert_eq!(b.features.prisms, [[2, 0], [8, 8]]);
            let saved = save_in(dir, &b).unwrap();
            assert_eq!(saved, "custom_sketch_0002");
            assert_eq!(import(dir, &saved).unwrap(), (b, false));
            assert_eq!(fs::read_to_string(path).unwrap(), raw);
        });
    }

    #[test]
    fn saves_are_independent_and_sorted() {
        with_folder(|dir| {
            let a = Blueprint::generate(12).unwrap();
            let b = Blueprint::generate(13).unwrap();
            assert!(installed_in(dir).is_empty());
            assert!(!dir.exists());
            let first = save_in(dir, &a).unwrap();
            assert_eq!(first, "custom_sketch_0001");
            let taken = dir.join("sketch_0002.toml");
            fs::write(&taken, "unfinished").unwrap();
            let second = save_in(dir, &b).unwrap();
            assert_eq!(second, "custom_sketch_0003");
            assert_eq!(fs::read_to_string(taken).unwrap(), "unfinished");
            assert_eq!(load_in(dir, &first).unwrap(), a);
            assert_eq!(load_in(dir, &second).unwrap(), b);
            fs::copy(dir.join("sketch_0003.toml"), dir.join("art.toml")).unwrap();
            assert_eq!(installed_in(dir), ["custom_art", &first, &second]);
        });
    }

    #[test]
    fn only_plain_portable_names_are_accepted() {
        for id in [
            "jungle",
            "custom_",
            "custom_../x",
            "custom_x\\y",
            "custom_a.toml",
            "custom_x_wide",
            "custom_con",
            "custom_nul",
            "custom_aux",
            "custom_prn",
            "custom_com1",
            "custom_lpt9",
        ] {
            assert!(name(id).is_err(), "{id}");
        }
        assert_eq!(name("custom_com11").unwrap(), "com11");
    }

    #[test]
    fn broken_files_are_never_offered_or_saved() {
        with_folder(|dir| {
            let mut board = Blueprint::generate(4).unwrap();
            let good = toml::to_string(&board).unwrap();
            board.layout[0].replace_range(..1, "#");
            assert!(save_in(dir, &board).is_err());
            assert!(!dir.exists());
            fs::create_dir(dir).unwrap();
            for text in [
                toml::to_string(&board).unwrap(),
                format!("theme = 'jungle'\n{good}"),
                format!("{good}\n#{}", " ".repeat(MAX_BYTES as usize)),
            ] {
                fs::write(dir.join("broken.toml"), text).unwrap();
                assert!(load_in(dir, "custom_broken").is_err());
                assert!(installed_in(dir).is_empty());
            }
        });
    }

    #[cfg(unix)]
    #[test]
    fn linked_files_and_folders_are_ignored() {
        use std::os::unix::fs::symlink;
        with_folder(|dir| {
            let board = Blueprint::generate(7).unwrap();
            let other = dir.with_file_name("other");
            let id = save_in(&other, &board).unwrap();
            symlink(&other, dir).unwrap();
            assert!(load_in(dir, &id).is_err());
            assert!(save_in(dir, &board).is_err());
            assert!(installed_in(dir).is_empty());
            fs::remove_file(dir).unwrap();
            fs::create_dir(dir).unwrap();
            symlink(other.join("sketch_0001.toml"), dir.join("alias.toml")).unwrap();
            assert!(load_in(dir, "custom_alias").is_err());
            assert!(installed_in(dir).is_empty());
        });
    }
}
