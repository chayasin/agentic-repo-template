use super::links::{Remap, Rewrite};
use super::moving::{editable, relinked, rename};
use crate::filing::{self, QUESTION, TASK};
use crate::settings::{SETTINGS_PATH, Settings};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

type Moves = Vec<(String, String)>;

fn flat_files(root: &Path, place: &str, pattern: &regex::Regex) -> Vec<String> {
    let found = filing::files_under(root, place, pattern);
    found.into_iter().filter(|f| !f.contains('/')).collect()
}

pub fn plan(root: &Path, settings: &Settings) -> Moves {
    let f = &settings.filing;
    let tasks = settings.places.tasks.trim_end_matches('/');
    let questions = settings.places.questions.trim_end_matches('/');
    let mut moves = Moves::new();
    for name in flat_files(root, tasks, &TASK) {
        let (letter, number) = filing::task_parts(&name).unwrap_or_default();
        let dir = filing::task_dir(f, &letter, number);
        moves.push((format!("{tasks}/{name}"), format!("{tasks}/{dir}/{name}")));
    }
    for name in flat_files(root, questions, &QUESTION) {
        let dir = filing::question_dir(f, filing::question_number(&name).unwrap_or(0));
        moves.push((
            format!("{questions}/{name}"),
            format!("{questions}/{dir}/{name}"),
        ));
    }
    let done = format!("{tasks}/done.md");
    if root.join(&done).exists() && !root.join(tasks).join("done/README.md").exists() {
        moves.push((done, format!("{tasks}/done/README.md")));
    }
    moves
}

fn edits(root: &Path, settings: &Settings, moves: &Moves) -> Result<Vec<(String, String)>, String> {
    let map: HashMap<&str, &str> = moves
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let to = |path: &str| map.get(path).map_or(path.to_owned(), |t| (*t).to_owned());
    let remap: Remap = &|path, anchor| (to(path), anchor.into());
    let mut found = Vec::new();
    for path in editable(root, settings) {
        let before = fs::read_to_string(root.join(&path)).map_err(|e| format!("{path}: {e}"))?;
        let job = Rewrite {
            from: &path,
            to: &to(&path),
            remap,
            rename_text: true,
        };
        found.push((to(&path), relinked(settings, &path, &before, &job)));
    }
    Ok(found)
}

fn git(root: &Path, args: &[&str]) -> Result<(), String> {
    let done = Command::new("git")
        .args(args)
        .current_dir(root)
        .status()
        .is_ok_and(|s| s.success());
    if done {
        Ok(())
    } else {
        Err(format!("git {} failed", args.join(" ")))
    }
}

fn unflat(text: &str) -> Result<String, String> {
    let key = "  flat: true\n";
    if !text.contains(key) {
        return Err(format!(
            "{SETTINGS_PATH} has no `flat: true` line to remove"
        ));
    }
    let said = "flat says a task or question may still sit directly in its\n    folder; `repo file-by-id` moves them and sets it false.";
    Ok(text.replacen(key, "", 1).replacen(
        said,
        "a task or question sits in the folder its ID names.",
        1,
    ))
}

pub fn run(root: &Path, dry: bool) -> Result<Vec<String>, String> {
    let settings = Settings::read(root)?;
    let moves = plan(root, &settings);
    if dry {
        return Ok(moves.iter().map(|(a, b)| format!("{a} -> {b}")).collect());
    }
    let file = root.join(SETTINGS_PATH);
    let current = fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let unflat = unflat(&current)?;
    let rewritten = edits(root, &settings, &moves)?;
    for (from, to) in &moves {
        rename(root, from, to)?;
    }
    for (path, text) in &rewritten {
        fs::write(root.join(path), text).map_err(|e| format!("{path}: {e}"))?;
    }
    fs::write(&file, unflat).map_err(|e| e.to_string())?;
    crate::lists::rewrite(root, "")?;
    let (tasks, questions) = (&settings.places.tasks[..], &settings.places.questions[..]);
    git(root, &["add", "-u"])?;
    git(root, &["add", "-A", "--", tasks, questions])?;
    Ok(moves.iter().map(|(a, b)| format!("{a} -> {b}")).collect())
}
