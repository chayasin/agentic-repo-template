use rayon::prelude::*;
use std::collections::HashSet;
use std::fs::{self, DirEntry};
use std::path::Path;
use std::process::Command;
use std::time::UNIX_EPOCH;

pub struct Entry {
    pub path: String,
    pub mtime: i64,
    pub size: i64,
    pub indexed: bool,
}

#[derive(Default)]
pub struct Tree {
    pub files: Vec<Entry>,
    pub folders: Vec<String>,
}

const INDEXED: [&str; 5] = ["md", "ts", "tsx", "rs", "json"];
const SKIPPED_FILES: [&str; 3] = ["bun.lock", "package-lock.json", "Cargo.lock"];

fn indexed(path: &str, name: &str) -> bool {
    if path == crate::settings::SETTINGS_PATH {
        return true;
    }
    let ext = Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    INDEXED.contains(&ext) && !SKIPPED_FILES.contains(&name)
}

fn file_entry(dirent: &DirEntry, path: String, name: &str) -> Option<Entry> {
    let meta = dirent.metadata().ok()?;
    let nanos = meta
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_nanos();
    let mtime = i64::try_from(nanos).ok()?;
    Some(Entry {
        indexed: indexed(&path, name),
        path,
        mtime,
        size: i64::try_from(meta.len()).ok()?,
    })
}

fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_string()
    } else {
        format!("{folder}/{name}")
    }
}

fn ignored(root: &Path) -> HashSet<String> {
    let out = Command::new("git")
        .args([
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
            "-z",
        ])
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .output();
    match out {
        Ok(o) if o.status.success() => o
            .stdout
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| String::from_utf8_lossy(p).trim_end_matches('/').to_owned())
            .collect(),
        _ => HashSet::new(),
    }
}

struct Skip<'a> {
    names: &'a [String],
    ignored: HashSet<String>,
}

fn walk_folder(root: &Path, folder: &str, skip: &Skip) -> Tree {
    let Ok(read) = fs::read_dir(root.join(folder)) else {
        return Tree::default();
    };
    let mut here = Tree::default();
    let mut inner = Vec::new();
    let mut files = Vec::new();
    for dirent in read.flatten() {
        let name = dirent.file_name().to_string_lossy().into_owned();
        if skip.names.contains(&name) || skip.ignored.contains(&join(folder, &name)) {
            continue;
        }
        match dirent.file_type() {
            Ok(t) if t.is_dir() => inner.push(join(folder, &name)),
            Ok(t) if t.is_file() => files.push((dirent, name)),
            _ => {}
        }
    }
    here.files = files
        .par_iter()
        .filter_map(|(d, name)| file_entry(d, join(folder, name), name))
        .collect();
    let nested: Vec<Tree> = inner
        .par_iter()
        .map(|f| walk_folder(root, f, skip))
        .collect();
    here.folders.extend(inner);
    for tree in nested {
        here.files.extend(tree.files);
        here.folders.extend(tree.folders);
    }
    here
}

pub fn walk(root: &Path, skipped: &[String]) -> Tree {
    let skip = Skip {
        names: skipped,
        ignored: ignored(root),
    };
    let mut tree = walk_folder(root, "", &skip);
    tree.files.par_sort_unstable_by(|a, b| a.path.cmp(&b.path));
    tree.folders.sort_unstable();
    tree
}
