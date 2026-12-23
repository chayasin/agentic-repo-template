use rusqlite::Connection;

const TABLES: &str = "
CREATE TABLE IF NOT EXISTS files (path TEXT PRIMARY KEY, kind TEXT, title TEXT, status TEXT, hash INTEGER, mtime INTEGER, size INTEGER);
CREATE TABLE IF NOT EXISTS sections (id INTEGER PRIMARY KEY, path TEXT, heading TEXT, line INTEGER, end_line INTEGER, body TEXT);
CREATE TABLE IF NOT EXISTS links (path TEXT, target TEXT, anchor TEXT, line INTEGER);
CREATE TABLE IF NOT EXISTS mentions (path TEXT, id TEXT, line INTEGER);
CREATE TABLE IF NOT EXISTS defines (path TEXT, id TEXT, line INTEGER);
CREATE TABLE IF NOT EXISTS symbols (path TEXT, name TEXT, kind TEXT, line INTEGER);
CREATE TABLE IF NOT EXISTS imports (path TEXT, target TEXT, name TEXT, line INTEGER);
CREATE TABLE IF NOT EXISTS fields (path TEXT, key TEXT, idx INTEGER, value TEXT);
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT);
CREATE TABLE IF NOT EXISTS lists_seen (grp TEXT PRIMARY KEY, input TEXT, files TEXT);
CREATE TABLE IF NOT EXISTS requirements (path TEXT PRIMARY KEY, id TEXT, title TEXT, state TEXT, area TEXT, now TEXT);
CREATE TABLE IF NOT EXISTS requirement_events (path TEXT, id TEXT, idx INTEGER, date TEXT, request TEXT, kind TEXT, words TEXT);
CREATE INDEX IF NOT EXISTS requirement_events_path ON requirement_events (path);
CREATE INDEX IF NOT EXISTS fields_path ON fields (path);
CREATE INDEX IF NOT EXISTS sections_path ON sections (path);
CREATE INDEX IF NOT EXISTS links_path ON links (path);
CREATE INDEX IF NOT EXISTS links_target ON links (target);
CREATE INDEX IF NOT EXISTS mentions_path ON mentions (path);
CREATE INDEX IF NOT EXISTS mentions_id ON mentions (id);
CREATE INDEX IF NOT EXISTS defines_path ON defines (path);
CREATE INDEX IF NOT EXISTS defines_id ON defines (id);
CREATE INDEX IF NOT EXISTS symbols_path ON symbols (path);
CREATE INDEX IF NOT EXISTS symbols_name ON symbols (name);
CREATE INDEX IF NOT EXISTS imports_path ON imports (path);
CREATE INDEX IF NOT EXISTS imports_target ON imports (target);
CREATE INDEX IF NOT EXISTS imports_name ON imports (name);
";

pub const WORDS: &str = "sections_words";
pub const TRIGRAM: &str = "sections_trigram";

fn search_tables() -> String {
    [(WORDS, "porter unicode61", "1"), (TRIGRAM, "trigram", "PATH LIKE '%.md'")]
        .iter()
        .map(|(name, tokenize, only)| {
            let new = only.replace("PATH", "new.path");
            let old = only.replace("PATH", "old.path");
            format!(
                "CREATE VIRTUAL TABLE IF NOT EXISTS {name} USING fts5(heading, body, content='sections', content_rowid='id', tokenize='{tokenize}');
CREATE TRIGGER IF NOT EXISTS {name}_insert AFTER INSERT ON sections WHEN {new} BEGIN INSERT INTO {name} (rowid, heading, body) VALUES (new.id, new.heading, new.body); END;
CREATE TRIGGER IF NOT EXISTS {name}_delete AFTER DELETE ON sections WHEN {old} BEGIN INSERT INTO {name} ({name}, rowid, heading, body) VALUES ('delete', old.id, old.heading, old.body); END;"
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn open(path: &str) -> rusqlite::Result<Connection> {
    let db = Connection::open(path)?;
    db.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
    db.execute_batch(TABLES)?;
    db.execute_batch(crate::adapt::TABLE)?;
    db.execute_batch(&search_tables())?;
    crate::views::create(&db)?;
    Ok(db)
}

pub fn remove_file(db: &Connection, path: &str) -> rusqlite::Result<()> {
    for table in [
        "sections",
        "links",
        "mentions",
        "defines",
        "symbols",
        "imports",
        "fields",
        "requirements",
        "requirement_events",
        "files",
    ] {
        db.prepare_cached(&format!("DELETE FROM {table} WHERE path = ?1"))?
            .execute([path])?;
    }
    Ok(())
}
