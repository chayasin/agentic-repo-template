use rayon::prelude::*;
use std::fs::{self, DirEntry};
use std::path::Path;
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

fn indexed(name: &str) -> bool {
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
        path,
        mtime,
        size: i64::try_from(meta.len()).ok()?,
        indexed: indexed(name),
    })
}

fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_string()
    } else {
        format!("{folder}/{name}")
    }
}

fn walk_folder(root: &Path, folder: &str, skipped: &[String]) -> Tree {
    let Ok(read) = fs::read_dir(root.join(folder)) else {
        return Tree::default();
    };
    let mut here = Tree::default();
    let mut inner = Vec::new();
    let mut files = Vec::new();
    for dirent in read.flatten() {
        let name = dirent.file_name().to_string_lossy().into_owned();
        if skipped.contains(&name) {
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
        .map(|f| walk_folder(root, f, skipped))
        .collect();
    here.folders.extend(inner);
    for tree in nested {
        here.files.extend(tree.files);
        here.folders.extend(tree.folders);
    }
    here
}

pub fn walk(root: &Path, skipped: &[String]) -> Tree {
    let mut tree = walk_folder(root, "", skipped);
    tree.files.par_sort_unstable_by(|a, b| a.path.cmp(&b.path));
    tree.folders.sort_unstable();
    tree
}
