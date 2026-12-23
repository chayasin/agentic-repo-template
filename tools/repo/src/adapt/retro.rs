use rusqlite::{Connection, OptionalExtension};

const SHOWN: usize = 3;
const NEWEST: &str = "SELECT id, COALESCE(opened, '') FROM tasks WHERE kind = 'retro' AND state <> 'dropped' ORDER BY n DESC LIMIT 1";
const CLOSED: &str = "SELECT id, COALESCE(opened, '') FROM tasks WHERE kind = 'retro' AND state = 'done' ORDER BY n DESC LIMIT 1";
const PLANNED: &str = "SELECT id FROM tasks WHERE kind = 'retro' AND state IN ('open', 'claimed', 'blocked') ORDER BY n";
const ENDED: &str = "SELECT g.id, MAX(c.done) FROM tasks g JOIN tasks c ON c.parent = g.id
WHERE g.kind = 'goal'
GROUP BY g.id
HAVING SUM(c.state NOT IN ('done', 'dropped')) = 0 AND MAX(c.done) > ?1
ORDER BY MAX(c.done) DESC, g.n DESC";
const ADAPTED: &str = "SELECT DISTINCT t.id, t.title FROM tasks t
JOIN task_links l ON l.task = t.id AND l.field = 'from'
JOIN tasks r ON r.id = l.target AND r.kind = 'retro'
WHERE t.state = 'done' AND COALESCE(t.done, '') >= ?1
ORDER BY t.n";

fn pairs(db: &Connection, sql: &str, since: &str) -> rusqlite::Result<Vec<(String, String)>> {
    let mut statement = db.prepare(sql)?;
    let found = statement.query_map([since], |r| Ok((r.get(0)?, r.get(1)?)))?;
    found.collect()
}

fn ids(db: &Connection, sql: &str) -> rusqlite::Result<Vec<String>> {
    let mut statement = db.prepare(sql)?;
    let found = statement.query_map([], |r| r.get(0))?;
    found.collect()
}

fn ended(db: &Connection, since: &str) -> rusqlite::Result<Option<String>> {
    let goals = pairs(db, ENDED, since)?;
    if goals.is_empty() {
        return Ok(None);
    }
    let shown: Vec<String> = goals
        .iter()
        .take(SHOWN)
        .map(|(id, day)| format!("{id} ended {day}"))
        .collect();
    let more = goals.len().saturating_sub(SHOWN);
    let tail = if more > 0 {
        format!(", {more} more")
    } else {
        String::new()
    };
    Ok(Some(format!("{}{tail}", shown.join(", "))))
}

fn due(db: &Connection, since: &str) -> rusqlite::Result<String> {
    let mut reasons = Vec::new();
    if let Some(goals) = ended(db, since)? {
        reasons.push(goals);
    }
    let planned = ids(db, PLANNED)?;
    if !planned.is_empty() {
        reasons.push(format!("planned: {}", planned.join(", ")));
    }
    Ok(if reasons.is_empty() {
        "no".to_owned()
    } else {
        reasons.join("; ")
    })
}

fn adapted(db: &Connection, last: Option<&(String, String)>) -> rusqlite::Result<String> {
    let Some((id, opened)) = last else {
        return Ok("no retro yet".to_owned());
    };
    let done = pairs(db, ADAPTED, opened)?;
    let names: Vec<String> = done
        .iter()
        .map(|(t, title)| format!("{t} {title}"))
        .collect();
    let list = if names.is_empty() {
        "nothing".to_owned()
    } else {
        names.join("; ")
    };
    Ok(format!("since {id}: {list}"))
}

fn last(db: &Connection, sql: &str) -> rusqlite::Result<Option<(String, String)>> {
    db.query_row(sql, [], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
}

pub fn lines(db: &Connection) -> rusqlite::Result<String> {
    let newest = last(db, NEWEST)?;
    let since = newest.as_ref().map_or("", |(_, opened)| opened.as_str());
    Ok(format!(
        "- **Retro due:** {}\n- **Adapted:** {}",
        due(db, since)?,
        adapted(db, last(db, CLOSED)?.as_ref())?
    ))
}
