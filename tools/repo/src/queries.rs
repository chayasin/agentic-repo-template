use crate::ids::Ids;
use regex::Regex;
use rusqlite::{Connection, params};
use std::collections::HashSet;
use std::sync::LazyLock;

mod sql;
#[cfg(test)]
mod tests;

pub use sql::sql;

#[derive(Debug, PartialEq)]
pub struct Relation {
    pub relation: String,
    pub path: String,
    pub line: i64,
    pub count: i64,
}

static ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:TT-\d+|S-\d+)$").expect("re"));
static TESTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.(tsx?)$").expect("re"));

const OF_A_FILE: [(&str, &str); 6] = [
    ("links to", "SELECT target, line FROM links WHERE path = ?1"),
    (
        "linked from",
        "SELECT path, line FROM links WHERE target = ?1",
    ),
    ("names", "SELECT id, line FROM mentions WHERE path = ?1"),
    ("defines", "SELECT id, line FROM defines WHERE path = ?1"),
    (
        "imports",
        "SELECT target, line FROM imports WHERE path = ?1",
    ),
    (
        "imported by",
        "SELECT path, line FROM imports WHERE target = ?1",
    ),
];

const NAMED: &str = "SELECT path, MIN(line), COUNT(*) FROM mentions m WHERE id = ?1 AND NOT EXISTS (SELECT 1 FROM defines d WHERE d.id = m.id AND d.path = m.path AND d.line = m.line) GROUP BY path ORDER BY path";

fn relation(name: &str, path: String, line: i64, count: i64) -> Relation {
    Relation {
        relation: name.into(),
        path,
        line,
        count,
    }
}

fn pairs(db: &Connection, name: &str, sql: &str, arg: &str) -> rusqlite::Result<Vec<Relation>> {
    let mut statement = db.prepare_cached(sql)?;
    let rows = statement.query_map([arg], |r| Ok(relation(name, r.get(0)?, r.get(1)?, 1)))?;
    rows.collect()
}

fn exists(db: &Connection, path: &str) -> rusqlite::Result<bool> {
    db.prepare_cached("SELECT 1 FROM files WHERE path = ?1")?
        .exists([path])
}

pub fn is_test(path: &str) -> bool {
    path.starts_with("tests/")
        || path.contains("/tests/")
        || path.ends_with("/tests.rs")
        || path.ends_with(".test.ts")
        || path.ends_with(".test.tsx")
}

fn of_an_id(db: &Connection, id: &str, all: bool) -> rusqlite::Result<Vec<Relation>> {
    let mut found = pairs(
        db,
        "defined in",
        "SELECT path, line FROM defines WHERE id = ?1",
        id,
    )?;
    let mut statement = db.prepare_cached(NAMED)?;
    let rows = statement.query_map(params![id], |r| {
        Ok(relation("named in", r.get(0)?, r.get(1)?, r.get(2)?))
    })?;
    for row in rows {
        let row = row?;
        if all || !is_test(&row.path) {
            found.push(row);
        }
    }
    Ok(found)
}

fn neighbours(db: &Connection, path: &str) -> rusqlite::Result<Vec<Relation>> {
    let mut found = Vec::new();
    let test = TESTED.replace(path, ".test.$1").into_owned();
    if test != path && exists(db, &test)? {
        found.push(relation("tested by", test, 1, 1));
    }
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    let map = if folder.is_empty() {
        "README.md".to_string()
    } else {
        format!("{folder}/README.md")
    };
    if name != "README.md" && exists(db, &map)? {
        found.push(relation("mapped in", map, 1, 1));
    }
    Ok(found)
}

fn of_a_file(db: &Connection, path: &str) -> rusqlite::Result<Vec<Relation>> {
    let mut found = Vec::new();
    for (name, sql) in OF_A_FILE {
        found.extend(pairs(db, name, sql, path)?);
    }
    found.extend(neighbours(db, path)?);
    Ok(found)
}

fn unique(list: Vec<Relation>) -> Vec<Relation> {
    let mut seen = HashSet::new();
    list.into_iter()
        .filter(|r| seen.insert((r.relation.clone(), r.path.clone(), r.line)))
        .collect()
}

pub fn related(
    db: &Connection,
    ids: &Ids,
    target: &str,
    all: bool,
) -> Result<Vec<Relation>, String> {
    let sql = |e: rusqlite::Error| e.to_string();
    let found = if ids.parse(target).is_some() || ID.is_match(target) {
        let mut found = Vec::new();
        for form in ids.forms(db, target)? {
            found.extend(of_an_id(db, &form, all).map_err(sql)?);
        }
        found
    } else {
        of_a_file(db, target).map_err(sql)?
    };
    Ok(unique(found))
}

pub fn symbol(db: &Connection, name: &str) -> rusqlite::Result<Vec<Relation>> {
    let mut found = pairs(
        db,
        "defined in",
        "SELECT path, line FROM symbols WHERE name = ?1",
        name,
    )?;
    found.extend(pairs(
        db,
        "used in",
        "SELECT path, line FROM imports WHERE name = ?1 ORDER BY path",
        name,
    )?);
    Ok(unique(found))
}

pub fn show(r: &Relation) -> String {
    let place = if r.line > 0 {
        format!("{}:{}", r.path, r.line)
    } else {
        r.path.clone()
    };
    if r.count > 1 {
        format!("{:<12} {place}  x{}", r.relation, r.count)
    } else {
        format!("{:<12} {place}", r.relation)
    }
}
