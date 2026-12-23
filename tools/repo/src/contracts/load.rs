use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const EXAMPLE: &str = ".example.json";
pub const CASES: &str = ".cases.tsv";

pub struct Doc {
    pub name: String,
    pub rel: String,
    pub value: Value,
}

pub struct Cases {
    pub name: String,
    pub rel: String,
    pub text: String,
}

pub struct Files {
    pub dir: String,
    pub schemas: Vec<Doc>,
    pub examples: Vec<Doc>,
    pub cases: Vec<Cases>,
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
        } else {
            out.push((path, here));
        }
    }
}

fn parse(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

impl Files {
    pub fn read(root: &Path, dir: &str, problems: &mut Vec<String>) -> Self {
        let mut files = Self {
            dir: dir.to_owned(),
            schemas: Vec::new(),
            examples: Vec::new(),
            cases: Vec::new(),
        };
        let mut found = Vec::new();
        walk(&root.join(dir), "", &mut found);
        for (path, rel) in found {
            let name = format!("{dir}/{rel}");
            if rel.ends_with(CASES) {
                match fs::read_to_string(&path) {
                    Ok(text) => files.cases.push(Cases { name, rel, text }),
                    Err(e) => problems.push(format!("{name}: {e}")),
                }
            } else if rel.ends_with(".json") {
                match parse(&path) {
                    Ok(value) if rel.ends_with(EXAMPLE) => {
                        files.examples.push(Doc { name, rel, value })
                    }
                    Ok(value) => files.schemas.push(Doc { name, rel, value }),
                    Err(e) => problems.push(format!("{name}: not readable JSON: {e}")),
                }
            }
        }
        files
    }

    pub fn schema_of(&self, rel: &str, suffix: &str) -> Option<usize> {
        let want = format!("{}.json", rel.strip_suffix(suffix)?);
        self.schemas.iter().position(|s| s.rel == want)
    }

    pub fn example_of(&self, cases: &Cases) -> Option<&Doc> {
        let want = format!("{}{EXAMPLE}", cases.rel.strip_suffix(CASES)?);
        self.examples.iter().find(|e| e.rel == want)
    }
}
