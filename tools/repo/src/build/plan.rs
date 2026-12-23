use crate::walk::Entry;
use rusqlite::{Connection, OptionalExtension};
use std::collections::{HashMap, HashSet};

pub struct Known {
    pub hash: i64,
    pub mtime: i64,
    pub size: i64,
}

fn known(db: &Connection) -> rusqlite::Result<HashMap<String, Known>> {
    let mut statement = db.prepare("SELECT path, hash, mtime, size FROM files")?;
    let rows = statement.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            Known {
                hash: r.get(1)?,
                mtime: r.get(2)?,
                size: r.get(3)?,
            },
        ))
    })?;
    rows.collect()
}

fn words_of(db: &Connection) -> rusqlite::Result<Option<String>> {
    db.query_row("SELECT value FROM meta WHERE key = 'words'", [], |r| {
        r.get(0)
    })
    .optional()
}

pub struct Plan<'a> {
    pub before: HashMap<String, Known>,
    pub present: HashSet<&'a str>,
    pub all: bool,
}

impl<'a> Plan<'a> {
    pub fn new(db: &Connection, indexed: &[&'a Entry], words: &str) -> rusqlite::Result<Self> {
        Ok(Plan {
            before: known(db)?,
            present: indexed.iter().map(|e| e.path.as_str()).collect(),
            all: words_of(db)?.as_deref() != Some(words),
        })
    }
}

pub fn stale<'a>(plan: &Plan, indexed: &[&'a Entry]) -> Vec<&'a Entry> {
    let moved = |e: &Entry| {
        plan.before
            .get(&e.path)
            .is_none_or(|k| k.mtime != e.mtime || k.size != e.size)
    };
    indexed
        .iter()
        .copied()
        .filter(|e| plan.all || moved(e))
        .collect()
}
