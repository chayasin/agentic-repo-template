mod adrs;
mod edit;
mod plan;
mod report;
mod requirements;

use super::links::{Remap, Rewrite};
use super::moving::{editable, relinked, rename};
use crate::branch::git;
use crate::branch::lock::Lock;
use crate::commands::flag;
use crate::filing;
use crate::ids::{self, Ids};
use crate::lists::{bare, rewrite};
use crate::record::check_flags;
use crate::settings::Settings;
use plan::Move;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn given(file: Option<String>) -> Result<HashMap<String, String>, String> {
    let Some(file) = file else {
        return Ok(HashMap::new());
    };
    let text = fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?;
    let mut map = HashMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (id, kind) = line
            .split_once(' ')
            .ok_or(format!("{file}: want `<old ID> <kind>`: {line}"))?;
        map.insert(id.trim().to_owned(), kind.trim().to_owned());
    }
    Ok(map)
}

fn refuse_unless_ready(root: &Path, settings: &Settings) -> Result<(), String> {
    let branch = git::current_branch(root);
    if branch != settings.branches.main {
        return Err(format!(
            "on {branch}: the move runs on {}",
            settings.branches.main
        ));
    }
    if !git::text(root, &["status", "--porcelain"]).is_empty() {
        return Err("the tree has changes: commit or stash them first".into());
    }
    Ok(())
}

fn relocate(root: &Path, settings: &Settings, moves: &mut [Move]) -> Result<(), String> {
    for m in moves {
        let pair = (m.date.as_str(), m.name.as_str());
        m.to = filing::path_for(root, &settings.filing, &m.place, pair);
        rename(root, &m.from, &m.to)?;
    }
    Ok(())
}

fn rewrite_texts(root: &Path, settings: &Settings, moves: &[Move]) -> Result<(), String> {
    let by_new: HashMap<&str, &Move> = moves.iter().map(|m| (m.to.as_str(), m)).collect();
    let pages = requirements::area_pages(moves);
    let paths: HashMap<&str, &str> = moves
        .iter()
        .map(|m| (m.from.as_str(), m.to.as_str()))
        .chain(pages.iter().map(|(a, b)| (a.as_str(), b.as_str())))
        .collect();
    let fix = edit::Fix::new(moves);
    let remap: Remap = &|path, anchor| {
        (
            paths.get(path).map_or(path, |t| *t).to_owned(),
            anchor.into(),
        )
    };
    let p = &settings.places;
    let records = [&p.tasks, &p.questions, &p.adrs].map(|p| bare(p).to_owned());
    let requests = format!("{}/", bare(&p.requests));
    for path in editable(root, settings) {
        let moved = by_new.get(path.as_str()).copied();
        let from = moved.map_or(path.as_str(), |m| m.from.as_str());
        let before = fs::read_to_string(root.join(&path)).map_err(|e| format!("{path}: {e}"))?;
        let job = Rewrite {
            from,
            to: &path,
            remap,
            rename_text: true,
        };
        let mut text = relinked(settings, &path, &before, &job);
        if records.iter().any(|r| path.starts_with(&format!("{r}/"))) {
            text = edit::fix_text(&text, &fix, moved);
        }
        if !path.starts_with(&requests) {
            text = edit::bare_paths(&text, moves);
        }
        if text != before {
            fs::write(root.join(&path), text).map_err(|e| format!("{path}: {e}"))?;
        }
    }
    Ok(())
}

fn prune(root: &Path, moves: &[Move]) {
    let mut dirs: Vec<&str> = Vec::new();
    for m in moves {
        let mut at = m.from.rsplit_once('/').map_or("", |d| d.0);
        while at != m.place && !at.is_empty() {
            dirs.push(at);
            at = at.rsplit_once('/').map_or("", |d| d.0);
        }
    }
    dirs.sort_by_key(|d| std::cmp::Reverse(d.len()));
    dirs.dedup();
    for dir in dirs {
        let left =
            fs::read_dir(root.join(dir)).map(|e| e.flatten().all(|f| f.file_name() == "README.md"));
        if left.unwrap_or(false) {
            let _ = fs::remove_dir_all(root.join(dir));
        }
    }
}

fn apply(root: &Path, settings: &Settings, moves: &mut [Move]) -> Result<(), String> {
    relocate(root, settings, moves)?;
    rewrite_texts(root, settings, moves)?;
    prune(root, moves);
    rewrite(root, "").map(|_| ())
}

fn rollback(root: &Path) -> Result<(), String> {
    git::run(root, &["reset", "-q", "--hard", "HEAD"])?;
    git::run(root, &["clean", "-fdq"]).map(|_| ())
}

fn failed(root: &Path, why: &str) -> String {
    match rollback(root) {
        Ok(()) => format!("{why}; rolled back, nothing changed"),
        Err(e) => format!("{why}; rolling back failed: {e}"),
    }
}

fn conclude(root: &Path, (dry, task): (bool, &str), moves: &[Move]) -> Result<(), String> {
    report::print(moves);
    if dry {
        let changed = git::text(root, &["status", "--porcelain"]).lines().count();
        println!(
            "dry run: {} records would move, {changed} files change",
            moves.len()
        );
        rollback(root)?;
        println!("rolled back, nothing changed");
        return Ok(());
    }
    let message = format!(
        "records: {} records filed by date, word IDs ({task})\n\nTree-Move: {task}",
        moves.len()
    );
    git::run(root, &["add", "-A"])?;
    git::run(root, &["commit", "-q", "-m", &message])?;
    println!("moved {} records in one commit", moves.len());
    Ok(())
}

pub fn run(root: &Path, args: &[String]) -> Result<(), String> {
    check_flags(args, &[("dry-run", false), ("map", true), ("task", true)])?;
    let _lock = Lock::acquire(root)?;
    let settings = Settings::read(root)?;
    refuse_unless_ready(root, &settings)?;
    let given = given(flag(args, "map"))?;
    let (ids, kinds) = (Ids::new(&settings, root), ids::kinds(&settings, root));
    let wants = plan::Wants {
        ids: &ids,
        kinds: &kinds,
        given: &given,
    };
    let mut moves = plan::plan(root, &settings, &wants)?;
    if moves.is_empty() {
        println!("nothing to move: every task, question, requirement and ADR is filed by date");
        return Ok(());
    }
    let dry = args.iter().any(|a| a == "--dry-run");
    let task = flag(args, "task").unwrap_or_else(|| "D-100".to_owned());
    apply(root, &settings, &mut moves)
        .and_then(|()| conclude(root, (dry, &task), &moves))
        .map_err(|e| failed(root, &e))
}
