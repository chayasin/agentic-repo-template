use crate::settings::Settings;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

const BLOCKED: i32 = 2;

pub struct Tree {
    pub path: PathBuf,
    pub branch: Option<String>,
}

fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

pub fn resolved(path: &Path) -> PathBuf {
    let mut rest = Vec::new();
    let mut head = path;
    while let Some(parent) = head.parent() {
        if let Ok(real) = head.canonicalize() {
            return normalise(&rest.iter().rev().fold(real, |acc, p| acc.join(p)));
        }
        if let Some(name) = head.file_name() {
            rest.push(name.to_owned());
        }
        head = parent;
    }
    normalise(path)
}

fn holds_nested_checkout(top: &Path, inside: &Path) -> bool {
    let mut at = top.to_path_buf();
    let parent = inside.parent().unwrap_or(Path::new(""));
    parent.components().any(|part| {
        at.push(part);
        at.join(".git").exists()
    })
}

pub fn trees(porcelain: &str) -> Vec<Tree> {
    porcelain
        .split("\n\n")
        .filter_map(|block| {
            let path = block.lines().find_map(|l| l.strip_prefix("worktree "))?;
            let branch = block
                .lines()
                .find_map(|l| l.strip_prefix("branch refs/heads/"))
                .map(str::to_owned);
            Some(Tree {
                path: resolved(Path::new(path)),
                branch,
            })
        })
        .collect()
}

pub fn locate<'a>(trees: &'a [Tree], path: &Path) -> Option<(&'a Tree, String)> {
    let full = resolved(path);
    trees
        .iter()
        .filter_map(|t| {
            let inside = full.strip_prefix(&t.path).ok()?;
            Some((t, inside.to_string_lossy().to_lowercase()))
        })
        .max_by_key(|(t, _)| t.path.components().count())
}

fn is_record(settings: &Settings, rel: &str) -> bool {
    let p = &settings.places;
    rel == p.status
        || [
            &p.requests,
            &p.questions,
            &p.tasks,
            &p.requirements,
            &p.sessions,
        ]
        .iter()
        .any(|place| rel.starts_with(place.as_str()))
}

pub fn verdict(settings: &Settings, rel: &str, main_checkout: impl Fn() -> bool) -> Option<String> {
    if settings.is_owner(rel) {
        return Some(format!(
            "guard: {rel} is the owner's own folder, read only (S-10); ask the owner first"
        ));
    }
    if is_record(settings, rel) && !main_checkout() {
        return Some(format!(
            "guard: {rel} is a record, written only through just in the main checkout on {} (S-14)",
            settings.branches.main
        ));
    }
    None
}

fn porcelain() -> Result<String, String> {
    let out = Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err("git worktree list failed".into())
    }
}

fn judge(path: &str) -> Result<Option<String>, String> {
    let settings = Settings::read(Path::new("."))?;
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let target = here.join(path);
    if let Ok(inside) = resolved(&target).strip_prefix(resolved(&here)) {
        let rel = inside.to_string_lossy().to_lowercase();
        if !is_record(&settings, &rel) && !holds_nested_checkout(&resolved(&here), inside) {
            return Ok(verdict(&settings, &rel, || false));
        }
    }
    let trees = trees(&porcelain()?);
    let Some((tree, rel)) = locate(&trees, &target) else {
        return Ok(None);
    };
    let first = trees.first().is_some_and(|f| f.path == tree.path);
    let on_main = tree.branch.as_deref() == Some(settings.branches.main.as_str());
    Ok(verdict(&settings, &rel, || first && on_main))
}

pub fn run(args: &[String]) -> i32 {
    let Some(path) = args.first() else {
        eprintln!("usage: guard <path>");
        return BLOCKED;
    };
    match judge(path) {
        Ok(None) => 0,
        Ok(Some(message)) => {
            eprintln!("{message}");
            BLOCKED
        }
        Err(e) => {
            eprintln!("guard: {e}");
            BLOCKED
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = "worktree /\nHEAD abc\nbranch refs/heads/main\n\nworktree /tmp\nHEAD def\nbranch refs/heads/x\n";

    fn settings() -> Settings {
        let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
        Settings::read(&Path::new(&manifest).join("../..")).expect("settings")
    }

    #[test]
    fn trees_read_each_block_with_its_branch() {
        let t = trees(LISTING);
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].branch.as_deref(), Some("main"));
        assert_eq!(t[1].branch.as_deref(), Some("x"));
        assert!(trees("").is_empty());
    }

    #[test]
    fn locate_picks_the_deepest_tree_and_lowercases() {
        let t = trees(LISTING);
        let (tree, rel) = locate(&t, Path::new("/tmp/Human_Review/a")).expect("in tree");
        assert_eq!(tree.branch.as_deref(), Some("x"));
        assert_eq!(rel, "human_review/a");
        assert!(locate(&[], Path::new("/tmp/a")).is_none());
        assert!(locate(&t, Path::new("/tmp/../etc/hosts")).is_some());
    }

    #[test]
    fn verdict_refuses_owner_paths_always_and_records_off_main() {
        let s = settings();
        assert!(verdict(&s, "human_review/a.md", || true).is_some());
        assert!(verdict(&s, "records/tasks/a.md", || true).is_none());
        assert!(verdict(&s, "records/tasks/a.md", || false).is_some());
        assert!(verdict(&s, "docs/status.md", || false).is_some());
        assert!(verdict(&s, "docs/guide.md", || false).is_none());
    }
}
