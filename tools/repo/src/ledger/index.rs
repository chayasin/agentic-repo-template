use super::events;
use crate::read::Parsed;
use rusqlite::{Connection, params};

fn one(p: &Parsed, key: &str) -> String {
    let found = p.fields.iter().find(|f| f.key == key && f.idx < 0);
    found.map(|f| f.value.clone()).unwrap_or_default()
}

pub fn insert(db: &Connection, p: &Parsed) -> rusqlite::Result<()> {
    if p.kind != "requirement" {
        return Ok(());
    }
    db.prepare_cached("INSERT INTO requirements VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?
        .execute(params![
            p.path,
            one(p, "id"),
            one(p, "title"),
            one(p, "state"),
            one(p, "area"),
            one(p, "## Now")
        ])?;
    let mut event =
        db.prepare_cached("INSERT INTO requirement_events VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")?;
    for (i, e) in events(&one(p, "## History")).iter().enumerate() {
        let at = i64::try_from(i).unwrap_or(0);
        event.execute(params![
            p.path,
            one(p, "id"),
            at,
            e.date,
            e.request,
            e.kind,
            e.words
        ])?;
    }
    Ok(())
}
