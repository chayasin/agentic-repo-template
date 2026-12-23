mod churn;
mod names;

use crate::Session;
use crate::check::status_head;
use names::Known;
use std::collections::{BTreeSet, HashSet};
use std::path::Path;

const AREA_DOCS: &str = "SELECT d.path, a.status FROM area_docs d JOIN areas a ON a.name = d.area
  UNION SELECT g.path, a.status FROM folder_agents g JOIN areas a ON a.name = g.area";

pub struct Line {
    pub path: String,
    pub line: usize,
    pub reason: &'static str,
    pub name: String,
}

fn rows(session: &Session, sql: &str) -> Vec<(String, String)> {
    let Ok(mut statement) = session.db.prepare(sql) else {
        return Vec::new();
    };
    let found = statement.query_map([], |r| Ok((r.get(0)?, r.get(1)?)));
    found.into_iter().flatten().flatten().collect()
}

fn read(root: &Path, path: &str) -> String {
    std::fs::read_to_string(root.join(path)).unwrap_or_default()
}

pub fn living(session: &Session, root: &Path) -> BTreeSet<String> {
    let s = &session.settings;
    let areas = s.places.areas_folder();
    let mut found: BTreeSet<String> = session
        .tree
        .files
        .iter()
        .map(|e| e.path.clone())
        .filter(|p| p.ends_with(".md") && s.years.adapt.is_living(areas, p))
        .collect();
    found.extend(rows(session, AREA_DOCS).into_iter().map(|(p, _)| p));
    found.retain(|p| status_head(&read(root, p)).is_none_or(|h| !h.historical));
    found
}

fn symbols(session: &Session) -> HashSet<String> {
    let found = session
        .db
        .prepare("SELECT DISTINCT name FROM symbols")
        .and_then(|mut s| {
            s.query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<HashSet<_>>>()
        });
    found.unwrap_or_default()
}

fn dead(session: &Session, root: &Path, docs: &BTreeSet<String>) -> Vec<Line> {
    let files: HashSet<&str> = session.tree.files.iter().map(|e| e.path.as_str()).collect();
    let folders: HashSet<&str> = session.tree.folders.iter().map(String::as_str).collect();
    let symbols = symbols(session);
    let known = Known {
        files: &files,
        folders: &folders,
        symbols: &symbols,
    };
    let mut found = Vec::new();
    for path in docs {
        for (line, name) in known.dead_names(&read(root, path)) {
            found.push(Line {
                path: path.clone(),
                line,
                reason: "dead name",
                name,
            });
        }
    }
    found
}

fn orphaned(session: &Session) -> Vec<Line> {
    let docs = rows(session, AREA_DOCS)
        .into_iter()
        .filter(|(_, s)| s == "orphan");
    docs.map(|(path, _)| Line {
        path,
        line: 0,
        reason: "orphan area",
        name: String::new(),
    })
    .collect()
}

pub fn list(session: &Session, root: &Path) -> Vec<Line> {
    let docs = living(session, root);
    let mut found = dead(session, root, &docs);
    found.extend(churn::lines(session, root, &docs));
    found.extend(orphaned(session));
    found
}

pub fn command(session: &Session) -> Result<bool, String> {
    println!("path\tline\treason\tname");
    for l in list(session, Path::new(".")) {
        println!("{}\t{}\t{}\t{}", l.path, l.line, l.reason, l.name);
    }
    Ok(true)
}
