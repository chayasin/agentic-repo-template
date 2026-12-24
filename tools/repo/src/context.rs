use crate::ids::{Family, Ids};
use crate::queries;
use rusqlite::Connection;
use std::collections::HashSet;
use std::path::Path;

mod area;
mod role;

const LIMITS: [&str; 4] = [
    "never edit human_review/",
    "never edit records/ from a branch; use just task, done, session",
    "never touch another task's files",
    "stop and ask (just ask) when the brief or a rule is unclear",
];

fn list(db: &Connection, path: &str, key: &str) -> Vec<String> {
    let sql = "SELECT value FROM fields WHERE path = ?1 AND key = ?2 ORDER BY idx";
    let Ok(mut statement) = db.prepare_cached(sql) else {
        return Vec::new();
    };
    let Ok(rows) = statement.query_map([path, key], |r| r.get(0)) else {
        return Vec::new();
    };
    rows.flatten().collect()
}

const CAP: usize = 10;

fn message(db: &Connection, ids: &Ids, root: &Path, from: &str) -> Option<String> {
    let parsed = ids.parse(from).filter(|p| p.family == Family::Msg)?;
    let (y, m, d) = (&parsed.day[..4], &parsed.day[4..6], &parsed.day[6..]);
    let like = format!("records/requests/{y}/{m}/%{y}-{m}-{d}-%");
    let id = ids.old_form(from);
    let sql = "SELECT path FROM files WHERE path LIKE ?1";
    let mut statement = db.prepare_cached(sql).ok()?;
    let paths: Vec<String> = statement
        .query_map([like], |r| r.get(0))
        .ok()?
        .flatten()
        .collect();
    paths
        .iter()
        .find_map(|p| crate::messages::words(&std::fs::read_to_string(root.join(p)).ok()?, &id))
}

fn led_by(db: &Connection, ids: &Ids, root: &Path, from: &str) -> Option<String> {
    message(db, ids, root, from).or_else(|| {
        let path = ids.stored(db, from).ok()??.path;
        let sql = "SELECT title FROM tasks WHERE path = ?1";
        let title: String = db.query_row(sql, [&path], |r| r.get(0)).ok()?;
        Some(format!("{title}\n{path}"))
    })
}

fn generated(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == "README.md"
        || name == "done.md"
        || path == "docs/status.md"
        || (path.starts_with("records/tasks/") && !path[14..].contains('/'))
}

fn print_related(db: &Connection, ids: &Ids, target: &str, own: &str) {
    let Ok(found) = queries::related(db, ids, target, false) else {
        return;
    };
    let mut seen = HashSet::new();
    let lines: Vec<String> = found
        .iter()
        .filter(|r| r.relation != "defined in" && r.relation != "names")
        .filter(|r| r.path != own && r.path != target && !generated(&r.path))
        .filter(|r| seen.insert((r.relation.clone(), r.path.clone())))
        .map(|r| format!("{:<12} {}", r.relation, r.path))
        .collect();
    for line in lines.iter().take(CAP) {
        println!("{line}");
    }
    if lines.len() > CAP {
        println!("+{} more", lines.len() - CAP);
    }
}

pub fn run(
    session: &crate::Session,
    root: &Path,
    want: &str,
    role_name: Option<&str>,
) -> Result<bool, String> {
    let (db, ids) = (&session.db, &session.ids);
    let found = ids.stored(db, want)?;
    let task = found.filter(|r| r.path.starts_with("records/tasks/"));
    let task = task.ok_or_else(|| format!("{want}: no such task"))?;
    let (id, path) = (task.id, task.path);
    let folder = crate::roles::folder(&session.settings);
    let role = role_name
        .map(|n| crate::roles::read(root, &folder, n))
        .transpose()?;
    let text = std::fs::read_to_string(root.join(&path)).map_err(|e| format!("{path}: {e}"))?;
    println!("## task {path}\n{}", text.trim_end());
    for from in list(db, &path, "from") {
        println!("\n## {from}");
        match led_by(db, ids, root, &from) {
            Some(words) => println!("{}", words.trim_end()),
            None => println!("(not found)"),
        }
    }
    println!("\n## related");
    print_related(db, ids, &id, &path);
    for result in list(db, &path, "result") {
        println!("file         {result}");
        print_related(db, ids, &result, &path);
    }
    if let Some(role) = role {
        println!("\n## brief: {} ({})", role.name, role.file);
        for line in &role.brief {
            println!("- {line}");
        }
        println!("\n## reading list: {}", role.name);
        for line in role::lines(&role) {
            println!("{line}");
        }
    }
    area::print(db, &path);
    println!("\n## limits");
    for limit in LIMITS {
        println!("{limit}");
    }
    Ok(true)
}
