use crate::branch::git;
use rusqlite::{Connection, params};
use std::path::Path;

pub fn commit_of(root: &Path, id: &str) -> Option<String> {
    let pattern = format!("^Task: {id}$");
    let found = git::text(root, &["log", "-n1", "--format=%h", "--grep", &pattern]);
    (!found.is_empty()).then_some(found)
}

fn flag(args: &[String], name: &str) -> Option<String> {
    let at = args.iter().position(|a| a == &format!("--{name}"))?;
    args.get(at + 1).cloned()
}

pub fn list(db: &Connection, args: &[String]) -> Result<Vec<String>, String> {
    let (state, area) = (flag(args, "state"), flag(args, "area"));
    let sql = "SELECT id, state, area, title FROM requirements WHERE (?1 IS NULL OR state = ?1) AND (?2 IS NULL OR area = ?2) ORDER BY CAST(substr(id, 4) AS INTEGER)";
    let mut statement = db.prepare(sql).map_err(|e| e.to_string())?;
    let rows = statement
        .query_map(params![state, area], |r| {
            let cell = |i| r.get::<_, String>(i);
            Ok(format!(
                "{}  {}  {}  {}",
                cell(0)?,
                cell(1)?,
                cell(2)?,
                cell(3)?
            ))
        })
        .map_err(|e| e.to_string())?;
    rows.map(|r| r.map_err(|e| e.to_string())).collect()
}

fn words_of(db: &Connection, request: &str) -> String {
    let day = crate::messages::day_of(request).unwrap_or_default();
    let stamp = day.get(..6).unwrap_or("");
    let dir = format!(
        "records/requests/{}/{}/",
        stamp.get(..4).unwrap_or(""),
        stamp.get(4..).unwrap_or("")
    );
    let sql =
        "SELECT body FROM sections WHERE path LIKE ?1 AND heading LIKE ?2 ORDER BY id DESC LIMIT 1";
    let body: Option<String> = db
        .query_row(
            sql,
            params![format!("{dir}%"), format!("{request} · %")],
            |r| r.get(0),
        )
        .ok();
    let first = body.unwrap_or_default();
    let line = first
        .lines()
        .find(|l| !l.trim().is_empty() && !l.starts_with("```"));
    line.unwrap_or("").trim().chars().take(100).collect()
}

fn tasks_of(db: &Connection, root: &Path, id: &str) -> Result<Vec<String>, String> {
    let sql = "SELECT d.value, s.value, t.value FROM fields f JOIN fields d ON d.path = f.path AND d.key = 'id' JOIN fields s ON s.path = f.path AND s.key = 'state' JOIN fields t ON t.path = f.path AND t.key = 'title' WHERE f.key = 'for' AND f.value = ?1 ORDER BY f.path";
    let mut statement = db.prepare(sql).map_err(|e| e.to_string())?;
    let rows = statement
        .query_map([id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    let mut lines = Vec::new();
    for row in rows {
        let (task, state, title) = row.map_err(|e| e.to_string())?;
        let commit = commit_of(root, &task).map_or(String::new(), |c| format!("  commit {c}"));
        lines.push(format!("  {task}  {state}{commit}  {title}"));
    }
    Ok(lines)
}

pub fn story(db: &Connection, root: &Path, id: &str) -> Result<Vec<String>, String> {
    let sql = "SELECT path, state, area, title, now FROM requirements WHERE id = ?1";
    let found = db.query_row(sql, [id], |r| {
        let cell = |i| r.get::<_, String>(i);
        Ok((cell(0)?, cell(1)?, cell(2)?, cell(3)?, cell(4)?))
    });
    let (path, state, area, title, now) = found.map_err(|_| format!("no requirement {id}"))?;
    let mut out = vec![
        format!("{id}  {state}  {area}  {title}"),
        path.clone(),
        String::new(),
        format!("Now: {now}"),
        String::new(),
        "History:".into(),
    ];
    let mut statement = db
        .prepare("SELECT date, request, kind, words FROM requirement_events WHERE path = ?1 ORDER BY idx")
        .map_err(|e| e.to_string())?;
    let rows = statement
        .query_map([&path], |r| {
            let cell = |i| r.get::<_, String>(i);
            Ok((cell(0)?, cell(1)?, cell(2)?, cell(3)?))
        })
        .map_err(|e| e.to_string())?;
    for row in rows {
        let (date, request, kind, words) = row.map_err(|e| e.to_string())?;
        out.push(format!("  {date}  {request}  {kind}  {words}"));
        if kind != "met" {
            out.push(format!("      the owner: {}", words_of(db, &request)));
        }
    }
    out.extend([String::new(), "Tasks:".into()]);
    out.extend(tasks_of(db, root, id)?);
    Ok(out)
}
