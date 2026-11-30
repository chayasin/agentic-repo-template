use crate::code::resolve_import;
use crate::kinds::Kinds;
use crate::read::{Parsed, Source, parse};
use crate::store::remove_file;
use crate::walk::{Entry, Tree};
use rayon::prelude::*;
use rusqlite::{Connection, params};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub struct Built {
    pub files: usize,
    pub changed: usize,
    pub removed: usize,
}

struct Known {
    hash: i64,
    mtime: i64,
    size: i64,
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

fn read_changed(root: &Path, kinds: &Kinds, stale: &[&Entry]) -> Vec<Parsed> {
    stale
        .par_iter()
        .filter_map(|e| {
            let text = std::fs::read_to_string(root.join(&e.path)).ok()?;
            Some(parse(&Source {
                path: &e.path,
                kind: kinds.of(&e.path),
                text: &text,
                stat: (e.mtime, e.size),
            }))
        })
        .collect()
}

fn write(db: &Connection, p: &Parsed, present: &HashSet<&str>) -> rusqlite::Result<()> {
    remove_file(db, &p.path)?;
    db.prepare_cached("INSERT INTO files VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")?
        .execute(params![
            p.path, p.kind, p.title, p.status, p.hash, p.mtime, p.size
        ])?;
    let mut section = db.prepare_cached(
        "INSERT INTO sections (path, heading, line, end_line, body) VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for s in &p.sections {
        section.execute(params![p.path, s.heading, s.line, s.end_line, s.body])?;
    }
    let mut link = db.prepare_cached("INSERT INTO links VALUES (?1, ?2, ?3, ?4)")?;
    for l in &p.links {
        link.execute(params![
            p.path,
            resolve(&p.path, &l.target),
            l.anchor,
            l.line
        ])?;
    }
    for (table, list) in [("mentions", &p.mentions), ("defines", &p.defines)] {
        let mut insert = db.prepare_cached(&format!("INSERT INTO {table} VALUES (?1, ?2, ?3)"))?;
        for m in list {
            insert.execute(params![p.path, m.id, m.line])?;
        }
    }
    write_fields(db, p)?;
    crate::ledger::insert(db, p)?;
    write_code(db, p, present)
}

fn write_fields(db: &Connection, p: &Parsed) -> rusqlite::Result<()> {
    let mut insert = db.prepare_cached("INSERT INTO fields VALUES (?1, ?2, ?3, ?4)")?;
    for f in &p.fields {
        insert.execute(params![p.path, f.key, f.idx, f.value])?;
    }
    Ok(())
}

fn write_code(db: &Connection, p: &Parsed, present: &HashSet<&str>) -> rusqlite::Result<()> {
    let mut symbol = db.prepare_cached("INSERT INTO symbols VALUES (?1, ?2, ?3, ?4)")?;
    for s in &p.symbols {
        symbol.execute(params![p.path, s.name, s.kind, s.line])?;
    }
    let mut import = db.prepare_cached("INSERT INTO imports VALUES (?1, ?2, ?3, ?4)")?;
    for i in &p.imports {
        let target = resolve_import(present, &p.path, &i.from);
        for name in &i.names {
            import.execute(params![p.path, target, name, i.line])?;
        }
    }
    Ok(())
}

pub fn resolve(from: &str, target: &str) -> String {
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for piece in target.split('/') {
        match piece {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") {
                    parts.pop();
                } else {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

pub fn build(
    db: &mut Connection,
    root: &Path,
    tree: &Tree,
    kinds: &Kinds,
) -> rusqlite::Result<Built> {
    let before = known(db)?;
    let indexed: Vec<&Entry> = tree.files.iter().filter(|e| e.indexed).collect();
    let stale: Vec<&Entry> = indexed
        .iter()
        .copied()
        .filter(|e| {
            before
                .get(&e.path)
                .is_none_or(|k| k.mtime != e.mtime || k.size != e.size)
        })
        .collect();
    let parsed = read_changed(root, kinds, &stale);
    let present: HashSet<&str> = indexed.iter().map(|e| e.path.as_str()).collect();
    let gone: Vec<&String> = before
        .keys()
        .filter(|p| !present.contains(p.as_str()))
        .collect();
    let tx = db.transaction()?;
    let mut changed = 0;
    for p in &parsed {
        if before.get(&p.path).is_some_and(|k| k.hash == p.hash) {
            tx.prepare_cached("UPDATE files SET mtime = ?1, size = ?2 WHERE path = ?3")?
                .execute(params![p.mtime, p.size, p.path])?;
        } else {
            write(&tx, p, &present)?;
            changed += 1;
        }
    }
    for path in &gone {
        remove_file(&tx, path)?;
    }
    tx.commit()?;
    if changed + gone.len() > 0 {
        db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")?;
    }
    Ok(Built {
        files: indexed.len(),
        changed,
        removed: gone.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::resolve;

    #[test]
    fn a_link_resolves_against_its_file_folder() {
        assert_eq!(
            resolve("docs/adr/0001-a.md", "../design/b.md"),
            "docs/design/b.md"
        );
        assert_eq!(resolve("README.md", "docs/"), "docs");
        assert_eq!(resolve("a/b/c.md", "./d.md"), "a/b/d.md");
        assert_eq!(resolve("a/b.md", "../../x.md"), "../x.md");
        assert_eq!(resolve("b.md", "../x.md"), "../x.md");
    }
}
