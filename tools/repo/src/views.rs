mod agents;
mod headers;
mod settings;
mod tasks;
#[cfg(test)]
mod tests;

use crate::adapt::views as adapt;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior};

pub const CONTRACTS: [(&str, &str); 10] = [
    ("tools/repo/docs/contracts/repo/role.md", headers::ROLES),
    ("tools/repo/docs/contracts/repo/kind.md", headers::KINDS),
    ("tools/repo/docs/contracts/repo/area.md", headers::AREAS),
    (
        "tools/repo/docs/contracts/repo/chapter.md",
        headers::CHAPTERS,
    ),
    (
        "tools/repo/docs/contracts/repo/folder-agents.md",
        agents::FOLDER_AGENTS,
    ),
    ("tools/repo/docs/contracts/repo/task-views.md", tasks::TASKS),
    (
        "tools/repo/docs/contracts/repo/settings/views.md",
        settings::SETTINGS,
    ),
    ("tools/repo/docs/contracts/repo/verdict.md", adapt::VERDICTS),
    ("tools/repo/docs/contracts/repo/land.md", adapt::LANDS),
    ("tools/repo/docs/contracts/repo/lesson.md", adapt::LESSONS),
];

fn version() -> String {
    let all: Vec<&str> = CONTRACTS.iter().map(|(_, sql)| *sql).collect();
    xxhash_rust::xxh3::xxh3_64(all.join("\n").as_bytes()).to_string()
}

fn view_names(db: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut statement = db.prepare("SELECT name FROM sqlite_master WHERE type = 'view'")?;
    let names = statement.query_map([], |r| r.get(0))?;
    names.collect()
}

fn current(db: &Connection, want: &str) -> rusqlite::Result<bool> {
    let have: Option<String> = db
        .query_row("SELECT value FROM meta WHERE key = 'views'", [], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(have.as_deref() == Some(want))
}

pub fn create(db: &Connection) -> rusqlite::Result<()> {
    let want = version();
    if current(db, &want)? {
        return Ok(());
    }
    let tx = Transaction::new_unchecked(db, TransactionBehavior::Immediate)?;
    if current(&tx, &want)? {
        return Ok(());
    }
    for name in view_names(&tx)? {
        tx.execute_batch(&format!("DROP VIEW IF EXISTS \"{name}\""))?;
    }
    for (_, sql) in CONTRACTS {
        tx.execute_batch(sql)?;
    }
    tx.execute("INSERT OR REPLACE INTO meta VALUES ('views', ?1)", [want])?;
    tx.commit()
}
