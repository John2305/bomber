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

/// Every save creates a separate drawing, including edits to an existing one.
pub fn save(board: &Blueprint) -> Result<String, String> {
    save_in(Path::new("maps"), board)
}

pub fn load(id: &str) -> Result<Blueprint, String> {
    load_in(Path::new("maps"), id)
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
            load_in(dir, &id).ok().map(|_| id)
        })
        .collect();
    ids.sort_unstable();
    ids
}

fn load_in(dir: &Path, id: &str) -> Result<Blueprint, String> {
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
    let board: Blueprint = toml::from_str(&text).map_err(|e| e.to_string())?;
    Rules::default().apply_blueprint(id, &board)?;
    Ok(board)
}

fn save_in(dir: &Path, board: &Blueprint) -> Result<String, String> {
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
