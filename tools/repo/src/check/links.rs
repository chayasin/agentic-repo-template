use super::{Problem, Repo};
use std::collections::{HashMap, HashSet};

pub fn slug(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

fn headings(repo: &Repo) -> rusqlite::Result<HashMap<String, HashSet<String>>> {
    let mut found: HashMap<String, HashSet<String>> = HashMap::new();
    let mut statement = repo.db.prepare(
        "SELECT DISTINCT s.path, s.heading FROM sections s JOIN links l ON l.target = s.path AND l.anchor != ''",
    )?;
    let rows = statement.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (path, heading) = row?;
        found.entry(path).or_default().insert(slug(&heading));
    }
    Ok(found)
}

fn unfinished_tasks(repo: &Repo) -> rusqlite::Result<HashSet<String>> {
    let prefix = format!("{}/%", crate::lists::bare(&repo.settings.places.tasks));
    let mut statement = repo.db.prepare(
        "SELECT path FROM fields WHERE key = 'state' AND value != 'done' AND path LIKE ?1",
    )?;
    let rows = statement.query_map([prefix], |r| r.get::<_, String>(0))?;
    rows.collect()
}

fn tool_example(target: &str) -> bool {
    target
        .strip_prefix(crate::contracts::TOOL)
        .and_then(|rest| rest.strip_prefix('/'))
        .is_some_and(|name| name.ends_with(".example.json") || name.ends_with(".cases.tsv"))
}

pub fn check(repo: &Repo) -> rusqlite::Result<Vec<Problem>> {
    let anchors = headings(repo)?;
    let unfinished = unfinished_tasks(repo)?;
    let mut statement = repo.db.prepare(
        "SELECT l.path, l.target, l.anchor, l.line FROM links l JOIN files f ON f.path = l.path WHERE f.kind != 'owner' AND l.path LIKE '%.md'",
    )?;
    let rows = statement.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, i64>(3)?,
        ))
    })?;
    let mut problems = Vec::new();
    let left = super::branch::records_left_to_main(repo);
    let published = !repo.files.iter().any(|f| tool_example(f));
    for row in rows {
        let (path, target, anchor, line) = row?;
        if left(&path) || (published && tool_example(&target)) {
            continue;
        }
        let message =
            if !repo.files.contains(target.as_str()) && !repo.folders.contains(target.as_str()) {
                (!unfinished.contains(&path)).then(|| format!("no file {target}"))
            } else if !anchor.is_empty()
                && target.ends_with(".md")
                && !anchors.get(&target).is_some_and(|h| h.contains(&anchor))
            {
                Some(format!("no heading #{anchor} in {target}"))
            } else {
                None
            };
        problems.extend(message.map(|message| Problem {
            path,
            line,
            check: "S-6",
            message,
        }));
    }
    Ok(problems)
}
