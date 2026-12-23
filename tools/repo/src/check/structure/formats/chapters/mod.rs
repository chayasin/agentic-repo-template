mod body;

use super::front::{exists, files_in, list, read, split, text};
use crate::check::structure::shared::problem;
use crate::check::{Problem, Repo};
use crate::contracts::Judge;
use crate::lists::progress::days_of;
use rusqlite::OptionalExtension;
use serde_json::Value;

const CHECK: &str = "S-27";
const KIND: &str = "SELECT kind FROM tasks WHERE id = ?1 OR alias = ?1";

pub struct Chapter<'a> {
    pub path: &'a str,
    pub n: Option<u32>,
    pub head: Value,
}

fn number(path: &str) -> Option<u32> {
    let name = path.rsplit_once('/').map_or(path, |(_, n)| n);
    let (nn, slug) = name.strip_suffix(".md")?.split_once('-')?;
    let fits = nn.len() == 2 && !slug.is_empty();
    let kebab = slug
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if fits && kebab { nn.parse().ok() } else { None }
}

pub fn chapters<'a>(repo: &'a Repo<'a>) -> Vec<Chapter<'a>> {
    let place = repo.settings.places.history_folder();
    let paths = files_in(repo, place);
    let read_one = |path| {
        let head = split(&read(repo, path)).and_then(|f| f.head.ok());
        Chapter {
            path,
            n: number(path),
            head: head.unwrap_or(Value::Null),
        }
    };
    paths.into_iter().map(read_one).collect()
}

fn by_faults(repo: &Repo, head: &Value) -> Vec<String> {
    let by = text(head, "by");
    if by.is_empty() {
        return Vec::new();
    }
    let kind: Option<Option<String>> = repo
        .db
        .query_row(KIND, [&by], |r| r.get(0))
        .optional()
        .unwrap_or(None);
    match kind {
        None => vec![format!("by {by} names no task")],
        Some(k) if k.as_deref() != Some("retro") => vec![format!("by {by} is not a retro task")],
        Some(_) => Vec::new(),
    }
}

fn frozen_faults(repo: &Repo, head: &Value) -> Vec<String> {
    let adapt = &repo.settings.years.adapt;
    let areas = repo.settings.places.areas_folder();
    list(head, "frozen")
        .into_iter()
        .filter_map(|p| {
            if !p.starts_with("docs/") || !exists(repo, &p) {
                Some(format!("frozen {p} is no doc under docs/"))
            } else if adapt.is_living(areas, &p) {
                Some(format!("frozen {p} is a living doc, never frozen"))
            } else {
                None
            }
        })
        .collect()
}

fn own_faults(repo: &Repo, c: &Chapter) -> Vec<String> {
    let mut faults = Vec::new();
    if c.n.is_none() {
        faults.push("the name is not <nn>-<slug>.md".to_owned());
    }
    let (from, to) = (text(&c.head, "from"), text(&c.head, "to"));
    if days_of(&to) < days_of(&from) {
        faults.push(format!("to {to} is before from {from}"));
    }
    let milestone = text(&c.head, "milestone");
    let known = repo
        .settings
        .tasks
        .milestones
        .iter()
        .any(|m| m.id == milestone);
    if !milestone.is_empty() && !known {
        faults.push(format!("milestone {milestone} is not in the settings"));
    }
    faults.extend(by_faults(repo, &c.head));
    faults.extend(frozen_faults(repo, &c.head));
    faults
}

fn order_faults(all: &[Chapter]) -> Vec<(usize, String)> {
    let mut faults = Vec::new();
    for (i, c) in all.iter().enumerate() {
        let want = u32::try_from(i + 1).unwrap_or(0);
        if c.n.is_some_and(|n| n != want) {
            faults.push((
                i,
                format!(
                    "numbered {:02}, one above the last is {want:02}",
                    c.n.unwrap_or(0)
                ),
            ));
        }
        let milestone = text(&c.head, "milestone");
        let Some(before) = all[..i]
            .iter()
            .rev()
            .find(|b| text(&b.head, "milestone") == milestone)
        else {
            continue;
        };
        if before.head.get("ends").and_then(Value::as_bool) == Some(true) {
            faults.push((i, format!("{milestone} ended with {}", before.path)));
        }
        let after = days_of(&text(&before.head, "to")).map(|d| d + 1);
        if after.is_some() && after != days_of(&text(&c.head, "from")) {
            faults.push((
                i,
                format!(
                    "from is not the day after {}'s to: a gap or an overlap",
                    before.path
                ),
            ));
        }
    }
    faults
}

pub fn check(repo: &Repo, judge: &Judge) -> Vec<Problem> {
    let all = chapters(repo);
    let mut problems = Vec::new();
    for c in &all {
        let mut faults = judge.errors("repo-chapter", &c.head).unwrap_or_default();
        faults = faults
            .into_iter()
            .map(|e| format!("repo-chapter.json refuses the header: {e}"))
            .collect();
        faults.extend(own_faults(repo, c));
        faults.extend(body::faults(&read(repo, c.path), c.n));
        problems.extend(
            faults
                .into_iter()
                .map(|m| problem(c.path, 1, CHECK, format!("chapter: {m}"))),
        );
    }
    for (i, m) in order_faults(&all) {
        problems.push(problem(all[i].path, 1, CHECK, format!("chapter: {m}")));
    }
    problems
}

pub fn frozen_paths(repo: &Repo) -> std::collections::HashMap<String, String> {
    let mut found = std::collections::HashMap::new();
    for c in chapters(repo) {
        for p in list(&c.head, "frozen") {
            found.entry(p).or_insert_with(|| c.path.to_owned());
        }
    }
    found
}
