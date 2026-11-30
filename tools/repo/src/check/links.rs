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

pub fn check(repo: &Repo) -> rusqlite::Result<Vec<Problem>> {
    let anchors = headings(repo)?;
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
    for row in rows {
        let (path, target, anchor, line) = row?;
        if left(&path) {
            continue;
        }
        let message =
            if !repo.files.contains(target.as_str()) && !repo.folders.contains(target.as_str()) {
                Some(format!("no file {target}"))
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
