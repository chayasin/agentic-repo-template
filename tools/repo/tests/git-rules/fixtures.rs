use crate::support::{committed, git, new_settings, old_settings, write};
use std::fs;
use std::path::Path;

pub const REQUEST: &str = "records/requests/2026-11-26-ask.md";
pub const OLD_REQUEST: &str = "docs/owner-requests/2026-11-26-ask.md";

pub fn check(root: &Path, message: Option<&str>, head_ref: Option<&str>) -> Vec<String> {
    crate::support::check(root, message, head_ref)
        .into_iter()
        .filter(|l| !l.contains("  S-14  "))
        .collect()
}

pub fn old_tree() -> tempfile::TempDir {
    committed(
        &old_settings(),
        &[
            (OLD_REQUEST, "the words\n"),
            ("tasks/d-1-one.md", "task\n"),
            ("records/sessions/2026-11/2026-11-26-one.md", "x\n"),
        ],
    )
}

pub fn moved(dir: &Path, change: Option<&str>) {
    fs::create_dir_all(dir.join("records/requests")).expect("mkdir");
    fs::create_dir_all(dir.join("records/tasks")).expect("mkdir");
    git(dir, &["mv", OLD_REQUEST, REQUEST]);
    git(dir, &["mv", "tasks/d-1-one.md", "records/tasks/d-1-one.md"]);
    write(dir, "docs/conventions/settings.yaml", &new_settings());
    if let Some(text) = change {
        write(dir, REQUEST, text);
    }
}

pub fn messages(found: &[String]) -> Vec<String> {
    found
        .iter()
        .map(|l| l.split("  S-9  ").nth(1).unwrap_or(l).to_owned())
        .collect()
}

pub fn paths(found: &[String]) -> Vec<String> {
    found
        .iter()
        .map(|l| l.split("  S-").next().unwrap_or(l).to_owned())
        .collect()
}
