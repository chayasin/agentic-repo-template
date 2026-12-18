use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Doc {
    pub name: String,
    pub rel: String,
    pub value: Value,
}

pub struct Files {
    pub schemas: Vec<Doc>,
    pub fixtures: Vec<Doc>,
}

fn walk(dir: &Path, rel: &str, out: &mut Vec<(PathBuf, String)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<_> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let here = if rel.is_empty() {
            name.to_string()
        } else {
            format!("{rel}/{name}")
        };
        if path.is_dir() {
            walk(&path, &here, out);
        } else if path.extension().is_some_and(|x| x == "json") {
            out.push((path, here));
        }
    }
}

fn parse(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn folder(root: &Path, dir: &str, problems: &mut Vec<String>) -> Vec<Doc> {
    if !root.join(dir).is_dir() {
        problems.push(format!("{dir}: folder is missing"));
        return Vec::new();
    }
    let mut found = Vec::new();
    walk(&root.join(dir), "", &mut found);
    let mut docs = Vec::new();
    for (path, rel) in found {
        let name = format!("{dir}/{rel}");
        match parse(&path) {
            Ok(value) => docs.push(Doc { name, rel, value }),
            Err(e) => problems.push(format!("{name}: not readable JSON: {e}")),
        }
    }
    docs
}

impl Files {
    pub fn read(root: &Path, problems: &mut Vec<String>) -> Self {
        Self {
            schemas: folder(root, "contracts/schemas", problems),
            fixtures: folder(root, "contracts/fixtures", problems),
        }
    }
}
