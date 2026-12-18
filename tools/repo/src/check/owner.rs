use super::{Problem, Repo, git};
use std::path::Path;

fn taken(message: &str) -> Vec<String> {
    if message.is_empty() {
        return git::status_paths(&["--no-renames", "--untracked-files=no"]);
    }
    crate::branch::git::staged_names(Path::new("."))
        .map(|names| names.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

pub fn check(repo: &Repo, message: &str) -> Vec<Problem> {
    let touched: Vec<String> = taken(message)
        .into_iter()
        .filter(|p| repo.settings.is_owner(p))
        .collect();
    if touched.is_empty() || git::has_line(message, "Owner-Approved: ") {
        return Vec::new();
    }
    touched
        .into_iter()
        .map(|path| Problem {
            path,
            line: 0,
            check: "S-10",
            message: "the owner's folder changed; the commit needs an Owner-Approved: line"
                .to_owned(),
        })
        .collect()
}
