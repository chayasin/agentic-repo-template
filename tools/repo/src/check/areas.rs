use super::{Problem, Repo};
use crate::contracts::TOOL;
use crate::fields::AGENTS_TITLE;
use rusqlite::Connection;
use std::collections::BTreeMap;

const UNNAMED: &str = "SELECT f.path, x.value FROM files f
  JOIN fields x ON x.path = f.path AND x.key = 'area' AND x.idx = -1
  WHERE f.kind IN ('task', 'adr') AND x.value NOT IN (SELECT name FROM area_names)
  ORDER BY f.path";

const UNPLACED: &str = "SELECT f.path FROM files f
  WHERE f.kind IN ('code', 'test')
    AND EXISTS (SELECT 1 FROM area_paths p JOIN areas a ON a.name = p.area
      WHERE p.excluded = 0 AND a.status <> 'retired')
    AND f.path NOT IN (SELECT path FROM file_area)
  ORDER BY f.path";

const PLACED: &str = "SELECT g.path, g.area, a.area FROM folder_agents g
  LEFT JOIN file_area a ON a.path = g.path ORDER BY g.path";

fn problem(path: &str, line: i64, check: &'static str, message: String) -> Problem {
    Problem {
        path: path.into(),
        line,
        check,
        message,
    }
}

fn rows<const N: usize>(db: &Connection, sql: &str) -> rusqlite::Result<Vec<[Option<String>; N]>> {
    let mut statement = db.prepare(sql)?;
    let found = statement.query_map([], |r| {
        let mut row: [Option<String>; N] = std::array::from_fn(|_| None);
        for (i, cell) in row.iter_mut().enumerate() {
            *cell = r.get(i)?;
        }
        Ok(row)
    })?;
    found.collect()
}

fn unnamed(db: &Connection, folder: &str) -> rusqlite::Result<Vec<Problem>> {
    Ok(rows::<2>(db, UNNAMED)?
        .into_iter()
        .map(|[path, area]| {
            let (path, area) = (path.unwrap_or_default(), area.unwrap_or_default());
            problem(
                &path,
                0,
                "S-5",
                format!("area {area} names no area file in {folder}"),
            )
        })
        .collect())
}

fn unplaced(db: &Connection, folder: &str) -> rusqlite::Result<Vec<Problem>> {
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    let tool = TOOL.trim_end_matches("contracts");
    for [path] in rows::<1>(db, UNPLACED)? {
        let path = path.unwrap_or_default();
        if path.starts_with(tool) {
            continue;
        }
        let parent = path.rsplit_once('/').map_or("", |(p, _)| p);
        *by.entry(format!("{parent}/")).or_default() += 1;
    }
    Ok(by
        .into_iter()
        .map(|(dir, n)| {
            let message = format!(
                "code files in no area: {n}; add the folder to an area's paths in {folder}"
            );
            problem(&dir, 0, "S-21 warn", message)
        })
        .collect())
}

fn placed(db: &Connection) -> rusqlite::Result<Vec<Problem>> {
    let mut found = Vec::new();
    for [path, named, actual] in rows::<3>(db, PLACED)? {
        let path = path.unwrap_or_default();
        let message = match (named, actual) {
            (_, None) => {
                "the folder is in no live area; an AGENTS.md below the root needs one".to_owned()
            }
            (Some(n), Some(a)) if n == a => continue,
            (n, Some(a)) => format!(
                "the title names area {}, the folder is in {a}",
                n.unwrap_or_default()
            ),
        };
        found.push(problem(&path, 1, "S-23", message));
    }
    Ok(found)
}

fn forbidden(repo: &Repo) -> Vec<String> {
    let p = &repo.settings.places;
    let mut all: Vec<String> = repo.settings.owner_paths.paths.clone();
    all.extend(
        [
            &p.requests,
            &p.questions,
            &p.tasks,
            &p.requirements,
            &p.sessions,
        ]
        .map(Clone::clone),
    );
    all.iter()
        .map(|f| format!("{}/", f.trim_end_matches('/')))
        .collect()
}

fn body(path: &str, text: &str) -> Option<Problem> {
    let mut lines = text.lines().zip(1..);
    if !lines
        .next()
        .is_some_and(|(l, _)| l.starts_with(AGENTS_TITLE))
    {
        let message = format!("the first line is not `{AGENTS_TITLE}<area>`");
        return Some(problem(path, 1, "S-23", message));
    }
    lines
        .find(|(l, _)| !l.is_empty() && !l.starts_with("- "))
        .map(|(_, n)| problem(path, n, "S-23", "rules only: each line a `- ` item".into()))
}

fn pair(repo: &Repo, path: &str) -> Option<Problem> {
    let (folder, name) = path.rsplit_once('/')?;
    let read = |p: &str| std::fs::read_to_string(repo.root.join(p)).ok();
    if name == "CLAUDE.md" {
        let beside = format!("{folder}/AGENTS.md");
        return (!repo.files.contains(beside.as_str())).then(|| {
            problem(
                path,
                0,
                "S-23",
                "a CLAUDE.md below the root needs an AGENTS.md beside it".into(),
            )
        });
    }
    let claude = format!("{folder}/CLAUDE.md");
    if read(&claude).as_deref() != Some("@AGENTS.md\n") {
        let message = format!("{claude} must hold one line, @AGENTS.md");
        return Some(problem(path, 0, "S-23", message));
    }
    body(path, &read(path)?)
}

fn folder_files(repo: &Repo) -> Vec<Problem> {
    let forbidden = forbidden(repo);
    let mut found = Vec::new();
    let mut paths: Vec<&str> = repo
        .files
        .iter()
        .copied()
        .filter(|p| p.ends_with("/AGENTS.md") || p.ends_with("/CLAUDE.md"))
        .collect();
    paths.sort_unstable();
    for path in paths {
        if forbidden.iter().any(|f| path.starts_with(f.as_str())) {
            found.push(problem(
                path,
                0,
                "S-23",
                "no AGENTS.md or CLAUDE.md in the owner's folder or a records place".into(),
            ));
            continue;
        }
        found.extend(pair(repo, path));
    }
    found
}

pub fn check(repo: &Repo) -> rusqlite::Result<Vec<Problem>> {
    let folder = repo.settings.places.areas_folder();
    let mut found = unnamed(repo.db, folder)?;
    found.extend(unplaced(repo.db, folder)?);
    found.extend(placed(repo.db)?);
    found.extend(folder_files(repo));
    Ok(found)
}

#[cfg(test)]
pub mod tests;
