use super::{history, lesson};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use std::path::Path;

pub const TABLE: &str = "CREATE TABLE IF NOT EXISTS items (kind TEXT, source TEXT, n INTEGER, at TEXT, key TEXT, idx INTEGER, value TEXT);
CREATE INDEX IF NOT EXISTS items_source ON items (kind, source);";

pub struct Item {
    pub key: String,
    pub idx: i64,
    pub value: String,
}

impl Item {
    pub fn new(key: &str, idx: i64, value: &str) -> Self {
        Item {
            key: key.to_owned(),
            idx,
            value: value.to_owned(),
        }
    }
}

pub struct Source {
    pub kind: &'static str,
    pub source: String,
    pub n: i64,
    pub at: Option<String>,
    pub rows: Vec<Item>,
}

impl Source {
    pub fn new(kind: &'static str, source: &str, at: Option<String>, rows: Vec<Item>) -> Self {
        Source {
            kind,
            source: source.to_owned(),
            n: 1,
            at,
            rows,
        }
    }
}

fn lesson_files(db: &Connection) -> rusqlite::Result<Vec<(String, i64)>> {
    let mut statement = db.prepare(
        "SELECT path, hash FROM files WHERE kind IN ('role', 'task-kind') ORDER BY path",
    )?;
    let rows = statement.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
    rows.collect()
}

fn lessons(root: &Path, files: &[(String, i64)]) -> Vec<Source> {
    let mut found = Vec::new();
    if files.is_empty() {
        return found;
    }
    let judge = crate::contracts::Judge::load(root, &[lesson::SCHEMA]);
    for (path, _) in files {
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        for (line, rows) in lesson::in_file(&judge, &text) {
            let mut source = Source::new("lesson", path, None, rows);
            source.n = line as i64;
            found.push(source);
        }
    }
    found
}

fn key_of(root: &Path, main: &str, files: &[(String, i64)]) -> String {
    let listed: Vec<String> = files.iter().map(|(p, h)| format!("{p}:{h}")).collect();
    let all = format!("{}\n{}", history::refs(root, main), listed.join("\n"));
    xxhash_rust::xxh3::xxh3_64(all.as_bytes()).to_string()
}

fn stored(db: &Connection) -> rusqlite::Result<Option<String>> {
    db.query_row("SELECT value FROM meta WHERE key = 'items'", [], |r| {
        r.get(0)
    })
    .optional()
}

fn save(tx: &Transaction, all: &[Source], key: &str) -> rusqlite::Result<()> {
    tx.execute("DELETE FROM items", [])?;
    let mut insert = tx.prepare("INSERT INTO items VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")?;
    for s in all {
        for r in &s.rows {
            insert.execute(params![s.kind, s.source, s.n, s.at, r.key, r.idx, r.value])?;
        }
    }
    drop(insert);
    tx.execute("INSERT OR REPLACE INTO meta VALUES ('items', ?1)", [key])?;
    Ok(())
}

pub fn refresh(db: &Connection, root: &Path, main: &str) -> rusqlite::Result<()> {
    let files = lesson_files(db)?;
    let key = key_of(root, main, &files);
    if stored(db)?.as_deref() == Some(key.as_str()) {
        return Ok(());
    }
    let mut all = history::reviews(root);
    all.extend(history::lands(root, main));
    all.extend(lessons(root, &files));
    let tx = Transaction::new_unchecked(db, TransactionBehavior::Immediate)?;
    save(&tx, &all, &key)?;
    tx.commit()
}
