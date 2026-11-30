use crate::queries;
use regex::Regex;
use rusqlite::Connection;
use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

mod alias;
mod role;

static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\(([^)#]+)").expect("re"));

const LIMITS: [&str; 4] = [
    "never edit human_review/",
    "never edit records/ from a branch; use just task, done, session",
    "never touch another task's files",
    "stop and ask (just ask) when the brief or a rule is unclear",
];

fn one(db: &Connection, sql: &str, arg: &str) -> Option<String> {
    db.query_row(sql, [arg], |r| r.get(0)).ok()
}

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

static MESSAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^R-(\d{4})(\d{2})(\d{2})-\d+$").expect("re"));

const CAP: usize = 10;

fn message(db: &Connection, root: &Path, id: &str) -> Option<String> {
    let d = MESSAGE.captures(id)?;
    let like = format!(
        "records/requests/{0}/{1}/{0}-{1}-{2}-%",
        &d[1], &d[2], &d[3]
    );
    let sql = "SELECT path FROM files WHERE path LIKE ?1";
    let mut statement = db.prepare_cached(sql).ok()?;
    let paths: Vec<String> = statement
        .query_map([like], |r| r.get(0))
        .ok()?
        .flatten()
        .collect();
    paths
        .iter()
        .find_map(|p| crate::messages::words(&std::fs::read_to_string(root.join(p)).ok()?, id))
}

fn generated(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == "README.md"
        || name == "done.md"
        || path == "docs/status.md"
        || (path.starts_with("records/tasks/") && !path[14..].contains('/'))
}

fn print_related(db: &Connection, target: &str, own: &str) {
    let Ok(found) = queries::related(db, target, false) else {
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
    db: &Connection,
    root: &Path,
    id: &str,
    role_name: Option<&str>,
) -> Result<bool, String> {
    let sql = "SELECT path FROM defines WHERE id = ?1 AND path LIKE 'records/tasks/%'";
    let path = one(db, sql, id).ok_or_else(|| format!("{id}: no such task"))?;
    let reads = role_name.map(|n| role::list(root, n)).transpose()?;
    let text = std::fs::read_to_string(root.join(&path)).map_err(|e| format!("{path}: {e}"))?;
    println!("## task {path}\n{}", text.trim_end());
    for from in list(db, &path, "from") {
        println!("\n## {from}");
        match message(db, root, &from) {
            Some(words) => println!("{}", words.trim_end()),
            None => println!("(not found)"),
        }
    }
    println!("\n## related");
    print_related(db, id, &path);
    for result in list(db, &path, "result") {
        println!("file         {result}");
        print_related(db, &result, &path);
    }
    if let (Some(name), Some(reads)) = (role_name, reads) {
        println!("\n## reading list: {name}");
        for read in reads {
            println!("{read}");
        }
    }
    println!("\n## limits");
    for limit in LIMITS {
        println!("{limit}");
    }
    Ok(true)
}

pub fn links(cell: &str, folder: &str) -> Vec<String> {
    LINK.captures_iter(cell)
        .map(|c| role::resolve(folder, &c[1]))
        .collect()
}
