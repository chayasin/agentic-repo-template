use super::shared::problem;
use crate::check::{Problem, Repo};

fn part_of<'a>(parts: &'a [String], path: &str) -> Option<&'a str> {
    parts
        .iter()
        .find(|p| path.starts_with(&format!("{p}/")))
        .map(String::as_str)
}

fn imported(repo: &Repo, parts: &[String], target: &str) -> Option<String> {
    let imports = &repo.settings.structure.imports;
    let scoped = target.strip_prefix(&format!("{}/", imports.scope));
    let named = scoped.map(|rest| {
        rest.chars()
            .take_while(|c| c.is_ascii_lowercase() || *c == '-')
    });
    match named
        .map(Iterator::collect::<String>)
        .filter(|n| !n.is_empty())
    {
        Some(name) => {
            let package = format!("{}/{name}", imports.packages);
            Some(part_of(parts, &format!("{package}/")).map_or(package, str::to_string))
        }
        None => part_of(parts, target).map(str::to_string),
    }
}

pub fn allowed(repo: &Repo, part: &str) -> Vec<String> {
    let table = &repo.settings.structure.imports.allowed;
    let list = table.get(part).and_then(|v| v.as_sequence());
    list.map(|l| {
        l.iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect()
    })
    .unwrap_or_default()
}

pub fn check(repo: &Repo) -> rusqlite::Result<Vec<Problem>> {
    let table = &repo.settings.structure.imports.allowed;
    let parts: Vec<String> = table
        .keys()
        .filter_map(|k| k.as_str().map(String::from))
        .collect();
    let mut statement = repo
        .db
        .prepare("SELECT DISTINCT path, target, line FROM imports ORDER BY path, line")?;
    let rows = statement.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })?;
    let mut problems = Vec::new();
    for row in rows {
        let (path, target, line) = row?;
        let Some(part) = part_of(&parts, &path) else {
            continue;
        };
        let Some(to) = imported(repo, &parts, &target) else {
            continue;
        };
        if to != part && !allowed(repo, part).contains(&to) {
            let message = format!("{part} may not import {to}");
            problems.push(problem(&path, line, "S-12", message));
        }
    }
    Ok(problems)
}
